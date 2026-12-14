# Creating a PRISM component

1. **Check it doesn't exist.** Search `prism-components` and GPUI Kit
   (`gpui_kit::base`, `gpui_kit::component`). Prefer theming a Kit widget
   (ADR 0008) or composing existing PRISM components.
2. **Pick the behavior.** Interactive? Start from a `gpui_kit::base` behavior
   (Button, Switch, Checkbox, Radio, Progress…) so keyboard, focus and roles
   come for free. Otherwise a `div()`.
3. **Write a `RenderOnce` builder** in the module that fits (`controls`,
   `display`, `navigation`, `overlays`, `engineering`, `shell`):
   - `new(id, …)` takes an `ElementId`; builder methods are chainable;
     callbacks are `impl Fn(…, &mut Window, &mut App) + 'static` stored as `Rc`.
   - Read every color/size/radius/duration from `cx.prism()`; branch on
     `cx.prism().language()` where composition differs.
   - Animate with `animated_value(window, cx, (id, "part"), target, MotionRole::…)`.
   - Apply `focus_ring` to focusable parts; set `accessibility_label`,
     `aria_selected`/`aria_toggled` where relevant.
4. **Export** it from `lib.rs` (and the `prism_ui` prelude if it is common).
5. **Gallery story**: add it to the right page in `apps/gallery/src/pages`
   with variants, states and a code sample.
6. **Tests**: a behavior/accessibility test in `tests/ui.rs`; add it to the
   visual sheet in `crates/prism-visual/tests/components.rs` and refresh goldens
   (`PRISM_UPDATE_GOLDENS=1`) after reviewing the images.
7. **Docs**: rustdoc on the type with a short example.
