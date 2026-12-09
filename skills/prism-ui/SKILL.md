---
name: prism-ui
description: Build or modify a Rust GPUI desktop app's UI with the PRISM UI design system (prism-ui crate) - app shell, sidebar, toolbar, controls, forms, data views, materials/Liquid Glass, theming and visual languages. Use when a project depends on prism-ui or the user asks for PRISM components.
---

# Building UI with PRISM

1. **Check dependencies**: `prism-ui` plus a direct `gpui-kit` dependency at
   the exact version PRISM pins (macros resolve it by name).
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
   AppKit. Overlays are emulated by design; never describe them as Liquid Glass.
8. **Missing component?** Do not build a look-alike in the app. Add it to
   PRISM (see the `prism-component` skill) or ask the user.
9. **Verify**: run the app; for tests use `gpui-kit/test-support` and the
   pattern in `crates/prism-components/tests/ui.rs`.
