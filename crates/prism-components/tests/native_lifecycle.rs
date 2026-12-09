//! Native material lifecycle on a real macOS window: mounts, reconfigures and
//! unmounts native Liquid Glass / vibrancy surfaces over hundreds of frames,
//! switching languages and appearance, then checks memory stays bounded.
//!
//! Needs a desktop session (it opens a real window), so it is not part of the
//! default test run: `cargo test -p prism-components --test native_lifecycle`.
fn main() {
    #[cfg(target_os = "macos")]
    lifecycle::run();
    #[cfg(not(target_os = "macos"))]
    println!("native_lifecycle: skipped; native materials are macOS-only");
}

#[cfg(target_os = "macos")]
mod lifecycle {
    use gpui_kit::{
        App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px, size,
    };
    use prism_components::{ActivePrism, Prism, PrismSettings, Surface, ToHsla, shell};
    use prism_materials::{Material, SurfaceRole};
    use prism_tokens::{ColorMode, VisualLanguage};

    const FRAMES: usize = 600;

    fn rss_bytes() -> u64 {
        // SAFETY: getrusage with RUSAGE_SELF fills a zeroed struct we own.
        unsafe {
            let mut usage: libc_rusage = std::mem::zeroed();
            getrusage(0, &mut usage);
            usage.ru_maxrss as u64
        }
    }

    #[repr(C)]
    struct libc_rusage {
        ru_utime: [i64; 2],
        ru_stime: [i64; 2],
        ru_maxrss: i64,
        _rest: [i64; 13],
    }
    unsafe extern "C" {
        fn getrusage(who: i32, usage: *mut libc_rusage) -> i32;
    }

    struct Churn {
        frame: usize,
        rss_after_warmup: u64,
        native_seen: usize,
    }

    impl Render for Churn {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            self.frame += 1;
            let f = self.frame;
            // Every 40 frames switch language/appearance; every 7 frames
            // change which surfaces exist and what they request.
            if f % 40 == 0 {
                let language = VisualLanguage::ALL[(f / 40) % 4];
                let dark = (f / 80) % 2 == 0;
                cx.defer(move |cx| {
                    Prism::update(cx, |s| {
                        s.language = language;
                        s.color_mode = if dark {
                            ColorMode::Dark
                        } else {
                            ColorMode::Light
                        };
                    })
                });
            }
            if f == 100 {
                self.rss_after_warmup = rss_bytes();
            }
            let phase = f / 7;
            let count = 1 + phase % 6;
            let materials = [
                Material::Glass,
                Material::ClearGlass,
                Material::Vibrant,
                Material::Translucent,
                Material::Solid,
            ];
            let mut native = 0;
            let surfaces: Vec<_> = (0..count)
                .map(|i| {
                    let material = materials[(phase + i) % materials.len()];
                    let surface = Surface::new(("churn", i), SurfaceRole::Inspector)
                        .material(material)
                        .radius(4.0 + (phase % 5) as f32 * 4.0)
                        .w(px(120.0 + (phase % 3) as f32 * 30.0))
                        .h(px(80.0));
                    if surface.resolution(cx).realization.is_native() {
                        native += 1;
                    }
                    surface
                })
                .collect();
            self.native_seen += native;

            if f < FRAMES {
                window.request_animation_frame();
            } else {
                let grown = rss_bytes().saturating_sub(self.rss_after_warmup);
                println!(
                    "native_lifecycle: {f} frames, {} native surface renders, max RSS grew {:.1} MB after warm-up",
                    self.native_seen,
                    grown as f64 / 1_048_576.0
                );
                assert!(
                    self.native_seen > 100,
                    "native materials were never realized"
                );
                assert!(
                    grown < 64 * 1_048_576,
                    "memory grew {grown} bytes: native views leak"
                );
                cx.defer(|cx| cx.quit());
            }
            let c = *cx.prism().colors();
            div()
                .size_full()
                .bg(c.background.hsla())
                .p_4()
                .flex()
                .flex_wrap()
                .gap_3()
                .children(surfaces)
        }
    }

    pub fn run() {
        // A window that never gets frames (display asleep, locked session)
        // would wait forever: fail instead of hanging CI or the lab.
        std::thread::spawn(|| {
            std::thread::sleep(std::time::Duration::from_secs(180));
            eprintln!("native_lifecycle: FAILED: no result after 180 s (is the display awake?)");
            std::process::exit(1);
        });
        gpui_kit::application().run(|cx: &mut App| {
            gpui_kit::init(cx);
            Prism::init(
                PrismSettings {
                    reduce_transparency: Some(false),
                    ..PrismSettings::default()
                },
                cx,
            );
            let options = shell::window_options("PRISM native lifecycle", size(900.0, 520.0), cx);
            cx.open_window(options, |_, cx| {
                cx.new(|_| Churn {
                    frame: 0,
                    rss_after_warmup: 0,
                    native_seen: 0,
                })
            })
            .detach();
            cx.activate(true);
        });
    }
}
