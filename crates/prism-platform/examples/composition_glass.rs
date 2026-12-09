//! Spike: real Liquid Glass over *in-window* GPUI content, official GPUI only.
//!
//! gpui-fast 0.1.22 exposes a public window-composition API: the root scene
//! is drawn on a base GPUI surface, native surfaces can be stacked above it,
//! and deferred draws land on an overlay GPUI surface above those. An
//! `NSGlassEffectView` in a native surface then samples the base surface's
//! pixels, i.e. it refracts the app's own content.
//!
//! Run (macOS 26+):
//! `cargo run -p prism-platform --example composition_glass --no-default-features --features gpui-fast`
//!
//! Pass `--auto-scroll` to scroll the content continuously (for capture).

#[cfg(all(target_os = "macos", feature = "gpui-fast"))]
mod spike {
    use gpui_kit::*;
    use objc2::MainThreadMarker;
    use objc2::rc::Retained;
    use objc2_app_kit::{NSAutoresizingMaskOptions, NSGlassEffectView, NSView};

    pub struct Spike {
        glass: Option<(WindowCompositionSurface, Retained<NSGlassEffectView>)>,
        error: Option<String>,
        scroll: ScrollHandle,
        auto_scroll: bool,
        clicks: u32,
    }

    impl Spike {
        pub fn new(window: &mut Window, auto_scroll: bool) -> Self {
            let mut error = None;
            let glass = match Self::create_glass(window) {
                Ok(glass) => Some(glass),
                Err(e) => {
                    error = Some(format!("{e:#}"));
                    None
                }
            };
            Self {
                glass,
                error,
                scroll: ScrollHandle::new(),
                auto_scroll,
                clicks: 0,
            }
        }

        fn create_glass(
            window: &mut Window,
        ) -> anyhow::Result<(WindowCompositionSurface, Retained<NSGlassEffectView>)> {
            let mtm = MainThreadMarker::new().ok_or_else(|| anyhow::anyhow!("main thread"))?;
            let composition = window.enable_window_composition()?;
            let surface = composition.create_native_surface()?;
            let handle = surface.platform_surface()?.platform_handle()?;
            let ptr = *handle
                .downcast::<usize>()
                .map_err(|_| anyhow::anyhow!("platform handle is not an NSView pointer"))?;
            // SAFETY: on macOS `platform_handle` is documented to return the
            // surface's live, GPUI-owned `NSView` as a `usize`. We only add a
            // subview to it on the main thread.
            let host: &NSView = unsafe { &*(ptr as *const NSView) };
            let glass = NSGlassEffectView::new(mtm);
            glass.setContentView(Some(&NSView::new(mtm)));
            glass.setCornerRadius(22.0);
            glass.setFrame(host.bounds());
            glass.setAutoresizingMask(
                NSAutoresizingMaskOptions::ViewWidthSizable
                    | NSAutoresizingMaskOptions::ViewHeightSizable,
            );
            host.addSubview(&glass);
            Ok((surface, glass))
        }
    }

    fn stripe(i: usize) -> Div {
        let hues = [0.0, 0.08, 0.15, 0.33, 0.5, 0.6, 0.72, 0.85];
        div()
            .h(px(64.))
            .w_full()
            .flex()
            .items_center()
            .px_6()
            .bg(hsla(hues[i % hues.len()], 0.75, 0.55, 1.0))
            .text_color(white())
            .text_xl()
            .font_weight(FontWeight::BOLD)
            .child(format!("Row {i} — GPUI content under native glass"))
    }

    impl Render for Spike {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            if self.auto_scroll {
                let max = self.scroll.max_offset().y;
                let mut y = self.scroll.offset().y - px(2.);
                if y < -max {
                    y = px(0.);
                }
                self.scroll.set_offset(point(px(0.), y));
                window.request_animation_frame();
            }
            let surface = self.glass.as_ref().map(|(s, _)| s.clone());
            let status = match (&self.glass, &self.error) {
                (Some(_), _) => "Native glass surface: composited above base GPUI surface".into(),
                (None, Some(e)) => format!("Composition unavailable: {e}"),
                (None, None) => "No glass".into(),
            };
            div()
                .size_full()
                .relative()
                .bg(rgb(0x101018))
                .font_family(".SystemUIFont")
                .child(
                    div()
                        .id("content")
                        .size_full()
                        .overflow_y_scroll()
                        .track_scroll(&self.scroll)
                        .children((0..60).map(stripe)),
                )
                .child(
                    // Placement of the native glass surface, in device pixels,
                    // set from prepaint as GPUI requires.
                    canvas(
                        move |bounds, window, _| {
                            if let Some(surface) = &surface {
                                let scale = window.scale_factor();
                                let device = Bounds {
                                    origin: point(
                                        DevicePixels((bounds.origin.x.as_f32() * scale) as i32),
                                        DevicePixels((bounds.origin.y.as_f32() * scale) as i32),
                                    ),
                                    size: size(
                                        DevicePixels((bounds.size.width.as_f32() * scale) as i32),
                                        DevicePixels((bounds.size.height.as_f32() * scale) as i32),
                                    ),
                                };
                                if let Ok(platform) = surface.platform_surface() {
                                    let _ = platform.set_bounds(device);
                                }
                            }
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .top(px(40.))
                    .left(px(40.))
                    .w(px(420.))
                    .h(px(220.)),
                )
                .child(
                    // Panel content on the overlay GPUI surface, above glass.
                    deferred(
                        div()
                            .absolute()
                            .top(px(40.))
                            .left(px(40.))
                            .w(px(420.))
                            .h(px(220.))
                            .p_5()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .text_color(white())
                            .child(
                                div()
                                    .text_2xl()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Liquid Glass over app content"),
                            )
                            .child(div().text_sm().child(status))
                            .child(
                                div()
                                    .id("btn")
                                    .px_3()
                                    .py_1p5()
                                    .rounded(px(999.))
                                    .bg(rgba(0xffffff30))
                                    .cursor_pointer()
                                    .hover(|s| s.bg(rgba(0xffffff55)))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.clicks += 1;
                                        cx.notify();
                                    }))
                                    .child(format!("Clicked {} times", self.clicks)),
                            ),
                    ),
                )
        }
    }

    pub fn main() {
        let auto_scroll = std::env::args().any(|a| a == "--auto-scroll");
        gpui_kit::application().run(move |cx| {
            let bounds = Bounds::centered(None, size(px(900.), px(640.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("PRISM composition glass spike".into()),
                        appears_transparent: true,
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                move |window, cx| cx.new(|_| Spike::new(window, auto_scroll)),
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
    }
}

fn main() {
    #[cfg(all(target_os = "macos", feature = "gpui-fast"))]
    spike::main();
    #[cfg(not(all(target_os = "macos", feature = "gpui-fast")))]
    eprintln!("composition_glass needs macOS and the `gpui-fast` feature");
}
