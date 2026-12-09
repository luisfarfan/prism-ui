# 0008 — Complex widgets come from GPUI Kit, themed by PRISM

**Status:** Accepted · 2026-12-08

## Decision
Text input, textarea, code editor, select, data table, tree, diff viewer,
command palette, dialog/sheet/notification, slider and resizable panels are
GPUI Kit components re-exported from `prism_components::kit`. PRISM maps its
tokens onto the Kit `Theme` (`Prism::sync_kit_theme`) on every theme change,
and wraps a few in thin PRISM helpers (`CodeEditor`, `DiffView`, `confirm`,
`toast`, `open_command_palette`, `Field`).

## Consequences
No duplicated text editing, virtualization or table logic. These widgets
follow PRISM color, radius and font but keep GPUI Kit's composition; their
per-language geometry is less distinct than PRISM-native controls.
