//! Spike B: do `NSGlassEffectView`s inside one `NSGlassEffectContainerView`
//! merge when they share a single native composition surface?
//!
//! One native surface over striped GPUI content holds two rows of the same
//! three glass shapes (an icon group, a round button, a labelled button):
//!
//! - top row: children of an `NSGlassEffectContainerView` with `spacing`
//! - bottom row: plain siblings, no container (the control sample)
//!
//! ADR 0014 rejected the container for separate cards; this only evaluates
//! it for neighbouring toolbar groups.
//!
//! Run (macOS 26+):
//! `cargo run -p prism-platform --example glass_merge --no-default-features --features gpui-fast`
//!
//! `--gap <pt>` sets the distance between the shapes (default 8),
//! `--spacing <pt>` the container's merge distance (default 16), and
//! `--out <dir>` captures the window after two seconds.

#[cfg(all(target_os = "macos", feature = "gpui-fast"))]
mod spike {
    use std::path::PathBuf;
    use std::time::Duration;

    use gpui_kit::prelude::FluentBuilder as _;
    use gpui_kit::*;
    use objc2::MainThreadMarker;
    use objc2::rc::Retained;
    use objc2_app_kit::{NSGlassEffectContainerView, NSGlassEffectView, NSView};
    use objc2_foundation::{NSPoint, NSRect, NSSize};

    const BAND_Y: f32 = 60.0;
    const BAND_H: f32 = 190.0;
    const SHAPE_H: f32 = 40.0;
    const WIDTHS: [f32; 3] = [124.0, 40.0, 150.0];
    const ROWS: [f32; 2] = [30.0, 120.0];
    const LEFT: f32 = 40.0;

    pub struct Spike {
        surface: Option<WindowCompositionSurface>,
        _views: Vec<Retained<NSView>>,
        error: Option<String>,
        gap: f32,
        spacing: f32,
    }

    impl Spike {
        pub fn new(
            window: &mut Window,
            cx: &mut Context<Self>,
            gap: f32,
            spacing: f32,
            out: Option<PathBuf>,
        ) -> Self {
            let mut this = Self {
                surface: None,
                _views: vec![],
                error: None,
                gap,
                spacing,
            };
            if let Err(error) = this.create(window) {
                this.error = Some(format!("{error:#}"));
            }
            println!("gap = {gap}, spacing = {spacing}, error = {:?}", this.error);
            if let (Some(out), Some(number)) = (out, window_number(window)) {
                cx.spawn(async move |_, cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(2000))
                        .await;
                    let file = out.join(format!("b-gap{gap}-spacing{spacing}.png"));
                    let status = std::process::Command::new("screencapture")
                        .args(["-x", "-o", "-l", &number.to_string()])
                        .arg(&file)
                        .status();
                    println!("capture {} -> {status:?}", file.display());
                })
                .detach();
            }
            this
        }

        fn create(&mut self, window: &mut Window) -> anyhow::Result<()> {
            let mtm = MainThreadMarker::new().ok_or_else(|| anyhow::anyhow!("main thread"))?;
            let width = window.viewport_size().width.as_f32();
            let composition = window.enable_window_composition()?;
            let surface = composition.create_native_surface()?;
            let handle = surface.platform_surface()?.platform_handle()?;
            let ptr = *handle
                .downcast::<usize>()
                .map_err(|_| anyhow::anyhow!("platform handle is not an NSView pointer"))?;
            // SAFETY: on macOS `platform_handle` returns the surface's live,
            // GPUI-owned `NSView` as a `usize`; we only add subviews to it on
            // the main thread.
            let host: &NSView = unsafe { &*(ptr as *const NSView) };
            let flipped = host.isFlipped();
            let frame = |x: f32, top: f32, w: f32| {
                let y = if flipped { top } else { BAND_H - top - SHAPE_H };
                NSRect::new(
                    NSPoint::new(f64::from(x), f64::from(y)),
                    NSSize::new(f64::from(w), f64::from(SHAPE_H)),
                )
            };
            let band = NSRect::new(
                NSPoint::new(0.0, 0.0),
                NSSize::new(f64::from(width), f64::from(BAND_H)),
            );
            // Top row: the shapes are descendants of the container's content.
            let container = NSGlassEffectContainerView::new(mtm);
            container.setFrame(band);
            container.setSpacing(f64::from(self.spacing));
            let content = NSView::new(mtm);
            content.setFrame(band);
            container.setContentView(Some(&content));
            host.addSubview(&container);
            for (row, parent) in [(0, &*content), (1, host)] {
                let mut x = LEFT;
                for w in WIDTHS {
                    let glass = NSGlassEffectView::new(mtm);
                    glass.setContentView(Some(&NSView::new(mtm)));
                    glass.setCornerRadius(f64::from(SHAPE_H / 2.0));
                    glass.setFrame(frame(x, ROWS[row], w));
                    parent.addSubview(&glass);
                    self._views.push(Retained::into_super(glass));
                    x += w + self.gap;
                }
            }
            self._views.push(Retained::into_super(container));
            self._views.push(content);
            self.surface = Some(surface);
            Ok(())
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
            .h(px(34.))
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
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let surface = self.surface.clone();
            let gap = self.gap;
            let label = |top: f32, text: String| {
                div()
                    .absolute()
                    .top(px(BAND_Y + top + SHAPE_H + 6.0))
                    .left(px(LEFT))
                    .px_2()
                    .rounded(px(6.))
                    .bg(rgba(0x000000b0))
                    .text_color(white())
                    .text_xs()
                    .child(text)
            };
            // GPUI content painted above the glass, on the overlay surface.
            let icons = ROWS.iter().flat_map(move |top| {
                let mut x = LEFT;
                WIDTHS.iter().enumerate().map(move |(i, w)| {
                    let el = div()
                        .absolute()
                        .top(px(BAND_Y + top))
                        .left(px(x))
                        .w(px(*w))
                        .h(px(SHAPE_H))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(white())
                        .text_sm()
                        .child(["◀  ▶  ⟳", "+", "Share…"][i]);
                    x += w + gap;
                    el
                })
            });
            div()
                .size_full()
                .relative()
                .bg(rgb(0x101018))
                .font_family(".SystemUIFont")
                .child(div().size_full().children((0..12).map(stripe)))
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
                    .top(px(BAND_Y))
                    .left_0()
                    .w_full()
                    .h(px(BAND_H)),
                )
                .child(label(
                    ROWS[0],
                    format!(
                        "NSGlassEffectContainerView, spacing {} · gap {}",
                        self.spacing, self.gap
                    ),
                ))
                .child(label(ROWS[1], format!("no container · gap {}", self.gap)))
                .child(deferred(div().absolute().inset_0().children(icons)))
                .when_some(self.error.clone(), |d, error| {
                    d.child(
                        div()
                            .absolute()
                            .bottom(px(12.))
                            .left(px(LEFT))
                            .bg(rgba(0x000000b0))
                            .text_color(white())
                            .child(error),
                    )
                })
        }
    }

    pub fn main() {
        let mut args = std::env::args().skip(1);
        let (mut gap, mut spacing, mut out) = (8.0, 16.0, None);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--gap" => gap = args.next().and_then(|n| n.parse().ok()).unwrap_or(gap),
                "--spacing" => {
                    spacing = args.next().and_then(|n| n.parse().ok()).unwrap_or(spacing);
                }
                "--out" => out = args.next().map(PathBuf::from),
                _ => {}
            }
        }
        gpui_kit::application().run(move |cx| {
            let bounds = Bounds::centered(None, size(px(700.), px(400.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("PRISM glass merge spike".into()),
                        appears_transparent: true,
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                move |window, cx| cx.new(|cx| Spike::new(window, cx, gap, spacing, out)),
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
    eprintln!("glass_merge needs macOS and the `gpui-fast` feature");
}
