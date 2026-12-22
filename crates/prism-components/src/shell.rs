//! Window chrome and application shell.

use gpui_kit::base::InteractiveElementExt as _;
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement, RenderOnce, Size, Stateful, Styled, TitlebarOptions, Window, WindowBounds,
    WindowControlArea, WindowOptions, div, point, prelude::FluentBuilder as _, px, relative, size,
};
use prism_tokens::VisualLanguage;

use crate::theme::{ActivePrism, Prism, ToHsla};

/// Window options for a PRISM window: transparent title bar with the window
/// controls placed for PRISM's sidebar, the material engine's window
/// background, and app-owned title bar dragging (see [`drag_region`]).
pub fn window_options(title: &str, window_size: Size<f32>, cx: &App) -> WindowOptions {
    let bounds = Bounds::centered(
        None,
        size(px(window_size.width), px(window_size.height)),
        cx,
    );
    WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some(title.to_string().into()),
            appears_transparent: true,
            traffic_light_position: Some(point(px(19.0), px(17.0))),
        }),
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_background: cx.prism().window_background(),
        window_min_size: Some(size(px(640.0), px(420.0))),
        app_owns_titlebar_drag: true,
        ..Default::default()
    }
}

/// Makes the empty area of `el` move the window and zoom on double click,
/// like a native title bar. Controls inside keep their clicks.
pub fn drag_region<E>(
    id: impl Into<ElementId>,
    el: E,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<gpui_kit::Div>
where
    E: IntoElement,
{
    let id = id.into();
    let should_move = window.use_keyed_state((id.clone(), "prism-drag"), cx, |_, _| false);
    let (a, b, c) = (
        should_move.clone(),
        should_move.clone(),
        should_move.clone(),
    );
    div()
        .id(id)
        .w_full()
        .flex_shrink_0()
        .window_control_area(WindowControlArea::Drag)
        .on_double_click(|_, window, _| {
            if cfg!(target_os = "macos") {
                window.titlebar_double_click()
            } else {
                window.zoom_window()
            }
        })
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            let prevented = window.default_prevented();
            a.update(cx, |m, _| *m = !prevented);
        })
        .on_mouse_up(MouseButton::Left, move |_, _, cx| {
            b.update(cx, |m, _| *m = false)
        })
        .on_mouse_move(move |e, window, cx| {
            if e.pressed_button != Some(MouseButton::Left) {
                c.update(cx, |m, _| *m = false);
                return;
            }
            if *c.read(cx) {
                c.update(cx, |m, _| *m = false);
                window.start_window_move();
            }
        })
        .child(el)
}

/// The standard application frame: optional sidebar, a toolbar above the
/// content, optional inspector. Paints the window background so native
/// materials hosted inside (sidebar glass) composite correctly over a
/// transparent window.
#[derive(IntoElement)]
pub struct AppShell {
    sidebar: Option<AnyElement>,
    toolbar: Option<AnyElement>,
    content: Option<AnyElement>,
    inspector: Option<AnyElement>,
    status_bar: Option<AnyElement>,
}

impl AppShell {
    pub fn new() -> Self {
        Self {
            sidebar: None,
            toolbar: None,
            content: None,
            inspector: None,
            status_bar: None,
        }
    }
    pub fn sidebar(mut self, el: impl IntoElement) -> Self {
        self.sidebar = Some(el.into_any_element());
        self
    }
    pub fn toolbar(mut self, el: impl IntoElement) -> Self {
        self.toolbar = Some(el.into_any_element());
        self
    }
    pub fn content(mut self, el: impl IntoElement) -> Self {
        self.content = Some(el.into_any_element());
        self
    }
    pub fn inspector(mut self, el: impl IntoElement) -> Self {
        self.inspector = Some(el.into_any_element());
        self
    }
    pub fn status_bar(mut self, el: impl IntoElement) -> Self {
        self.status_bar = Some(el.into_any_element());
        self
    }
}

impl Default for AppShell {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for AppShell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        sync_window(window, cx);
        let prism = cx.global::<Prism>();
        let c = *prism.colors();
        let ty = prism.tokens().typography.body;
        let content_bg = match prism.language() {
            VisualLanguage::MaterialExpressive => c.surface,
            _ => c.background,
        };
        div()
            .size_full()
            .flex()
            .bg(c.background.hsla())
            .text_color(c.text.hsla())
            .font_family(prism.ui_font())
            .text_size(px(ty.size))
            .line_height(px(ty.line_height))
            .children(self.sidebar)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .flex_col()
                    .bg(content_bg.hsla())
                    // An ambient tint lights the top of the content plane and
                    // fades into it. Still an opaque plane: glass stays on chrome.
                    .when_some(c.ambient_glow, |d, glow| {
                        d.relative().child(
                            div()
                                .absolute()
                                .top_0()
                                .left_0()
                                .right_0()
                                .h(relative(0.62))
                                .bg(gpui_kit::linear_gradient(
                                    180.0,
                                    gpui_kit::linear_color_stop(glow.hsla(), 0.0),
                                    gpui_kit::linear_color_stop(content_bg.hsla(), 1.0),
                                )),
                        )
                    })
                    .children(self.toolbar)
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .flex()
                            .children(self.content)
                            .children(self.inspector),
                    )
                    .when_some(self.status_bar, |d, s| d.child(s)),
            )
    }
}

/// A slim status bar for the bottom of a window.
#[derive(IntoElement)]
pub struct StatusBar {
    children: Vec<AnyElement>,
}

impl StatusBar {
    pub fn new() -> Self {
        Self { children: vec![] }
    }
}

impl Default for StatusBar {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for StatusBar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for StatusBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = *cx.prism().colors();
        let ty = cx.prism().tokens().typography.caption;
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(14.0))
            .h(px(24.0))
            .px(px(12.0))
            .border_t_1()
            .border_color(c.separator.hsla())
            .text_size(px(ty.size))
            .text_color(c.text_secondary.hsla())
            .children(self.children)
    }
}

/// Keeps a window in step with PRISM: applies the material engine's window
/// background when the language or accessibility settings change. Called by
/// [`AppShell`]; call it from your root view if you don't use `AppShell`.
pub fn sync_window(window: &mut Window, cx: &mut App) {
    let wanted = cx.prism().window_background();
    let applied = window.use_keyed_state("prism-window-background", cx, move |window, _| {
        window.set_background_appearance(wanted);
        wanted
    });
    if *applied.read(cx) != wanted {
        window.set_background_appearance(wanted);
        applied.update(cx, |a, _| *a = wanted);
    }
}
