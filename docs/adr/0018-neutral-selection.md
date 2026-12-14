# 0018 — Selection is neutral; the accent means action, focus and on

**Status:** Accepted · 2026-12-14

## Context
Selected rows, the current sidebar item, the primary button, links and
switches all used the accent. On a screen with a sidebar and a list, three
things claimed to be the most important one, and brands with a light accent
got black text on their buttons.

## Decision
- `ColorTokens::selected` and `highlight` are neutral steps. Lists, tables,
  menus, sidebars and segmented controls use them.
- The accent is kept for the primary action, keyboard focus and "on".
- The accent is tuned in lightness until white text on it reaches 4.5:1; only
  an accent that would lose its hue gets dark text.
- Keyboard focus is drawn inside a control with shadows; only opaque buttons
  draw it outside. GPUI paints an outer shadow under the whole element, so an
  outer ring on a transparent control fills it.

## Consequences
- Apps look calmer and brand colour reads as "do this".
- A selected row and a hovered row differ by one step, so selection must also
  be exposed to assistive technology (`aria_selected`), which `List`,
  `SidebarItem` and `SegmentedControl` do.
