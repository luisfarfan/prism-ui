#!/usr/bin/env python3
"""PRISM comparative lab runner.

Builds prism-lab for gpui-pre and gpui-fast, runs every scenario on the
GPUI Kit and PRISM stacks several times (interleaved, so thermal drift and
background noise spread across variants instead of biasing one), samples GPU
utilisation while each run is live (macOS, `ioreg`, no privileges needed),
and writes raw JSONL plus a Markdown summary of medians across runs.

    scripts/lab.py [--runs 5] [--warmup 120] [--frames 600]
                   [--scenarios a,b] [--stacks kit,prism] [--backends pre,fast]
                   [--extra-bin NAME=PATH] [--out docs/evidence/0.2/lab]

Variants: A = kit/gpui-pre, B = kit/gpui-fast, D = prism/gpui-pre,
E = prism/gpui-fast. `--extra-bin bezel=PATH` adds an external binary that
speaks the same CLI and JSON (variant C, built outside this repository).
"""

import argparse
import json
import os
import signal
import platform
import re
import statistics
import subprocess
import sys
import threading
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCENARIOS = ["idle", "startup", "dashboard", "table", "list", "tree", "logs",
             "editor", "scroll", "resize", "animation", "glass"]
BUILDS = {
    "pre": (["cargo", "build", "--release", "-p", "prism-lab"], "target/release/prism-lab"),
    "fast": (["cargo", "build", "--release", "-p", "prism-lab", "--no-default-features",
              "--features", "gpui-fast"], "target/fast/release/prism-lab"),
}
VARIANT = {("kit", "gpui-pre"): "A", ("kit", "gpui-fast"): "B", ("bezel", "bezel-gpui"): "C",
           ("prism", "gpui-pre"): "D", ("prism", "gpui-fast"): "E"}


def gpu_sampler(stop, out):
    """Polls IOAccelerator 'Device Utilization %' (system-wide) every 200 ms."""
    if sys.platform != "darwin":
        return
    pat = re.compile(r'"Device Utilization %"=(\d+)')
    while not stop.is_set():
        try:
            txt = subprocess.run(["ioreg", "-r", "-d", "1", "-c", "IOAccelerator"],
                                 capture_output=True, text=True, timeout=2).stdout
            m = pat.search(txt)
            if m:
                out.append(int(m.group(1)))
        except Exception:
            pass
        stop.wait(0.2)


def run_one(binary, scenario, stack, args, tmp):
    tmp.unlink(missing_ok=True)
    # Keep the display awake: with the display asleep no frame is
    # presented and a run never completes.
    keep_awake = ["caffeinate", "-d", "-i"] if sys.platform == "darwin" else []
    cmd = keep_awake + [binary, "--scenario", scenario, "--warmup", str(args.warmup),
           "--frames", str(args.frames), "--out", str(tmp)]
    if stack:
        cmd += ["--stack", stack]
    stop, gpu = threading.Event(), []
    t = threading.Thread(target=gpu_sampler, args=(stop, gpu), daemon=True)
    t.start()
    # Own process group, so a timeout kills prism-lab too, not only
    # caffeinate (an orphan would keep rendering and skew later runs).
    proc = subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                            start_new_session=True)
    try:
        proc.wait(timeout=120)
    except subprocess.TimeoutExpired:
        print(f"  timeout: {' '.join(cmd)}", file=sys.stderr)
        try:
            os.killpg(proc.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        proc.wait()
    stop.set()
    t.join()
    if not tmp.exists():
        return None
    rec = json.loads(tmp.read_text().strip().splitlines()[-1])
    # Skip the first ~0.5 s of samples (launch) when there are enough.
    steady = gpu[3:] if len(gpu) > 6 else gpu
    rec["gpu_util_percent"] = round(statistics.mean(steady), 1) if steady else None
    return rec


def get(rec, path):
    cur = rec
    for k in path.split("."):
        if not isinstance(cur, dict) or cur.get(k) is None:
            return None
        cur = cur[k]
    return cur


METRICS = [
    ("first frame ms", "first_frame_ms"),
    ("interval p50", "interval_ms.p50"),
    ("interval p99", "interval_ms.p99"),
    ("interval max", "interval_ms.max"),
    ("work p50", "work_ms.p50"),
    ("work p95", "work_ms.p95"),
    ("work p99", "work_ms.p99"),
    ("work max", "work_ms.max"),
    ("drop@60", "dropped_60hz"),
    ("drop@120", "dropped_120hz"),
    ("CPU %", "process.cpu_percent"),
    ("GPU %", "gpu_util_percent"),
    ("footprint MB", "process.footprint_mb"),
    ("RSS MB", "process.resident_mb"),
]


def summarize(records, args):
    groups = {}
    for r in records:
        key = (r["scenario"], VARIANT.get((r["stack"], r["backend"]), "?"), r["stack"], r["backend"])
        groups.setdefault(key, []).append(r)
    lines = [
        "# PRISM Lab results",
        "",
        f"Host: {platform.platform()} · {platform.machine()} · runs requested per variant: {args.runs} · "
        f"warm-up {args.warmup} frames, measured {args.frames} frames.",
        "",
        "Values are medians across runs; `±` is the spread (max−min) across runs. "
        "`interval` is the time between presented frames (vsync-paced: 8.33 ms at "
        "120 Hz). `work` is CPU time from `render` to the end of `paint` for a frame. "
        "`drop@N` counts intervals above 1.5 refresh periods. `GPU %` is "
        "system-wide IOAccelerator utilisation. Billed energy is kept in the raw "
        "data but not tabulated: macOS updates it lazily, so short windows are "
        "not comparable. "
        "For `startup`, run 1 is cold (first launch after a build), later runs warm.",
        "",
    ]
    for scenario in SCENARIOS:
        rows = [(k, v) for k, v in groups.items() if k[0] == scenario]
        if not rows:
            continue
        rows.sort(key=lambda kv: kv[0][1])
        lines += [f"## {scenario}", ""]
        used = [(n, p) for n, p in METRICS if any(get(r, p) is not None for _, rs in rows for r in rs)]
        lines.append("| variant | " + " | ".join(n for n, _ in used) + " |")
        lines.append("|---|" + "---|" * len(used))
        for (sc, var, stack, backend), rs in rows:
            cells = []
            for _, p in used:
                vals = [get(r, p) for r in rs if get(r, p) is not None]
                if not vals:
                    cells.append("–")
                    continue
                med = statistics.median(vals)
                spread = max(vals) - min(vals)
                cells.append(f"{med:.2f} ±{spread:.2f}" if len(vals) > 1 else f"{med:.2f}")
            lines.append(f"| {var} {stack}/{backend} | " + " | ".join(cells) + " |")
        if scenario == "startup":
            lines.append("")
            for (sc, var, stack, backend), rs in rows:
                # Run 0 is the cold launch; if it failed there is no cold value.
                cold = next((r.get("first_frame_ms") for r in rs if r.get("run") == 0), None)
                warm = [r["first_frame_ms"] for r in rs
                        if r.get("run") != 0 and r.get("first_frame_ms")]
                if warm:
                    cold_txt = f"{cold:.1f} ms" if cold else "n/a (run 1 failed)"
                    lines.append(f"- {var} {stack}/{backend}: cold {cold_txt}, warm median "
                                 f"{statistics.median(warm):.1f} ms")
        lines.append("")
    return "\n".join(lines)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--runs", type=int, default=5)
    ap.add_argument("--warmup", type=int, default=120)
    ap.add_argument("--frames", type=int, default=600)
    ap.add_argument("--scenarios", default=",".join(SCENARIOS))
    ap.add_argument("--stacks", default="kit,prism")
    ap.add_argument("--backends", default="pre,fast")
    ap.add_argument("--extra-bin", action="append", default=[])
    ap.add_argument("--no-build", action="store_true")
    ap.add_argument("--out", default="docs/evidence/0.2/lab")
    args = ap.parse_args()

    os.chdir(ROOT)
    bins = {}
    for b in args.backends.split(","):
        cmd, path = BUILDS[b]
        env = dict(os.environ)
        if b == "fast":
            env["CARGO_TARGET_DIR"] = "target/fast"
        if not args.no_build:
            print("building", b, flush=True)
            subprocess.run(cmd, check=True, env=env)
        bins[b] = str(ROOT / path)
    extras = dict(e.split("=", 1) for e in args.extra_bin)

    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    raw = out / "raw.jsonl"
    tmp = out / ".run.jsonl"
    records = []
    scenarios = args.scenarios.split(",")
    with raw.open("w") as f:
        for run in range(args.runs):
            for scenario in scenarios:
                jobs = [(bins[b], s) for b in bins for s in args.stacks.split(",")]
                jobs += [(p, None) for p in extras.values()]
                for binary, stack in jobs:
                    rec = run_one(binary, scenario, stack, args, tmp)
                    if rec is None:
                        continue  # e.g. an external binary without this scenario
                    rec["run"] = run
                    records.append(rec)
                    f.write(json.dumps(rec) + "\n")
                    f.flush()
                    print(f"run {run} {scenario:<9} {rec['stack']:<5} {rec['backend']:<10} "
                          f"work p50 {get(rec, 'work_ms.p50')} cpu {get(rec, 'process.cpu_percent')}",
                          flush=True)
    tmp.unlink(missing_ok=True)
    (out / "summary.md").write_text(summarize(records, args))
    print("wrote", out / "summary.md")


if __name__ == "__main__":
    main()
