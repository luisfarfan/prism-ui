# PRISM 0.3 benchmarks — Performance First

Raw data: [`docs/evidence/0.3/lab/raw.jsonl`](evidence/0.3/lab/raw.jsonl)
(565 runs). Full tables with interquartile ranges and bootstrap intervals:
[`docs/evidence/0.3/lab/summary.md`](evidence/0.3/lab/summary.md). The
perf gate reference is [`perf-reference.jsonl`](evidence/0.3/perf-reference.jsonl),
the Kit and PRISM 0.3 records of the same run.

```bash
python3 scripts/lab.py --runs 5 --display 1 --baseline 7a70dd8 --bezel \
    --out docs/evidence/0.3/lab
```

## Setup

- **Machine:** Apple silicon Mac running macOS 27.2.1 (26B131) and rustc
  1.100.1. Runs used the built-in 120 Hz panel (`--display 1`, 8.33 ms
  budget).
- **Stacks:**
  - Kit: GPUI Kit widgets.
  - Kit-equivalent (`kit-eq`): Kit cards with the same structure as PRISM's
    `Stat`.
  - PRISM 0.2: commit `7a70dd8`, built from git with the 0.3 lab harness.
  - PRISM 0.3: this branch. Each PRISM version runs on both gpui-pre
    0.3.16 and gpui-fast 0.1.22.
  - Bezel: isolated reference in `bench/bezel-reference`, never a PRISM
    dependency.
- **Runs:** 5 per variant, 120 warm-up frames, 600 measured frames.
  Variant order is shuffled with a fixed seed, with 1 s of quiet before
  every run.
- **Unthrottled windows:** the inactive, low-power and thermal frame
  intervals are all off, so a window that loses focus still renders at
  full rate.
- **Provenance:** each record holds the git SHA, a dirty-tree flag,
  rustc, macOS build and display. The tree was dirty: 0.3 was uncommitted
  when it ran.
- **Degraded runs:** 139 of 565 runs are marked degraded. Every one of
  them lost window focus at some point, and none hit Low Power Mode or a
  thermal state of serious or worse. Because the windows are unthrottled,
  focus does not change cadence, but it adds noise. The tables keep these
  runs and count them in a `degraded` column.

### What each metric is

- **Direct measurements:**
  - `frame`: main-thread wall time from the view's render to the end of
    its paint. It does not include the GPU, presentation or WindowServer.
  - `CPU ms/frame`: CPU time of all the process's threads over the
    measured frames, divided by the number of frames.
  - `cadence`: time between the ends of consecutive frames' paint.
  - `footprint`: the `footprint` tool's breakdown for the process. Bezel
    reports none.
  - `launch→paint`.
- **Self-reported:** `release ms`, PRISM's own counters with one-frame
  resolution.
- **System-global and directional:** `GPU %`, the IOAccelerator
  utilisation of the whole machine.
- **Derived:** Bezel's CPU ms/frame, computed as CPU % × cadence.

Ratios below are **paired per run**: PRISM's value divided by Kit's in
the same run index. Each cell shows the median and the min–max over 5
runs.

## Targets

| Target | Result | Status |
|---|---|---|
| Idle CPU ≤ 0.1 % | PRISM 0.3: **0.01 %** on both backends, 0.6 wakeups/s, same as Kit. PRISM 0.2: 0.04–0.05 % | **Met** |
| 120 Hz (8.33 ms) | Median cadence 8.31–8.43 ms in every PRISM scenario except `resize`, which is event-driven. Worst PRISM frame p99: 7.3 ms (scroll, gpui-pre) | **Met** |
| PRISM CPU overhead ≤ 10 % vs Kit | 9 of 11 non-glass scenarios have a CPU ms/frame ratio ≤ 1.10 on both backends. Over 1.10: tree on gpui-pre (1.12) and editor on gpui-fast (1.16). Scroll is 1.07 on gpui-pre and 1.10 on gpui-fast | **Met in 9 of 11**; 2 exceptions documented |
| Glass footprint −50 % vs 0.2 | Overhead over Kit on gpui-fast: 6 glass **−83 %** (387 → 64 MB), app **−62 %**, 1 glass **−44 %**, glass-stack **0 %** | **Met for glass and app**; not for stacks or one glass |
| 0 orphans, 0 leaks | `native_stress`: everything released in 5–9 ms on gpui-fast; IOSurfaces back below their warm-up level. glass-churn in the lab: released in 9–18 ms; footprint 1 s later is 206 MB (0.2: 563 MB, never released) | **Met** |
| Non-blocking perf gates | CI job `perf`; `perf_gate.py --strict --min-runs 3` passes on this run. `--strict` also fails on any scenario, backend or metric the run lacks (`scripts/test_perf_gate.py`), so a partial run cannot pass | **Met** |

### Native glass on gpui-fast

Composited native glass costs CPU that Kit's emulated glass does not.
PRISM 0.3 cut that cost, but it remains:

| Scenario | CPU ms/frame vs Kit, 0.2 | 0.3 |
|---|---|---|
| glass1 (1 glass) | 1.41× | **1.24×** |
| glass (6 glass) | 2.14× | **1.36×** |
| glass-stack (4 overlapping) | 1.79× | **1.74×** |
| glass-churn (mount/unmount) | 3.41× | **1.67×** |

The remaining cost is AppKit and Core Animation work for real native
views: one `NSGlassEffectView` per material, plus a CAMetalLayer per
shared layer. The ≤ 10 % target applies to PRISM's own overhead.
Composited native glass is a different material from what Kit renders,
and Balanced caps it at 8 per window (ADR 0015).

## Memory on gpui-fast

Footprint in MB, median of 5 runs, taken while rendering after the
measured frames:

| Scenario | Kit | PRISM 0.2 | PRISM 0.3 |
|---|---|---|---|
| glass1 | 175 | 293 | **241** |
| glass | 175 | 562 | **239** |
| glass-stack | 175 | 402 | 404 |
| app | 200 | 373 | **266** |
| glass-churn, 1 s after release | 175 | 563 | **206** |

On gpui-pre all three stacks use the same memory (173–179 MB): glass
there is rendered or emulated, and nothing is composited.

Why glass-stack does not improve: glass that overlaps needs one GPUI
surface per stacking depth, so the content of each depth can sit between
the glass below it and the glass above it (ADR 0014). In glass-stack all
four panels overlap, which means four depths, the same as 0.2's one
surface per material. Glass that does not overlap shares one surface,
which is where the −83 % comes from.

## Overhead vs Kit, all scenarios

Paired per-run medians of PRISM / Kit (Kit-equivalent where it exists):

| Scenario | gpui-pre frame | gpui-pre CPU | gpui-fast frame | gpui-fast CPU | 0.2 CPU (pre / fast) |
|---|---|---|---|---|---|
| list | 1.15 | 1.07 | 1.07 | 1.04 | 1.09 / 1.06 |
| logs | 1.10 | 1.06 | 1.09 | 1.04 | 1.09 / 1.08 |
| animation | 1.00 | 1.01 | 1.04 | 0.99 | 1.06 / 0.97 |
| resize (eq) | 1.06 | 1.01 | 1.03 | 1.00 | 1.04 / 1.03 |
| dashboard (eq) | 1.09 | 1.00 | 0.90 | 1.00 | 0.98 / 1.04 |
| scroll (eq) | 1.08 | 1.07 | 1.10 | 1.10 | 1.15 / 1.11 |
| table | 1.00 | 0.99 | 1.05 | 1.05 | 1.03 / 0.99 |
| tree | 1.19 | 1.12 | 0.83 | 1.00 | 1.19 / 1.01 |
| editor | 1.16 | 0.99 | 1.07 | 1.16 | 1.07 / 1.14 |
| app | 1.12 | 1.09 | 0.91 | 1.07 | 1.10 / 1.15 |

The intervals are wide: for scroll on gpui-fast the min–max is
0.84–1.24. The controlled A/B used for ADR 0017 is the sharper
measurement. It ran 5 alternating Kit-eq/PRISM pairs, before and after
the change, in a quiet session. It found 1.28× before the plain-element
change and 1.09× after on gpui-fast, and 1.08× after on gpui-pre.

## Startup and idle

| | launch→first paint (pre / fast) | Idle CPU | Idle wakeups/s |
|---|---|---|---|
| Kit | 214 / 198 ms | 0.01 % / 0.11 % | 0.6 |
| PRISM 0.2 | 234 / 243 ms | 0.05 % / 0.04 % | – |
| PRISM 0.3 | 245 / 215 ms | **0.01 % / 0.01 %** | 0.6 |
| Bezel | – | 0.07 % | 1.9 |

PRISM 0.3 idles at the same cost as Kit. 0.2 polled preferences every
500 ms; 0.3 uses notifications instead (ADR 0016). Launch time has a
spread of about 50–100 ms between runs, so the stacks cannot be told
apart on it.

## Bezel (isolated reference)

Bezel renders the dashboard at 6.1 ms per frame (PRISM 1.4–1.8 ms). In
scroll it takes 42 ms per frame, CPU-bound at 100 % (PRISM: 5–6.5 ms).
It shows no cadence advantage in any scenario it implements. It stays a
reference only, outside the workspace.

## Pre vs Fast

- **gpui-fast:**
  - Less main-thread time per frame where layout dominates (PRISM frame
    p50, fast / pre): dashboard 0.77, scroll 0.78, tree 0.80, resize 0.88,
    editor 0.90.
  - More where it does not: animation 1.53, table 1.08, and about the same
    in list, logs and app.
  - The only backend with in-window native glass that refracts app
    content.
  - Costs memory per composited layer, measured above.
- **gpui-pre:** composites nothing. The right choice when the app does
  not need refracting in-window glass, or when memory matters more than
  that effect.

The default stays gpui-pre: it is the published GPUI. gpui-fast is the
recommended opt-in for native glass (ADR 0012).

## Findings that shaped the method

- **240 Hz displays:** on a 240 Hz external display, gpui-fast renders at
  240 fps while the 0.2 baseline ran on a 120 Hz panel. Comparing them
  made gpui-fast look twice as busy. The lab now pins a display
  (`--display`) and records its refresh rate in every run.
- **Lazy release:**
  - Core Animation and Metal free released layers and drawables on later
    run loop turns. Measured with the main thread asleep, 15 stale
    full-window drawables (111 MB) looked like a leak.
  - Memory is now measured while the app keeps rendering, at fixed delays
    after the teardown.
  - The GPU driver keeps freed memory as "owned, unmapped" footprint and
    returns it lazily. `native_stress` checks IOSurfaces and mapped GPU
    memory, and reports the driver's share separately.
- **Sampling the right process:** `caffeinate` execs the lab in its own
  pid. An earlier harness measured a child process instead, which reported
  2.4 MB footprints.

## Caveats

- `frame` covers the main thread only. For native glass, read it together
  with CPU ms/frame: the compositor work is in the CPU number, not in the
  frame time.
- GPU % is for the whole machine, and other apps' activity is included.
- `kit-eq` matches the structure and typography of PRISM's card, but not
  its borders, shadows or token lookups. The remaining ratio is the cost
  of those visuals.
- The 0.2 baseline is commit 7a70dd8 built with the 0.3 harness. Its
  numbers can differ from `docs/benchmarks-0.2.md`, which used the 0.2
  harness and throttled windows.
- One machine and one session. The perf gate compares ratios, not
  absolute numbers, so it holds on other Macs. The values in these tables
  do not transfer to other hardware.
