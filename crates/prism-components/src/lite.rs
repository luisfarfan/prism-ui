//! A lighter element for PRISM's stateless building blocks.
//!
//! GPUI wraps every `RenderOnce` component in a view element. On gpui-fast
//! that element also pushes an id made of the component's full type name,
//! hashed in each phase, and goes through the retained-view bookkeeping
//! meant for entity views. For leaf components rendered by the hundred
//! (`Text`, `Surface`, `Card`, `Stat`), that was most of PRISM's own cost
//! in the 400-card scroll benchmark (docs/benchmarks-0.3.md).
//!
//! [`Lite`] renders the component when it is laid out and then just
//! delegates to the element it rendered. The component's ids are then
//! scoped by its parent, like any `div`'s: a component keeping element state
//! must give its stateful children ids that include its own id (PRISM's do).

use gpui_kit::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId,
    IntoElement as _, LayoutId, Pixels, RenderOnce, Window,
};

/// A `RenderOnce` component as a plain element (see the module docs).
pub struct Lite<C> {
    component: Option<C>,
}

impl<C: RenderOnce> Lite<C> {
    pub fn new(component: C) -> Self {
        Self {
            component: Some(component),
        }
    }
}

impl<C: RenderOnce> Element for Lite<C> {
    type RequestLayoutState = Option<AnyElement>;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let component = self
            .component
            .take()
            .expect("a PRISM component is laid out once");
        let mut element = component.render(window, cx).into_any_element();
        let layout_id = element.request_layout(window, cx);
        (layout_id, Some(element))
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        element: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(element) = element {
            element.prepaint(window, cx);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        element: &mut Self::RequestLayoutState,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(element) = element {
            element.paint(window, cx);
        }
    }
}

/// Implements `IntoElement` through [`Lite`] for a `RenderOnce` component.
macro_rules! lite_element {
    ($($ty:ty),* $(,)?) => {$(
        impl gpui_kit::IntoElement for $ty {
            type Element = $crate::lite::Lite<$ty>;

            fn into_element(self) -> Self::Element {
                $crate::lite::Lite::new(self)
            }
        }
    )*};
}
pub(crate) use lite_element;
