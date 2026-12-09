# Spike: real Liquid Glass in a GPUI window

**Question.** Can a GPUI app show Apple's real Liquid Glass (not an imitation)
using only public API, without forking GPUI, GPUI Kit or gpui-macos?

**Answer: yes, for anchored chrome; no, for in-window overlays.**

## Method
`crates/prism-platform/examples/glass_spike.rs` opens a GPUI window with a
transparent background and hosts `NSGlassEffectView` and
`NSVisualEffectView` instances through `gpui::NativeView`
(`prism_platform::NativeBackdrop`). GPUI content (text, buttons, scroll views)
is drawn above them.

Run: `cargo run -p prism-platform --example glass_spike`.

## Results (macOS 27.2.1, Apple Silicon)
| Check | Result |
|---|---|
| `NSGlassEffectView` renders beneath GPUI content | ✅ refracts the desktop/apps behind the window |
| `NSVisualEffectView` vibrancy | ✅ |
| GPUI content above glass is crisp, clickable, scrollable | ✅ |
| Window resize keeps the native view aligned | ✅ (GPUI drives the frame) |
| Clipping inside scroll views | ✅ |
| Rounded corners | ✅ with `cornerRadius` + GPUI corner masks |
| Retina (2×) | ✅ all evidence captured at 2× |
| Glass beneath a GPUI popover shows app content | ❌ shows the desktop → emulated instead |
| Mount/unmount churn, 600 frames | ✅ RSS +0.2 MB (`tests/native_lifecycle.rs`) |
| Light glass under dark system appearance | ❌ initially; ✅ after forcing `NSAppearance` from PRISM mode |

Evidence: `docs/evidence/spike-glass-desktop.png`,
`docs/evidence/gallery-materials-liquid-glass-dark.png`,
`docs/evidence/gallery-dashboard-liquid-glass-light.png`.

## Decision
Adopt `NativeView` hosting for anchored surfaces (ADR 0002), emulate and label
overlays (ADR 0003).
