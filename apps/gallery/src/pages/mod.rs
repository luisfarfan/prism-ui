//! Page routing.

mod components;
mod examples;
mod foundations;
mod native;
mod playground;

pub use native::{open_demo_overlay, surface_records};
pub use playground::acme;

use prism_ui::gpui::{AnyElement, Context, Window};

use crate::app::{Gallery, Page};

pub fn render(g: &mut Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    match g.page {
        Page::Overview => foundations::overview(g, window, cx),
        Page::Colors => foundations::colors(g, window, cx),
        Page::Typography => foundations::typography(g, window, cx),
        Page::Shape => foundations::shape(g, window, cx),
        Page::Motion => foundations::motion(g, window, cx),
        Page::Materials => foundations::materials(g, window, cx),
        Page::NativeOverlays => native::native_overlays(g, window, cx),
        Page::Refraction => native::refraction(g, window, cx),
        Page::Playground => playground::playground(g, window, cx),
        Page::Diagnostics => foundations::diagnostics(g, window, cx),
        Page::Buttons => components::buttons(g, window, cx),
        Page::Selection => components::selection(g, window, cx),
        Page::Inputs => components::inputs(g, window, cx),
        Page::Display => components::display(g, window, cx),
        Page::Navigation => components::navigation(g, window, cx),
        Page::Overlays => components::overlays(g, window, cx),
        Page::Data => components::data(g, window, cx),
        Page::Developer => components::developer(g, window, cx),
        Page::Dashboard => examples::dashboard(g, window, cx),
        Page::Settings => examples::settings(g, window, cx),
        Page::Workspace => examples::workspace(g, window, cx),
        Page::Secrets => examples::secrets(g, window, cx),
    }
}
