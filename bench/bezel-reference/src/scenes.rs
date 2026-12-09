//! The lab scenarios that use plain GPUI elements, with the geometry,
//! content and per-frame changes of `apps/lab/src/scenes.rs` on the Kit
//! stack (`--stack kit`). Kit-widget scenarios (`table`, `tree`, `editor`)
//! are not implemented.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnyElement, App, Context, Hsla, IntoElement, ParentElement as _, Render, ScrollHandle,
    ScrollStrategy, SharedString, Styled as _, UniformListScrollHandle, Window, canvas, div,
    point, prelude::*, px, rgb, size, uniform_list,
};

use crate::meter::Meter;
use crate::{Args, emit};

/// UI font: what GPUI Kit's theme names by default (`Theme::font_family`).
const UI_FONT: &str = ".SystemUIFont";
/// Monospaced font the Kit `logs` rows set explicitly.
const MONO_FONT: &str = "Menlo";
/// GPUI Kit's theme `font_size`, applied as the window rem size every frame.
const REM_SIZE: f32 = 16.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario {
    Idle,
    Startup,
    Dashboard,
    List,
    Logs,
    Scroll,
    Resize,
    Animation,
    Glass,
}

impl Scenario {
    pub const ALL: [Scenario; 9] = [
        Scenario::Idle,
        Scenario::Startup,
        Scenario::Dashboard,
        Scenario::List,
        Scenario::Logs,
        Scenario::Scroll,
        Scenario::Resize,
        Scenario::Animation,
        Scenario::Glass,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Scenario::Idle => "idle",
            Scenario::Startup => "startup",
            Scenario::Dashboard => "dashboard",
            Scenario::List => "list",
            Scenario::Logs => "logs",
            Scenario::Scroll => "scroll",
            Scenario::Resize => "resize",
            Scenario::Animation => "animation",
            Scenario::Glass => "glass",
        }
    }

    pub fn describe(self) -> &'static str {
        match self {
            Scenario::Idle => "dashboard shown, no redraws; CPU and power over 5 s",
            Scenario::Startup => "process start to first painted frame, then exit",
            Scenario::Dashboard => "48 stat cards and a 12-row activity list, redrawn every frame",
            Scenario::List => "100,000-row virtualized list, scrolled every frame",
            Scenario::Logs => "100,000-line monospaced log, scrolled every frame",
            Scenario::Scroll => "non-virtualized page of 400 cards, scrolled every frame",
            Scenario::Resize => "dashboard while the window is resized every frame",
            Scenario::Animation => "400 independently animated elements",
            Scenario::Glass => "6 emulated translucent panels over moving content",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|x| x.name() == s)
    }
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[(self.next() as usize) % items.len()]
    }
}

const SERVICES: &[&str] = &[
    "api", "auth", "billing", "search", "worker", "gateway", "cdn",
];
const ENVS: &[&str] = &["production", "staging", "preview", "dev"];
const LEVELS: &[&str] = &["TRACE", "DEBUG", "INFO", "INFO", "INFO", "WARN", "ERROR"];

fn log_lines(n: usize) -> Rc<Vec<SharedString>> {
    let mut rng = Rng(42);
    Rc::new(
        (0..n)
            .map(|i| {
                format!(
                    "12:{:02}:{:02}.{:03} {:<5} {:<8} request {} completed in {} ms (status {})",
                    (i / 3600) % 60,
                    (i / 60) % 60,
                    i % 1000,
                    rng.pick(LEVELS),
                    rng.pick(SERVICES),
                    rng.next() % 100_000,
                    rng.next() % 900,
                    [200, 201, 204, 304, 404, 500][(rng.next() % 6) as usize],
                )
                .into()
            })
            .collect(),
    )
}

/// GPUI Kit's default light theme (gpui-component 0.13 `default-theme.json`,
/// shadcn neutral scale).
#[derive(Clone, Copy)]
struct Palette {
    bg: Hsla,
    fg: Hsla,
    muted: Hsla,
    border: Hsla,
    accent: Hsla,
}

impl Palette {
    fn kit_light() -> Self {
        Palette {
            bg: rgb(0xffffff).into(),     // background: white
            fg: rgb(0x0a0a0a).into(),     // foreground: neutral-950
            muted: rgb(0x737373).into(),  // muted.foreground: neutral-500
            border: rgb(0xe5e5e5).into(), // border: neutral-200
            accent: rgb(0x171717).into(), // primary.background: neutral-900
        }
    }
}

pub struct Lab {
    args: Rc<Args>,
    meter: Rc<RefCell<Meter>>,
    frame: u64,
    done: bool,
    logs: Rc<Vec<SharedString>>,
    list_scroll: UniformListScrollHandle,
    page_scroll: ScrollHandle,
    display_hz: Option<u32>,
}

impl Lab {
    pub fn new(
        args: Rc<Args>,
        meter: Rc<RefCell<Meter>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let scenario = args.scenario;
        let logs = if matches!(scenario, Scenario::Logs | Scenario::List) {
            log_lines(100_000)
        } else {
            Rc::new(Vec::new())
        };
        if scenario == Scenario::Idle {
            Self::schedule_idle(cx);
        }
        Self {
            args,
            meter,
            frame: 0,
            done: false,
            logs,
            list_scroll: UniformListScrollHandle::new(),
            page_scroll: ScrollHandle::new(),
            display_hz: display_refresh_hz(window),
        }
    }

    /// Idle: after the first frame, wait 1 s, then sample CPU/power for 5 s
    /// without requesting any frame.
    fn schedule_idle(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let timer = cx.background_executor().clone();
            timer.timer(Duration::from_secs(1)).await;
            let a = crate::process::ProcessSample::now();
            let t = std::time::Instant::now();
            timer.timer(Duration::from_secs(5)).await;
            let b = crate::process::ProcessSample::now();
            let _ = this.update(cx, |lab, cx| {
                let first = lab
                    .meter
                    .borrow()
                    .first_frame
                    .map(|d| (crate::meter::ms(d) * 100.0).round() / 100.0);
                let record = serde_json::json!({
                    "display_hz": lab.display_hz,
                    "first_frame_ms": first,
                    "frames": lab.frame,
                    "process": crate::meter::process_delta(&a, &b, t.elapsed()),
                });
                emit(&lab.args, record);
                cx.quit();
            });
        })
        .detach();
    }

    /// Moves the scenario forward one step (scroll, resize...).
    fn step(&mut self, window: &mut Window) {
        let f = self.frame;
        match self.args.scenario {
            Scenario::List | Scenario::Logs => {
                let ix = ((f * 9) % 99_000) as usize;
                self.list_scroll.scroll_to_item(ix, ScrollStrategy::Top);
            }
            Scenario::Scroll => {
                let y = (f as f32 * 23.0) % 30_000.0;
                self.page_scroll.set_offset(point(px(0.), px(-y)));
            }
            Scenario::Resize => {
                let w = 1000. + ((f % 60) as f32 * 5.0);
                let h = 700. + ((f % 40) as f32 * 4.0);
                window.resize(size(px(w), px(h)));
            }
            _ => {}
        }
    }

    fn body(&mut self, p: Palette) -> AnyElement {
        match self.args.scenario {
            Scenario::Idle | Scenario::Startup | Scenario::Dashboard | Scenario::Resize => {
                dashboard(p, self.frame).into_any_element()
            }
            Scenario::List | Scenario::Logs => {
                let lines = self.logs.clone();
                let mono = self.args.scenario == Scenario::Logs;
                uniform_list("lab-list", lines.len(), move |range, _, _| {
                    range
                        .map(|i| row(mono, i, &lines[i], p))
                        .collect::<Vec<_>>()
                })
                .track_scroll(&self.list_scroll)
                .size_full()
                .into_any_element()
            }
            Scenario::Scroll => div()
                .id("lab-page")
                .size_full()
                .overflow_y_scroll()
                .track_scroll(&self.page_scroll)
                .p_4()
                .flex()
                .flex_col()
                .gap_2()
                .children((0..400).map(|i| card(p, i, self.frame)))
                .into_any_element(),
            Scenario::Animation => animation(p, self.frame).into_any_element(),
            Scenario::Glass => glass(p, self.frame).into_any_element(),
        }
    }

    fn finish(&mut self, cx: &mut Context<Self>) {
        if self.done {
            return;
        }
        self.done = true;
        let mut record = self.meter.borrow_mut().finish();
        record["display_hz"] = self.display_hz.into();
        // PRISM's material/composition diagnostics have no Bezel equivalent.
        record["composition"] = serde_json::Value::Null;
        emit(&self.args, record);
        cx.defer(|cx| cx.quit());
    }
}

impl Render for Lab {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.meter.borrow_mut().frame_started();
        // GPUI Kit's root sets the rem size from its theme every frame.
        window.set_rem_size(px(REM_SIZE));
        if self.frame > 0 {
            self.step(window);
        }
        let p = Palette::kit_light();
        let body = self.body(p);
        self.frame += 1;
        let scenario = self.args.scenario;
        let animate = !matches!(scenario, Scenario::Idle) && !self.done;
        if animate {
            window.request_animation_frame();
        }
        let meter = self.meter.clone();
        let entity = cx.entity().downgrade();
        div()
            .size_full()
            .font_family(UI_FONT)
            .bg(p.bg)
            .text_color(p.fg)
            .flex()
            .flex_col()
            .child(body)
            // Painted last: marks the end of the frame's paint phase.
            .child(
                canvas(
                    |_, _, _| {},
                    move |_, _, _, cx: &mut App| {
                        let complete = {
                            let mut m = meter.borrow_mut();
                            let done = m.frame_painted();
                            done || (scenario == Scenario::Startup && m.first_frame.is_some())
                        };
                        if complete
                            && scenario != Scenario::Idle
                            && let Some(lab) = entity.upgrade()
                        {
                            lab.update(cx, |lab, cx| lab.finish(cx));
                        }
                    },
                )
                .absolute()
                .size_0(),
            )
    }
}

fn row(mono: bool, i: usize, line: &SharedString, p: Palette) -> AnyElement {
    let base = div()
        .id(i)
        .h(px(22.))
        .px_3()
        .flex()
        .items_center()
        .gap_2()
        .border_b_1()
        .border_color(p.border);
    if mono {
        base.font_family(MONO_FONT)
            .text_sm()
            .child(line.clone())
            .into_any_element()
    } else {
        base.text_sm()
            .child(div().text_color(p.muted).child(format!("#{i}")))
            .child(line.clone())
            .into_any_element()
    }
}

fn card(p: Palette, i: usize, frame: u64) -> AnyElement {
    let value = format!("{}", (i as u64 * 37 + frame) % 10_000);
    div()
        .p_3()
        .rounded(px(10.))
        .border_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .text_sm()
                .text_color(p.muted)
                .child(format!("Metric {i}")),
        )
        .child(div().text_xl().child(value))
        .child(
            div()
                .text_xs()
                .text_color(p.accent)
                .child(format!("{}%", i % 9)),
        )
        .into_any_element()
}

fn dashboard(p: Palette, frame: u64) -> impl IntoElement {
    div()
        .size_full()
        .p_4()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_3()
                .children((0..48).map(|i| div().w(px(190.)).child(card(p, i, frame)))),
        )
        .child(div().flex().flex_col().children((0..12).map(|i| {
            div()
                .h(px(26.))
                .border_b_1()
                .border_color(p.border)
                .child(format!(
                    "deploy #{} · {} · {}",
                    frame + i,
                    SERVICES[i as usize % SERVICES.len()],
                    ENVS[i as usize % ENVS.len()]
                ))
        })))
}

fn animation(p: Palette, frame: u64) -> impl IntoElement {
    let t = frame as f32 / 60.0;
    div()
        .size_full()
        .relative()
        .children((0..400).map(move |i| {
            let fi = i as f32;
            let x = 600. + (t * 1.3 + fi * 0.37).sin() * (200. + fi % 7. * 40.);
            let y = 380. + (t * 0.9 + fi * 0.21).cos() * (140. + fi % 5. * 40.);
            let s = 10. + (t * 2.0 + fi).sin().abs() * 18.;
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .size(px(s))
                .rounded(px(s / 2.))
                .bg(if i % 3 == 0 { p.accent } else { p.muted })
                .opacity(0.4 + 0.6 * (t + fi).sin().abs())
        }))
}

fn stripes(p: Palette, frame: u64) -> impl IntoElement {
    let offset = (frame as f32 * 3.0) % 120.0;
    div()
        .absolute()
        .top(px(-offset))
        .left_0()
        .right_0()
        .flex()
        .flex_col()
        .children((0..20).map(move |i| {
            div()
                .h(px(60.))
                .bg(if i % 2 == 0 { p.accent } else { p.bg })
                .child(format!("content row {i}"))
        }))
}

/// Kit's emulated glass: translucent white panels with a border, no blur.
fn glass(p: Palette, frame: u64) -> impl IntoElement {
    let panels = (0..6).map(move |i| {
        let pos = (
            px(40. + (i % 3) as f32 * 400.),
            px(60. + (i / 3) as f32 * 340.),
        );
        let content = div()
            .size_full()
            .p_4()
            .child(format!("panel {i}"))
            .child(div().text_sm().child(format!("frame {frame}")));
        let panel = div()
            .size_full()
            .rounded(px(18.))
            .bg(gpui::hsla(0., 0., 1., 0.35))
            .border_1()
            .border_color(p.border)
            .child(content);
        div()
            .absolute()
            .left(pos.0)
            .top(pos.1)
            .w(px(360.))
            .h(px(300.))
            .child(panel)
    });
    div()
        .size_full()
        .relative()
        .overflow_hidden()
        .child(stripes(p, frame))
        .children(panels)
}

/// `NSScreen.maximumFramesPerSecond` of the window's screen.
#[cfg(target_os = "macos")]
fn display_refresh_hz(window: &Window) -> Option<u32> {
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSView;
    use raw_window_handle::RawWindowHandle;
    MainThreadMarker::new()?;
    let handle = raw_window_handle::HasWindowHandle::window_handle(window).ok()?;
    let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
        return None;
    };
    // SAFETY: an AppKit raw window handle holds the window's live content
    // NSView, valid while the GPUI window exists (it does for this call).
    let view: &NSView = unsafe { appkit.ns_view.cast::<NSView>().as_ref() };
    let screen = view.window()?.screen()?;
    u32::try_from(screen.maximumFramesPerSecond()).ok()
}

#[cfg(not(target_os = "macos"))]
fn display_refresh_hz(_window: &Window) -> Option<u32> {
    None
}
