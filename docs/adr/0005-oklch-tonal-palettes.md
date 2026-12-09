# 0005 — OKLCH tonal palettes, not HCT

**Status:** Accepted · 2026-12-08

## Context
Material 3 uses HCT (CAM16) tonal palettes. A faithful HCT port is a large,
hard-to-verify dependency; the system needs perceptually even tones for four
languages and brand seeds, plus guaranteed WCAG contrast.

## Decision
Generate tonal palettes in OKLCH (perceptually uniform lightness, simple and
exact sRGB conversion) and derive semantic colors from tones. Contrast is not
assumed: a unit test gate checks WCAG ratios for every language × appearance ×
contrast level × brand preset.

## Consequences
Material Expressive is *inspired by* M3 tonal roles, not an exact HCT
reproduction. Documented as such.
