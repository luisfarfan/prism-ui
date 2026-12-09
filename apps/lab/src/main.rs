//! PRISM Lab — a reproducible comparison of GPUI Kit and PRISM on the
//! `gpui-pre` and `gpui-fast` backends.
//!
//! One process measures one scenario on one stack and prints (or writes) a
//! JSON record. `scripts/lab.sh` builds both backends and runs every
//! variant several times; `scripts/lab_report.py` aggregates the records.
//!
//! ```text
//! prism-lab --scenario <name> [--stack kit|prism] [--warmup N] [--frames N]
//!           [--out FILE] [--display N] [--equivalent] [--policy P] [--hold S] [--smoke] [--list]
//! ```

mod meter;
mod scenes;

use std::cell::RefCell;
use std::io::Write as _;
use std::rc::Rc;
use std::time::Instant;

use prism_ui::gpui::{self, AppContext as _, size};
use prism_ui::prelude::*;

use crate::meter::Meter;
use crate::scenes::{Lab, Scenario, Stack};

pub struct Args {
    pub scenario: Scenario,
    pub stack: Stack,
    pub warmup: usize,
    pub frames: usize,
    pub out: Option<String>,
    /// Index into the app's displays (`--display`); `None` = main display.
    pub display: Option<usize>,
    /// Kit stack only: draw cards with the same element structure and
    /// visuals as PRISM's `Stat` (shadow, border, three text roles), so the
    /// PRISM-vs-Kit difference is PRISM's own cost, not richer visuals.
    pub equivalent: bool,
    /// PRISM performance policy (`--policy balanced|performance|fidelity`).
    pub policy: Option<String>,
    /// Seconds to keep rendering the scene, unmeasured, after the result is
    /// written (`--hold S`), announced by a `READY` line on stdout. The
    /// runner samples memory then, outside the measured frames.
    pub hold: f64,
}

fn parse_args() -> Args {
    let mut args = Args {
        scenario: Scenario::Dashboard,
        stack: Stack::Prism,
        warmup: 120,
        frames: 600,
        out: None,
        display: None,
        equivalent: false,
        policy: None,
        hold: 0.0,
    };
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--scenario" => {
                let s = it.next().unwrap_or_default();
                args.scenario = Scenario::from_name(&s).unwrap_or_else(|| {
                    eprintln!("unknown scenario {s}; see --list");
                    std::process::exit(2)
                });
            }
            "--stack" => {
                args.stack = match it.next().as_deref() {
                    Some("kit") => Stack::Kit,
                    _ => Stack::Prism,
                }
            }
            "--warmup" => args.warmup = it.next().and_then(|n| n.parse().ok()).unwrap_or(120),
            "--frames" => args.frames = it.next().and_then(|n| n.parse().ok()).unwrap_or(600),
            "--out" => args.out = it.next(),
            "--display" => args.display = it.next().and_then(|n| n.parse().ok()),
            "--equivalent" => args.equivalent = true,
            "--policy" => args.policy = it.next(),
            "--hold" => args.hold = it.next().and_then(|v| v.parse().ok()).unwrap_or(0.0),
            "--smoke" => {
                args.warmup = 5;
                args.frames = 30;
            }
            "--list" => {
                for s in Scenario::ALL {
                    println!("{:<10} {}", s.name(), s.describe());
                }
                std::process::exit(0);
            }
            "--help" | "-h" => {
                println!(
                    "prism-lab --scenario <name> [--stack kit|prism] [--warmup N] [--frames N] [--out FILE] [--display N] [--equivalent] [--policy P] [--hold S] [--smoke] [--list]"
                );
                std::process::exit(0);
            }
            _ => {}
        }
    }
    args
}

pub fn emit(args: &Args, mut record: serde_json::Value) {
    record["scenario"] = args.scenario.name().into();
    record["stack"] = match (args.stack, args.equivalent) {
        (Stack::Kit, true) => "kit-eq".into(),
        (stack, _) => stack.name().into(),
    };
    record["backend"] = prism_ui::platform::Backend::current().name().into();
    record["policy"] = args.policy.clone().into();
    record["os"] = std::env::consts::OS.into();
    record["arch"] = std::env::consts::ARCH.into();
    let line = record.to_string();
    match &args.out {
        Some(path) => {
            let mut f = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .expect("open --out file");
            writeln!(f, "{line}").expect("write --out file");
        }
        None => println!("{line}"),
    }
}

/// The display chosen with `--display`, if any.
fn lab_display(args: &Args, cx: &gpui::App) -> Option<gpui::DisplayId> {
    args.display
        .and_then(|i| cx.displays().get(i).map(|d| d.id()))
}

/// The window, centered on the display chosen with `--display`.
fn lab_bounds(
    args: &Args,
    window_size: gpui::Size<f32>,
    cx: &gpui::App,
) -> gpui::Bounds<gpui::Pixels> {
    gpui::Bounds::centered(lab_display(args, cx), window_size.map(gpui::px), cx)
}

/// Benchmark windows run at the display rate whatever the machine does:
/// GPUI otherwise caps inactive and Low Power windows at 30 fps and windows
/// under thermal pressure ("fair" or worse) at 60 fps, which would measure the
/// throttle instead of the stack. Same for every stack. The conditions each
/// run saw are still recorded (`conditions`).
fn unthrottled(mut options: gpui::WindowOptions) -> gpui::WindowOptions {
    options.inactive_frame_interval = None;
    options.low_power_frame_interval = None;
    options.thermal_frame_interval = None;
    options
}

fn main() {
    let started = Instant::now();
    let args = Rc::new(parse_args());
    let meter = Rc::new(RefCell::new(Meter::new(started, args.warmup, args.frames)));
    let window_size = size(1280., 820.);
    match args.stack {
        Stack::Prism => {
            #[allow(unused_mut)]
            let mut settings = PrismSettings::default();
            #[cfg(not(feature = "baseline-0-2"))]
            if let Some(p) = &args.policy {
                settings.performance_policy = match p.as_str() {
                    "performance" => PerformancePolicy::Performance,
                    "fidelity" => PerformancePolicy::VisualFidelity,
                    _ => PerformancePolicy::Balanced,
                };
            }
            prism_ui::run(settings, move |cx| {
                let mut options = prism_ui::window_options("PRISM Lab", window_size, cx);
                options.window_bounds = Some(gpui::WindowBounds::Windowed(lab_bounds(
                    &args,
                    window_size,
                    cx,
                )));
                options.display_id = lab_display(&args, cx);
                let options = unthrottled(options);
                #[cfg(not(feature = "baseline-0-2"))]
                prism_ui::open_window_with_options(options, cx, move |window, cx| {
                    cx.new(|cx| Lab::new(args, meter, window, cx))
                });
                // PRISM 0.2 has no `open_window_with_options`: the same
                // window and observers as its `open_window`.
                #[cfg(feature = "baseline-0-2")]
                {
                    use gpui_kit::TaskExt as _;
                    gpui_kit::open_window(options, cx, move |window, cx| {
                        window
                            .observe_window_appearance(|w, cx| Prism::sync_system(w, cx))
                            .detach();
                        Prism::sync_system(window, cx);
                        let view = cx.new(|cx| Lab::new(args, meter, window, cx));
                        view.update(cx, |_, cx| {
                            cx.observe_window_activation(window, |_, w, cx| {
                                Prism::sync_system(w, cx)
                            })
                            .detach();
                        });
                        view
                    })
                    .detach_and_log_err(cx);
                }
                cx.activate(true);
            });
        }
        Stack::Kit => {
            gpui_kit::application()
                .with_assets(gpui_kit::assets::AllAssets)
                .run(move |cx| {
                    gpui_kit::init(cx);
                    let bounds = lab_bounds(&args, window_size, cx);
                    // The same title bar as PRISM's windows (content under a
                    // transparent bar), so both stacks lay out the same area.
                    let options = unthrottled(gpui::WindowOptions {
                        titlebar: Some(gpui::TitlebarOptions {
                            title: Some("Kit Lab".into()),
                            appears_transparent: true,
                            traffic_light_position: Some(gpui::point(
                                gpui::px(18.0),
                                gpui::px(18.0),
                            )),
                        }),
                        window_bounds: Some(gpui::WindowBounds::Windowed(bounds)),
                        display_id: lab_display(&args, cx),
                        ..Default::default()
                    });
                    use gpui_kit::TaskExt as _;
                    gpui_kit::open_window(options, cx, move |window, cx| {
                        cx.new(|cx| Lab::new(args, meter, window, cx))
                    })
                    .detach_and_log_err(cx);
                    cx.activate(true);
                });
        }
    }
}
