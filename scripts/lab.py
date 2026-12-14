#!/usr/bin/env python3
"""PRISM comparative lab runner (0.3).

Builds prism-lab for gpui-pre and gpui-fast (and, on request, the PRISM 0.2
library with the same lab harness and the isolated Bezel reference), runs
every scenario on every variant several times, interleaved, so thermal drift
and background noise spread across variants instead of biasing one. While a
run is live it samples system GPU utilisation (`ioreg`) and the process's
memory breakdown (`footprint`: IOSurfaces, GPU memory), no privileges needed.
It writes raw JSONL plus a Markdown summary of medians across runs, grouped
in the four benchmarks of docs/benchmarks-0.3.md.

    scripts/lab.py [--runs 5] [--warmup 120] [--frames 600] [--display 1]
                   [--scenarios a,b] [--stacks kit,kit-eq,prism]
                   [--backends pre,fast] [--baseline REF] [--bezel]
                   [--extra-bin NAME=PATH] [--out docs/evidence/0.3/lab]

Variants (stack/backend):
  A kit/gpui-pre      B kit/gpui-fast      C bezel/bezel-gpui
  D prism/gpui-pre    E prism/gpui-fast    (PRISM 0.3, this tree)
  F prism-0.2/gpui-pre  G prism-0.2/gpui-fast  (--baseline: PRISM 0.2 library)
  H kit-eq/gpui-pre   I kit-eq/gpui-fast   (Kit cards structurally equal to PRISM Stat)

Method (docs/benchmarks-0.3.md):
  * The order of the variants is shuffled for every (run, scenario) with a
    recorded seed, with a pause between runs, so position and heat do not
    line up with one variant.
  * Lab windows are unthrottled (GPUI's inactive / Low Power / thermal
    frame caps off) for every stack; the conditions each run saw are
    recorded, and a run is marked `degraded` (Low Power Mode, thermal
    "serious" or worse, or window not active), never retried or dropped:
    the summary reports how many per variant.
  * Memory (`footprint`) is sampled after the measured frames, while the
    lab keeps rendering the same scene unmeasured (`--hold`), so the sample
    never stalls a measured frame. System GPU utilisation is averaged only
    between the lab's STEADY and READY lines.
"""

import argparse
import json
import os
import platform
import random
import re
import shutil
import signal
import statistics
import subprocess
import sys
import threading
import time
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CATEGORIES = [
    ("Engine benchmark",
     "Engines drawing equivalent plain-element content (Kit stack on each backend, Bezel).",
     ["list", "logs", "animation", "resize"]),
    ("Design system benchmark",
     "Equivalent interfaces: GPUI Kit widgets/cards vs PRISM components (`kit-eq` = Kit cards with PRISM Stat's structure).",
     ["dashboard", "scroll", "table", "tree", "editor"]),
    ("Material benchmark",
     "Cost of materials: emulated (Kit, gpui-pre) vs native composited glass (PRISM on gpui-fast).",
     ["glass1", "glass", "glass-stack", "glass-churn"]),
    ("Real application benchmark",
     "A productivity window: material sidebar, floating toolbar, 10k-row table, streaming log.",
     ["app"]),
    ("Process baseline", "Idle cost and startup.", ["idle", "startup"]),
]
SCENARIOS = [s for _, _, group in CATEGORIES for s in group]
BUILDS = {
    "pre": ([], "release"),
    "fast": (["--no-default-features", "--features", "gpui-fast"], "fast/release"),
}
VARIANT = {("kit", "gpui-pre"): "A", ("kit", "gpui-fast"): "B", ("bezel", "bezel-gpui"): "C",
           ("prism", "gpui-pre"): "D", ("prism", "gpui-fast"): "E",
           ("prism-0.2", "gpui-pre"): "F", ("prism-0.2", "gpui-fast"): "G",
           ("kit-eq", "gpui-pre"): "H", ("kit-eq", "gpui-fast"): "I"}
NO_FOOTPRINT = {"idle", "startup"}


def gpu_sampler(stop, out):
    """Polls IOAccelerator 'Device Utilization %' (system-wide) every 200 ms,
    timestamped."""
    if sys.platform != "darwin":
        return
    pat = re.compile(r'"Device Utilization %"=(\d+)')
    while not stop.is_set():
        try:
            txt = subprocess.run(["ioreg", "-r", "-d", "1", "-c", "IOAccelerator"],
                                 capture_output=True, text=True, timeout=2).stdout
            m = pat.search(txt)
            if m:
                out.append((time.time(), int(m.group(1))))
        except Exception:
            pass
        stop.wait(0.2)


FOOTPRINT_ROWS = {
    "IOSurface": "iosurface_mb",
    "IOAccelerator (graphics)": "ioaccelerator_mb",
    "Owned physical footprint (unmapped) (graphics)": "graphics_unmapped_mb",
    "CoreAnimation": "coreanimation_mb",
}


def to_mb(value, unit):
    scale = {"B": 1 / 1048576, "KB": 1 / 1024, "MB": 1, "GB": 1024}[unit]
    return round(float(value) * scale, 2)


def footprint_breakdown(pid):
    """Dirty memory by category from `footprint -p PID` (macOS)."""
    try:
        txt = subprocess.run(["footprint", "-p", str(pid)], capture_output=True,
                             text=True, timeout=20).stdout
    except Exception:
        return None
    out = {}
    for line in txt.splitlines():
        m = re.match(r"\s*([\d.]+)\s+(B|KB|MB|GB)\s+[\d.]+\s+(?:B|KB|MB|GB)\s+[\d.]+\s+"
                     r"(?:B|KB|MB|GB)\s+\d+\s+(.+?)\s*$", line)
        if m and m.group(3) in FOOTPRINT_ROWS:
            out[FOOTPRINT_ROWS[m.group(3)]] = to_mb(m.group(1), m.group(2))
        m = re.search(r"Footprint:\s+([\d.]+)\s+(B|KB|MB|GB)", line)
        if m:
            out["total_mb"] = to_mb(m.group(1), m.group(2))
    graphics = [out.get(k, 0.0) for k in ("iosurface_mb", "ioaccelerator_mb", "graphics_unmapped_mb")]
    if out:
        out["graphics_mb"] = round(sum(graphics), 2)
    return out or None


HOLD_S = 2.0


def run_one(binary, scenario, flags, args, tmp, holds):
    """One process, one scenario. `holds`: the binary understands --hold
    (prism-lab, also the 0.2 baseline build), so memory is sampled after
    the measured frames; otherwise no memory breakdown is taken."""
    tmp.unlink(missing_ok=True)
    # Keep the display awake: with the display asleep no frame is
    # presented and a run never completes.
    keep_awake = ["caffeinate", "-d", "-i"] if sys.platform == "darwin" else []
    cmd = keep_awake + [binary, "--scenario", scenario, "--warmup", str(args.warmup),
                        "--frames", str(args.frames), "--out", str(tmp)] + flags
    sample_memory = holds and scenario not in NO_FOOTPRINT and sys.platform == "darwin"
    if sample_memory:
        cmd += ["--hold", str(HOLD_S)]
    if args.display is not None:
        cmd += ["--display", str(args.display)]
    stop, gpu = threading.Event(), []
    t = threading.Thread(target=gpu_sampler, args=(stop, gpu), daemon=True)
    t.start()
    spawned_ms = time.time() * 1000.0
    # Own process group, so a timeout kills prism-lab too, not only
    # caffeinate (an orphan would keep rendering and skew later runs).
    # caffeinate execs the command in its own pid, so proc.pid is the lab.
    proc = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                            start_new_session=True, text=True)
    memory, steady_at, ready_at = None, None, None
    deadline = time.time() + 180
    for line in proc.stdout:
        line = line.strip()
        if line == "STEADY":
            steady_at = time.time()
        elif line == "READY":
            ready_at = time.time()
            if sample_memory:
                memory = footprint_breakdown(proc.pid)
        if time.time() > deadline:
            break
    try:
        proc.wait(timeout=max(1, deadline - time.time()))
    except subprocess.TimeoutExpired:
        print(f"  timeout: {' '.join(cmd)}", file=sys.stderr)
        try:
            os.killpg(proc.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        proc.wait()
    stop.set()
    t.join()
    code = proc.returncode
    if not tmp.exists() or not tmp.read_text().strip():
        return None, code
    rec = json.loads(tmp.read_text().strip().splitlines()[-1])
    # System GPU utilisation over the measured frames only (where the lab
    # announces them); else the whole run minus launch.
    if steady_at and ready_at:
        window = [u for ts, u in gpu if steady_at <= ts <= ready_at]
    else:
        window = [u for _, u in gpu[3:]] if len(gpu) > 6 else [u for _, u in gpu]
    rec["gpu_util_percent"] = round(statistics.mean(window), 1) if window else None
    rec["memory"] = memory
    if rec.get("first_frame_unix_ms"):
        # From before spawning the process to its first painted frame.
        rec["launch_to_first_frame_ms"] = round(rec["first_frame_unix_ms"] - spawned_ms, 2)
    if get(rec, "process.cpu_ms_per_frame") is None:
        cpu, interval = get(rec, "process.cpu_percent"), get(rec, "interval_ms.mean")
        if cpu is not None and interval:
            # Older harnesses (Bezel): derived, marked as such.
            rec["cpu_ms_per_frame_derived"] = round(cpu / 100 * interval, 3)
    rec["degraded"] = degraded(rec)
    return rec, code


def degraded(rec):
    """Ran under conditions that change performance (still kept, reported)."""
    c = rec.get("conditions")
    if not isinstance(c, dict):
        return None  # not observable for this binary or scenario
    return bool(not c.get("always_active", True) or c.get("low_power")
                or (c.get("max_thermal_state") or 0) >= 2)


def get(rec, path):
    cur = rec
    for k in path.split("."):
        if not isinstance(cur, dict) or cur.get(k) is None:
            return None
        cur = cur[k]
    return cur


METRICS = [
    ("launch→paint ms", "launch_to_first_frame_ms"),
    ("cadence p50", "interval_ms.p50"),
    ("cadence p99", "interval_ms.p99"),
    ("cadence max", "interval_ms.max"),
    ("frame p50", "work_ms.p50"),
    ("frame p95", "work_ms.p95"),
    ("frame p99", "work_ms.p99"),
    ("frame max", "work_ms.max"),
    ("missed vsync@120", "missed_vsyncs_120hz"),
    ("CPU ms/frame", "process.cpu_ms_per_frame"),
    ("CPU ms/frame (derived)", "cpu_ms_per_frame_derived"),
    ("CPU %", "process.cpu_percent"),
    ("wakeups/s", "process.wakeups_per_s"),
    ("GPU %", "gpu_util_percent"),
    ("footprint MB", "process.footprint_mb"),
    ("graphics MB", "memory.graphics_mb"),
    ("IOSurface MB", "memory.iosurface_mb"),
    ("RSS MB", "process.resident_mb"),
    ("release ms", "release.ms"),
    ("MB at release", "release.footprint_mb.0ms"),
    ("MB +1 s", "release.footprint_mb.1000ms"),
    ("MB +3 s", "release.footprint_mb.3000ms"),
]


def fmt_cell(vals):
    med = statistics.median(vals)
    if len(vals) == 1:
        return f"{med:.2f}"
    if len(vals) >= 4:
        q = statistics.quantiles(vals, n=4)
        lo, hi = q[0], q[2]
    else:
        lo, hi = min(vals), max(vals)
    return f"{med:.2f} [{lo:.2f}–{hi:.2f}]"


def bootstrap_ratio(num, den, n=2000, seed=7):
    """Median-of-runs ratio with a 95 % bootstrap interval (runs resampled)."""
    rng = random.Random(seed)
    point = statistics.median(num) / statistics.median(den)
    samples = []
    for _ in range(n):
        a = [rng.choice(num) for _ in num]
        b = [rng.choice(den) for _ in den]
        mb = statistics.median(b)
        if mb:
            samples.append(statistics.median(a) / mb)
    samples.sort()
    lo = samples[int(0.025 * len(samples))]
    hi = samples[int(0.975 * len(samples)) - 1]
    return point, lo, hi


RATIO_METRICS = [("frame p50", "work_ms.p50"), ("CPU ms/frame", "process.cpu_ms_per_frame")]


def ratio_lines(rows):
    """PRISM / Kit ratios per backend (kit-eq where it exists), with CIs."""
    by = {(stack, backend): rs for (sc, var, stack, backend), rs in rows}
    out = []
    for backend in sorted({b for _, b in by}):
        for prism in ("prism", "prism-0.2"):
            if (prism, backend) not in by:
                continue
            base = "kit-eq" if ("kit-eq", backend) in by else "kit"
            if (base, backend) not in by:
                continue
            for name, path in RATIO_METRICS:
                num = [get(r, path) for r in by[(prism, backend)] if get(r, path)]
                den = [get(r, path) for r in by[(base, backend)] if get(r, path)]
                if len(num) < 2 or len(den) < 2:
                    continue
                point, lo, hi = bootstrap_ratio(num, den)
                verdict = "no clear difference" if lo <= 1.0 <= hi else (
                    "slower" if lo > 1.0 else "faster")
                out.append(f"- {backend}: {prism} / {base} {name} = {point:.2f} "
                           f"(95 % CI {lo:.2f}–{hi:.2f}, {verdict})")
    return out


def variant_key(r):
    return VARIANT.get((r["stack"], r["backend"]), "?")


def summarize(records, args, runs_failed):
    groups = {}
    for r in records:
        key = (r["scenario"], variant_key(r), r["stack"], r["backend"])
        groups.setdefault(key, []).append(r)
    hz = sorted({r.get("display_hz") for r in records if r.get("display_hz")})
    lines = [
        "# PRISM Lab results",
        "",
        f"Host: {platform.platform()} · {platform.machine()} · display refresh {hz or 'unknown'} Hz · "
        f"runs per variant: {args.runs} · warm-up {args.warmup} frames, measured {args.frames} frames.",
        "",
        "Values are medians across runs; `[a–b]` is the interquartile range (min–max with "
        "fewer than 4 runs). What each column measures:",
        "",
        "- `frame` (direct): main-thread wall time from the lab view's `render` to the end of "
        "its `paint`. It excludes scene encoding, presentation, GPU and WindowServer work, so "
        "it understates the cost of native glass; read it with `CPU ms/frame`.",
        "- `cadence` (direct): time between the ends of consecutive frames' paint on the main "
        "thread. Not on-glass presentation: no presentation timestamps or per-frame GPU time "
        "were measured. `missed vsync@120` sums refresh periods skipped (an interval of n "
        "periods missed n − 1); not meaningful for `resize` (event-driven).",
        "- `CPU ms/frame` (direct): CPU time of all the process's threads over the measured "
        "frames, divided by their number. `(derived)` = CPU % × mean cadence, for harnesses "
        "that do not report it (Bezel).",
        "- `wakeups/s` (direct): idle + interrupt wakeups of the process.",
        "- `GPU %` (system-global): IOAccelerator utilisation of the whole machine (desktop "
        "included) between the lab's STEADY and READY lines. Directional only.",
        "- `graphics MB`, `IOSurface MB` (direct): `footprint` of the process right after "
        "the measured frames, while it keeps rendering the same scene unmeasured. Not taken "
        "for Bezel.",
        "- `release ms` (self-reported by PRISM, one-frame resolution): glass-churn, from "
        "removing every material until PRISM's own counters show nothing held (PRISM 0.3 + "
        "gpui-fast only). `MB at release / +1 s / +3 s`: footprint at fixed delays after "
        "the teardown, for every variant (Core Animation and Metal free memory lazily).",
        "- `launch→paint ms` (direct): from just before the runner spawns the process to its "
        "first painted frame (warm file cache: the binaries just ran).",
        "",
        "Every lab window runs unthrottled (GPUI's inactive, Low Power and thermal frame caps "
        "off). `degraded` = Low Power Mode, thermal state serious or worse, or a window that "
        "was not active during the measured frames; such runs are kept and counted per row.",
        "",
    ]
    if runs_failed:
        lines += [f"Runs that produced no record ({len(runs_failed)}): "
                  + "; ".join(runs_failed) + ".", ""]
    prov = next((r.get("provenance") for r in records if r.get("provenance")), None)
    if prov:
        lines += [f"Provenance: git {prov.get('git')} (dirty: {prov.get('dirty')}), baseline "
                  f"{prov.get('baseline_ref')}, {prov.get('rustc')}, macOS {prov.get('macos')} "
                  f"({prov.get('build')}), display index {prov.get('display')}.", ""]
    for title, about, scenarios in CATEGORIES:
        present = [s for s in scenarios if any(k[0] == s for k in groups)]
        if not present:
            continue
        lines += [f"# {title}", "", about, ""]
        for scenario in present:
            rows = sorted(((k, v) for k, v in groups.items() if k[0] == scenario),
                          key=lambda kv: kv[0][1])
            lines += [f"## {scenario}", ""]
            used = [(n, p) for n, p in METRICS
                    if any(get(r, p) is not None for _, rs in rows for r in rs)]
            lines.append("| variant | n | degraded | " + " | ".join(n for n, _ in used) + " |")
            lines.append("|---|---|---|" + "---|" * len(used))
            for (sc, var, stack, backend), rs in rows:
                cells = []
                for _, p in used:
                    vals = [get(r, p) for r in rs if get(r, p) is not None]
                    if not vals:
                        cells.append("–")
                        continue
                    cells.append(fmt_cell(vals))
                deg = [r.get("degraded") for r in rs]
                deg_txt = "n/a" if all(d is None for d in deg) else str(sum(1 for d in deg if d))
                lines.append(f"| {var} {stack}/{backend} | {len(rs)} | {deg_txt} | "
                             + " | ".join(cells) + " |")
            ratios = ratio_lines(rows)
            if ratios:
                lines += [""] + ratios
            if scenario == "idle":
                busy = [f"{var} {stack}/{backend}" for (sc, var, stack, backend), rs in rows
                        if any((r.get("frames") or 1) > 1 for r in rs)]
                if busy:
                    lines += ["", f"Redrew while idle (frames > 1): {', '.join(busy)}."]
            lines.append("")
    return "\n".join(lines)


EQUIVALENT_SCENARIOS = ("dashboard", "scroll", "resize", "idle")


def collect_provenance(args):
    def run(*cmd, cwd=ROOT):
        try:
            return subprocess.run(cmd, capture_output=True, text=True, cwd=cwd).stdout.strip()
        except Exception:
            return None
    return {
        "git": run("git", "rev-parse", "HEAD"),
        "dirty": bool(run("git", "status", "--porcelain", "--untracked-files=no")),
        "baseline_ref": args.baseline,
        "rustc": run("rustc", "--version"),
        "macos": run("sw_vers", "-productVersion") if sys.platform == "darwin" else None,
        "build": run("sw_vers", "-buildVersion") if sys.platform == "darwin" else None,
        "display": args.display,
        "frames": args.frames,
        "warmup": args.warmup,
    }


def cargo(cmd_args, target_dir, cwd=ROOT):
    env = dict(os.environ)
    env["CARGO_TARGET_DIR"] = str(target_dir)
    subprocess.run(["cargo", "build", "--release"] + cmd_args, check=True, env=env, cwd=cwd)


def build_baseline(ref, backends):
    """PRISM 0.2 library at `ref`, with this tree's lab harness."""
    src = ROOT / "target" / "baseline-src"
    if src.exists():
        subprocess.run(["git", "worktree", "remove", "--force", str(src)], cwd=ROOT)
        shutil.rmtree(src, ignore_errors=True)
    subprocess.run(["git", "worktree", "add", "--detach", str(src), ref], check=True, cwd=ROOT)
    shutil.rmtree(src / "apps" / "lab")
    shutil.copytree(ROOT / "apps" / "lab", src / "apps" / "lab")
    bins = {}
    for b in backends:
        extra, _ = BUILDS[b]
        feats = ["--features", "baseline-0-2"] if b == "pre" else \
            ["--no-default-features", "--features", "gpui-fast,baseline-0-2"]
        target = ROOT / "target" / f"baseline-{b}"
        print("building PRISM 0.2 baseline", b, flush=True)
        cargo(["-p", "prism-lab"] + feats, target, cwd=src)
        bins[b] = str(target / "release" / "prism-lab")
    return bins


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--runs", type=int, default=5)
    ap.add_argument("--warmup", type=int, default=120)
    ap.add_argument("--frames", type=int, default=600)
    ap.add_argument("--display", type=int, default=None,
                    help="display index (prism-lab --display); pick a fixed-refresh panel")
    ap.add_argument("--scenarios", default=",".join(SCENARIOS))
    ap.add_argument("--stacks", default="kit,kit-eq,prism")
    ap.add_argument("--backends", default="pre,fast")
    ap.add_argument("--baseline", default=None, help="git ref of PRISM 0.2 to compare against")
    ap.add_argument("--baseline-label", default="prism-0.2",
                    help="stack name the baseline is reported under")
    ap.add_argument("--bezel", action="store_true", help="build and run bench/bezel-reference")
    ap.add_argument("--extra-bin", action="append", default=[])
    ap.add_argument("--no-build", action="store_true")
    ap.add_argument("--out", default="docs/evidence/0.3/lab")
    ap.add_argument("--seed", type=int, default=3)
    ap.add_argument("--cooldown", type=float, default=1.0,
                    help="seconds of quiet before every run")
    args = ap.parse_args()

    os.chdir(ROOT)
    backends = args.backends.split(",")
    bins = {}
    for b in backends:
        extra, path = BUILDS[b]
        if not args.no_build:
            print("building", b, flush=True)
            cargo(["-p", "prism-lab"] + extra, ROOT / "target" if b == "pre" else ROOT / "target" / "fast")
        bins[b] = str(ROOT / "target" / path / "prism-lab")
    baseline = {}
    if args.baseline:
        if args.no_build:
            baseline = {b: str(ROOT / "target" / f"baseline-{b}" / "release" / "prism-lab")
                        for b in backends}
        else:
            baseline = build_baseline(args.baseline, backends)
    extras = dict(e.split("=", 1) for e in args.extra_bin)
    if args.bezel:
        bezel = ROOT / "bench" / "bezel-reference"
        if not args.no_build:
            print("building Bezel reference", flush=True)
            subprocess.run(["cargo", "build", "--release"], check=True, cwd=bezel)
        extras["bezel"] = str(bezel / "target" / "release" / "lab-bezel")

    provenance = collect_provenance(args)
    jobs = []
    for b in backends:
        for stack in args.stacks.split(","):
            if stack == "kit-eq":
                jobs.append((bins[b], ["--stack", "kit", "--equivalent"], None))
            else:
                jobs.append((bins[b], ["--stack", stack], None))
        if b in baseline:
            jobs.append((baseline[b], ["--stack", "prism"], args.baseline_label))
    jobs += [(p, [], None) for p in extras.values()]

    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    raw = out / "raw.jsonl"
    tmp = out / ".run.jsonl"
    records, failed = [], []
    scenarios = args.scenarios.split(",")
    extra_bins = set(extras.values())
    with raw.open("w") as f:
        for run in range(args.runs):
            for scenario in scenarios:
                seed = zlib.crc32(f"{args.seed}-{run}-{scenario}".encode())
                order = list(jobs)
                random.Random(seed).shuffle(order)
                for position, (binary, flags, label) in enumerate(order):
                    if "--equivalent" in flags and scenario not in EQUIVALENT_SCENARIOS:
                        continue  # kit-eq only differs where cards are drawn
                    time.sleep(args.cooldown)
                    holds = binary not in extra_bins
                    rec, code = run_one(binary, scenario, flags, args, tmp, holds)
                    if rec is None:
                        # External references exit 3 for scenarios they lack.
                        if not (binary in extra_bins and code == 3):
                            failed.append(f"{scenario} {label or ' '.join(flags) or binary} "
                                          f"run {run} (exit {code})")
                        continue
                    if label:
                        rec["stack"] = label
                    rec["run"] = run
                    rec["order"] = {"seed": seed, "position": position}
                    rec["provenance"] = provenance
                    records.append(rec)
                    f.write(json.dumps(rec) + "\n")
                    f.flush()
                    print(f"run {run} {scenario:<11} {rec['stack']:<9} {rec['backend']:<10} "
                          f"frame p50 {get(rec, 'work_ms.p50')} "
                          f"cpu ms/frame {get(rec, 'process.cpu_ms_per_frame')} "
                          f"graphics {get(rec, 'memory.graphics_mb')}"
                          f"{' DEGRADED' if rec.get('degraded') else ''}", flush=True)
    tmp.unlink(missing_ok=True)
    (out / "summary.md").write_text(summarize(records, args, failed))
    print("wrote", out / "summary.md")


if __name__ == "__main__":
    main()
