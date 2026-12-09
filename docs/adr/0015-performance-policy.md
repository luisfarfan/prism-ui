# 0015 — Performance policy and per-window native glass budget

**Status:** Accepted · 2026-12-09

## Context
Native glass is the most expensive material. It is right for chrome
(navigation, sidebars, floating toolbars, popovers) and wrong for
repeated content (cards in a grid, rows of a table or list): Apple's
guidance says so, and every native surface costs memory and compositor
work. Before 0.3, apps had no single switch to trade fidelity for cost,
and nothing stopped a list of cards from all asking for native glass.

## Decision
`prism_materials::PerformancePolicy`, set through
`PrismSettings::performance_policy`:

| Policy | Native glass | Window budget |
|---|---|---|
| `Balanced` (default) | chrome, overlays and floating surfaces; inline cards resolve to translucent (`Reason::RepetitiveContent`) | 8 per window |
| `Performance` | overlay windows only; everything in-window resolves to translucent (`Reason::PerformancePolicy`) | 0 in-window |
| `VisualFidelity` | wherever the platform can | unlimited |

- The policy is an input to the pure `resolve` function, like
  capabilities and preferences. It is deterministic, has no language or
  backend dependency, and its outcome is visible in diagnostics as a
  `Reason`.
- The budget counts surfaces holding native in-window glass, per
  window, keyed by the surface's global element id (so two surfaces with
  the same local id under different parents count twice, and one surface
  painted twice counts once). Admission is first come, first served. A
  surface keeps its slot until it unmounts, so materials do not swap back
  and forth between frames (no oscillation). When a slot frees, a window
  that turned a surface away is refreshed so the waiting surface can take
  it. Over budget, a surface resolves to translucent
  with `Reason::OverBudget`.
- Overlay windows (`NativeOverlay`) are never budgeted. Each one is its
  own window, and closing it frees it.

## Consequences
- An app that renders 400 glass cards gets 0 native cards in Balanced
  mode, rather than 400 native surfaces.
- Policies do not hide engine costs. The lab runs the default policy, and
  its material scenarios use floating glass within the budget (at most 6
  per window), so every requested native surface is really created and
  engine regressions stay visible. `--policy` selects another policy
  explicitly.
- Changing the policy at runtime re-resolves every surface on the next
  frame, as a theme change does.
