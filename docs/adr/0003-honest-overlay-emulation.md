# 0003 — In-window overlays are emulated and labelled

**Status:** Accepted · 2026-12-08

## Context
A popover, menu, dialog or sheet drawn by GPUI sits above other GPUI content
in the same Metal layer. A native view placed beneath it can only show what
is behind the *window*, not the app content under the overlay, so it would
look wrong (a hole to the desktop) rather than like glass.

## Decision
- `Placement::Overlay` resolves to `Realization::Translucent` with reason
  `OverlayCannotSampleContent`. The Gallery shows "emulated" next to it.
- `Realization::is_liquid_glass()` is `true` only for `NativeGlass`. UI and
  docs must never call anything else Liquid Glass.

## Alternatives considered
- Child `NSPanel` windows with their own glass: real glass for floating
  surfaces, but focus, IME, accessibility tree and z-order handling across two
  windows is a large surface. Deferred; tracked in `docs/limitations.md`.
