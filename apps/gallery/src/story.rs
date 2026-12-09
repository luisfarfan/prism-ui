//! Gallery page scaffolding, composed from PRISM components.

use prism_ui::gpui::{
    AnyElement, App, Div, IntoElement, ParentElement, SharedString, Styled, div, px,
};
use prism_ui::prelude::*;

/// A padded page column with a large title.
pub fn page(title: &str, subtitle: &str, children: Vec<AnyElement>) -> AnyElement {
    div()
        .w_full()
        .flex()
        .justify_center()
        .child(
            div()
                .w_full()
                .max_w(px(1080.))
                .px(px(32.))
                .pt(px(12.))
                .pb(px(48.))
                .flex()
                .flex_col()
                .gap(px(24.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .child(Text::large_title(title.to_string()))
                        .child(
                            div()
                                .max_w(px(720.))
                                .child(Text::secondary(subtitle.to_string())),
                        ),
                )
                .children(children),
        )
        .into_any_element()
}

/// A section heading inside a page.
pub fn heading(title: &str, description: Option<&str>) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .pt(px(8.))
        .child(Text::new(title.to_string()).role(TextRole::Title3))
        .children(description.map(|d| Text::secondary(d.to_string())))
        .into_any_element()
}

/// A component story: title, description, live preview and Rust code.
pub fn story(
    id: &str,
    title: &str,
    description: &str,
    preview: impl IntoElement,
    code: &str,
    cx: &App,
) -> AnyElement {
    let c = *cx.prism().colors();
    let g = cx.prism().tokens().geometry;
    Card::new(SharedString::from(format!("story-{id}")))
        .title(title.to_string())
        .subtitle(description.to_string())
        .child(
            div()
                .w_full()
                .p(px(20.))
                .rounded(px(g.radius_md))
                .bg(c.surface_sunken.hsla())
                .child(preview),
        )
        .child(code_block(code, cx))
        .into_any_element()
}

/// A read-only Rust snippet.
pub fn code_block(code: &str, cx: &App) -> AnyElement {
    let c = *cx.prism().colors();
    let g = cx.prism().tokens().geometry;
    div()
        .w_full()
        .p(px(12.))
        .rounded(px(g.radius_sm))
        .bg(c.code_background.hsla())
        .border_1()
        .border_color(c.border.hsla())
        .children(code.trim().lines().map(|l| Text::mono(l.to_string())))
        .into_any_element()
}

/// A wrapping row of previews.
pub fn row() -> Div {
    div().flex().flex_wrap().items_center().gap(px(10.))
}

/// A vertical stack.
pub fn stack(gap: f32) -> Div {
    div().flex().flex_col().gap(px(gap))
}

/// A responsive grid of fixed-min-width columns.
pub fn grid(min: f32) -> Div {
    let _ = min;
    div().flex().flex_wrap().gap(px(16.))
}

/// A labeled key/value line used in diagnostics.
pub fn kv(key: impl Into<SharedString>, value: impl IntoElement) -> AnyElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.))
        .py(px(6.))
        .child(Text::secondary(key.into()))
        .child(value)
        .into_any_element()
}
