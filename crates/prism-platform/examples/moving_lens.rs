//! Spike C: can one small glass follow GPUI content every frame without
//! visible lag?
//!
//! A glass lens in its own native composition surface slides across striped
//! GPUI content and stretches with its speed, as a switch knob or a segmented
//! control's selection would while pressed. Its bounds are set from GPUI's
//! prepaint. In the same frame GPUI paints a white frame 4 pt outside the
//! lens on the base surface and a dot at its centre on the overlay surface:
//! if the native view lags the GPUI frame, the glass leaves the white frame.
//!
//! Run (macOS 26+):
//! `cargo run --release -p prism-platform --example moving_lens --no-default-features --features gpui-fast`
//!
//! `--out <dir>` captures the window eight times while the lens moves and
//! prints the lens rectangle GPUI used for the frame before each capture.

#[cfg(all(target_os = "macos", feature = "gpui-fast"))]
mod spike {
    use std::cell::Cell;
    use std::path::PathBuf;
    use std::rc::Rc;
    use std::time::{Duration, Instant};

    use gpui_kit::*;
    use objc2::MainThreadMarker;
    use objc2::rc::Retained;
    use objc2_app_kit::{NSAutoresizingMaskOptions, NSGlassEffectView, NSView};

    const TRACK_Y: f32 = 150.0;
    const LENS_H: f32 = 34.0;
    const LENS_W: f32 = 56.0;
    const TRAVEL: f32 = 560.0;
    const LEFT: f32 = 60.0;
    const RING: f32 = 4.0;

    pub struct Spike {
        glass: Option<(WindowCompositionSurface, Retained<NSGlassEffectView>)>,
        error: Option<String>,
        start: Instant,
        frames: u64,
        /// Lens `(x, width)` of the frame last rendered.
        last: Rc<Cell<(f32, f32)>>,
    }

    impl Spike {
        pub fn new(window: &mut Window, cx: &mut Context<Self>, out: Option<PathBuf>) -> Self {
            let mut this = Self {
                glass: None,
                error: None,
                start: Instant::now(),
                frames: 0,
                last: Rc::new(Cell::new((LEFT, LENS_W))),
            };
            match Self::create(window) {
                Ok(glass) => this.glass = Some(glass),
                Err(error) => this.error = Some(format!("{error:#}")),
            }
            println!("error = {:?}", this.error);
            if let (Some(out), Some(number)) = (out, window_number(window)) {
                let last = this.last.clone();
                cx.spawn(async move |_, cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(1500))
                        .await;
                    for shot in 0..8 {
                        let (x, w) = last.get();
                        let file = out.join(format!("c-{shot}.png"));
                        let status = std::process::Command::new("screencapture")
                            .args(["-x", "-o", "-l", &number.to_string()])
                            .arg(&file)
                            .status();
                        println!(
                            "capture {shot}: lens x {x:.1} w {w:.1} before the call -> {status:?}"
                        );
                        cx.background_executor()
                            .timer(Duration::from_millis(230))
                            .await;
                    }
                    println!("captures done");
                })
                .detach();
            }
            this
        }

        fn create(
            window: &mut Window,
        ) -> anyhow::Result<(WindowCompositionSurface, Retained<NSGlassEffectView>)> {
            let mtm = MainThreadMarker::new().ok_or_else(|| anyhow::anyhow!("main thread"))?;
            let composition = window.enable_window_composition()?;
            let surface = composition.create_native_surface()?;
            let handle = surface.platform_surface()?.platform_handle()?;
            let ptr = *handle
                .downcast::<usize>()
                .map_err(|_| anyhow::anyhow!("platform handle is not an NSView pointer"))?;
            // SAFETY: on macOS `platform_handle` returns the surface's live,
            // GPUI-owned `NSView` as a `usize`; we only add a subview to it
            // on the main thread.
            let host: &NSView = unsafe { &*(ptr as *const NSView) };
            let glass = NSGlassEffectView::new(mtm);
            glass.setContentView(Some(&NSView::new(mtm)));
            glass.setCornerRadius(f64::from(LENS_H / 2.0));
            glass.setFrame(host.bounds());
            glass.setAutoresizingMask(
                NSAutoresizingMaskOptions::ViewWidthSizable
                    | NSAutoresizingMaskOptions::ViewHeightSizable,
            );
            host.addSubview(&glass);
            Ok((surface, glass))
        }
    }

    fn window_number(window: &Window) -> Option<isize> {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let handle = HasWindowHandle::window_handle(window).ok()?;
        let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
            return None;
        };
        // SAFETY: an AppKit raw window handle holds the window's live content
        // NSView, valid while the GPUI window exists.
        let view: &NSView = unsafe { appkit.ns_view.cast::<NSView>().as_ref() };
        Some(view.window()?.windowNumber())
    }

    fn stripe(i: usize) -> Div {
        let hues = [0.0, 0.08, 0.15, 0.33, 0.5, 0.6, 0.72, 0.85];
        div()
            .h(px(30.))
            .w_full()
            .px_6()
            .flex()
            .items_center()
            .bg(hsla(hues[i % hues.len()], 0.75, 0.5, 1.0))
            .text_color(white())
            .font_weight(FontWeight::BOLD)
            .child(format!("Row {i} of GPUI content under the lens"))
    }

    impl Render for Spike {
        fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            window.request_animation_frame();
            self.frames += 1;
            // About 840 pt/s at the centre of the track.
            let t = self.start.elapsed().as_secs_f32() * 3.0;
            let speed = t.cos().abs();
            let width = LENS_W + 44.0 * speed;
            let x = LEFT + TRAVEL * (0.5 + 0.5 * t.sin()) - (width - LENS_W) / 2.0;
            self.last.set((x, width));
            let surface = self.glass.as_ref().map(|(s, _)| s.clone());
            let fps = self.frames as f32 / self.start.elapsed().as_secs_f32().max(0.001);
            div()
                .size_full()
                .relative()
                .bg(rgb(0x101018))
                .font_family(".SystemUIFont")
                .child(div().size_full().children((0..12).map(stripe)))
                .child(
                    // Base surface: a frame the glass must stay inside.
                    div()
                        .absolute()
                        .top(px(TRACK_Y - RING))
                        .left(px(x - RING))
                        .w(px(width + RING * 2.0))
                        .h(px(LENS_H + RING * 2.0))
                        .rounded(px(LENS_H / 2.0 + RING))
                        .border_2()
                        .border_color(white()),
                )
                .child(
                    canvas(
                        move |bounds, window, _| {
                            let scale = window.scale_factor();
                            let d = |v: Pixels| DevicePixels((v.as_f32() * scale).round() as i32);
                            if let Some(Ok(platform)) =
                                surface.as_ref().map(|s| s.platform_surface())
                            {
                                let _ = platform.set_bounds(Bounds {
                                    origin: point(d(bounds.origin.x), d(bounds.origin.y)),
                                    size: size(d(bounds.size.width), d(bounds.size.height)),
                                });
                            }
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .top(px(TRACK_Y))
                    .left(px(x))
                    .w(px(width))
                    .h(px(LENS_H)),
                )
                .child(
                    // Overlay surface: a dot at the lens centre.
                    deferred(
                        div()
                            .absolute()
                            .top(px(TRACK_Y + LENS_H / 2.0 - 3.0))
                            .left(px(x + width / 2.0 - 3.0))
                            .size(px(6.))
                            .rounded(px(3.))
                            .bg(black()),
                    ),
                )
                .child(
                    div()
                        .absolute()
                        .bottom(px(12.))
                        .left(px(LEFT))
                        .px_2()
                        .rounded(px(6.))
                        .bg(rgba(0x000000b0))
                        .text_color(white())
                        .text_sm()
                        .child(match &self.error {
                            Some(error) => format!("Composition unavailable: {error}"),
                            None => format!("{fps:.0} frames per second"),
                        }),
                )
        }
    }

    pub fn main() {
        let mut args = std::env::args().skip(1);
        let mut out = None;
        while let Some(arg) = args.next() {
            if arg == "--out" {
                out = args.next().map(PathBuf::from);
            }
        }
        gpui_kit::application().run(move |cx| {
            let bounds = Bounds::centered(None, size(px(760.), px(360.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("PRISM moving lens spike".into()),
                        appears_transparent: true,
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                move |window, cx| cx.new(|cx| Spike::new(window, cx, out)),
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
    eprintln!("moving_lens needs macOS and the `gpui-fast` feature");
}
