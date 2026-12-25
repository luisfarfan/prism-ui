//! Spike A: does `NSGlassEffectView.effectIsInteractive` (macOS 27) react
//! when GPUI, not AppKit, receives the click?
//!
//! Four glass capsules over striped GPUI content, each in its own native
//! composition surface:
//!
//! 0. static glass, nothing from GPUI above it (the control sample)
//! 1. interactive glass, nothing from GPUI above it: AppKit delivers the
//!    mouse to the glass view
//! 2. interactive glass under a GPUI hitbox on the overlay surface, which is
//!    how PRISM hosts controls on glass today
//! 3. interactive glass whose surface has a `WindowComposition::on_input`
//!    consumer
//!
//! Run (macOS 27+):
//! `cargo run -p prism-platform --example interactive_glass --no-default-features --features gpui-fast`
//!
//! `--press <n> --out <dir>` posts a synthetic mouse down on capsule `n`,
//! captures the window while it is held and after release, and prints every
//! event GPUI saw. The property is set with `msg_send!` behind
//! `respondsToSelector:` because objc2-app-kit 0.3.2 does not bind it.

#[cfg(all(target_os = "macos", feature = "gpui-fast"))]
mod spike {
    use std::path::PathBuf;
    use std::time::Duration;

    use gpui_kit::*;
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::{MainThreadMarker, class, msg_send, sel};
    use objc2_app_kit::{NSAutoresizingMaskOptions, NSGlassEffectView, NSView};
    use objc2_foundation::NSPoint;

    const PILL_W: f32 = 190.0;
    const PILL_H: f32 = 48.0;
    const PILL_Y: f32 = 120.0;
    const LABELS: [&str; 4] = [
        "0 static",
        "1 interactive, AppKit input",
        "2 interactive, GPUI hitbox",
        "3 interactive, on_input",
    ];

    fn pill_x(i: usize) -> f32 {
        40.0 + i as f32 * (PILL_W + 25.0)
    }

    pub struct Spike {
        pills: Vec<WindowCompositionSurface>,
        _glass: Vec<Retained<NSGlassEffectView>>,
        responds: bool,
        error: Option<String>,
        clicks: u32,
        window_number: isize,
        height: f32,
    }

    impl Spike {
        pub fn new(
            window: &mut Window,
            cx: &mut Context<Self>,
            press: Option<usize>,
            out: Option<PathBuf>,
        ) -> Self {
            let mut this = Self {
                pills: vec![],
                _glass: vec![],
                responds: false,
                error: None,
                clicks: 0,
                window_number: window_number(window).unwrap_or(0),
                height: window.viewport_size().height.as_f32(),
            };
            if let Err(error) = this.create(window) {
                this.error = Some(format!("{error:#}"));
            }
            println!(
                "setEffectIsInteractive: responds = {}; error = {:?}",
                this.responds, this.error
            );
            if let (Some(n), Some(out)) = (press, out) {
                this.self_test(n, out, cx);
            }
            this
        }

        fn create(&mut self, window: &mut Window) -> anyhow::Result<()> {
            let mtm = MainThreadMarker::new().ok_or_else(|| anyhow::anyhow!("main thread"))?;
            let composition = window.enable_window_composition()?;
            for i in 0..LABELS.len() {
                let surface = composition.create_native_surface()?;
                let handle = surface.platform_surface()?.platform_handle()?;
                let ptr = *handle
                    .downcast::<usize>()
                    .map_err(|_| anyhow::anyhow!("platform handle is not an NSView pointer"))?;
                // SAFETY: on macOS `platform_handle` returns the surface's
                // live, GPUI-owned `NSView` as a `usize`; we only add a
                // subview to it on the main thread.
                let host: &NSView = unsafe { &*(ptr as *const NSView) };
                let glass = NSGlassEffectView::new(mtm);
                glass.setContentView(Some(&NSView::new(mtm)));
                glass.setCornerRadius(f64::from(PILL_H / 2.0));
                glass.setFrame(host.bounds());
                glass.setAutoresizingMask(
                    NSAutoresizingMaskOptions::ViewWidthSizable
                        | NSAutoresizingMaskOptions::ViewHeightSizable,
                );
                // SAFETY: `respondsToSelector:` is NSObject API; the setter
                // is public AppKit API from macOS 27 (NSGlassEffectView.h)
                // and is only sent when the view implements it.
                let responds: bool = unsafe {
                    msg_send![&*glass, respondsToSelector: sel!(setEffectIsInteractive:)]
                };
                self.responds = responds;
                if responds && i > 0 {
                    // SAFETY: as above; a BOOL property setter.
                    unsafe {
                        let _: () = msg_send![&*glass, setEffectIsInteractive: true];
                    }
                }
                host.addSubview(&glass);
                if i == 3 {
                    composition.on_input(surface.id(), |input| {
                        println!("on_input consumer: {}", describe(input));
                        DispatchEventResult {
                            propagate: true,
                            default_prevented: false,
                        }
                    })?;
                }
                self.pills.push(surface);
                self._glass.push(glass);
            }
            Ok(())
        }

        fn self_test(&self, n: usize, out: PathBuf, cx: &mut Context<Self>) {
            let number = self.window_number;
            let location = NSPoint::new(
                f64::from(pill_x(n) + PILL_W / 2.0),
                f64::from(self.height - PILL_Y - PILL_H / 2.0),
            );
            cx.spawn(async move |_, cx| {
                let wait = |ms| cx.background_executor().timer(Duration::from_millis(ms));
                wait(2000).await;
                capture(number, &out, &format!("a-{n}-0-rest"));
                post_mouse(1, location, number);
                println!("posted mouse down on capsule {n}");
                wait(350).await;
                capture(number, &out, &format!("a-{n}-1-pressed"));
                wait(250).await;
                post_mouse(2, location, number);
                println!("posted mouse up on capsule {n}");
                wait(120).await;
                capture(number, &out, &format!("a-{n}-2-released"));
                wait(900).await;
                capture(number, &out, &format!("a-{n}-3-settled"));
                println!("self test done");
            })
            .detach();
        }
    }

    fn describe(input: &PlatformInput) -> &'static str {
        match input {
            PlatformInput::MouseDown(_) => "mouse down",
            PlatformInput::MouseUp(_) => "mouse up",
            PlatformInput::MouseMove(_) => "mouse move",
            _ => "other",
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

    /// Queues a left mouse event (`kind` 1 down, 2 up) for the window, as a
    /// real click would arrive.
    fn post_mouse(kind: usize, location: NSPoint, window_number: isize) {
        // SAFETY: public AppKit API on the main thread:
        // `+[NSEvent mouseEventWithType:…]` and `-[NSApplication postEvent:atStart:]`.
        unsafe {
            let info: *mut AnyObject = msg_send![class!(NSProcessInfo), processInfo];
            let now: f64 = msg_send![info, systemUptime];
            let event: *mut AnyObject = msg_send![
                class!(NSEvent),
                mouseEventWithType: kind,
                location: location,
                modifierFlags: 0usize,
                timestamp: now,
                windowNumber: window_number,
                context: std::ptr::null::<AnyObject>(),
                eventNumber: 0isize,
                clickCount: 1isize,
                pressure: 1.0f32
            ];
            let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
            let _: () = msg_send![app, postEvent: event, atStart: false];
        }
    }

    fn capture(window_number: isize, out: &std::path::Path, name: &str) {
        let file = out.join(format!("{name}.png"));
        let status = std::process::Command::new("screencapture")
            .args(["-x", "-o", "-l", &window_number.to_string()])
            .arg(&file)
            .status();
        println!("capture {} -> {status:?}", file.display());
    }

    fn stripe(i: usize) -> Div {
        let hues = [0.0, 0.08, 0.15, 0.33, 0.5, 0.6, 0.72, 0.85];
        div()
            .h(px(36.))
            .w_full()
            .px_6()
            .flex()
            .items_center()
            .bg(hsla(hues[i % hues.len()], 0.75, 0.55, 1.0))
            .text_color(white())
            .font_weight(FontWeight::BOLD)
            .child(format!("Row {i} of GPUI content under the glass"))
    }

    impl Render for Spike {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let status = match &self.error {
                Some(error) => format!("Composition unavailable: {error}"),
                None => format!(
                    "setEffectIsInteractive: responds = {} · GPUI clicks on capsule 2: {}",
                    self.responds, self.clicks
                ),
            };
            let placements = self.pills.iter().enumerate().map(|(i, surface)| {
                let surface = surface.clone();
                canvas(
                    move |bounds, window, _| {
                        let scale = window.scale_factor();
                        let d = |v: Pixels| DevicePixels((v.as_f32() * scale).round() as i32);
                        if let Ok(platform) = surface.platform_surface() {
                            let _ = platform.set_bounds(Bounds {
                                origin: point(d(bounds.origin.x), d(bounds.origin.y)),
                                size: size(d(bounds.size.width), d(bounds.size.height)),
                            });
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top(px(PILL_Y))
                .left(px(pill_x(i)))
                .w(px(PILL_W))
                .h(px(PILL_H))
            });
            let labels = LABELS.iter().enumerate().map(|(i, label)| {
                div()
                    .absolute()
                    .top(px(PILL_Y + PILL_H + 10.0))
                    .left(px(pill_x(i)))
                    .w(px(PILL_W))
                    .px_2()
                    .rounded(px(6.))
                    .bg(rgba(0x000000b0))
                    .text_color(white())
                    .text_xs()
                    .child(*label)
            });
            div()
                .size_full()
                .relative()
                .bg(rgb(0x101018))
                .font_family(".SystemUIFont")
                .capture_any_mouse_down(|event, _, _| {
                    println!("gpui capture: mouse down at {:?}", event.position);
                })
                .on_mouse_down(MouseButton::Left, |event, _, _| {
                    println!("gpui root: mouse down at {:?}", event.position);
                })
                .child(div().size_full().children((0..12).map(stripe)))
                .children(placements)
                .children(labels)
                .child(
                    div()
                        .absolute()
                        .bottom(px(12.))
                        .left(px(40.))
                        .px_2()
                        .rounded(px(6.))
                        .bg(rgba(0x000000b0))
                        .text_color(white())
                        .text_sm()
                        .child(status),
                )
                .child(
                    // The way PRISM puts a control on glass: a GPUI hitbox on
                    // the overlay surface, above the native view.
                    deferred(
                        div()
                            .id("gpui-button")
                            .absolute()
                            .top(px(PILL_Y))
                            .left(px(pill_x(2)))
                            .w(px(PILL_W))
                            .h(px(PILL_H))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(white())
                            .child("GPUI button")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.clicks += 1;
                                println!("gpui button: click {}", this.clicks);
                                cx.notify();
                            })),
                    ),
                )
        }
    }

    pub fn main() {
        let mut args = std::env::args().skip(1);
        let (mut press, mut out) = (None, None);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--press" => press = args.next().and_then(|n| n.parse().ok()),
                "--out" => out = args.next().map(PathBuf::from),
                _ => {}
            }
        }
        gpui_kit::application().run(move |cx| {
            let bounds = Bounds::centered(None, size(px(940.), px(420.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("PRISM interactive glass spike".into()),
                        appears_transparent: true,
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                move |window, cx| cx.new(|cx| Spike::new(window, cx, press, out)),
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
    eprintln!("interactive_glass needs macOS and the `gpui-fast` feature");
}
