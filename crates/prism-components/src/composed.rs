//! `ComposedGlass`: the element behind `Placement::Floating` on gpui-fast.
//! It places a [`CompositedBackdrop`] at its bounds and paints its child on
//! the backdrop's own GPUI surface above the glass (ADR 0010).

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId,
    Pixels, Window,
};
use prism_platform::CompositedBackdrop;

pub(crate) struct ComposedGlass {
    pub backdrop: Rc<CompositedBackdrop>,
    pub child: Option<AnyElement>,
}

impl Element for ComposedGlass {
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
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, AnyElement) {
        let mut child = self.child.take().expect("ComposedGlass laid out twice");
        (child.request_layout(window, cx), child)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        child: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        CompositedBackdrop::collect_released(window);
        let clip = window.content_mask().bounds;
        self.backdrop.set_frame(bounds, clip, window);
        let surface = self.backdrop.content_surface();
        if window
            .with_composition_surface(surface, |window| child.prepaint(window, cx))
            .is_err()
        {
            child.prepaint(window, cx);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        child: &mut AnyElement,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let surface = self.backdrop.content_surface();
        if window
            .with_composition_surface(surface, |window| child.paint(window, cx))
            .is_err()
        {
            child.paint(window, cx);
        }
    }
}
