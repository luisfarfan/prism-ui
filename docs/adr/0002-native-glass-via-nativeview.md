# 0002 — Native Liquid Glass via `gpui::NativeView`

**Status:** Accepted · 2026-12-08 · Evidence: `docs/spike-liquid-glass.md`

## Context
GPUI draws the whole window into one Metal layer. Apple's Liquid Glass is the
public `NSGlassEffectView` (macOS 26+); vibrancy is `NSVisualEffectView`.
gpui-macos shows one approach, but the brief forbids forking it or depending
on it. GPUI 0.3.16 exposes `gpui::NativeView`, which hosts an `NSView`
*beneath* GPUI content in a rectangular hole that GPUI keeps positioned.

## Decision
- `prism-platform::NativeBackdrop` creates `NSGlassEffectView` (or
  `NSVisualEffectView`) through `objc2-app-kit` public API only and hands it to
  `NativeView`. GPUI owns frame, visibility and ordering; PRISM only sets
  style, tint, corner radius and appearance.
- The window background becomes `Transparent` when native materials are used,
  so the glass samples what is behind the window.
- Rounded corners: the NSView corner radius is set, and the GPUI corners
  outside the radius are painted with the backing color (cubic corner masks)
  because the hole GPUI erases is rectangular.
- Appearance is forced from PRISM's resolved light/dark mode so glass matches
  the content when the app overrides the system appearance.

## Consequences
- Real, refracting Liquid Glass for anchored chrome (sidebar, toolbar,
  inspector, HUD) on macOS 26+; vibrancy on earlier macOS.
- Glass refracts the desktop/other apps, never GPUI content in the same
  window (see ADR 0003).
- No private API; no method swizzling; ideas from gpui-macos are credited in
  `NOTICE`, no code copied.
