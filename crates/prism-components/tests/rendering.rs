//! Visual regression: renders a component sheet in every visual language and
//! appearance with GPUI's real offscreen renderer (Metal on macOS) and compares
//! the pixels with checked-in goldens.
//!
//! Run: `cargo test -p prism-components --features test-support --test rendering`
//! Update goldens after an intended visual change: `PRISM_UPDATE_GOLDENS=1 …`.
//! On mismatch the actual image and a diff are written to
//! `target/prism-visual/`.
//!
//! Goldens are produced on macOS; on other platforms the test only checks
//! that rendering is deterministic and that languages differ, because font
//! rasterization differs by OS.
fn main() {
    #[cfg(target_os = "macos")]
    rendering::run();
    #[cfg(not(target_os = "macos"))]
    println!("rendering: skipped; goldens are recorded with the macOS Metal renderer");
}

#[cfg(target_os = "macos")]
mod rendering {
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{
        AnyWindowHandle, AppContext, Context, HeadlessAppContext, IntoElement, ParentElement,
        Render, Styled, Window, WindowBounds, WindowOptions, assets::AllAssets, div, px, size,
    };
    use image::RgbaImage;
    use prism_components::*;
    use prism_materials::{Material, SurfaceRole};
    use prism_tokens::{ColorMode, VisualLanguage};
    use std::{path::PathBuf, sync::Arc};

    const W: f32 = 560.;
    const H: f32 = 420.;

    struct Sheet;
    impl Render for Sheet {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let c = *cx.prism().colors();
            div()
                .size_full()
                .bg(c.background.hsla())
                .text_color(c.text.hsla())
                .p_4()
                .flex()
                .flex_col()
                .gap_3()
                .child(Text::title("PRISM visual sheet"))
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(Button::new("b1", "Primary").primary())
                        .child(Button::new("b2", "Tonal").tonal())
                        .child(Button::new("b3", "Outline").outline())
                        .child(Button::new("b4", "Ghost").ghost())
                        .child(
                            Button::new("b5", "Delete")
                                .destructive()
                                .icon(IconName::Trash),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .gap_4()
                        .items_center()
                        .child(Switch::new("s1").checked(true))
                        .child(Switch::new("s2"))
                        .child(Checkbox::new("c1").checked(true).label("Checked"))
                        .child(Radio::new("r1", "Radio").checked(true))
                        .child(
                            SegmentedControl::new("seg")
                                .options(["Day", "Week", "Month"])
                                .selected(1),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .items_center()
                        .child(Badge::new("Live").status(Status::Success))
                        .child(Badge::new("Degraded").status(Status::Warning))
                        .child(Badge::new("Down").status(Status::Danger).solid())
                        .child(Chip::new("chip", "Filter").selected(true))
                        .child(Avatar::new("Ada Lovelace"))
                        .child(Kbd::new("⌘K")),
                )
                .child(ProgressBar::new("p", 0.62).label("Uploading"))
                .child(
                    Tabs::new("tabs")
                        .tab("General")
                        .tab("Advanced")
                        .tab("About")
                        .selected(0),
                )
                .child(
                    div()
                        .flex()
                        .gap_3()
                        .child(
                            Card::new("card")
                                .title("Card")
                                .subtitle("Solid surface")
                                .w(px(240.))
                                .child(Text::body("Body text")),
                        )
                        .child(
                            Surface::new("glass", SurfaceRole::Popover)
                                .material(Material::Glass)
                                .w(px(240.))
                                .h(px(80.))
                                .p_3()
                                .child(Text::secondary("Overlay glass (emulated)")),
                        ),
                )
        }
    }

    fn context() -> HeadlessAppContext {
        let mut cx = HeadlessAppContext::with_platform(
            gpui_kit::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            gpui_kit::platform::current_headless_renderer,
        );
        cx.update(gpui_kit::init);
        cx
    }

    fn ready<T: 'static>(task: gpui_kit::Task<T>) -> T {
        use std::future::Future as _;
        let mut task = std::pin::pin!(task);
        match task
            .as_mut()
            .poll(&mut std::task::Context::from_waker(std::task::Waker::noop()))
        {
            std::task::Poll::Ready(output) => output,
            std::task::Poll::Pending => panic!("the task has not finished"),
        }
    }

    fn render(language: VisualLanguage, mode: ColorMode) -> RgbaImage {
        let mut cx = context();
        cx.update(|cx| {
            // Pin accessibility so the machine's settings cannot change pixels.
            let settings = PrismSettings {
                reduce_transparency: Some(false),
                reduce_motion: Some(true),
                increase_contrast: Some(false),
                ..PrismSettings::default().language(language).color_mode(mode)
            };
            Prism::init(settings, cx);
        });
        let opening = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds {
                        origin: Default::default(),
                        size: size(px(W), px(H)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| Sheet),
            )
        });
        cx.run_until_parked();
        let (handle, _) = ready(opening).expect("window opens");
        let handle: AnyWindowHandle = handle;
        // Two frames: the first registers keyed animation state at its target.
        for _ in 0..2 {
            cx.update_window(handle, |_, window, cx| window.render_frame(cx))
                .unwrap();
        }
        cx.capture_screenshot(handle)
            .expect("offscreen rendering must be available")
    }

    fn golden_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden")
    }

    fn out_dir() -> PathBuf {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/prism-visual");
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Fraction of pixels whose channels differ by more than `tolerance`.
    fn mismatch(a: &RgbaImage, b: &RgbaImage, tolerance: u8) -> (f64, RgbaImage) {
        assert_eq!(a.dimensions(), b.dimensions(), "image size changed");
        let mut diff = RgbaImage::new(a.width(), a.height());
        let mut bad = 0u64;
        for (x, y, pa) in a.enumerate_pixels() {
            let pb = b.get_pixel(x, y);
            let off =
                pa.0.iter()
                    .zip(pb.0.iter())
                    .any(|(p, q)| p.abs_diff(*q) > tolerance);
            if off {
                bad += 1;
                diff.put_pixel(x, y, image::Rgba([255, 0, 255, 255]));
            } else {
                let l = (pa.0[0] as u16 + pa.0[1] as u16 + pa.0[2] as u16) / 3 / 4;
                diff.put_pixel(x, y, image::Rgba([l as u8, l as u8, l as u8, 255]));
            }
        }
        (bad as f64 / (a.width() * a.height()) as f64, diff)
    }

    pub fn run() {
        let update = std::env::var_os("PRISM_UPDATE_GOLDENS").is_some();
        let mut failures = Vec::new();
        let mut renders = Vec::new();
        for language in VisualLanguage::ALL {
            for mode in [ColorMode::Light, ColorMode::Dark] {
                let name = format!(
                    "{}-{}",
                    language.slug(),
                    if mode == ColorMode::Dark {
                        "dark"
                    } else {
                        "light"
                    }
                );
                let image = render(language, mode);
                let again = render(language, mode);
                assert!(image == again, "{name}: rendering is not deterministic");
                let path = golden_dir().join(format!("{name}.png"));
                if update {
                    image.save(&path).unwrap();
                    println!("rendering: wrote golden {}", path.display());
                } else if !path.exists() {
                    image
                        .save(out_dir().join(format!("{name}-actual.png")))
                        .unwrap();
                    failures.push(format!(
                        "{name}: no golden; run with PRISM_UPDATE_GOLDENS=1"
                    ));
                } else {
                    let golden = image::open(&path).unwrap().to_rgba8();
                    let (fraction, diff) = mismatch(&image, &golden, 3);
                    if fraction > 0.001 {
                        image
                            .save(out_dir().join(format!("{name}-actual.png")))
                            .unwrap();
                        diff.save(out_dir().join(format!("{name}-diff.png")))
                            .unwrap();
                        failures.push(format!("{name}: {:.3}% of pixels differ", fraction * 100.0));
                    } else {
                        println!(
                            "rendering: {name} matches golden ({:.4}% off)",
                            fraction * 100.0
                        );
                    }
                }
                renders.push((name, image));
            }
        }
        // Every language/appearance pair must look different from every other.
        for i in 0..renders.len() {
            for j in i + 1..renders.len() {
                let (fraction, _) = mismatch(&renders[i].1, &renders[j].1, 3);
                assert!(
                    fraction > 0.01,
                    "{} and {} render (almost) the same",
                    renders[i].0,
                    renders[j].0
                );
            }
        }
        assert!(
            failures.is_empty(),
            "visual regressions:\n{}",
            failures.join("\n")
        );
        println!("rendering: {} renders verified", renders.len());
    }
}
