# Visual quality checks

`prism-visual` renders real views offscreen with GPUI's own renderer and
reports what a reviewer should never have to point out. It is an ordinary
test: exit code 0 or 1, captures, and a JSON report.

## Add it to an app

```toml
[dev-dependencies]
prism-visual = "0.5"

[[test]]
name = "visual"
harness = false        # AppKit needs the main thread
```

```rust
// tests/visual.rs
use prism_visual::{Scene, Suite};

fn main() {
    let mut suite = Suite::new("my-app");
    for (width, height) in [(1280., 820.), (900., 600.)] {
        for scene in Scene::matrix(width, height) {
            suite.check("inbox", scene, |window, cx| {
                cx.new(|cx| Inbox::with_fixture(window, cx))
            });
        }
    }
    suite.finish();
}
```

`cargo test --test visual` writes `target/prism-visual/my-app/*.png` and
`report.json`, and ends with one line:

```
my-app: 16 captures, 0 failures; …/report.json
```

Use fixtures, never live data: captures are evidence and get shared. To check
a state reached by input, open a `Stage`, press and click in `update`, then
pass it to `suite.check_stage`.

## What it finds

| Rule | Fails | Meaning |
|---|---|---|
| `clipped-glyphs` | yes | ascenders or descenders cut by the text's own box |
| `cut-text` | yes | text cut sideways with no ellipsis |
| `overlapping-text` | yes | two texts painted over each other |
| `cut-control` | yes | a control cut by its container or the window |
| `overlapping-controls` | yes | two controls overlap |
| `unnamed-control` | yes | nothing for a screen reader to say |
| `low-contrast` | yes | under WCAG AA against the pixels behind it |
| `truncated` | notice | shortened with an ellipsis; fine for data |
| `small-target` | notice | pointer target under 18 pt |

Text and contrast rules see PRISM `Text`, labels and `audited_text`. Control rules see PRISM
controls and any element registered with `.test_support()`.

`Suite::allow(rule, subject)` accepts a known finding. Write the reason next
to it. `Suite::goldens(dir)` also compares pixels: keep those for a few stable
views, since every intended change has to be re-recorded with
`PRISM_UPDATE_GOLDENS=1`. Recording also writes the macOS release to a
`SYSTEM` file beside the goldens; on another release (CI's runner, for one)
text rasterizes differently, so pixels are not compared there, and the
structural audit still runs.

## What it cannot find

- Taste, hierarchy, wording, the wrong pattern. Look at the captures:
  `skills/prism-design/reference/review.md`.
- Text that is a plain string added with `child`: only PRISM's `Text`,
  controls' labels and `audited_text(div, text)` report where they were laid
  out, and their cuts, overlaps and contrast are checked from that report.
  Prefer `Text`; use `audited_text` where a row styles its own text.
- Native glass and vibrancy. The system composites them outside GPUI, so
  captures use fills. Look at the running app:
  `scripts/capture-gallery.sh <out-dir>` photographs the real Gallery, window
  by window, in light and dark.
- The full-bleed shell, unless you force it. Without window composition the
  chrome docks, so a headless capture never lays content out beneath it.
  `AppShell::force_floating_chrome()` floats the chrome as fills: the `bleed`
  suite (`crates/prism-visual/tests/bleed.rs`) uses it to check that text
  starts clear of the chrome and that the page's edges are the toolbar's.
  That is a layout audit. It says nothing about what glass shows through or
  whether text stays legible over it.
- Jank. Measure it: `docs/benchmarks-0.3.md`.

Captures need macOS. Elsewhere suites print `skipped` and pass; do not count
that as a check.

## In CI or a verification harness

The contract is the command, its exit code and the last line. A harness that
wants proof that work was done can require `(\d+) captures, 0 failures` with
at least one capture; to prove the check can fail, plant a test view that
paints text in the colour of its background. Nothing else needs to know about
PRISM.
