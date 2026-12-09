# 0006 — Visual languages change tokens, geometry, materials and motion

**Status:** Accepted · 2026-12-08

## Decision
`VisualLanguage` (Liquid Glass, Material Expressive, Professional, Minimal) is
an input to token resolution, not a CSS-like skin. It selects:
- color roles and default brand, density and type scale;
- geometry (corner radii, control heights, capsule vs rounded-rect);
- default materials per surface role (glass chrome vs solid vs vibrancy);
- motion (springs vs eased curves, enter offsets, reduced-motion behavior);
- composition inside components (e.g. capsule vs underline tabs, Material's
  growing switch knob, toolbar glass groups only in Liquid Glass).

Switching language at runtime re-resolves tokens and repaints without losing
component state (covered by `changing_language_retokens_without_losing_state`).
