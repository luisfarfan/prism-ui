# Adopting PRISM in an existing GPUI Kit app

PRISM is built on GPUI Kit and does not replace it: your Kit widgets keep
working, and PRISM themes them. Adopt it one step at a time; every step
ships on its own. This guide applies to any GPUI Kit desktop app; PRISM
never references the apps that use it.

## Recommended setup at a glance

| Decision | Recommendation |
|---|---|
| Backend | The one your app already runs on. New app, no glass over scrolling content: `gpui-pre` (default, the published GPUI). Glass toolbars/sidebars that must refract scrolling content, and the memory is acceptable: `gpui-fast`. Both are tested in CI and smoke-tested from crates.io. |
| `PerformancePolicy` | `Balanced` (default) for most apps; `Performance` for low-end or battery-sensitive ones; `VisualFidelity` only for showcase apps |
| Init | `prism_ui::init(settings, cx)` in place of `gpui_kit::init(cx)`; or `prism_ui::run` for a new app |
| Theming | `PrismSettings` (language, color mode, brand, density), changed at runtime with `Prism::update`; persist it |
| Materials | Native glass on chrome only; request a `Material`, never call AppKit |
| Components | Consume PRISM's; add missing ones to PRISM, never copy-and-restyle in the app |
| Quality gates | [Section 7](#7-quality-gates-for-your-app) |

PRISM 0.3 on macOS 26+; Windows and Linux build and run headless tests in
CI but are not visually certified ([platform matrix](../platform-matrix.md)).

## 0. Match the backend
PRISM supports both Kit backends (ADR 0012). Use the one your app already
uses, and pin Kit exactly like PRISM does.

```toml
# gpui-pre (default)
prism-ui = "0.5"
gpui-kit = { version = "=0.13.0", default-features = false, features = ["gpui-pre", "component"] }

# gpui-fast
prism-ui = { version = "0.5", default-features = false, features = ["gpui-fast"] }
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

Theming is data: `PrismSettings` (language, color mode, brand color,
density, text size, performance policy) is `Copy`, so store it in your
config and change it at runtime with `Prism::update(cx, |s| s.color_mode =
ColorMode::Dark)`; PRISM re-themes PRISM and Kit widgets together. Do not
poll system preferences yourself: PRISM observes them.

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

Choose a `PerformancePolicy` (ADR 0015) once, in your settings:

```rust
PrismSettings::default().performance_policy(PerformancePolicy::Balanced)
```

- `Balanced` (default): native glass on chrome, overlays and floating
  surfaces; inline cards resolve to translucent; at most 8 native glass
  surfaces per window.
- `Performance`: native glass only in overlay windows; everything in-window
  is translucent.
- `VisualFidelity`: native glass wherever the platform can, unlimited.

The outcome is never silent: diagnostics show the `Reason`
(`RepetitiveContent`, `PerformancePolicy`, `OverBudget`).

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

## 7. Quality gates for your app
Run these in your app's CI and before each release.

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings   # and with your gpui-fast features if you use it
cargo test --workspace                                   # with gpui-kit/test-support in dev-dependencies
```

- **No hard-coded visuals.** Nothing in your views should carry literal
  colors, radii, font sizes or durations; read `cx.prism()`. A cheap gate:
  `rg -n '\b(rgb|rgba|hsla)\(|Rgba::(hex|new)\(|#[0-9a-fA-F]{6}\b' src/` returns nothing
  except the brand color you pass to `PrismSettings`.
- **No look-alike components.** A new control or variant is added to
  `prism-components` (with a Gallery story and tests), then consumed.
- **Native resources are released.** In a test or debug build that opens
  and closes windows with glass, assert
  `prism_ui::components::diagnostics::composition()` ends at 0 materials,
  0 content layers and `pending_release == 0` (gpui-fast; gpui-pre has no
  composition), and `native_materials_held(window)` is 0 after the last
  glass unmounts.
- **Materials are what you asked for.** In debug builds call
  `diagnostics::set_detailed(true)` and check the Diagnostics page: only
  `Realization::NativeGlass` is Liquid Glass; fallbacks carry a reason.
- **Performance.** PRISM's own overhead is measured in this repo
  (`docs/benchmarks-0.3.md`, `scripts/perf_gate.py`). For your app: keep
  native glass off repeated content (cards, rows), leave `Balanced` on, and
  compare frame time and CPU with `Performance` if a screen feels heavy.
- **Both of your supported platforms.** If you ship Windows or Linux, say
  in your own docs that they get PRISM's honest fallbacks, not native glass.

## What not to do
- Don't enable both `gpui-pre` and `gpui-fast`: the build succeeds and GPUI Kit
  uses `gpui-fast` alone, so nothing runs on `gpui-pre`.
- Don't call AppKit for materials yourself; request a `Material`.
- Don't keep a second theme in sync by hand; PRISM writes Kit's theme.
