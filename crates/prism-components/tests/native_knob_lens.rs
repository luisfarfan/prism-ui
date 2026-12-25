//! The knob lens on a real macOS window: a held switch knob, segmented
//! indicator or slider knob becomes one native glass material, the control still changes
//! its value, and the glass is released once the knob rests.
//!
//! Needs a desktop session (it opens a real window), so it is not part of
//! the default test run: `cargo test -p prism-components --test native_knob_lens`.
//! It prints a line when each press begins and holds it for two seconds, so
//! a script can capture the window while the knob is glass.
fn main() {
    #[cfg(target_os = "macos")]
    knob_lens::run();
    #[cfg(not(target_os = "macos"))]
    println!("native_knob_lens: skipped; native materials are macOS-only");
}

#[cfg(target_os = "macos")]
mod knob_lens {
    use std::time::{Duration, Instant};

    use gpui_kit::{
        App, AppContext, Context, Entity, IntoElement, Modifiers, MouseButton, MouseDownEvent,
        MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, PlatformInput, Point, Render, Styled,
        Window, div, point, px, size,
    };
    use prism_components::{
        ActivePrism, Prism, PrismSettings, SegmentedControl, Slider, Switch, ToHsla, diagnostics,
        kit::SliderState, shell,
    };
    use prism_materials::{Material, Placement, Realization, SurfaceRole};
    use prism_tokens::VisualLanguage;

    fn fail(msg: String) -> ! {
        eprintln!("native_knob_lens: FAILED: {msg}");
        std::process::exit(1);
    }

    /// What the script does next, in order.
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Step {
        Rest,
        HoldSwitch,
        ReleaseSwitch,
        HoldSegment,
        ReleaseSegment,
        DragSlider,
        ReleaseSlider,
        Done,
    }

    struct Controls {
        on: bool,
        selected: usize,
        level: Entity<SliderState>,
        step: Step,
        since: Instant,
        native: bool,
    }

    const SWITCH: (f32, f32) = (60.0, 60.0);
    const SEGMENTS: (f32, f32, f32) = (60.0, 130.0, 360.0);
    const SLIDER: (f32, f32, f32) = (60.0, 200.0, 360.0);
    const HOLD: Duration = Duration::from_secs(2);
    const SETTLE: Duration = Duration::from_millis(1500);

    fn press(window: &mut Window, cx: &mut App, at: Point<Pixels>, down: bool) {
        let event = if down {
            PlatformInput::MouseDown(MouseDownEvent {
                button: MouseButton::Left,
                position: at,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            })
        } else {
            PlatformInput::MouseUp(MouseUpEvent {
                button: MouseButton::Left,
                position: at,
                modifiers: Modifiers::default(),
                click_count: 1,
            })
        };
        window.dispatch_event(event, cx);
    }

    fn drag(window: &mut Window, cx: &mut App, at: Point<Pixels>) {
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: at,
                pressed_button: Some(MouseButton::Left),
                modifiers: Modifiers::default(),
            }),
            cx,
        );
    }

    impl Controls {
        fn go(&mut self, step: Step) {
            self.step = step;
            self.since = Instant::now();
        }

        /// The glass materials the window should hold while a knob is held.
        fn expect_lens(&self, held: bool, what: &str) {
            let c = diagnostics::composition();
            let want = usize::from(held && self.native);
            if c.materials != want {
                fail(format!("{what}: expected {want} glass material(s), {c:?}"));
            }
        }
    }

    impl Render for Controls {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            window.request_animation_frame();
            let switch_at = point(px(SWITCH.0 + 20.0), px(SWITCH.1 + 12.0));
            // The last of three segments.
            let segment_at = point(
                px(SEGMENTS.0 + SEGMENTS.2 * 5.0 / 6.0),
                px(SEGMENTS.1 + 14.0),
            );
            // A share of the slider's travel: its track less one knob.
            let knob = cx.prism().tokens().geometry.slider_knob_width;
            let slider_at = move |share: f32| {
                point(
                    px(SLIDER.0 + knob / 2.0 + (SLIDER.2 - knob) * share),
                    px(SLIDER.1 + 12.0),
                )
            };
            let waited = self.since.elapsed();
            match self.step {
                Step::Rest if waited > SETTLE => {
                    self.expect_lens(false, "at rest");
                    window.defer(cx, move |window, cx| press(window, cx, switch_at, true));
                    println!("native_knob_lens: holding switch");
                    self.go(Step::HoldSwitch);
                }
                Step::HoldSwitch if waited > HOLD => {
                    self.expect_lens(true, "switch held");
                    if self.on {
                        fail("the switch changed before the press ended".into());
                    }
                    window.defer(cx, move |window, cx| press(window, cx, switch_at, false));
                    self.go(Step::ReleaseSwitch);
                }
                Step::ReleaseSwitch if waited > SETTLE => {
                    if !self.on {
                        fail("releasing the switch did not turn it on".into());
                    }
                    self.expect_lens(false, "switch at rest again");
                    window.defer(cx, move |window, cx| press(window, cx, segment_at, true));
                    println!("native_knob_lens: holding segment");
                    self.go(Step::HoldSegment);
                }
                Step::HoldSegment if waited > HOLD => {
                    self.expect_lens(true, "segment held");
                    window.defer(cx, move |window, cx| press(window, cx, segment_at, false));
                    self.go(Step::ReleaseSegment);
                }
                Step::ReleaseSegment if waited > SETTLE => {
                    if self.selected != 2 {
                        fail(format!("releasing the segment selected {}", self.selected));
                    }
                    self.expect_lens(false, "segment at rest again");
                    window.defer(cx, move |window, cx| {
                        press(window, cx, slider_at(0.75), true);
                        // The first moves begin the drag; the last sets the value.
                        for share in [0.7, 0.5, 0.25] {
                            drag(window, cx, slider_at(share));
                        }
                    });
                    println!("native_knob_lens: holding slider");
                    self.go(Step::DragSlider);
                }
                Step::DragSlider if waited > HOLD => {
                    self.expect_lens(true, "slider held");
                    window.defer(cx, move |window, cx| {
                        press(window, cx, slider_at(0.25), false)
                    });
                    self.go(Step::ReleaseSlider);
                }
                Step::ReleaseSlider if waited > SETTLE => {
                    let level = self.level.read(cx).value().end();
                    if (level - 25.0).abs() > 1.0 {
                        fail(format!(
                            "dragging the slider to a quarter left it at {level}"
                        ));
                    }
                    self.expect_lens(false, "slider at rest again");
                    let c = diagnostics::composition();
                    if c.pending_release != 0 {
                        fail(format!("the lens was not released: {c:?}"));
                    }
                    println!(
                        "native_knob_lens: ok, native lens {}, switch on, segment 2 selected, slider at {level}, nothing held at rest",
                        self.native
                    );
                    self.go(Step::Done);
                    cx.defer(|cx| cx.quit());
                }
                _ => {}
            }
            let c = *cx.prism().colors();
            let this = cx.entity().downgrade();
            let on_switch = {
                let this = this.clone();
                move |on: bool, _: &mut Window, cx: &mut App| {
                    let _ = this.update(cx, |controls, cx| {
                        controls.on = on;
                        cx.notify();
                    });
                }
            };
            let on_segment = move |ix: usize, _: &mut Window, cx: &mut App| {
                let _ = this.update(cx, |controls, cx| {
                    controls.selected = ix;
                    cx.notify();
                });
            };
            div()
                .size_full()
                .bg(c.background.hsla())
                .child(
                    div().absolute().left(px(SWITCH.0)).top(px(SWITCH.1)).child(
                        Switch::new("switch")
                            .accessibility_label("Wi-Fi")
                            .checked(self.on)
                            .on_change(on_switch),
                    ),
                )
                .child(
                    div()
                        .absolute()
                        .left(px(SEGMENTS.0))
                        .top(px(SEGMENTS.1))
                        .w(px(SEGMENTS.2))
                        .child(
                            SegmentedControl::new("segments")
                                .options(["Day", "Week", "Month"])
                                .selected(self.selected)
                                .full_width()
                                .on_select(on_segment),
                        ),
                )
                .child(
                    div()
                        .absolute()
                        .left(px(SLIDER.0))
                        .top(px(SLIDER.1))
                        .w(px(SLIDER.2))
                        .child(Slider::new(&self.level).accessibility_label("Level")),
                )
        }
    }

    pub fn run() {
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(120));
            eprintln!("native_knob_lens: FAILED: no result after 120 s (is the display awake?)");
            std::process::exit(1);
        });
        gpui_kit::application().run(|cx: &mut App| {
            gpui_kit::init(cx);
            Prism::init(
                PrismSettings {
                    reduce_transparency: Some(false),
                    ..PrismSettings::default().language(VisualLanguage::LiquidGlass)
                },
                cx,
            );
            let native = matches!(
                cx.prism()
                    .resolve_material(
                        Material::ClearGlass,
                        SurfaceRole::Hud,
                        Placement::Floating,
                        None
                    )
                    .realization,
                Realization::NativeGlass { .. }
            ) && cx.prism().capabilities().window_composition;
            let options = shell::window_options("PRISM knob lens", size(480.0, 280.0), cx);
            cx.open_window(options, move |_, cx| {
                let level = cx.new(|_| SliderState::new().default_value(50.));
                cx.new(|_| Controls {
                    on: false,
                    selected: 0,
                    level,
                    step: Step::Rest,
                    since: Instant::now(),
                    native,
                })
            })
            .detach();
            cx.activate(true);
        });
    }
}
