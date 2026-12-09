# 0007 — `prism_ui::run` bundles the full Lucide catalog

**Status:** Accepted · 2026-12-08

## Context
`gpui_kit::assets::Assets` contains ~106 icons; any other `IconName` renders
blank, silently. `AllAssets` contains all 1,830 Lucide SVGs.

## Decision
`prism_ui::run` uses `AllAssets` so every `IconName` works. Apps that care
about binary size call `prism_ui::run_with_assets` with their own source.
SF Symbols are not used for icons: they are licensed for Apple platforms only
and would break cross-platform parity.
