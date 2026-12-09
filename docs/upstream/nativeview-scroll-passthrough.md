# Upstream proposal: let a `NativeView` pass scroll through

**Target:** Zed GPUI (`crates/gpui/src/window/native_view.rs`), then GPUI
Kit's gpui-pre release. Prepared by PRISM UI; not yet filed.

## Problem
`NativeView::prepaint` (gpui-pre 0.3.16, `window/native_view.rs`) inserts its
hitbox with `HitboxBehavior::BlockMouse` whenever the view is shown. That
blocks *all* mouse input to elements behind it, scroll wheel included, so a
decorative native view (a glass or vibrancy backdrop) inside a scrolling
container stops the container from scrolling while the pointer is over it.
An element drawn above the view cannot fix this: the native view's hitbox
is what the scroll hit test reaches.

## Proposal
Add a builder option on the native view element, defaulting to today's
behaviour:

```rust
pub fn hitbox_behavior(mut self, behavior: HitboxBehavior) -> Self
```

so a host can choose `HitboxBehavior::BlockMouseExceptScroll` (which GPUI
already defines and uses for overlays). Three lines in `prepaint`:

```rust
let behavior = if shows_view { self.hitbox_behavior } else { HitboxBehavior::Normal };
```

## Workaround shipped in PRISM 0.2
`prism_components::scroll_scope(&handle, child)` records the nearest
scroll container's `ScrollHandle`; every native surface inside the scope
forwards wheel deltas to it from a shield element. On gpui-fast PRISM's
native materials are composited surfaces with no `NativeView` hitbox at
all, so the problem does not arise there.
