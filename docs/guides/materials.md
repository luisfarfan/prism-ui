# Materials

Declare intent, not implementation:
```rust
Surface::new("sidebar", SurfaceRole::Sidebar)       // role drives defaults
    .material(Material::Glass)                       // optional override
    .placement(Placement::Anchored)                  // Anchored | Inline | Overlay
    .child(...)
```

| Material | macOS 26+ | macOS 11–15 | Reduce Transparency | Other OS |
|---|---|---|---|---|
| `Glass`, `ClearGlass` (Anchored/Inline) | `NSGlassEffectView` | `NSVisualEffectView` | Solid | Translucent fill |
| `Vibrant` | `NSVisualEffectView` | `NSVisualEffectView` | Solid | Translucent fill |
| `Translucent` | GPUI fill | GPUI fill | Solid | GPUI fill |
| `Solid` | GPUI fill | GPUI fill | Solid | GPUI fill |
| any, `Placement::Overlay` | Translucent (emulated, labelled) | same | Solid | same |

`surface.resolution(cx)` returns the `Resolution` (realization + reason), which
the Gallery's Materials and Diagnostics pages display. Only
`Realization::NativeGlass` may be called Liquid Glass.

Window background: Transparent on macOS when native hosting is available,
Mica / Mica Alt on Windows 11, blur on KDE Wayland, opaque in Minimal and with
Reduce Transparency.

## Native surfaces inside scrolling content

GPUI routes all mouse input over a hosted native view to that view, so a
native-glass `Surface` or `Card` placed *inside* a scrolling page would stop
the page scrolling under the pointer. PRISM already keeps hover and clicks
with your GPUI content; for scroll, give the surface the page's handle:

```rust,ignore
let scroll = ScrollHandle::new(); // stored in your view
div().id("page").overflow_y_scroll().track_scroll(&scroll).child(
    Card::new("stats").material(Material::Glass).scroll_passthrough(&scroll),
)
```

Anchored chrome (sidebar, toolbar, inspector) does not need this.
