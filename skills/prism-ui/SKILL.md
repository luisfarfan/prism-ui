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
4. **Compose** windows with `AppShell::new().sidebar(..).toolbar(..).content(..)`.
   Use `Sidebar`/`SidebarSection`/`SidebarItem`, `Toolbar`/`ToolbarGroup`,
   `Card`, `Stat`, `Banner`, `Field`, `labeled(..)`, `Tabs`,
   `SegmentedControl`, `Button` (`primary/tonal/outline/ghost/destructive/link`),
   `Switch`, `Checkbox`, `Radio`, `Badge`, `Chip`, `Avatar`, `ProgressBar`,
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
10. **Verify**: run the app; for tests use `gpui-kit/test-support` and the
   pattern in `crates/prism-components/tests/ui.rs`.
