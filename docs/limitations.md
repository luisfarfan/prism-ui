# Known limitations

1. **Overlays are not native glass.** GPUI composites the whole window in one
   Metal layer, so a native view under a popover/menu/dialog cannot see the
   app content beneath it. PRISM paints an emulated translucent fill and
   labels it "emulated" (ADR 0003). A child-`NSPanel` approach is possible
   future work.
2. **Glass refracts what is behind the window**, not other GPUI content in the
   same window (e.g. a glass sidebar does not refract scrolling content).
3. **Native hole is rectangular.** Rounded corners are achieved by setting the
   NSView corner radius *and* painting corner masks in the backing color; a
   surface must therefore sit on a known solid backing. Surfaces over
   gradients/images should use `Material::Translucent`.
4. **macOS < 26** gets vibrancy instead of glass (by design); not executed on
   such a machine.
5. **Windows and Linux** have not been run. Mica/Acrylic/blur use GPUI's
   window background appearances; in-window materials are emulated there.
   System accessibility preferences and accent color are only detected on
   macOS; elsewhere they default to off and apps set them via
   `PrismSettings`.
6. **VoiceOver** has not been verified end to end; accessibility metadata is
   verified through GPUI's test observation layer.
7. **Kit widgets** (editor, table, tree, select, diff, palette, dialogs) follow
   PRISM colors, radius and fonts but keep GPUI Kit's composition, so they are
   less language-specific than PRISM-native controls (ADR 0008).
8. **Material Expressive** uses OKLCH tonal palettes, not Google's HCT, so
   tones approximate M3 rather than match it (ADR 0005).
9. **Frame-time outliers.** Release Gallery p50 is vsync-bound (8.3 ms at 120
   Hz) but p99 is ~27–44 ms, dominated by first-use shader/atlas work in the
   first frames.
10. **GPUI Kit is pinned exactly** (`=0.13.0`); GPUI is pre-1.0 and its API
    moves, so upgrades are deliberate.
11. **Icons are Lucide**, not SF Symbols (licensing + cross-platform parity,
    ADR 0007).
12. **Native surfaces block scroll to what is behind them.** GPUI gives a
    hosted native view a hitbox that blocks all mouse input, scroll included,
    so a native-glass card *inside* a scrolling page stops the page scrolling
    while the pointer is over it. PRISM shields hover and clicks itself; for
    scroll, pass the page's `ScrollHandle` to `Surface::scroll_passthrough`
    (or `Card::scroll_passthrough`). Anchored chrome (sidebar, toolbar)
    needs nothing.
13. **Accessibility preference changes apply on window activation**, not
    instantly: System Settings is in front while the user changes them, and
    PRISM re-reads them when the app's window becomes active again.
    Light/dark changes apply immediately.
