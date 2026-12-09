//! Native resource stress test on real macOS windows (PRISM 0.3).
//!
//! Unlike `native_lifecycle` (which counts what the engine *resolved*), this
//! checks what was actually **created, rendered and released**: the native
//! materials each window holds (one per live native view) and, on gpui-fast,
//! the composition surfaces PRISM keeps in every window.
//!
//! Over ~1,500 frames in two windows it mounts and unmounts thousands of
//! native materials, switches appearance, turns Reduce Transparency on and
//! off (every native material must go), stacks overlapping floating glass
//! (layers must appear, then go), closes a window that still holds glass,
//! and finally unmounts everything and measures how long it takes until
//! nothing is held. Physical footprint must stay bounded.
//!
//! Needs a desktop session, so it is not part of the default test run:
//! `cargo test -p prism-components --test native_stress` (gpui-pre) and
//! `cargo test -p prism-components --no-default-features --features gpui-fast --test native_stress`.

fn main() {
    #[cfg(target_os = "macos")]
    stress::run();
    #[cfg(not(target_os = "macos"))]
    println!("native_stress: skipped; native materials are macOS-only");
}

#[cfg(target_os = "macos")]
mod stress {
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::time::Instant;

    use gpui_kit::{
        AnyWindowHandle, App, AppContext, Context, IntoElement, ParentElement, Render, Styled,
        Window, div, px, size,
    };
    use prism_components::{
        ActivePrism, Prism, PrismSettings, Surface, ToHsla, diagnostics, shell,
    };
    use prism_materials::{Material, PerformancePolicy, Placement, SurfaceRole};
    use prism_platform::ProcessSample;
    use prism_tokens::ColorMode;

    const CHURN_END: usize = 1100;
    const STACK_END: usize = 1200;
    const TEARDOWN: usize = 1200;
    const DEADLINE: usize = 1500;
    /// Core Animation frees released layers and their drawables on later
    /// run loop turns: memory is measured this many frames after PRISM
    /// holds nothing (≈ 2 s at 120 Hz).
    const SETTLE: usize = 240;
    /// IOSurfaces and mapped GPU memory may grow by less than one
    /// full-window layer's drawables (3 × ≈ 7 MB at 900 × 520 @2×).
    const MAX_MAPPED_GROWTH_MB: f64 = 16.0;
    /// Total footprint: bounds the driver's lazily returned memory too.
    const MAX_GROWTH_MB: f64 = 160.0;

    fn fail(msg: String) -> ! {
        eprintln!("native_stress: FAILED: {msg}");
        std::process::exit(1);
    }

    fn footprint_mb() -> f64 {
        ProcessSample::now().footprint_bytes.unwrap_or(0) as f64 / 1_048_576.0
    }

    /// Graphics memory of this process by `footprint` category, in MB.
    #[derive(Clone, Copy, Debug)]
    #[allow(dead_code)] // fields are read through Debug
    struct GraphicsMemory {
        iosurface: f64,
        ioaccelerator: f64,
        unmapped: f64,
    }

    impl GraphicsMemory {
        fn sample() -> Option<Self> {
            let out = std::process::Command::new("footprint")
                .args(["--pid", &std::process::id().to_string()])
                .output()
                .ok()?;
            let text = String::from_utf8_lossy(&out.stdout);
            let row = |name: &str| {
                text.lines()
                    .find(|l| l.trim_end().ends_with(name))
                    .and_then(|l| {
                        let mut it = l.split_whitespace();
                        let value: f64 = it.next()?.parse().ok()?;
                        let unit = it.next()?;
                        Some(match unit {
                            "GB" => value * 1024.0,
                            "MB" => value,
                            "KB" => value / 1024.0,
                            _ => value / 1_048_576.0,
                        })
                    })
                    .unwrap_or(0.0)
            };
            Some(Self {
                iosurface: row(" IOSurface"),
                ioaccelerator: row("IOAccelerator (graphics)"),
                unmapped: row("Owned physical footprint (unmapped) (graphics)"),
            })
            .filter(|_| text.contains("Footprint:"))
        }

        fn mapped_mb(&self) -> f64 {
            self.iosurface + self.ioaccelerator
        }
    }

    #[derive(Default)]
    struct Shared {
        /// Native materials each window rendered last frame.
        expected: [usize; 2],
        second: Option<AnyWindowHandle>,
        second_closed: bool,
    }

    struct Stress {
        frame: usize,
        shared: Rc<RefCell<Shared>>,
        mounts: usize,
        prev_count: usize,
        footprint_warm: f64,
        graphics_warm: Option<GraphicsMemory>,
        peak_layers: usize,
        teardown_started: Option<Instant>,
        /// Frame and time (ms) at which nothing was held any more.
        released: Option<(usize, f64)>,
        native_ever: bool,
    }

    fn glass(id: (&'static str, usize), placement: Placement, x: f32, y: f32) -> impl IntoElement {
        div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(150.))
            .h(px(90.))
            .child(
                Surface::new(id, SurfaceRole::Toolbar)
                    .placement(placement)
                    .material(Material::Glass)
                    .radius(14.)
                    .size_full()
                    .child(div().p_2().child(format!("{} {}", id.0, id.1))),
            )
    }

    impl Render for Stress {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            self.frame += 1;
            let f = self.frame;
            let id = window.window_handle().window_id();
            let composing = cfg!(feature = "gpui-fast");

            // What was created last frame must be what is held now (states
            // not used in a frame are dropped at its end).
            let held = diagnostics::native_materials_held(id);
            let expected = self.shared.borrow().expected[0];
            if f > 3 && f < TEARDOWN && held != expected {
                fail(format!(
                    "frame {f}: window holds {held} natives, rendered {expected}"
                ));
            }
            self.native_ever |= held > 0;
            // Both windows render in turns: skip the frames right after an
            // appearance/Reduce Transparency switch and the second window's
            // close, where the other window is a frame behind.
            let settled = (3..57).contains(&(f % 60)) && !(1150..1165).contains(&f);
            if composing && settled && f > 3 && f < TEARDOWN {
                let c = diagnostics::composition();
                let total = {
                    let s = self.shared.borrow();
                    s.expected[0] + if s.second_closed { 0 } else { s.expected[1] }
                };
                if c.materials != total {
                    fail(format!(
                        "frame {f}: {} composited materials live, {total} rendered",
                        c.materials
                    ));
                }
                self.peak_layers = self.peak_layers.max(c.content_layers);
            }

            // Appearance flips every 60 frames; Reduce Transparency is on
            // for frames 300..360 and 700..760 (every native must go).
            if f % 60 == 0 {
                let dark = (f / 60) % 2 == 0;
                let reduce = (300..360).contains(&f) || (700..760).contains(&f);
                cx.defer(move |cx| {
                    Prism::update(cx, |s| {
                        s.color_mode = if dark {
                            ColorMode::Dark
                        } else {
                            ColorMode::Light
                        };
                        s.reduce_transparency = Some(reduce);
                    })
                });
            }
            if f == 200 {
                self.footprint_warm = footprint_mb();
                self.graphics_warm = GraphicsMemory::sample();
            }
            if f == 1150 {
                // Close the second window while it still holds glass.
                let second = self.shared.borrow_mut().second.take();
                if let Some(second) = second {
                    cx.defer(move |cx| {
                        let _ = second.update(cx, |_, window, _| window.remove_window());
                    });
                    self.shared.borrow_mut().second_closed = true;
                }
            }

            let mut children = Vec::new();
            let reduce = cx.prism().capabilities().accessibility.reduce_transparency;
            if f < CHURN_END {
                // 0..6 floating glass cards, re-mounted every 5 frames, at
                // non-overlapping spots; plus one anchored sidebar glass on
                // odd phases.
                let phase = f / 5;
                let count = phase % 7;
                if count > self.prev_count {
                    self.mounts += count - self.prev_count;
                }
                self.prev_count = count;
                for i in 0..count {
                    let x = 20. + (i % 3) as f32 * 190.;
                    let y = 20. + (i / 3) as f32 * 130.;
                    children
                        .push(glass(("churn", i), Placement::Floating, x, y).into_any_element());
                }
                if phase % 2 == 1 {
                    children.push(
                        glass(("anchored", 0), Placement::Anchored, 620., 20.).into_any_element(),
                    );
                }
                // Floating glass is native only where windows compose (gpui-fast).
                let floating = if composing { count } else { 0 };
                let natives = if reduce { 0 } else { floating + phase % 2 };
                self.shared.borrow_mut().expected[0] = natives;
            } else if f < STACK_END {
                // Three overlapping floating glass cards: layers 0, 1, 2.
                for i in 0..3 {
                    let o = i as f32 * 40.;
                    children.push(
                        glass(("stack", i), Placement::Floating, 60. + o, 60. + o)
                            .into_any_element(),
                    );
                }
                self.shared.borrow_mut().expected[0] = if reduce || !composing { 0 } else { 3 };
                // Popovers, menus and tooltips draw on the overlay surface:
                // it must stay in front of every stacked glass layer.
                #[cfg(feature = "gpui-fast")]
                if f == CHURN_END + 60 && !reduce {
                    let composition = window
                        .enable_window_composition()
                        .unwrap_or_else(|e| fail(format!("composition: {e:#}")));
                    let roots = composition
                        .children(None)
                        .unwrap_or_else(|e| fail(format!("composition tree: {e:#}")));
                    if roots.first() != Some(&composition.base_surface())
                        || roots.last() != Some(&composition.overlay_surface())
                    {
                        fail(format!(
                            "stacked glass is not between the base and overlay surfaces: {roots:?}"
                        ));
                    }
                    if roots.len() < 2 + 3 + 3 {
                        fail(format!("expected 3 glass and their layers, tree {roots:?}"));
                    }
                }
            } else {
                // Teardown: nothing mounted. Wait until nothing is held.
                self.shared.borrow_mut().expected[0] = 0;
                let started = *self.teardown_started.get_or_insert_with(Instant::now);
                let c = diagnostics::composition();
                let clean = held == 0
                    && c.materials == 0
                    && c.content_layers == 0
                    && c.pending_release == 0
                    && c.windows == 0;
                if clean && self.released.is_none() {
                    self.released = Some((f, started.elapsed().as_secs_f64() * 1000.0));
                }
                let settled = self.released.is_some_and(|(at, _)| f >= at + SETTLE);
                if settled || (self.released.is_none() && f >= DEADLINE) {
                    let release_ms = self.released.map_or(f64::NAN, |(_, ms)| ms);
                    let grown = footprint_mb() - self.footprint_warm;
                    let graphics = GraphicsMemory::sample();
                    println!(
                        "native_stress: {f} frames, {} native mounts, peak stacked layers {}, \
                         PRISM released in {release_ms:.1} ms; {SETTLE} frames later: \
                         footprint {grown:+.1} MB after warm-up, {graphics:?} \
                         (was {:?}), composition {c:?}",
                        self.mounts, self.peak_layers, self.graphics_warm
                    );
                    if let Some(secs) = std::env::var("PRISM_STRESS_HOLD")
                        .ok()
                        .and_then(|v| v.parse::<u64>().ok())
                    {
                        // Lets `footprint -p` inspect the torn-down process.
                        println!("native_stress: holding pid {}", std::process::id());
                        std::thread::sleep(std::time::Duration::from_secs(secs));
                    }
                    if !clean {
                        fail(format!(
                            "resources still held at the deadline: held {held}, {c:?}"
                        ));
                    }
                    if !self.native_ever {
                        fail("no native material was ever created".into());
                    }
                    if composing && self.peak_layers == 0 {
                        fail("overlapping glass never got its own layer".into());
                    }
                    // A released layer's drawables are IOSurfaces: those must
                    // be gone. (The GPU driver keeps freed memory "owned but
                    // unmapped" and returns it lazily: reported, not a leak.)
                    if let (Some(now), Some(warm)) = (graphics, self.graphics_warm)
                        && now.mapped_mb() > warm.mapped_mb() + MAX_MAPPED_GROWTH_MB
                    {
                        fail(format!(
                            "IOSurface + GPU memory grew from {warm:?} to {now:?}: \
                             native resources leak"
                        ));
                    }
                    if grown > MAX_GROWTH_MB {
                        fail(format!(
                            "footprint grew {grown:.1} MB: native resources leak"
                        ));
                    }
                    cx.defer(|cx| cx.quit());
                }
            }
            window.request_animation_frame();
            let c = *cx.prism().colors();
            div()
                .size_full()
                .relative()
                .bg(c.background.hsla())
                .children(children)
        }
    }

    /// The second window: two floating glass surfaces until it is closed.
    struct Second {
        shared: Rc<RefCell<Shared>>,
    }

    impl Render for Second {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let reduce = cx.prism().capabilities().accessibility.reduce_transparency;
            self.shared.borrow_mut().expected[1] = if reduce || !cfg!(feature = "gpui-fast") {
                0
            } else {
                2
            };
            window.request_animation_frame();
            let c = *cx.prism().colors();
            div()
                .size_full()
                .relative()
                .bg(c.background.hsla())
                .child(glass(("second", 0), Placement::Floating, 20., 20.))
                .child(glass(("second", 1), Placement::Floating, 220., 20.))
        }
    }

    pub fn run() {
        // A window that never gets frames (display asleep, locked session)
        // would wait forever: fail instead of hanging CI or the lab.
        std::thread::spawn(|| {
            std::thread::sleep(std::time::Duration::from_secs(180));
            eprintln!("native_stress: FAILED: no result after 180 s (is the display awake?)");
            std::process::exit(1);
        });
        gpui_kit::application().run(|cx: &mut App| {
            gpui_kit::init(cx);
            Prism::init(
                PrismSettings {
                    reduce_transparency: Some(false),
                    performance_policy: PerformancePolicy::VisualFidelity,
                    ..PrismSettings::default()
                },
                cx,
            );
            let shared = Rc::new(RefCell::new(Shared::default()));
            let options = shell::window_options("PRISM native stress", size(900.0, 520.0), cx);
            let s = shared.clone();
            cx.open_window(options, move |_, cx| {
                cx.new(|_| Stress {
                    frame: 0,
                    shared: s,
                    mounts: 0,
                    prev_count: 0,
                    footprint_warm: 0.0,
                    graphics_warm: None,
                    peak_layers: 0,
                    teardown_started: None,
                    released: None,
                    native_ever: false,
                })
            })
            .detach();
            let options = shell::window_options("PRISM native stress 2", size(480.0, 200.0), cx);
            let s = shared.clone();
            let second = cx.open_window(options, move |_, cx| cx.new(|_| Second { shared: s }));
            cx.spawn(async move |_| {
                if let Ok(handle) = second.await {
                    shared.borrow_mut().second = Some(handle.into());
                }
            })
            .detach();
            cx.activate(true);
        });
    }
}
