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

## Content beneath the chrome

```rust,ignore
AppShell::new()
    .sidebar(sidebar)
    .toolbar(Toolbar::new("bar").trailing(ToolbarGroup::new("view").child(...)))
    .full_bleed_content(Page::new("library", "Library").hero(picture).child(...))
```

With `full_bleed_content` the content fills the window and the sidebar and
toolbar float over it as glass that refracts it. That needs glass composited
over the app's own content: macOS 26+, the `gpui-fast` backend, a language
whose chrome is glass, and neither Reduce Transparency nor the Performance
policy. Everywhere else the same shell docks and nothing shows through.

Content keeps its text clear of the chrome with `safe_area()`; `Page` and
`SafeAreaView` already pad by it. Keep glass in the chrome: a toolbar's
groups, the sidebar, overlays. Glass on glass and glass inside content are
not materials the system's own apps use (ADR 0020).

In Liquid Glass a held switch knob, segmented indicator or slider knob turns
into a glass lens. A window lends that lens to one control at a time, so a
whole window of controls spends one native material (ADR 0021).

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
