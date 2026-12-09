# 0001 — Build on official GPUI Kit, no forks

**Status:** Accepted · 2026-12-08

## Context
PRISM must be a reusable design system for GPUI desktop apps (FORJEN, AEGIS,
MOTIVE and others) without coupling to any of them, and without forking GPUI
or GPUI Kit. GPUI Kit 0.13.0 ships three layers: `gpui_kit::base`
(unstyled, accessible behaviors), `gpui_kit::component` (styled widgets with a
theme) and `gpui_kit::assets` (Lucide icons). It pins `gpui-pre =0.3.16`.

## Decision
- Depend on `gpui-kit = "=0.13.0"` (exact pin, because GPUI's API moves
  between pre-releases) with features `gpui-pre`, `component`, `assets`.
- Re-export it as `prism_ui::gpui` so apps get one coherent GPUI version.
- Never vendor or patch GPUI/GPUI Kit. Gaps are worked around in PRISM or
  reported upstream.

## Consequences
- GPUI macros resolve `gpui-kit` by crate name, so any crate that uses
  `#[derive(IntoElement)]` or `actions!` must list `gpui-kit` as a direct
  dependency (documented in the integration guide).
- Upgrading GPUI Kit is a deliberate, tested step (goldens + UI tests).
