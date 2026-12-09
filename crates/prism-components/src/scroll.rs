//! `ScrollScope`: lets native surfaces inside a scroll container keep it
//! scrolling, without the app wiring `ScrollHandle`s into each surface.
//!
//! GPUI gives a hosted native view a hitbox that blocks every mouse event to
//! what is behind it, scroll included, and has no option to let scroll
//! through (gpui-pre 0.3.16 / gpui-fast 0.1.22). A surface can only forward
//! scroll to a handle it knows. `ScrollScope` publishes the handle of the
//! scroll container it wraps while that subtree lays out; every PRISM
//! [`Surface`](crate::Surface) inside picks the nearest one up automatically.

use std::cell::RefCell;

use gpui_kit::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, ScrollHandle, Window,
};

thread_local! {
    static STACK: RefCell<Vec<ScrollHandle>> = const { RefCell::new(Vec::new()) };
}

/// The handle of the innermost [`ScrollScope`] being laid out, if any.
pub(crate) fn current() -> Option<ScrollHandle> {
    STACK.with(|s| s.borrow().last().cloned())
}

/// Wraps a scroll container (the element you call `track_scroll(handle)`
/// on) so native surfaces inside it forward scroll to `handle`.
///
/// ```ignore
/// scroll_scope(&self.scroll, div().id("page").overflow_y_scroll().track_scroll(&self.scroll).child(cards))
/// ```
pub fn scroll_scope(handle: &ScrollHandle, child: impl IntoElement) -> ScrollScope {
    ScrollScope {
        handle: handle.clone(),
        child: Some(child.into_any_element()),
    }
}

pub struct ScrollScope {
    handle: ScrollHandle,
    child: Option<AnyElement>,
}

impl Element for ScrollScope {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, AnyElement) {
        let mut child = self.child.take().expect("ScrollScope laid out twice");
        STACK.with(|s| s.borrow_mut().push(self.handle.clone()));
        let layout = child.request_layout(window, cx);
        STACK.with(|s| s.borrow_mut().pop());
        (layout, child)
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        child: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        child: &mut AnyElement,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        child.paint(window, cx);
    }
}
