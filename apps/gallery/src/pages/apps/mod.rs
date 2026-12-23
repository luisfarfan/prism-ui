//! Complete applications composed only from PRISM components: how a product
//! screen should look, behave and respond to the keyboard.

mod atlas;
mod atlas_art;
mod dashboard;
mod launcher;
mod runs;
mod secrets;
mod settings;
mod workspace;

pub use atlas::{
    AtlasState, atlas, sample as atlas_sample, sidebar as atlas_sidebar, toolbar as atlas_toolbar,
};
pub use dashboard::dashboard;
pub use launcher::{LauncherState, launcher};
pub use runs::{RunsState, runs};
pub use secrets::secrets;
pub use settings::settings;
pub use workspace::workspace;

use prism_ui::gpui::{AnyElement, App, Div, IntoElement, ParentElement as _, Styled as _, div, px};
use prism_ui::prelude::*;

/// A master-detail layout: a list column, a detail that takes the rest and
/// the actions on what is selected.
fn master_detail(
    list_width: f32,
    list: impl IntoElement,
    detail: impl IntoElement,
    actions: ActionBar,
    cx: &App,
) -> AnyElement {
    let separator = cx.prism().colors().separator.hsla();
    column()
        .child(
            div()
                .flex()
                .flex_1()
                .min_h_0()
                .child(
                    div()
                        .w(px(list_width))
                        .h_full()
                        .flex_shrink_0()
                        .border_r_1()
                        .border_color(separator)
                        .child(list),
                )
                .child(div().flex_1().min_w_0().h_full().child(detail)),
        )
        .child(actions)
        .into_any_element()
}

fn column() -> Div {
    div().size_full().min_h_0().flex().flex_col()
}
