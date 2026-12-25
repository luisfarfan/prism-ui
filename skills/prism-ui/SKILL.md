---
name: prism-ui
description: Build or modify a Rust GPUI desktop app's UI with the PRISM UI design system (prism-ui crate) - app shell, sidebar, toolbar, controls, forms, data views, materials/Liquid Glass, theming and visual languages. Use when a project depends on prism-ui or the user asks for PRISM components.
---

# Building UI with PRISM

1. **Check dependencies**: `prism-ui` plus a direct `gpui-kit` dependency at
   the exact version PRISM pins (macros resolve it by name). Both must use
   the same backend: `gpui-pre` (default) or `gpui-fast`
   (`prism-ui = { default-features = false, features = ["gpui-fast"] }`);
   never both. Existing Kit app: follow `docs/guides/adopting-in-kit-apps.md`.
2. **Entry point**: `prism_ui::run(PrismSettings::default(), |cx| prism_ui::open_window(title, size(w, h), cx, |window, cx| cx.new(|cx| View::new(window, cx))))`.
3. **Import** `use prism_ui::prelude::*;`. Kit widgets (Input, Select,
   DataTable, Tree, Editor, Diff, Dialog, Notification, Command palette) are
   in `prism_ui::components::kit`.
   Deciding what a screen should be, or reviewing one: use the
   `prism-design` skill first.
4. **Compose** windows with `AppShell::new().sidebar(..).toolbar(..).content(..)`.
   A page that scrolls as one column, or opens on a picture, goes in
   `.full_bleed_content(..)` instead: on macOS 26+ with gpui-fast it passes
   beneath a floating glass sidebar and toolbar; elsewhere the shell docks.
   `Page` and `SafeAreaView` keep text clear of the chrome (`safe_area()`).
   Split panes stay in `.content(..)`.
   Use `Sidebar`/`SidebarSection`/`SidebarItem`, `Toolbar`/`ToolbarGroup`,
   `Page`, `Section`, `Grid`, `List`, `Table`, `PropertyList`, `ActionBar`,
   `Picker`, `SettingsGroup`, `Card`, `Stat`, `Banner`, `Field`, `labeled(..)`, `Tabs`,
   `SegmentedControl`, `Button` (`primary/tonal/outline/ghost/destructive/link`),
   `Switch`, `Checkbox`, `Radio`, `Slider`, `Badge`, `Chip`, `Avatar`, `ProgressBar`,
   `Picture`, `Mosaic`, `Expand`,
   `EmptyState`, `LogView`, `TerminalFrame`, `CodeEditor`, `DiffView`.
5. **State is the caller's.** Pass `checked/selected/value`; update your entity
   in callbacks and `cx.notify()`.
6. **Never hard-code** colors, radii, sizes or durations. Use
   `cx.prism().colors()`, `.tokens()`, `.transition(MotionRole::…)`, `Text`
   roles and tones.
7. **Materials**: request `Material::Glass` etc. on a `Surface`; do not call
   AppKit. Only `Realization::NativeGlass` is Liquid Glass. In-window
   overlays (Kit popups, `Placement::Overlay`) are emulated; for real glass
   over app content open the popover/palette/HUD with `NativeOverlay`.
   Glass over scrolling in-window content (`Placement::Floating`) is native
   only on gpui-fast; on gpui-pre it is emulated with a reason. Wrap
   scrolling content that contains native surfaces in
   `scroll_scope(&handle, ..)`.
   Check what actually rendered in `prism_ui::components::diagnostics`
   (call `diagnostics::set_detailed(true)` in debug builds to record
   per-paint state; it is off by default because it costs work per frame).
   **Performance**: use native glass for chrome (navigation, sidebar,
   floating toolbar, popovers), not for repeated content (cards, rows,
   list items): use `Material::Translucent` or `Solid` there. The default
   `PerformancePolicy::Balanced` already resolves inline glass cards to
   translucent and caps native in-window glass at 8 per window; set
   `PrismSettings::performance_policy(PerformancePolicy::Performance)` for
   low-end or battery-sensitive apps. Do not build your own polling of
   system preferences: PRISM observes them.
8. **Custom brand language**: `Prism::set_custom_language(cx,
   Some(CustomLanguage::new(name, base, |config, tokens| ..)))`.
9. **Missing component?** Do not build a look-alike in the app. Add it to
   PRISM (see the `prism-component` skill) or ask the user.
10. **Verify**: run the app; add a `prism-visual` suite
   (`docs/guides/visual-quality.md`); for behaviour tests use `gpui-kit/test-support` and the
   pattern in `crates/prism-components/tests/ui.rs`.

## Adopting PRISM in an existing GPUI Kit app

Follow `docs/guides/adopting-in-kit-apps.md` step by step; each step ships
alone. The decisions to make, in order:

1. **Backend**: keep the app's current one. New app: `gpui-pre` (default).
   Choose `gpui-fast` only for glass that must refract scrolling in-window
   content and when its extra memory per composited layer is acceptable
   (`docs/benchmarks-0.3.md`). Never enable both. Both are tested in CI.
2. **Dependencies**: `prism-ui = "0.5"` plus a direct `gpui-kit = "=0.13.0"`
   with the same backend feature.
3. **Init**: replace `gpui_kit::init(cx)` with `prism_ui::init(settings, cx)`
   (new apps: `prism_ui::run`).
4. **Theming**: set `PrismSettings` (language, `color_mode`, `brand`,
   `density`) once; persist it (`VisualLanguage::slug()/from_slug()`);
   change it at runtime with `Prism::update`.
5. **Policy**: `PerformancePolicy::Balanced` unless the app is low-end or
   battery-sensitive (`Performance`) or a showcase (`VisualFidelity`).
6. **Materials**: native glass on chrome only; never AppKit directly.
7. **Components**: use PRISM's; a missing one is added to PRISM, never copied
   into the app and restyled.
8. **Gates**: fmt, clippy `-D warnings`, tests, no literal colors/radii/sizes
   in views, and (gpui-fast) `diagnostics::composition()` back to zero after
   windows with glass close.

Do not edit the consuming app's own repository from a PRISM task: change
PRISM here, release it, then adopt the released version in the app.
