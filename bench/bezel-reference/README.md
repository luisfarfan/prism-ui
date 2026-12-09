# Bezel GPUI reference (`lab-bezel`)

A reproducible rebuild of PRISM lab variant C ("Bezel"): the plain-element
scenarios of `apps/lab` (`prism-lab --stack kit`) drawn with
[Bezel GPUI](https://crates.io/crates/bezel-gpui) `=0.3.34`. It writes the same
one-line JSON record as `prism-lab`, so `scripts/lab.py` can compare it with the
Kit and PRISM variants.

## Isolation rule

This is an **experimental reference only**. Bezel must never become a
dependency of any PRISM crate.

- It is a standalone Cargo project. Its `Cargo.toml` has an empty
  `[workspace]` table, and the root `Cargo.toml` does not list it as a member.
- It has its own `Cargo.lock` (committed) and its own `target/` (ignored by
  the root `target/` rule).
- It does not depend on any PRISM crate. The meter
  (`apps/lab/src/meter.rs`) and the process sampler
  (`crates/prism-platform/src/process.rs`) are copied, not imported. If those
  files change, update `src/meter.rs` and `src/process.rs` to match.

## Build and run

```sh
cd bench/bezel-reference
cargo build --release          # about 30 s from a warm registry on an M-series Mac
target/release/lab-bezel --list
target/release/lab-bezel --scenario dashboard --display 1 --warmup 30 --frames 120
```

The CLI matches `prism-lab`:
`--scenario <name> --warmup N --frames N --out FILE --display N --smoke --list`.
`--stack` is accepted and ignored. The window is 1280×820 logical points,
centred on display `N` of `cx.displays()`, with `WindowOptions.display_id` set as
well. A scenario this binary does not implement exits with status 3 and prints
nothing.

Features enabled on `bezel-gpui-platform`:

- `runtime_shaders`: compiles the Metal shaders at run time, so the Metal
  toolchain (`xcrun metal`) is not needed.
- `font-kit`: selects the CoreText text system. Without it, Bezel 0.3.34 on
  macOS uses a no-op text system and draws no text.

The release profile matches the root workspace: `lto = "thin"`,
`codegen-units = 4`.

## Record

The keys are the same as `prism-lab`'s, plus:

- `"stack": "bezel"`, `"backend": "bezel-gpui"`, `"os"`, `"arch"`
- `"display_hz"`: `NSScreen.maximumFramesPerSecond` of the window's screen
  (null off macOS)
- `"composition": null` on frame records. PRISM's material diagnostics have no
  Bezel equivalent. The `idle` record has no `composition` key, the same as
  `prism-lab`.

## Scenarios

| name        | what                                                            |
|-------------|-----------------------------------------------------------------|
| `idle`      | dashboard shown, no redraws; CPU and power over 5 s             |
| `startup`   | process start to first painted frame, then exit                 |
| `dashboard` | 48 stat cards and a 12-row activity list, redrawn every frame   |
| `list`      | 100,000-row virtualized list, scrolled every frame              |
| `logs`      | 100,000-line monospaced log, scrolled every frame               |
| `scroll`    | non-virtualized page of 400 cards, scrolled every frame         |
| `resize`    | dashboard while the window is resized every frame               |
| `animation` | 400 independently animated elements                             |
| `glass`     | 6 emulated translucent panels (Kit's version) over moving content |

These scenarios use the Kit stack's geometry, content and per-frame changes
from `apps/lab/src/scenes.rs`. `scroll` uses the Kit card, because
`scenes.rs` had no Kit-equivalent card variant when this was written. The
Kit-widget scenarios (`table`, `tree`, `editor`) have no plain-GPUI
counterpart, so they are not implemented and exit with status 3.

## Fairness choices

- **Fonts.** The root element sets `font_family(".SystemUIFont")`, the GPUI
  Kit theme's default UI family. `logs` rows set `font_family("Menlo")`, as the
  Kit rows do. The rem size is set to 16 px every frame, as the Kit root does
  from its theme `font_size`. So `text_xs`, `text_sm` and `text_xl` resolve to
  12, 14 and 20 px on both stacks.
- **Colours.** These are GPUI Kit's default light theme from gpui-component
  0.13 `default-theme.json`:
  background `#ffffff`, foreground `#0a0a0a` (neutral-950),
  muted foreground `#737373` (neutral-500), border `#e5e5e5` (neutral-200),
  primary `#171717` (neutral-900). They are hard-coded, so the window is
  always light. Kit follows the system appearance, so on a Mac in dark mode
  Kit draws dark colours and this binary does not. The colours do not change
  the work per frame.
- **Root.** Kit wraps the view in its `Root` (a text-selection layer, focus
  plumbing and overlay plugins). Bezel has no such root, so this binary
  renders the lab view directly. That makes Bezel's element tree slightly
  smaller.
- **Window options.** These are Bezel's `WindowOptions::default()`. Its frame
  throttles for inactive, low-power and thermal states have the same defaults
  as `gpui-pre`/`gpui-fast`.

## Known result: text layout cost

Text-heavy scenes are much slower on Bezel 0.3.34 than on Kit, even with the
font named explicitly. The cause is not a font-fallback path. In a `sample`
profile of `scroll`, about 90% of main-thread time is in `CTLineCreateWithAttributedString`
on the many line-layout cache misses: the card values change every frame.
`bezel-gpui-apple`'s `layout_line` creates a new sized `CTFont` for each run
(`clone_with_font_size`), so CoreText re-initialises its shaping tables
(`TFont::InitShapingGlyphs`, GSUB coverage) every time. `gpui-pre-apple`
caches sized fonts (`sized_font`) and does not pay this cost. This is how
Bezel actually behaves. The reference does not patch it.
