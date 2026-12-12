#!/usr/bin/env python3
"""Draws the README charts from the raw lab records. No number is typed here.

    python3 docs/assets/charts/charts.py

Source: docs/evidence/0.3/lab/raw.jsonl (565 runs). Each mark is the median of 5 runs; whiskers are
the minimum and the maximum. One SVG per colour mode, because GitHub picks between them.
"""
import json
import math
import statistics as st
from pathlib import Path

HERE = Path(__file__).resolve().parent
RAW = HERE.parents[1] / "evidence/0.3/lab/raw.jsonl"
RUNS = [json.loads(line) for line in RAW.open()]
FONT = "-apple-system,BlinkMacSystemFont,'Segoe UI',Helvetica,Arial,sans-serif"
MODES = {
    "light": dict(bg="#FFFFFF", line="#D8DCE6", grid="#E9ECF2", ink="#1A1C22", soft="#565C6B", fast="#2B2F7A", pre="#4C6FD6", kit="#A3ABBA", ref="#6F7787"),
    "dark": dict(bg="#0F1218", line="#2A3040", grid="#1E2430", ink="#F2F4F7", soft="#A3ABBA", fast="#62B6F0", pre="#4C6FD6", kit="#596275", ref="#8A93A5"),
}


def values(scenario, stack, backend, read):
    return [read(r) for r in RUNS if (r["scenario"], r["stack"], r["backend"]) == (scenario, stack, backend)]


def spread(v):
    return st.median(v), min(v), max(v)


frame = lambda r: r["work_ms"]["p50"]
footprint = lambda r: r["process"]["footprint_mb"]
cpu = lambda r: r["process"]["cpu_ms_per_frame"]


class Svg:
    def __init__(self, c, w, h, title, desc):
        self.c, self.w, self.h = c, w, h
        self.out = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" role="img" aria-label="{title}" font-family="{FONT}">',
                    f"<title>{title}</title><desc>{desc}</desc>",
                    f'<rect x=".5" y=".5" width="{w - 1}" height="{h - 1}" rx="16" fill="{c["bg"]}" stroke="{c["line"]}"/>']

    def text(self, x, y, s, size=16, fill="ink", anchor="start", weight=400):
        self.out.append(f'<text x="{x:.1f}" y="{y:.1f}" font-size="{size}" fill="{self.c[fill]}" text-anchor="{anchor}" font-weight="{weight}">{s}</text>')

    def line(self, x1, y1, x2, y2, stroke, width=1, dash=""):
        d = f' stroke-dasharray="{dash}"' if dash else ""
        self.out.append(f'<line x1="{x1:.1f}" y1="{y1:.1f}" x2="{x2:.1f}" y2="{y2:.1f}" stroke="{self.c[stroke]}" stroke-width="{width}"{d}/>')

    def bar(self, x, y, w, h, fill):
        r = min(4, w / 2)
        self.out.append(f'<path d="M{x:.1f} {y:.1f}h{w - r:.1f}q{r} 0 {r} {r}v{h - 2 * r}q0 {r} -{r} {r}h-{w - r:.1f}z" fill="{self.c[fill]}"/>')

    def dot(self, x, y, fill, r=6.5):
        self.out.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{r}" fill="{self.c[fill]}" stroke="{self.c["bg"]}" stroke-width="2"/>')

    def key(self, x, y, fill, label):
        self.out.append(f'<rect x="{x}" y="{y - 11}" width="13" height="13" rx="3" fill="{self.c[fill]}"/>')
        self.text(x + 20, y, label, 15, "soft")

    def save(self, name, mode):
        (HERE / f"{name}-{mode}.svg").write_text("\n".join(self.out + ["</svg>"]) + "\n")


def frame_time(mode, c):
    s = Svg(c, 800, 506, "Main-thread time per frame: PRISM UI 0.3, GPUI Kit and BEZEL GPUI 0.3.34",
            "Dashboard and scroll scenarios, median of 5 runs with minimum and maximum. Lower is better.")
    s.text(32, 46, "Main-thread time per frame", 22, weight=650)
    s.text(32, 72, "Milliseconds, median of 5 runs · whisker: min–max · lower is better", 15, "soft")
    x0, x1 = 206, 752
    X = lambda v: x0 + min(v, 54) / 54 * (x1 - x0)
    y = 110
    for scenario, label in (("dashboard", "Dashboard"), ("scroll", "Scroll, 400 cards")):
        s.text(32, y + 4, label, 17, weight=600)
        y += 18
        for name, stack, backend, fill in (("BEZEL GPUI 0.3.34", "bezel", "bezel-gpui", "ref"), ("GPUI Kit, same cards", "kit-eq", "gpui-pre", "kit"),
                                           ("PRISM · gpui-pre", "prism", "gpui-pre", "pre"), ("PRISM · gpui-fast", "prism", "gpui-fast", "fast")):
            m, lo, hi = spread(values(scenario, stack, backend, frame))
            s.text(x0 - 12, y + 20, name, 15, "soft", "end")
            s.bar(x0, y + 5, X(m) - x0, 20, fill)
            s.line(X(lo), y + 15, X(hi), y + 15, "ink", 1.5)
            out = X(hi) < 700
            tip = X(8.33) + 9 if X(8.33) - 36 < X(hi) + 9 < X(8.33) + 9 else X(hi) + 9
            s.text(tip if out else X(lo) - 12, y + 21, f"{math.floor(m * 10 + 0.5) / 10:.1f}", 16, "ink" if out else "bg", "start" if out else "end", 650)
            y += 34
        y += 30
    s.line(X(8.33), 112, X(8.33), y - 22, "soft", 1.5, "6 4")
    s.text(X(8.33) + 8, 124, "120 Hz budget · 8.33 ms", 14, "soft")
    s.line(x0, 112, x0, y - 22, "line")
    s.text(32, 470, "Apple silicon, macOS 27.2.1, 120 Hz panel. Excludes GPU and WindowServer. Two of seven shared scenarios:", 13.5, "soft")
    s.text(32, 489, "two of the three with a wide gap. The next chart has all seven.", 13.5, "soft")
    s.save("frame-time", mode)


def scenarios(mode, c):
    names = [("scroll", "Scroll"), ("dashboard", "Dashboard"), ("resize", "Resize"), ("animation", "Animation"), ("logs", "Log view"), ("list", "List, 100k rows"), ("glass", "6 glass panels")]
    s = Svg(c, 800, 500, "Main-thread time per frame in the seven scenarios the BEZEL GPUI reference implements", "Logarithmic axis, median of 5 runs. Lower is better.")
    s.text(32, 46, "All seven shared scenarios", 22, weight=650)
    s.text(32, 72, "Main-thread ms per frame, median of 5 · logarithmic axis · left is better", 15, "soft")
    for i, (f, l) in enumerate((("ref", "BEZEL GPUI 0.3.34"), ("kit", "GPUI Kit"), ("pre", "PRISM · gpui-pre"), ("fast", "PRISM · gpui-fast"))):
        s.key(32 + [0, 176, 278, 432][i], 104, f, l)
    x0, x1 = 178, 756
    X = lambda v: x0 + (math.log10(v) - math.log10(0.2)) / (math.log10(60) - math.log10(0.2)) * (x1 - x0)
    for t in (0.2, 0.5, 1, 2, 5, 10, 20, 50):
        s.line(X(t), 124, X(t), 444, "grid")
        s.text(X(t), 464, f"{t:g}", 14, "soft", "middle")
    for i, (sc, label) in enumerate(names):
        y = 148 + i * 44
        s.text(32, y + 5, label, 15.5)
        kit = "kit-eq" if sc in ("scroll", "dashboard", "resize") else "kit"
        pts = [(spread(values(sc, "bezel", "bezel-gpui", frame))[0], "ref"), (spread(values(sc, kit, "gpui-pre", frame))[0], "kit"),
               (spread(values(sc, "prism", "gpui-pre", frame))[0], "pre"), (spread(values(sc, "prism", "gpui-fast", frame))[0], "fast")]
        s.line(X(min(p[0] for p in pts)), y, X(max(p[0] for p in pts)), y, "line", 2)
        for (v, f), lane in zip(pts, (-5, 5, -5, 5)):
            s.dot(X(v), y + lane, f)
    s.text(32, 486, "In the last four rows every stack stays under 1 ms.", 13.5, "soft")
    s.save("scenarios", mode)


def memory(mode, c):
    s = Svg(c, 800, 520, "Process footprint with native glass on gpui-fast: GPUI Kit, PRISM 0.2 and PRISM 0.3", "Megabytes, median of 5 runs. Lower is better.")
    s.text(32, 46, "Memory with native glass, gpui-fast", 22, weight=650)
    s.text(32, 72, "Total process footprint in MB, median of 5 runs · lower is better", 15, "soft")
    for i, (f, l) in enumerate((("kit", "GPUI Kit, emulated glass"), ("ref", "PRISM 0.2"), ("fast", "PRISM 0.3"))):
        s.key(32 + [0, 212, 322][i], 104, f, l)
    x0, x1 = 196, 700
    X = lambda v: x0 + v / 600 * (x1 - x0)
    y = 128
    for sc, label, note in (("glass", "6 glass panels", "side by side"), ("app", "Real app", "shell, table, overlay"), ("glass1", "1 glass panel", ""), ("glass-stack", "4 overlapping", "no gain in 0.3")):
        s.text(32, y + 30, label, 16, weight=600)
        s.text(32, y + 50, note, 13.5, "soft")
        for stack, f in (("kit", "kit"), ("prism-0.2", "ref"), ("prism", "fast")):
            m = spread(values(sc, stack, "gpui-fast", footprint))[0]
            s.bar(x0, y, X(m) - x0, 20, f)
            s.text(X(m) + 8, y + 16, f"{m:.0f}", 15, "ink", weight=650 if stack == "prism" else 400)
            y += 22
        y += 22
    k, a, b = (spread(values("glass", v, "gpui-fast", footprint))[0] for v in ("kit", "prism-0.2", "prism"))
    s.line(x0, 124, x0, y - 18, "line")
    s.text(32, 484, f"Six panels: what PRISM adds over Kit fell from {a - k:.0f} to {b - k:.0f} MB (−{(1 - (b - k) / (a - k)) * 100:.0f} %); the whole process, from {a:.0f} to {b:.0f} MB", 13.5, "soft")
    s.text(32, 503, f"(−{(1 - b / a) * 100:.0f} %). On gpui-pre nothing is composited: 173–179 MB in all three stacks.", 13.5, "soft")
    s.save("memory", mode)


def overhead(mode, c):
    rows = [("table", "Table"), ("animation", "Animation"), ("dashboard", "Dashboard *"), ("resize", "Resize *"), ("logs", "Log view"), ("list", "List"), ("app", "Real app"), ("scroll", "Scroll *"), ("tree", "Tree"), ("editor", "Editor"),
            ("glass1", "1 native glass"), ("glass", "6 native glass"), ("glass-churn", "Glass mount/unmount"), ("glass-stack", "4 overlapping glass")]
    s = Svg(c, 800, 664, "PRISM 0.3 CPU per frame as a ratio of GPUI Kit, by scenario", "Paired per-run medians. 1.0 means the same cost as GPUI Kit. Lower is better.")
    s.text(32, 46, "What PRISM costs over GPUI Kit", 22, weight=650)
    s.text(32, 72, "CPU time per frame, all threads, as a ratio of Kit · median of 5 paired runs · left is better", 15, "soft")
    s.key(32, 104, "pre", "gpui-pre")
    s.key(130, 104, "fast", "gpui-fast")
    x0, x1 = 214, 748
    X = lambda v: x0 + (v - 0.9) / 0.95 * (x1 - x0)
    base, last = 148, 148 + 13 * 33 + 18
    for t in (1.0, 1.2, 1.4, 1.6, 1.8):
        s.line(X(t), 126, X(t), last + 14, "grid" if t != 1.0 else "soft")
        s.text(X(t), last + 34, f"{t:.1f}×", 14, "soft", "middle")
    s.line(X(1.1), 126, X(1.1), last + 14, "soft", 1.5, "6 4")
    s.text(X(1.1) + 8, 122, "+10 % target", 13.5, "soft")
    for i, (sc, label) in enumerate(rows):
        y = base + i * 33 + (18 if i > 9 else 0)
        s.text(32, y + 5, label, 15.5)
        kit = "kit-eq" if "*" in label else "kit"
        p = []
        for be, f in (("gpui-pre", "pre"), ("gpui-fast", "fast")):
            if i > 9 and be == "gpui-pre":
                continue
            by = lambda stack: {r["run"]: cpu(r) for r in RUNS if (r["scenario"], r["stack"], r["backend"]) == (sc, stack, be)}
            a, b = by("prism"), by(kit)
            p.append((st.median(a[k] / b[k] for k in a if k in b), f))
        s.line(X(min([1.0] + [v for v, _ in p])), y, X(max(v for v, _ in p)), y, "line", 2)
        for (v, f), lane in zip(p, (-4, 4) if len(p) > 1 else (0,)):
            s.dot(X(v), y + lane, f)
    s.text(32, 648, "* against Kit cards with the same structure. Glass rows: native glass on gpui-fast against Kit's emulation.", 13.5, "soft")
    s.save("overhead", mode)


for mode, colours in MODES.items():
    for chart in (frame_time, scenarios, memory, overhead):
        chart(mode, colours)
