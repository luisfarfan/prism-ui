# Architecture Decision Records

| # | Decision | Status |
|---|----------|--------|
| [0001](0001-build-on-gpui-kit.md) | Build on official GPUI Kit (gpui-base + gpui-component), no forks | Accepted |
| [0002](0002-native-glass-via-nativeview.md) | Native Liquid Glass via `gpui::NativeView` hosting `NSGlassEffectView` | Accepted |
| [0003](0003-honest-overlay-emulation.md) | In-window overlays are emulated and labelled as such | Accepted |
| [0004](0004-presentation-over-base-behaviors.md) | PRISM components are presentation over gpui-base behaviors | Accepted |
| [0005](0005-oklch-tonal-palettes.md) | OKLCH tonal palettes, not HCT | Superseded for Material by 0013 |
| [0006](0006-visual-languages-as-token-sets.md) | Visual languages change tokens, geometry, materials and motion | Accepted |
| [0007](0007-full-icon-catalog-by-default.md) | `prism_ui::run` bundles the full Lucide catalog | Accepted |
| [0008](0008-adopt-kit-widgets-for-complex-controls.md) | Complex widgets (editor, table, tree, diff, select) come from GPUI Kit, themed by PRISM | Accepted |
| [0009](0009-testing-strategy.md) | Behavior tests headless, pixel goldens with the real renderer, native lifecycle on a real window | Accepted |
| [0010](0010-native-overlay-host.md) | Native overlays are child windows with their own glass | Accepted |
| [0011](0011-material-strategies-and-composited-glass.md) | Three material strategies; in-window glass via window composition (gpui-fast) | Accepted |
| [0012](0012-backend-features.md) | GPUI backend selected by mutually exclusive features | Accepted |
| [0013](0013-hct-for-material-expressive.md) | Material Expressive uses Material's HCT color | Accepted |
| [0014](0014-shared-composition-layers.md) | Composited glass shares GPUI surfaces by layer; release is event-driven | Accepted |
| [0015](0015-performance-policy.md) | Performance policy and per-window native glass budget | Accepted |
| [0016](0016-event-driven-preferences-bounded-state.md) | Event-driven preferences; bounded diagnostics and caches | Accepted |
| [0017](0017-lite-elements.md) | Stateless building blocks render as plain elements | Accepted |
| [0018](0018-neutral-selection.md) | Selection is neutral; the accent means action, focus and on | Accepted |
| [0019](0019-visual-quality-crate.md) | Visual checks are a crate that apps run as a test | Accepted |
| [0020](0020-full-bleed-shell.md) | Content runs beneath floating chrome; the shell publishes a safe area | Accepted |
| [0021](0021-control-shape-and-glass-response.md) | Liquid Glass controls are shaped by size and answer a press as glass | Proposed |
