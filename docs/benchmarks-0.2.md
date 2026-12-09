# Benchmarks 0.2 — GPUI Kit vs PRISM, gpui-pre vs gpui-fast, Bezel reference

Machine: MacBook Pro, Apple Silicon, macOS 27.2.1, built-in display at
120 Hz, Rust 1.100.1, release profile (`lto = "thin"`, `codegen-units = 4`).
GPUI Kit 0.13.0 with gpui-pre 0.3.16 / gpui-fast 0.1.22; bezel-gpui 0.3.34.
Run on 2026-12-09. Full tables: `docs/evidence/0.2/lab/summary.md`; raw
records: `docs/evidence/0.2/lab/raw.jsonl`.

## Method

**Variants** (spec §3):

| | Stack | Backend | Binary |
|---|---|---|---|
| A | GPUI Kit only (Kit application, root, theme, widgets) | gpui-pre 0.3.16 | `prism-lab --stack kit` |
| B | GPUI Kit only | gpui-fast 0.1.22 | `prism-lab --stack kit` (built with `gpui-fast`) |
| C | Bezel's GPUI fork, plain GPUI elements (isolated reference) | bezel-gpui 0.3.34 | `lab-bezel`, built outside this repo |
| D | PRISM on GPUI Kit | gpui-pre | `prism-lab --stack prism` |
| E | PRISM on GPUI Kit | gpui-fast | `prism-lab --stack prism` (gpui-fast) |

**Scenarios** (`prism-lab --list`): idle (no redraws, 5 s), startup (process
start → first painted frame), dashboard (48 stat cards + activity list),
table (Kit `DataTable`, 10,000 rows), list (`uniform_list`, 100,000 rows),
tree (Kit `Tree`, 10,000 expanded entries), logs (100,000 monospaced
lines), editor (Kit editor, 20,000 lines of Rust, paged every frame),
scroll (non-virtualized page of 400 cards), resize (window resized every
frame), animation (400 independently animated elements), glass (6 material
surfaces over moving content). Every scenario except idle/startup redraws
and *changes* something every frame.

**Measurement.** One process per (variant, scenario, run). After 120 warm-up
frames, 600 frames are measured. `interval` = time between consecutive
painted frames (vsync-paced: 8.33 ms at 120 Hz). `work` = time from the
start of `render` to the end of the frame's `paint` (CPU cost of the frame,
independent of vsync). Dropped frames = intervals above 1.5 refresh
periods at 60 / 120 Hz. CPU % and billed power come from
`proc_pid_rusage` (user+system time and kernel-billed energy over the
steady window); memory is resident size and physical footprint at the end;
GPU % is system-wide `IOAccelerator` utilisation sampled every 200 ms
(includes the rest of the desktop, so compare variants, not absolutes).
Runs are interleaved (run 1 of every variant, then run 2…) so drift and
background noise spread across variants. Tables show the median of the completed runs (3–5 per cell; see below)
and the spread (max − min). Startup run 1 is the coldest launch available
without purging the OS cache (which needs root).

**Reproduce:** `python3 scripts/lab.py --runs 5` (add
`--extra-bin bezel=PATH` for variant C). Raw data:
`docs/evidence/0.2/lab/raw.jsonl`; generated tables:
`docs/evidence/0.2/lab/summary.md`.

**Fairness notes (variant C).** Bezel's binary is built from Bezel's
published `bezel-gpui` with `runtime_shaders` (the Metal toolchain is not
installed on the machine; GPUI Kit also compiles shaders at runtime), the
same release profile as PRISM, no Kit wrapper view, Bezel's default font,
and only the scenarios that use plain GPUI elements (Bezel has no Kit
widgets). Its platform crate also links an HTTP client. Treat C as a
renderer-level reference, not a like-for-like product comparison.

**Run completeness.** 5 runs were requested. In runs 4–5, 53 processes timed
out for *every* variant alike because the display went to sleep (no vsync,
no frame). Each value below is the median of the 3–5 completed runs (the `glass`
scenario, for every variant, and Bezel `animation` have only 3, so treat the
glass row, including its memory figure, as indicative); the
harness now keeps the display awake. Billed energy proved unusable over
5-second windows (macOS updates it lazily) and is not used for any
conclusion.

## Results (medians; ms unless noted)

`work` = CPU time per frame (render → end of paint); presented frame rate
was vsync-bound (interval p50 8.33 ms) for every variant in every scenario
except `resize` (6.6–7.1 ms for Kit and PRISM: the window is resized every
frame, so presentation is driven by resize events, not vsync) and Bezel's
`scroll`.

| Scenario | metric | A Kit/pre | B Kit/fast | C Bezel | D PRISM/pre | E PRISM/fast |
|---|---|---|---|---|---|---|
| dashboard | work p50 / p99 | 1.15 / 2.28 | 0.94 / 2.08 | 6.96 / 7.92 | 1.65 / 3.23 | 1.44 / 2.23 |
| scroll (400 cards) | work p50 / p99 | 3.40 / 4.09 | 2.37 / 3.90 | 42.86 / 62.80 | 6.83 / 8.05 | 5.39 / 6.25 |
| table 10k | work p50 / max | 0.91 / 7.57 | 0.98 / 3.00 | – | 0.89 / 11.00 | 1.02 / 3.67 |
| list 100k | work p50 / p99 | 0.60 / 4.39 | 0.69 / 4.30 | 0.53 / 7.88 | 0.67 / 4.52 | 0.71 / 4.76 |
| tree 10k | work p50 / p99 | 0.40 / 1.36 | 0.46 / 1.00 | – | 0.54 / 2.18 | 0.49 / 1.45 |
| logs 100k | work p50 / p99 | 0.46 / 1.36 | 0.51 / 1.64 | 0.65 / 2.41 | 0.62 / 1.74 | 0.49 / 2.10 |
| editor 20k lines | work p50 / p99 | 0.64 / 1.66 | 0.61 / 1.30 | – | 0.70 / 1.79 | 0.67 / 1.50 |
| animation 400 | work p50 / p99 | 0.43 / 1.21 | 0.58 / 1.50 | 0.63 / 1.70 | 0.45 / 1.22 | 0.59 / 1.51 |
| resize | work p50; drops@120 | 0.79; 0 | 0.84; 7.5 | 7.15; 138.5 | 1.31; 4 | 1.35; 4 |
| glass (6 surfaces) | work p50; CPU %; GPU %; footprint MB | 0.24; 10.6; 24.0; 176 | 0.27; 11.9; 23.7; 178 | 0.32; 11.3; 29.7; 211 | 0.26; 11.7; 29.5; 174 | 0.33; **27.1; 67.0; 563** |
| idle (5 s) | CPU %; footprint MB | 0.03; 71 | 0.02; 72 | 0.03; 73 | 0.04; 71 | 0.05; 71 |
| steady state, all scenarios | interval p99 | 8.8–13.1 | 8.8–12.7 | 8.6–63.5 | 8.4–12.6 | 8.9–12.5 |

Startup first frame (median of runs, ms): A 211, B 135, C 340, D 130,
E 133; spread across runs is ±90–210 ms and does not follow cold/warm order (run 1
was often the fastest), so startup does not separate the GPUI backends. PRISM on either backend
starts no slower than Kit alone.

## What the evidence says

1. **Neither backend changes the presented frame rate here.** Every Kit and
   PRISM scenario except `resize` holds 120 Hz (interval p50 8.33 ms;
   median p99 at most one missed vsync).
2. **gpui-fast lowers frame work where layout dominates:** dashboard
   −13–18 %, non-virtualized scroll −21–30 %, and much smaller worst cases
   in the 10k table (max 3.0–3.7 ms vs 7.6–11.0 ms). It is **slower** for
   many small animated elements (+31–35 % work in `animation`) and neutral for
   virtualized list, tree, logs and editor.
3. **PRISM's own cost** over plain Kit is up to 0.5 ms per frame in widget-heavy
   scenes (dashboard, tree) and up to 3.4 ms in the 400-card scroll page
   (PRISM `Stat` cards are richer than the Kit-stack cards), never enough
   to miss a frame. Idle CPU and memory match Kit.
4. **Real in-window refraction on gpui-fast is expensive:** six composited
   glass surfaces cost 2.3× CPU, 2.3× GPU and +390 MB footprint versus the
   same six surfaces on gpui-pre (which can only show emulated glass there).
5. **Bezel (renderer-level reference)** matches Kit on virtualized lists,
   logs, animation and glass, but its text-heavy scenes (dashboard, scroll,
   resize) cost 6–13× more frame work in this port, likely the default-font
   fallback path rather than the renderer (see fairness notes). No
   conclusion about Bezel as a product is drawn from that.

## Decision

**gpui-pre stays the default backend; gpui-fast is a supported, opt-in
feature.**

- The measured win of gpui-fast (less CPU per frame in layout-heavy views,
  tighter worst cases in big tables) does not translate into more presented
  frames on this machine, and it regresses the animation scenario.
- gpui-pre tracks upstream Zed GPUI, which is what GPUI Kit's default and
  most users build on; gpui-fast is Longbridge's performance fork.
- Choose gpui-fast when an app is dominated by large non-virtualized
  layouts or large tables, or when it wants real glass that refracts
  in-window content (`Placement::Floating`) and accepts its memory/CPU cost.

This decision is re-evaluated whenever GPUI Kit, gpui-pre or gpui-fast
is upgraded, by re-running `scripts/lab.py`.

## Limitation 9 (frame-time outliers)
0.1 reported p99 of 27–44 ms in the Gallery, measured from the first frame.
With warm-up excluded, steady-state interval p99 is 8.4–13.1 ms for every
Kit and PRISM scenario on both backends, and the median run drops 0–7.5 of 600
frames at 120 Hz (worst single run: 17 of 600, 2.8 %; at 60 Hz at most 2 of 600 in
any run). The remaining outliers are first-use shader/atlas
work in the warm-up window, which lives in GPUI. Status: **MITIGATED**.
