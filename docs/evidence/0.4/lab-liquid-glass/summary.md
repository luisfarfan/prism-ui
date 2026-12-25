# PRISM Lab results

Host: macOS-27.2.1-arm64-arm-64bit-Mach-O · arm64 · display refresh [240] Hz · runs per variant: 7 · warm-up 120 frames, measured 600 frames.

Values are medians across runs; `[a–b]` is the interquartile range (min–max with fewer than 4 runs). What each column measures:

- `frame` (direct): main-thread wall time from the lab view's `render` to the end of its `paint`. It excludes scene encoding, presentation, GPU and WindowServer work, so it understates the cost of native glass; read it with `CPU ms/frame`.
- `cadence` (direct): time between the ends of consecutive frames' paint on the main thread. Not on-glass presentation: no presentation timestamps or per-frame GPU time were measured. `missed vsync@120` sums refresh periods skipped (an interval of n periods missed n − 1); not meaningful for `resize` (event-driven).
- `CPU ms/frame` (direct): CPU time of all the process's threads over the measured frames, divided by their number. `(derived)` = CPU % × mean cadence, for harnesses that do not report it (Bezel).
- `wakeups/s` (direct): idle + interrupt wakeups of the process.
- `GPU %` (system-global): IOAccelerator utilisation of the whole machine (desktop included) between the lab's STEADY and READY lines. Directional only.
- `graphics MB`, `IOSurface MB` (direct): `footprint` of the process right after the measured frames, while it keeps rendering the same scene unmeasured. Not taken for Bezel.
- `release ms` (self-reported by PRISM, one-frame resolution): glass-churn, from removing every material until PRISM's own counters show nothing held (PRISM 0.3 + gpui-fast only). `MB at release / +1 s / +3 s`: footprint at fixed delays after the teardown, for every variant (Core Animation and Metal free memory lazily).
- `launch→paint ms` (direct): from just before the runner spawns the process to its first painted frame (warm file cache: the binaries just ran).

Every lab window runs unthrottled (GPUI's inactive, Low Power and thermal frame caps off). `degraded` = Low Power Mode, thermal state serious or worse, or a window that was not active during the measured frames; such runs are kept and counted per row.

Provenance: git a03547f12679f5b04b830bff4dc23e3cce681b22 (dirty: True), baseline 4017426, rustc 1.100.1 (20ddd0171 2026-11-25), macOS 27.2.1 (26B131), display index None.

# Design system benchmark

Equivalent interfaces: GPUI Kit widgets/cards vs PRISM components (`kit-eq` = Kit cards with PRISM Stat's structure).

## dashboard

| variant | n | degraded | launch→paint ms | cadence p50 | cadence p99 | cadence max | frame p50 | frame p95 | frame p99 | frame max | missed vsync@120 | CPU ms/frame | CPU % | wakeups/s | GPU % | footprint MB | graphics MB | IOSurface MB | RSS MB |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| ? prism-before/gpui-fast | 7 | 0 | 256.87 [180.73–301.61] | 8.33 [8.33–8.33] | 9.80 [9.56–9.99] | 17.04 [12.04–20.25] | 1.41 [1.32–1.52] | 2.43 [2.27–2.54] | 2.70 [2.58–3.00] | 3.32 [3.15–3.66] | 2.00 [0.00–2.00] | 2.40 [2.32–2.44] | 28.70 [27.84–29.18] | – | 29.20 [28.20–34.20] | 181.45 [180.74–181.69] | 146.42 [146.42–146.42] | 49.00 [49.00–49.00] | 90.09 [89.30–97.63] |
| ? prism-before/gpui-pre | 7 | 0 | 252.26 [230.01–360.57] | 8.33 [8.33–8.34] | 9.92 [9.40–10.13] | 15.92 [11.85–17.71] | 1.50 [1.41–1.90] | 2.99 [2.19–3.21] | 3.29 [2.84–3.43] | 3.58 [3.26–3.79] | 1.00 [0.00–3.00] | 2.62 [2.50–2.69] | 31.39 [29.98–32.28] | – | 32.30 [30.60–36.00] | 176.24 [175.78–176.58] | 146.17 [146.17–146.17] | 49.00 [49.00–49.00] | 84.72 [84.06–91.97] |
| D prism/gpui-pre | 7 | 0 | 243.78 [209.99–324.76] | 8.33 [8.33–8.33] | 9.93 [9.38–10.06] | 12.35 [10.34–16.02] | 1.65 [1.47–1.88] | 2.96 [2.17–3.28] | 3.22 [2.71–3.49] | 3.87 [2.92–3.96] | 0.00 [0.00–1.00] | 2.67 [2.60–2.71] | 32.02 [31.17–32.53] | 90.56 [89.84–92.10] | 29.30 [28.50–29.50] | 176.20 [175.19–176.53] | 146.17 [146.17–146.17] | 49.00 [49.00–49.00] | 91.59 [85.08–92.03] |
| E prism/gpui-fast | 7 | 0 | 261.27 [166.78–308.43] | 8.33 [8.32–8.34] | 9.78 [9.57–9.92] | 11.12 [10.39–12.06] | 1.47 [1.31–1.69] | 2.60 [2.52–2.64] | 2.94 [2.80–3.08] | 3.25 [3.14–3.65] | 0.00 [0.00–0.00] | 2.44 [2.39–2.50] | 29.52 [28.65–29.95] | 90.62 [88.94–94.07] | 29.90 [27.70–33.00] | 181.50 [179.36–182.24] | 146.42 [146.42–146.42] | 49.00 [49.00–49.00] | 95.80 [90.81–98.63] |

## scroll

| variant | n | degraded | launch→paint ms | cadence p50 | cadence p99 | cadence max | frame p50 | frame p95 | frame p99 | frame max | missed vsync@120 | CPU ms/frame | CPU % | wakeups/s | GPU % | footprint MB | graphics MB | IOSurface MB | RSS MB |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| ? prism-before/gpui-pre | 7 | 0 | 214.29 [201.33–232.18] | 10.41 [8.34–10.73] | 12.85 [9.03–12.89] | 13.13 [10.96–13.32] | 9.28 [7.64–9.70] | 10.68 [8.06–10.75] | 10.94 [8.32–11.02] | 11.14 [9.08–11.45] | 45.00 [0.00–72.00] | 10.26 [8.42–10.66] | 98.30 [97.75–99.97] | – | 28.60 [27.60–28.70] | 192.75 [192.47–193.13] | 146.17 [146.17–146.17] | 49.00 [49.00–49.00] | 108.30 [101.36–108.52] |
| ? prism-before/gpui-fast | 7 | 0 | 246.15 [220.25–265.53] | 8.34 [8.32–8.35] | 9.13 [8.97–10.76] | 11.45 [10.40–16.55] | 6.44 [5.57–7.71] | 7.03 [6.01–8.41] | 7.25 [6.24–8.79] | 7.91 [6.94–9.03] | 0.00 [0.00–3.00] | 7.37 [6.32–8.64] | 88.09 [75.83–99.95] | – | 33.40 [31.50–34.00] | 194.45 [193.97–195.34] | 146.42 [146.42–146.42] | 49.00 [49.00–49.00] | 111.00 [110.53–111.86] |
| D prism/gpui-pre | 7 | 0 | 238.63 [210.05–253.92] | 9.88 [8.32–11.60] | 12.61 [9.08–13.03] | 13.06 [10.70–13.27] | 9.11 [7.55–9.89] | 10.06 [8.02–10.93] | 10.37 [8.34–11.20] | 11.03 [8.73–12.01] | 11.00 [0.00–136.00] | 9.92 [8.30–10.89] | 99.02 [96.17–99.11] | 140.92 [136.21–211.61] | 30.30 [28.60–33.20] | 193.05 [192.66–193.34] | 146.17 [146.17–146.17] | 49.00 [49.00–49.00] | 108.47 [101.09–109.45] |
| E prism/gpui-fast | 7 | 0 | 225.79 [216.04–243.76] | 8.33 [8.32–8.35] | 8.97 [8.90–9.02] | 11.76 [9.23–12.40] | 6.51 [5.71–7.63] | 7.01 [6.18–8.03] | 7.35 [6.35–8.23] | 7.69 [6.68–8.32] | 0.00 [0.00–0.00] | 7.41 [6.50–8.36] | 89.02 [77.97–99.66] | 148.06 [92.60–189.01] | 31.40 [29.00–35.00] | 194.36 [193.61–195.24] | 146.42 [146.42–146.42] | 49.00 [49.00–49.00] | 110.88 [110.13–111.52] |

# Material benchmark

Cost of materials: emulated (Kit, gpui-pre) vs native composited glass (PRISM on gpui-fast).

## glass

| variant | n | degraded | launch→paint ms | cadence p50 | cadence p99 | cadence max | frame p50 | frame p95 | frame p99 | frame max | missed vsync@120 | CPU ms/frame | CPU % | wakeups/s | GPU % | footprint MB | graphics MB | IOSurface MB | RSS MB |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| ? prism-before/gpui-pre | 7 | 0 | 248.43 [232.78–285.70] | 8.33 [8.33–8.34] | 8.69 [8.63–8.84] | 13.41 [8.85–16.64] | 0.28 [0.26–0.32] | 0.52 [0.33–0.52] | 0.55 [0.37–0.56] | 0.59 [0.55–0.62] | 1.00 [0.00–2.00] | 1.06 [1.00–1.10] | 12.72 [12.01–13.16] | – | 31.20 [29.60–34.50] | 172.99 [172.49–175.41] | 146.17 [146.17–148.20] | 49.00 [49.00–49.00] | 88.44 [81.58–88.83] |
| ? prism-before/gpui-fast | 7 | 0 | 234.40 [225.43–277.79] | 4.17 [4.17–4.17] | 4.50 [4.48–8.39] | 12.50 [8.41–16.76] | 0.32 [0.31–0.37] | 0.54 [0.47–0.58] | 0.64 [0.54–0.70] | 0.72 [0.69–0.75] | 1.00 [0.00–1.00] | 1.31 [1.29–1.35] | 31.02 [30.66–32.35] | – | 38.80 [37.70–40.90] | 240.19 [238.47–240.42] | 204.00 [202.00–204.00] | 98.00 [98.00–98.00] | 94.39 [87.05–94.66] |
| D prism/gpui-pre | 7 | 0 | 223.60 [198.31–299.23] | 8.34 [8.33–8.34] | 8.74 [8.69–8.85] | 12.54 [11.91–20.43] | 0.26 [0.25–0.33] | 0.51 [0.48–0.52] | 0.55 [0.54–0.55] | 0.58 [0.56–0.61] | 1.00 [0.00–1.00] | 1.06 [1.03–1.08] | 12.65 [12.34–12.94] | 92.32 [91.13–92.97] | 32.20 [30.90–32.90] | 173.25 [172.67–182.80] | 146.17 [146.17–150.20] | 49.00 [49.00–49.00] | 88.20 [80.64–88.47] |
| E prism/gpui-fast | 7 | 0 | 216.83 [193.28–272.08] | 4.17 [4.17–4.17] | 4.81 [4.53–8.46] | 16.77 [12.05–24.99] | 0.32 [0.30–0.36] | 0.58 [0.47–0.60] | 0.69 [0.58–0.71] | 0.78 [0.71–0.81] | 1.00 [0.00–3.00] | 1.29 [1.28–1.35] | 30.58 [30.13–31.92] | 332.43 [321.86–351.34] | 39.30 [38.40–43.50] | 238.36 [238.16–240.05] | 204.00 [202.00–204.00] | 98.00 [98.00–98.00] | 94.19 [90.78–94.27] |

# Real application benchmark

A productivity window: material sidebar, floating toolbar, 10k-row table, streaming log.

## app

| variant | n | degraded | launch→paint ms | cadence p50 | cadence p99 | cadence max | frame p50 | frame p95 | frame p99 | frame max | missed vsync@120 | CPU ms/frame | CPU % | wakeups/s | GPU % | footprint MB | graphics MB | IOSurface MB | RSS MB |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| ? prism-before/gpui-pre | 7 | 0 | 233.40 [192.32–264.20] | 8.35 [8.33–8.39] | 10.00 [9.72–10.32] | 12.95 [12.00–15.51] | 1.14 [1.09–1.17] | 2.05 [1.72–2.21] | 2.44 [2.27–2.79] | 2.95 [2.71–3.12] | 1.00 [0.00–1.00] | 2.12 [2.06–2.14] | 25.32 [24.76–25.74] | – | 33.40 [33.10–34.10] | 178.69 [177.86–178.83] | 146.17 [146.17–146.17] | 49.00 [49.00–49.00] | 94.98 [88.69–95.42] |
| ? prism-before/gpui-fast | 7 | 0 | 276.21 [219.57–282.32] | 4.19 [4.17–4.23] | 5.00 [4.75–5.30] | 8.10 [5.45–13.50] | 1.07 [0.87–1.25] | 1.37 [1.12–1.50] | 1.71 [1.48–1.89] | 1.88 [1.71–2.23] | 0.00 [0.00–1.00] | 2.43 [1.94–2.77] | 58.28 [46.58–65.72] | – | 38.20 [35.50–39.00] | 262.61 [262.27–263.67] | 202.00 [202.00–202.00] | 98.00 [98.00–98.00] | 119.39 [114.06–119.98] |
| D prism/gpui-pre | 7 | 1 | 290.28 [199.12–350.33] | 8.41 [8.32–8.42] | 10.55 [10.01–11.80] | 13.91 [12.37–20.85] | 1.18 [1.15–1.26] | 2.03 [1.69–2.25] | 2.45 [1.83–2.83] | 3.06 [1.98–3.26] | 2.00 [0.00–8.00] | 2.17 [2.11–2.20] | 26.05 [25.25–26.32] | 92.45 [90.63–93.01] | 33.00 [30.50–36.40] | 178.64 [178.36–179.34] | 146.17 [146.17–146.17] | 49.00 [49.00–49.00] | 94.83 [88.88–95.36] |
| E prism/gpui-fast | 7 | 0 | 230.45 [177.81–273.87] | 4.18 [4.17–4.23] | 4.97 [4.75–8.15] | 8.82 [8.67–12.86] | 0.96 [0.90–1.26] | 1.21 [1.10–1.64] | 1.29 [1.20–1.76] | 1.89 [1.39–2.17] | 0.00 [0.00–1.00] | 2.14 [1.97–2.89] | 51.04 [47.25–68.53] | 268.02 [267.42–271.81] | 36.50 [29.10–37.30] | 261.49 [259.59–262.47] | 202.00 [202.00–202.00] | 98.00 [98.00–98.00] | 117.14 [116.16–119.56] |

# Process baseline

Idle cost and startup.

## idle

| variant | n | degraded | launch→paint ms | CPU % | wakeups/s | GPU % | footprint MB | RSS MB |
|---|---|---|---|---|---|---|---|---|
| ? prism-before/gpui-pre | 7 | n/a | 225.21 [188.57–254.58] | 0.01 [0.01–0.01] | – | 1.30 [0.80–3.00] | 63.99 [63.91–64.38] | 85.95 [81.86–91.52] |
| ? prism-before/gpui-fast | 7 | n/a | 239.70 [222.06–308.14] | 0.01 [0.01–0.01] | – | 1.10 [0.70–4.20] | 64.45 [63.70–64.70] | 84.56 [83.88–92.86] |
| D prism/gpui-pre | 7 | n/a | 242.43 [202.42–277.74] | 0.01 [0.01–0.01] | 0.51 [0.44–0.51] | 1.20 [0.80–4.00] | 63.69 [63.63–63.99] | 85.06 [83.03–91.02] |
| E prism/gpui-fast | 7 | n/a | 225.09 [195.19–285.91] | 0.01 [0.01–0.01] | 0.51 [0.44–0.51] | 1.20 [0.90–2.80] | 64.19 [63.89–64.39] | 92.53 [82.13–92.81] |

Redrew while idle (frames > 1): ? prism-before/gpui-pre, ? prism-before/gpui-fast, D prism/gpui-pre, E prism/gpui-fast.

## startup

| variant | n | degraded | launch→paint ms | missed vsync@120 | CPU % | wakeups/s | GPU % | footprint MB | RSS MB |
|---|---|---|---|---|---|---|---|---|---|
| ? prism-before/gpui-pre | 7 | n/a | 253.49 [176.27–279.82] | 0.00 [0.00–0.00] | 0.00 [0.00–0.00] | – | 6.00 [0.00–13.00] | 21.20 [20.88–21.28] | 80.59 [80.27–80.67] |
| ? prism-before/gpui-fast | 7 | n/a | 228.16 [173.68–269.50] | 0.00 [0.00–0.00] | 0.00 [0.00–0.00] | – | 12.70 [0.00–14.00] | 21.09 [20.89–21.13] | 81.75 [81.53–81.77] |
| D prism/gpui-pre | 7 | n/a | 217.81 [198.65–258.46] | 0.00 [0.00–0.00] | 0.00 [0.00–0.00] | 0.00 [0.00–0.00] | 7.50 [0.00–13.00] | 20.81 [20.78–21.08] | 80.19 [80.19–80.47] |
| E prism/gpui-fast | 7 | n/a | 208.65 [198.16–240.77] | 0.00 [0.00–0.00] | 0.00 [0.00–0.00] | 0.00 [0.00–0.00] | 0.00 [0.00–18.00] | 20.97 [20.83–21.20] | 81.56 [81.42–81.80] |
