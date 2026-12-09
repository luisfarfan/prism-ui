//! `ComposedGlass`: the element behind every native material on gpui-fast.
//! It places a [`CompositedBackdrop`] at its bounds and paints its child on
//! the GPUI surface of the backdrop's layer, above the glass (ADRs 0010,
//! 0014).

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
    /// The surface the child was prepainted on, so paint matches it.
    type PrepaintState = Option<gpui_kit::CompositionSurfaceId>;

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
    ) -> Option<gpui_kit::CompositionSurfaceId> {
        let clip = window.content_mask().bounds;
        let surface = match self.backdrop.set_frame(bounds, clip, window) {
            Ok(surface) => surface,
            Err(error) => {
                crate::diagnostics::report_native_error("composited material frame", &error);
                // No glass rather than content hidden under stale glass.
                self.backdrop.abandon_frame();
                child.prepaint(window, cx);
                return None;
            }
        };
        if window
            .with_composition_surface(surface, |window| child.prepaint(window, cx))
            .is_err()
        {
            self.backdrop.abandon_frame();
            child.prepaint(window, cx);
            return None;
        }
        Some(surface)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        child: &mut AnyElement,
        surface: &mut Option<gpui_kit::CompositionSurfaceId>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(surface) = *surface else {
            child.paint(window, cx);
            return;
        };
        if window
            .with_composition_surface(surface, |window| child.paint(window, cx))
            .is_err()
        {
            child.paint(window, cx);
        }
    }
}
