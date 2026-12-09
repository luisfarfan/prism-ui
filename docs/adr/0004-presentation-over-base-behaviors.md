# 0004 — Components are presentation over gpui-base behaviors

**Status:** Accepted · 2026-12-08

## Context
Keyboard handling, focus, roles and AccessKit metadata are the hard part of
controls and are already solved by `gpui_kit::base` (Button, Switch, Checkbox,
Radio, Progress...). The styled `gpui_kit::component` widgets carry their own
visual language that cannot express four PRISM languages.

## Decision
Simple controls (Button, Switch, Checkbox, Radio, SegmentedControl, Tabs,
SidebarItem, Chip, ProgressBar) are PRISM `RenderOnce` builders that render a
`base::*` behavior styled from PRISM tokens. State stays with the owner
(controlled components), matching GPUI Kit conventions.

## Consequences
- Accessibility and keyboard behavior come from one audited place.
- PRISM must still set selection/toggled metadata where base leaves it to the
  caller (found by tests: segments and tabs now set `aria_selected`).
