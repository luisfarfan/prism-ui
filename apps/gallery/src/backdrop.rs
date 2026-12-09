//! `--backdrop`: an opaque, colorful window placed behind the Gallery so the
//! refraction of native Liquid Glass is visible regardless of the desktop
//! wallpaper (native glass samples what is behind the window).

use prism_ui::gpui::{
    App, AppContext as _, Bounds, Context, IntoElement, ParentElement, Render, Styled,
    TaskExt as _, Window, WindowBackgroundAppearance, WindowBounds, WindowKind, WindowOptions, div,
    px, size,
};
use prism_ui::prelude::*;

struct Backdrop;

impl Render for Backdrop {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let blob = |x: f32, y: f32, d: f32, c: u32| {
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .size(px(d))
                .rounded_full()
                .bg(Rgba::hex(c).hsla())
        };
        let stripe = |y: f32, c: u32| {
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px(y))
                .h(px(38.))
                .bg(Rgba::hex(c).hsla())
        };
        div()
            .size_full()
            .relative()
            .bg(Rgba::hex(0x0B1026).hsla())
            .child(stripe(120., 0x1E3A8A))
            .child(stripe(300., 0x7C2D12))
            .child(stripe(520., 0x14532D))
            .child(stripe(700., 0x581C87))
            .child(blob(-60., 380., 420., 0xF97316))
            .child(blob(160., -80., 360., 0x22D3EE))
            .child(blob(520., 420., 380., 0xA855F7))
            .child(blob(900., 40., 420., 0xFACC15))
            .child(blob(1040., 520., 360., 0x10B981))
            .child(
                div()
                    .absolute()
                    .left(px(40.))
                    .top(px(640.))
                    .text_size(px(64.))
                    .text_color(Rgba::WHITE.hsla())
                    .child("PRISM · Liquid Glass"),
            )
    }
}

pub fn open(cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(1320.), px(860.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_background: WindowBackgroundAppearance::Opaque,
        kind: WindowKind::Normal,
        focus: false,
        ..Default::default()
    };
    cx.open_window(options, |_, cx| cx.new(|_| Backdrop))
        .detach_and_log_err(cx);
}
