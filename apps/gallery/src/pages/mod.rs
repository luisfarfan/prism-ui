//! Page routing.

mod apps;
mod components;
mod foundations;
mod native;
mod patterns;
mod playground;

pub use apps::{AtlasState, LauncherState, RunsState, atlas_sidebar, atlas_toolbar};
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
        Page::Patterns => patterns::patterns(g, window, cx),
        Page::Atlas => apps::atlas(g, window, cx),
        Page::Launcher => apps::launcher(g, window, cx),
        Page::Runs => apps::runs(g, window, cx),
        Page::Dashboard => apps::dashboard(g, window, cx),
        Page::Settings => apps::settings(g, window, cx),
        Page::Workspace => apps::workspace(g, window, cx),
        Page::Secrets => apps::secrets(g, window, cx),
    }
}
