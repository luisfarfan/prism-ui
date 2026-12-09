# 0014 — Composited glass shares GPUI surfaces by layer

**Status:** Accepted · 2026-12-09 · refines [0011](0011-material-strategies-and-composited-glass.md)

## Context
In 0.2, each composited material (gpui-fast) added two composition
surfaces: one native surface holding the glass, and one GPUI surface for
its content. On macOS, every GPUI composition surface is a **full-window**
`CAMetalLayer` with its own renderer and up to three drawables, however
small the content. With six glass cards, a 2× window held eight
full-window layers. `footprint` measured 577 MB total, 392 MB of it
IOSurfaces in 32 regions. On gpui-pre the same scene measured 184 MB.

Releasing a surface needs the `Window`, which `Drop` cannot reach. 0.2
therefore released dropped surfaces the next time another
`ComposedGlass` painted. If no other one painted, the surfaces stayed
alive.

## Decision
- Materials of a window are grouped into **layers**. A material whose
  glass (its real bounds, clipped) overlaps no earlier material's glass is
  on layer 0. Earlier means creation order, which is the order 0.2 stacked
  them in.
- While nothing is stacked, layer 0 paints its content into the window's
  own **overlay surface**. gpui-fast already keeps that surface while any
  native surface exists, so non-overlapping materials add no GPUI surface
  at all.
- A material that overlaps one on layer `k` goes on layer `k+1`. While any
  material is stacked, every layer (0 included) has one shared GPUI content
  surface, and all of them sit **below** the overlay surface. Popovers,
  menus and tooltips (deferred draws, on the overlay) therefore stay above
  every glass and receive input first. A material is placed explicitly on
  its first frame, so one created while glass is stacked still goes below
  its layer's content.
- A layer change schedules a redraw, so materials prepainted earlier in the
  frame re-check against the new layout.
- At most `MAX_STACKED_LAYERS = 3` layers sit above layer 0; a deeper
  material stays on the top layer. There is no unbounded pool: a layer
  exists only while a material uses it.
- On drop, a material hides its view at once and schedules a release
  task on the app's executor. The task removes the material's surfaces,
  and any layer no longer in use, then refreshes the window. A window that
  closes first takes its whole tree with it. If the window is busy (a
  nested run loop), the task retries; it forgets the window's state only
  when the window is really gone.
- `CompositedBackdrop::new` rolls back the native surface if hosting
  fails. `set_frame` errors are reported through diagnostics, and the
  material hides its glass, so content is never left under stale glass,
  and paints on the current surface.

## Consequences
- 6-glass scene, gpui-fast: 239 MB total, 98 MB IOSurface in 11 regions.
  The overhead over gpui-pre fell from +393 MB to +55 MB (−86 %); see
  `docs/benchmarks-0.3.md`.
- Release no longer depends on other rendering. `native_stress` measured
  2.4 ms from the last drop to an empty composition tree.
- Z-order, hit testing, clipping and refraction are unchanged for up to
  four overlapping levels, with deferred draws above all of them. Stacking
  costs one extra GPUI surface per level, layer 0 included, and only while
  glass actually overlaps. Beyond that, content of the top layer may draw
  over glass of the same layer (documented in `limitations.md`).
- `CompositionStats::current()` exposes windows, materials, layers and
  pending releases, and `diagnostics::composition()` re-exports them.

## Alternatives considered
- **`NSGlassEffectContainerView`.** It merges nearby glass shapes so they
  blend and morph. It does not reduce the GPUI surfaces, which were the
  cost, and it would change how separate cards look. Not adopted.
- **One GPUI surface per material, sized to the material.** Not possible
  through the public gpui-fast API: surfaces are full-window. This would
  need a fork, which ADR 0001 rules out.
- **A pool of reusable surfaces.** It keeps memory after the last
  material is gone, which is exactly the failure being fixed.
