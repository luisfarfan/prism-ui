# 0013 — Material Expressive uses Material's HCT color

**Status:** Accepted · 2026-12-09 · supersedes [0005](0005-oklch-tonal-palettes.md) for Material Expressive only

## Context
0005 chose OKLCH tonal palettes for every language, accepting that Material
Expressive only approximated Material 3. `gpui-kit-material-color` 0.1.1
(MIT AND Apache-2.0, no GPUI dependency) ports Google's
material-color-utilities: HCT, tonal palettes, dynamic schemes, and the 2025
Expressive spec.

## Decision
Material Expressive takes surfaces (`SURFACE`, `SURFACE_CONTAINER_*`),
text (`ON_SURFACE`, `ON_SURFACE_VARIANT`), outlines, primary/on-primary and
secondary container from `SeedScheme::new(brand).spec(Spec2025)` in the
requested appearance and contrast. State layers and status colors remain
PRISM's so they stay consistent across languages, and PRISM's WCAG floors
are applied on top. The other three languages keep OKLCH.

## Consequences
- Material Expressive's surface, primary and on-primary roles match
  `gpui-kit-material-color` for the same seed (test
  `material_expressive_uses_material_hct_roles`); the remaining roles follow
  the same scheme but are not individually asserted.
- One small, pure-Rust dependency, pinned exactly.
