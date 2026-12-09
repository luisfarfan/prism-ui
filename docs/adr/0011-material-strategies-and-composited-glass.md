# 0011 — Three material strategies; in-window glass via window composition

**Status:** Accepted · 2026-12-09

## Context
"Glass" can mean three different things and PRISM must never blur them:

1. **Native Glass** — the OS draws it: `NSGlassEffectView` (macOS 26+,
   the only thing PRISM calls Liquid Glass, `Realization::NativeGlass`) or
   `NSVisualEffectView` vibrancy (native, but not Liquid Glass).
2. **Rendered Glass** — the GPU renderer samples already-drawn app content
   behind a shape and blurs/refracts it (what Bezel and Sailry do).
3. **Portable** — a translucent token fill with an edge highlight.

Under gpui-pre the whole window is one Metal layer, so native glass hosted
in a `NativeView` can only show what is behind the window. gpui-fast adds a
public **window composition** API (`Window::enable_window_composition`,
native and GPUI surfaces, `place_above`, `with_composition_surface`): GPUI
content can be split into separate surfaces and native layers interleaved
between them.

Rendered Glass needs a renderer hook to sample the frame behind an element.
Bezel and Sailry get it by patching GPUI's Metal renderer (scene snapshot,
`MPSImageGaussianBlur`, refraction shaders). Official GPUI has no such hook;
GPUI Kit closed the request (gpui-kit#3598) as "propose it upstream to Zed
GPUI". Forking is forbidden (ADR 0001).

## Decision
- `prism_materials::Strategy { NativeGlass, RenderedGlass, Portable }` with
  `availability(&caps)`. `RenderedGlass` is always unavailable and says why;
  the engine never produces it.
- `Realization::NativeGlass` / `NativeVibrancy` carry `samples:
  Samples::{BehindWindow, AppContent}` so diagnostics state exactly what the
  glass can see.
- `Placement::Floating` (glass over scrolling in-window content) resolves to
  native glass sampling `AppContent` when `Capabilities::window_composition`
  (gpui-fast on macOS), otherwise to the labelled emulation with reason
  `NeedsWindowComposition`.
- On gpui-fast every native PRISM material goes through
  `prism_platform::CompositedBackdrop`: the glass lives in a native
  composition surface and the surface's children are drawn into a GPUI
  surface placed above it. Mixing composed surfaces and plain `NativeView`s
  is not done, because with composition enabled GPUI-fast stacks
  `NativeView`s above all base content.
- The upstream proposal for a backdrop-sampling hook is in
  `docs/upstream/rendered-glass.md`; when such a hook ships in official
  GPUI, `RenderedGlass` becomes available without API changes.

## Consequences
- gpui-fast: glass toolbars and cards refract the app content scrolling
  beneath them (evidence: `docs/evidence/0.2/gallery-refraction-fast-*`).
  Each composed surface costs one native layer plus one GPUI surface; the
  lab measures the memory and CPU cost (`docs/benchmarks-0.2.md`).
- gpui-pre: unchanged behaviour (certified in 0.1; the 0.2 lifecycle re-run is pending); floating glass is
  emulated and labelled.
- Composed surfaces do not need corner masks, so rounded glass works over
  gradients and images on gpui-fast.
