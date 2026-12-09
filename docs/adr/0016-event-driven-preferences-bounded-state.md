# 0016 — Event-driven preferences; bounded diagnostics and caches

**Status:** Accepted · 2026-12-09

## Context
0.2 re-read system preferences every 500 ms, even in the background, which
woke an idle app twice a second. The diagnostics registry was a `Vec`
searched linearly. It allocated strings on every paint, and its records
had no window id, so two windows' surfaces with the same element id
collided. The SF Symbols cache cleared everything when full, so every
symbol re-decoded at once.

## Decision
- **Preferences.** `prism_platform::observe_system_changes` registers
  block observers for `NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification`
  (Reduce Transparency, Reduce Motion, Increase Contrast) and
  `NSSystemColorsDidChangeNotification` (accent, appearance), both public
  APIs, on the main queue. The returned `SystemObserver` removes them on
  drop. Nothing polls. `Prism::resync_preferences` re-reads on demand.
- **Diagnostics.** Records are keyed by `(WindowId, global element id
  hash)` in a `HashMap` bounded at 256. When full, a new painted-only
  record is dropped (and counted), while a native or failed record evicts
  the oldest painted record first, so the registry never churns and never
  loses the records that matter. A
  record is written only when its requested or resolved material changes.
  The per-paint "rendered" state is recorded only when
  `diagnostics::set_detailed(true)` or `PRISM_DIAGNOSTICS` is set. Native
  errors are always recorded. `forget_window` drops a closed window's
  records; PRISM calls it when a window closes.
- **SF Symbols.** The cache is an LRU of 512 entries that evicts one entry
  at a time and calls `Window::drop_image` on it.

## Consequences
- Idle PRISM costs the same as idle Kit (see `docs/benchmarks-0.3.md`).
- Diagnostics cost nothing per frame unless detailed mode is on (it was
  ~3 % of the 400-card scroll profile).
- Memory held by diagnostics and the symbol cache is bounded.
