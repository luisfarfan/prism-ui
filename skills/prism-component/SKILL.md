---
name: prism-component
description: Add or change a component inside the PRISM UI repository (prism-components crate) including Gallery story, accessibility, tests and visual goldens. Use when working in the PRISM repo on components, tokens, materials or the Gallery.
---

# Adding a PRISM component

Follow `AGENTS.md`. Steps:

1. **Search first**: `prism-components/src/*`, `gpui_kit::base`,
   `gpui_kit::component`. Prefer composing or theming what exists.
2. **Behavior**: wrap a `gpui_kit::base` behavior for anything interactive.
3. **Builder**: `#[derive(IntoElement)] pub struct X { id: ElementId, … }` +
   `impl RenderOnce`. Callbacks `Rc<dyn Fn(.., &mut Window, &mut App)>`.
   A stateless leaf rendered by the hundred (text, badges, cards) drops the
   derive and uses `crate::lite::lite_element!(X)` instead (ADR 0017): no
   view wrapper per instance. Only do that if it keeps no element state and
   gives no stateful child a fixed id (ids are then scoped by the parent).
4. **Styling**: tokens via `cx.prism()`; per-language composition via
   `match cx.prism().language()`. Animate with `animated_value`.
5. **Accessibility**: role, `accessibility_label`, `aria_selected` /
   `aria_toggled` / position-in-set where relevant; `focus_ring(..)`.
6. **Export** from `lib.rs`; add to `prism_ui::prelude` if common.
7. **Gallery**: story with variants, states, code sample in
   `apps/gallery/src/pages/`.
8. **Tests**: `crates/prism-components/tests/ui.rs` (click/keys, role, label,
   disabled) and add to the sheet in `crates/prism-visual/tests/components.rs`
   (and `tests/focus.rs` if it takes focus); inspect
   `target/prism-visual/` diffs, then `PRISM_UPDATE_GOLDENS=1`.
9. **Gates**: fmt, clippy `-D warnings`, `cargo test --workspace` for
   **both backends**, each named for every crate (`--no-default-features
   --features` with every crate's `gpui-pre`, then `gpui-fast`; the exact
   lines are in AGENTS.md; never workspace defaults, which enable both); on macOS also
   `--test native_lifecycle` and `--test native_stress` if you touched
   surfaces/materials. Native
   failures go through `diagnostics::report_native_error`, never `.ok()`.
   Keep render paths allocation-light: no per-paint diagnostics writes (record through
   `diagnostics::record_surface`, which writes only on change), no unbounded
   caches, no timers or polling; release native resources on drop without
   waiting for another element to render (ADR 0014, 0016).
   Performance-sensitive changes: compare with `scripts/lab.py`.
10. **Evidence**: `scripts/capture-gallery.sh <out-dir> page:language:mode`
    captures the real Gallery by window (no page named: the review set, light
    and dark). Look at the pictures; the suites cannot show glass.
