//! Technical spike: authentic Liquid Glass inside a GPUI window, public APIs
//! only, unmodified GPUI.
//!
//! Run: `cargo run -p prism-platform --example glass_spike`
//!
//! What it validates (see docs/spike-liquid-glass.md for results):
//! - NSGlassEffectView hosted through gpui::NativeView beneath GPUI content
//! - z-order: GPUI children paint over the glass; earlier pixels are erased
//! - clipping: a glass card inside a scroll container is clipped by it
//! - events: buttons on glass receive clicks; scroll works over glass
//! - resize / HiDPI: glass follows layout every frame
//! - lifecycle: toggling a surface off detaches its NSView (drop)
//! - Regular vs Clear style, tint, corner radius; NSVisualEffectView fallback

use gpui_kit::*;
use prism_platform::{BackdropKind, Capabilities, GlassStyle, NativeBackdrop, VibrancyMaterial};

struct Spike {
    caps: Capabilities,
    show_card: bool,
    clear: bool,
    tinted: bool,
    radius: f32,
    clicks: u32,
}

fn backdrop_layer(
    key: &'static str,
    kind: BackdropKind,
    radius: f32,
    window: &mut Window,
    cx: &mut App,
) -> Option<NativeView> {
    let state = window.use_keyed_state(
        ElementId::Name(
            format!("spike-{key}-{}", matches!(kind, BackdropKind::Glass { .. })).into(),
        ),
        cx,
        |window, cx| NativeBackdrop::new(kind, window, cx).ok(),
    );
    let backdrop = state.read(cx).clone()?;
    backdrop.configure(kind, radius);
    Some(backdrop.view())
}

fn button(id: &'static str, label: String) -> Stateful<Div> {
    div()
        .id(id)
        .px_3()
        .py_1p5()
        .rounded(px(999.))
        .bg(rgba(0xffffff30))
        .border_1()
        .border_color(rgba(0xffffff50))
        .text_sm()
        .text_color(white())
        .cursor_pointer()
        .hover(|s| s.bg(rgba(0xffffff50)))
        .active(|s| s.bg(rgba(0xffffff70)))
        .child(label)
}

impl Render for Spike {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let glass = BackdropKind::Glass {
            style: if self.clear {
                GlassStyle::Clear
            } else {
                GlassStyle::Regular
            },
            tint: self.tinted.then_some([0.25, 0.45, 1.0, 0.35]),
        };
        let sidebar_glass = backdrop_layer("sidebar", glass, 18.0, window, cx);
        let card_glass = if self.show_card {
            backdrop_layer("card", glass, self.radius, window, cx)
        } else {
            None
        };
        let vibrancy = backdrop_layer(
            "vibrancy",
            BackdropKind::Vibrancy {
                material: VibrancyMaterial::HudWindow,
                emphasized: false,
            },
            14.0,
            window,
            cx,
        );

        let report = self.caps.report();
        let surface = |view: Option<NativeView>| div().absolute().inset_0().children(view);

        div()
            .size_full()
            .flex()
            .bg(rgb(0x1b1f2a))
            .text_color(white())
            .font_family(".SystemUIFont")
            .p_2()
            .gap_2()
            // Sidebar: real glass at the window edge.
            .child(
                div()
                    .relative()
                    .w(px(240.))
                    .h_full()
                    .rounded(px(18.))
                    .child(surface(sidebar_glass))
                    .child(
                        div()
                            .relative()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .p_4()
                            .pt(px(40.))
                            .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).child("Glass sidebar"))
                            .child(button("toggle-card", format!("Card: {}", if self.show_card { "on" } else { "off" }))
                                .on_click(cx.listener(|this, _, _, cx| { this.show_card = !this.show_card; cx.notify(); })))
                            .child(button("toggle-style", format!("Style: {}", if self.clear { "Clear" } else { "Regular" }))
                                .on_click(cx.listener(|this, _, _, cx| { this.clear = !this.clear; cx.notify(); })))
                            .child(button("toggle-tint", format!("Tint: {}", if self.tinted { "blue" } else { "none" }))
                                .on_click(cx.listener(|this, _, _, cx| { this.tinted = !this.tinted; cx.notify(); })))
                            .child(button("radius", format!("Radius: {}", self.radius))
                                .on_click(cx.listener(|this, _, _, cx| { this.radius = if this.radius >= 40.0 { 0.0 } else { this.radius + 10.0 }; cx.notify(); })))
                            .child(button("click", format!("Clicks on glass: {}", self.clicks))
                                .on_click(cx.listener(|this, _, _, cx| { this.clicks += 1; cx.notify(); }))),
                    ),
            )
            .child(
                div()
                    .id("scroll")
                    .flex_1()
                    .h_full()
                    .overflow_y_scroll()
                    .rounded(px(12.))
                    .bg(rgb(0x252b3a))
                    .p_4()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(div().text_xl().child("Content (GPUI-painted, opaque)"))
                    .children(self.show_card.then(|| {
                        div()
                            .relative()
                            .h(px(160.))
                            .rounded(px(self.radius))
                            .child(surface(card_glass))
                            .child(
                                div().relative().p_4().child("Glass card inside a scroll view: clipped by the viewport, refracts the desktop behind the window."),
                            )
                    }))
                    .child(
                        div()
                            .relative()
                            .h(px(120.))
                            .rounded(px(14.))
                            .child(surface(vibrancy))
                            .child(div().relative().p_4().child("NSVisualEffectView (HUD) fallback")),
                    )
                    .children(report.into_iter().map(|(k, v)| {
                        div()
                            .flex()
                            .justify_between()
                            .px_3()
                            .py_2()
                            .rounded(px(8.))
                            .bg(rgb(0x2e3547))
                            .child(k)
                            .child(v)
                    }))
                    .children((0..20).map(|i| div().h(px(28.)).px_3().bg(rgb(0x2a3040)).rounded(px(6.)).child(format!("Row {i}")))),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        gpui_kit::init(cx);
        let caps = Capabilities::detect();
        println!("PRISM spike capabilities:");
        for (k, v) in caps.report() {
            println!("  {k:<40} {v}");
        }
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: Some("PRISM Liquid Glass spike".into()),
                appears_transparent: true,
                traffic_light_position: Some(point(px(22.), px(22.))),
            }),
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(980.), px(680.)),
                cx,
            ))),
            window_background: WindowBackgroundAppearance::Transparent,
            ..Default::default()
        };
        cx.open_window(options, |_, cx| {
            cx.new(|_| Spike {
                caps,
                show_card: true,
                clear: false,
                tinted: false,
                radius: 20.0,
                clicks: 0,
            })
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
