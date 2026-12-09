#!/usr/bin/env python3
"""PRISM performance regression gate.

Compares a lab run (`raw.jsonl` from scripts/lab.py) with the frozen
reference (`docs/evidence/0.3/perf-reference.jsonl` by default) using **ratios
measured on the same machine in the same run**, never absolute numbers, so
it holds on any Mac:

  * overhead   PRISM / Kit frame p50 and CPU ms/frame per scenario and
               backend (`kit-eq` when both runs have it: same visual
               complexity; the base stack must match in both runs)
  * memory     PRISM / Kit footprint per material scenario and backend
  * idle       PRISM idle CPU, absolute ceiling (target: <= 0.1 %)
  * release    glass-churn: native resources must be released

A check fails when the current ratio exceeds the reference ratio by more
than its tolerance: the larger of a floor and twice the reference's own
run-to-run spread (IQR of the per-run ratios). Missing metrics, a missing
Kit stack and too few runs are failures. Prints a table; exits 1 on failure
only with --strict.

Coverage: every scenario/backend the reference measured is mandatory. Under
--strict a case, backend (idle, glass-churn release) or metric the current run
did not produce is a failure (`MISSING case`), and so is a run that evaluated
nothing: a partial run can never pass. Without --strict the same gaps are
listed as `not measured` and do not fail, so a short CI run stays informative.
CI runs it without --strict (shared runners are noisy); run it with
--strict locally before a release.

    python3 scripts/lab.py --runs 3 --scenarios idle,scroll,dashboard,glass,glass-churn,app \\
        --out target/perf-gate
    python3 scripts/perf_gate.py target/perf-gate/raw.jsonl --strict
"""
import argparse
import json
import statistics
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REFERENCE = ROOT / "docs/evidence/0.3/perf-reference.jsonl"

# Tolerance floors above the reference ratio before a check fails.
OVERHEAD_FLOOR = 0.10   # 10 % more PRISM work per frame relative to Kit
MEMORY_FLOOR = 0.15     # 15 % more footprint relative to Kit
IDLE_CPU_CEILING = 0.1  # percent, absolute (spec target)
MATERIAL_SCENARIOS = {"glass1", "glass", "glass-stack", "glass-churn", "app"}
OVERHEAD_METRICS = [("frame p50", "work_ms.p50"), ("CPU ms/frame", "process.cpu_ms_per_frame")]


def load(path):
    recs = []
    for line in Path(path).read_text().splitlines():
        if line.strip():
            r = json.loads(line)
            if not r.get("tainted"):
                recs.append(r)
    return recs


def get(rec, dotted):
    for part in dotted.split("."):
        if not isinstance(rec, dict):
            return None
        rec = rec.get(part)
    return rec


def base_stack(current, reference, scenario, backend):
    """The Kit stack both runs measured for this case: kit-eq first."""
    for stack in ("kit-eq", "kit"):
        if all(any(r["scenario"] == scenario and r["backend"] == backend and r["stack"] == stack
                   for r in recs) for recs in (current, reference)):
            return stack
    return None


def run_ratios(recs, scenario, backend, base, metric):
    """PRISM / base per run index (runs pair up: same order seed and cooldown)."""
    by_run = defaultdict(dict)
    for r in recs:
        if r["scenario"] == scenario and r["backend"] == backend and r["stack"] in ("prism", base):
            v = get(r, metric)
            if v is not None:
                by_run[r.get("run", 0)][r["stack"]] = v
    return [d["prism"] / d[base] for d in by_run.values() if "prism" in d and d.get(base)]


def iqr(xs):
    if len(xs) < 4:
        return (max(xs) - min(xs)) if xs else 0.0
    q = statistics.quantiles(xs, n=4)
    return q[2] - q[0]


def compare(current, reference, metric, floor, label, scenarios, rows, min_runs, strict=False):
    ok = True
    cases = sorted({(r["scenario"], r["backend"]) for r in reference
                    if r["stack"] == "prism" and r["scenario"] in scenarios
                    and get(r, metric) is not None})
    ran = {(r["scenario"], r["backend"]) for r in current if r["stack"] == "prism"}
    if not cases:
        # A reference without this metric cannot certify anything.
        rows.append((label, "(reference)", "-", "-", "-", "MISSING reference" if strict else "not measured"))
        return not strict
    for scenario, backend in cases:
        case = f"{scenario} / {backend}"
        if (scenario, backend) not in ran:
            # Never silently skipped: the gap is listed, and fails a strict run.
            rows.append((label, case, "-", "-", "-", "MISSING case" if strict else "not measured"))
            ok &= not strict
            continue
        base = base_stack(current, reference, scenario, backend)
        if base is None:
            rows.append((label, case, "-", "-", "-", "MISSING kit stack"))
            ok = False
            continue
        ref = run_ratios(reference, scenario, backend, base, metric)
        cur = run_ratios(current, scenario, backend, base, metric)
        if len(cur) < min_runs or not ref:
            rows.append((label, case, f"{len(ref)} runs", f"{len(cur)} runs",
                         f">= {min_runs} runs", "MISSING data"))
            ok = False
            continue
        ref_m, cur_m = statistics.median(ref), statistics.median(cur)
        tolerance = max(floor, 2 * iqr(ref) / ref_m)
        limit = ref_m * (1 + tolerance)
        passed = cur_m <= limit
        ok &= passed
        rows.append((label, f"{case} vs {base}", f"{ref_m:.2f}", f"{cur_m:.2f}",
                     f"<= {limit:.2f}", "ok" if passed else "REGRESSION"))
    return ok


def evaluate(current, reference, min_runs=1, strict=False):
    """Runs every check; returns (rows, ok). Pure: no I/O, testable."""
    rows = []
    ok = True
    everything = {r["scenario"] for r in reference}
    for name, metric in OVERHEAD_METRICS:
        ok &= compare(current, reference, metric, OVERHEAD_FLOOR, f"overhead {name}",
                      everything - {"idle"}, rows, min_runs, strict)
    ok &= compare(current, reference, "memory.total_mb", MEMORY_FLOOR, "memory",
                  MATERIAL_SCENARIOS, rows, min_runs, strict)

    def prism(recs, scenario, backend=None):
        return [r for r in recs if r["scenario"] == scenario and r["stack"] == "prism"
                and (backend is None or r["backend"] == backend)]

    # Idle: every backend the reference measured must be measured now.
    idle = defaultdict(list)
    for r in prism(current, "idle"):
        idle[r["backend"]].append(get(r, "process.cpu_percent"))
    for backend in sorted({r["backend"] for r in prism(reference, "idle")} | set(idle)):
        if backend not in idle:
            rows.append(("idle cpu", backend, "-", "-", f"<= {IDLE_CPU_CEILING} %",
                         "MISSING case" if strict else "not measured"))
            ok &= not strict
            continue
        values = [v for v in idle[backend] if v is not None]
        if not values:
            rows.append(("idle cpu", backend, "-", "-", f"<= {IDLE_CPU_CEILING} %", "MISSING data"))
            ok = False
            continue
        cpu = statistics.median(values)
        passed = cpu <= IDLE_CPU_CEILING
        ok &= passed
        rows.append(("idle cpu", backend, "-", f"{cpu:.2f} %", f"<= {IDLE_CPU_CEILING} %",
                     "ok" if passed else "REGRESSION"))

    # Release: only gpui-fast composites glass (gpui-pre has nothing to
    # release), and it must have been measured whenever the reference did.
    churn = prism(current, "glass-churn", "gpui-fast")
    if not churn and prism(reference, "glass-churn", "gpui-fast"):
        rows.append(("release", "gpui-fast", "-", "-", "released",
                     "MISSING case" if strict else "not measured"))
        ok &= not strict
    for r in churn:
        released = get(r, "release.observed")
        passed = bool(released)
        ok &= passed
        rows.append(("release", f"{r['backend']} run {r.get('run')}", "-",
                     f"{get(r, 'release.ms')} ms", "released",
                     "ok" if passed else ("MISSING data" if released is None else "REGRESSION")))

    if strict and not any(row[-1] == "ok" for row in rows):
        rows.append(("coverage", "-", "-", "-", ">= 1 check", "MISSING data"))
        ok = False
    return rows, ok


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("current", help="raw.jsonl of the run to check")
    ap.add_argument("--reference", default=str(REFERENCE))
    ap.add_argument("--min-runs", type=int, default=1, help="paired runs needed per case")
    ap.add_argument("--strict", action="store_true",
                    help="exit 1 on a regression or on any missing case, backend or metric")
    args = ap.parse_args(argv)

    current, reference = load(args.current), load(args.reference)
    if not current or not reference:
        print("perf_gate: no untainted records in", args.current if not current else args.reference)
        return 1 if args.strict else 0
    rows, ok = evaluate(current, reference, args.min_runs, args.strict)

    header = ("check", "case", "ref", "now", "limit", "")
    widths = [max(len(str(c)) for c in col) for col in zip(*rows, header)]
    for row in (header, *rows):
        print("  ".join(str(c).ljust(w) for c, w in zip(row, widths)))
    print("perf_gate:", "PASS" if ok else "REGRESSION")
    return 0 if ok or not args.strict else 1


if __name__ == "__main__":
    sys.exit(main())
