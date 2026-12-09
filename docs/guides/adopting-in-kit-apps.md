# Adopting PRISM in an existing GPUI Kit app

PRISM is built on GPUI Kit and does not replace it: your Kit widgets keep
working, and PRISM themes them. Adopt it one step at a time; every step
ships on its own.

## 0. Match the backend
PRISM supports both Kit backends (ADR 0012). Use the one your app already
uses, and pin Kit exactly like PRISM does.

```toml
# gpui-pre (default)
prism-ui = "0.3"
gpui-kit = { version = "=0.13.0", default-features = false, features = ["gpui-pre", "component"] }

# gpui-fast
prism-ui = { version = "0.3", default-features = false, features = ["gpui-fast"] }
gpui-kit = { version = "=0.13.0", default-features = false, features = ["gpui-fast", "component"] }
```

## 1. Initialise PRISM (no visual change to your layout)
Replace `gpui_kit::init(cx)` with `prism_ui::init(settings, cx)`; it calls
`gpui_kit::init` itself, then installs the PRISM theme, the overlay host
key bindings and the system-preference observer.

```rust
gpui_kit::application().with_assets(gpui_kit::assets::AllAssets).run(|cx| {
    prism_ui::init(PrismSettings::default().language(VisualLanguage::Professional), cx);
    // ... your existing gpui_kit::open_window(...) calls ...
});
```

From now on every Kit widget (inputs, buttons, tables, trees, menus,
dialogs) takes its colors, radius and fonts from PRISM, including the
user's light/dark and accessibility preferences, live.

## 2. Read tokens instead of constants
In your own views, swap hard-coded colors and sizes for
`cx.prism().colors()` / `tokens()`; this is what makes language, density
and contrast changes reach your custom UI.

## 3. Adopt materials where they matter
Wrap chrome in `Surface` with the right role and let the engine decide:

```rust
Surface::new("sidebar", SurfaceRole::Sidebar).child(your_sidebar)
```

On macOS 26+ that is native Liquid Glass; elsewhere it is the best honest
fallback, and the Diagnostics page (or `prism_ui::components::diagnostics`)
tells you which. If native surfaces sit inside a scrolling area, wrap the
scroll container's content in `scroll_scope(&handle, ...)` so wheel events
over them reach the page (gpui-pre; gpui-fast needs nothing).

## 4. Move floating UI to native overlays (optional)
For popovers, palettes, HUDs and tooltips that should be real glass over
your content, open them with `NativeOverlay::open(OverlayOptions::new(role,
anchor, size), window, cx, |window, cx| view)`. Kit's own in-window popups
keep working unchanged.

## 5. Use PRISM components for new screens
`AppShell`, `Sidebar`, `Toolbar`, `Card`, `Stat`, `Badge`, `Banner`,
`LogView`, `CodeEditor`, … are presentation over the same Kit behaviours.
Mix them freely with Kit widgets; there is nothing to migrate in bulk.

## 6. Your own visual language
Start from the closest built-in language and adjust tokens:

```rust
Prism::set_custom_language(cx, Some(CustomLanguage::new(
    "Acme", VisualLanguage::Professional,
    |config, t| { t.geometry.radius_md = 4.0; },
)));
```

## What not to do
- Don't enable both `gpui-pre` and `gpui-fast`; `gpui-base` refuses to build.
- Don't call AppKit for materials yourself; request a `Material`.
- Don't keep a second theme in sync by hand; PRISM writes Kit's theme.
