# 0010 — Native overlays are child windows with their own glass

**Status:** Accepted · 2026-12-09 · supersedes the "deferred" alternative in
[0003](0003-honest-overlay-emulation.md)

## Context
0003 kept in-window overlays emulated because GPUI composites a window into
one Metal layer: a native view beneath a popover sees the desktop, not the
app content under it. A separate window, however, is composited by the
WindowServer *above* the main window, so an `NSGlassEffectView` inside it
samples whatever the main window shows beneath it, live.

GPUI already opens such windows: `WindowKind::PopUp` (gpui-pre and
gpui-fast) is a non-activating `NSPanel` at pop-up level with a transparent
background. Nothing has to be forked or patched.

## Decision
- `prism_components::NativeOverlay` opens a `PopUp`, title-bar-less,
  transparent, non-movable window placed by `overlay_host::place` (anchor,
  side, gap, flip at screen edges, clamp to the anchor's display) and makes
  it a **child window** of the app window (`addChildWindow:ordered:` in
  `prism-platform`), so it moves, minimises and closes with its parent and
  stays above it.
- Its root renders a `Surface` with `Placement::OverlayWindow`, which the
  material engine resolves to `NativeGlass { samples: AppContent }` when
  `Capabilities::overlay_windows` is true. No corner masks are needed: the
  window is transparent, so the glass's own corner radius shapes it.
- Lifecycle: Escape (`DismissOverlay` in the `PrismOverlay` key context),
  deactivation of the overlay window when `dismiss_on_blur`, or
  `NativeOverlay::close` remove the window and give focus back to the
  element that had it in the parent window. Passive roles (tooltip, HUD)
  never take focus.
- Native failures are reported through `diagnostics::report_native_error`
  instead of being dropped.

## Consequences
- Popovers, menus, palettes, HUDs and tooltips built with `NativeOverlay`
  are real Liquid Glass over app content on macOS 26+ (vibrancy before).
- GPUI Kit's own in-window popups (inside its Select, DatePicker, context
  menus, Dialog) are unchanged and stay emulated; 0003 still governs them.
- Text input, IME and the accessibility tree are expected to work because
  the overlay is an ordinary GPUI window with its own AccessKit adapter;
  text input is shown in the popover capture, IME and the AX tree are not
  yet verified.
- Elsewhere (Windows/Linux) `overlay_windows` is false and the same surface
  resolves to the emulated translucent fill, labelled.

## Alternatives considered
- `WindowKind::AnchoredPopup` (child `NSPanel` created by GPUI itself):
  exists only in gpui-fast and is rejected by gpui-pre on macOS.
- `NSPopover`/`NSMenu` from AppKit: native, but content would have to be
  AppKit views, not GPUI elements. Kit's `NativeMenu` remains available for
  real menu-bar/context menus.
