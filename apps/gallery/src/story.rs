//! Gallery page scaffolding, composed from PRISM components.

use prism_ui::gpui::ScrollHandle;
use prism_ui::gpui::{
    AnyElement, App, Div, InteractiveElement as _, IntoElement, ParentElement, SharedString,
    Styled, div, px,
};
use prism_ui::prelude::*;

thread_local! {
    static PAGE_SCROLL: ScrollHandle = ScrollHandle::new();
}

/// The scroll position of the page on screen. One handle for every page, so
/// the Gallery can start a page scrolled (`--scroll`); the Gallery sets it
/// back to the top when the page changes.
pub fn page_scroll() -> ScrollHandle {
    PAGE_SCROLL.with(Clone::clone)
}

/// A page of stories; scrolling starts at the top of every page.
pub fn page(title: &str, subtitle: &str, children: Vec<AnyElement>) -> AnyElement {
    Page::new(SharedString::from(title.to_string()), title.to_string())
        .track_scroll(&page_scroll())
        .description(subtitle.to_string())
        .max_width(1040.)
        .children(children)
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
    Section::new(title.to_string())
        .description(description.to_string())
        .child(
            // An outline, so what it shows can rise from the page itself.
            div()
                .id(SharedString::from(format!("story-{id}")))
                .p(px(20.))
                .rounded(px(cx.prism().tokens().geometry.card_radius))
                .border_1()
                .border_color(cx.prism().colors().border.hsla())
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
