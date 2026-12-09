//! Bezel GPUI reference variant for the PRISM performance lab.
//!
//! Experimental reference only: a standalone binary, never a PRISM
//! dependency. It mirrors `apps/lab` (`prism-lab --stack kit`) with plain
//! Bezel GPUI elements so that its JSON records can be compared line for line.
//!
//! ```text
//! lab-bezel --scenario <name> [--warmup N] [--frames N] [--out FILE]
//!           [--display N] [--smoke] [--list]
//! ```
//!
//! `--stack` is accepted and ignored. A scenario this reference does not
//! implement (the Kit-widget scenarios `table`, `tree`, `editor`, or any
//! unknown name) exits with status 3 and prints nothing.

mod meter;
mod process;
mod scenes;

use std::cell::RefCell;
use std::io::Write as _;
use std::rc::Rc;
use std::time::Instant;

use gpui::{App, AppContext as _, Bounds, DisplayId, Pixels, Size, WindowBounds, WindowOptions, px, size};

use crate::meter::Meter;
use crate::scenes::{Lab, Scenario};

pub struct Args {
    pub scenario: Scenario,
    pub warmup: usize,
    pub frames: usize,
    pub out: Option<String>,
    /// Index into the app's displays (`--display`); `None` = main display.
    pub display: Option<usize>,
}

/// Exit status for a scenario this reference does not implement.
const UNSUPPORTED: i32 = 3;

fn parse_args() -> Args {
    let mut args = Args {
        scenario: Scenario::Dashboard,
        warmup: 120,
        frames: 600,
        out: None,
        display: None,
    };
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--scenario" => {
                let s = it.next().unwrap_or_default();
                args.scenario = Scenario::from_name(&s)
                    .unwrap_or_else(|| std::process::exit(UNSUPPORTED));
            }
            "--stack" => {
                let _ = it.next();
            }
            "--warmup" => args.warmup = it.next().and_then(|n| n.parse().ok()).unwrap_or(120),
            "--frames" => args.frames = it.next().and_then(|n| n.parse().ok()).unwrap_or(600),
            "--out" => args.out = it.next(),
            "--display" => args.display = it.next().and_then(|n| n.parse().ok()),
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
                    "lab-bezel --scenario <name> [--warmup N] [--frames N] [--out FILE] [--display N] [--smoke] [--list]"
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
    record["stack"] = "bezel".into();
    record["backend"] = "bezel-gpui".into();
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
fn lab_display(args: &Args, cx: &App) -> Option<DisplayId> {
    args.display.and_then(|i| cx.displays().get(i).map(|d| d.id()))
}

/// The window, centered on the display chosen with `--display`.
fn lab_bounds(args: &Args, window_size: Size<f32>, cx: &App) -> Bounds<Pixels> {
    Bounds::centered(lab_display(args, cx), window_size.map(px), cx)
}

fn main() {
    let started = Instant::now();
    let args = Rc::new(parse_args());
    let meter = Rc::new(RefCell::new(Meter::new(started, args.warmup, args.frames)));
    let window_size = size(1280., 820.);
    gpui_platform::application().run(move |cx: &mut App| {
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(lab_bounds(&args, window_size, cx))),
            display_id: lab_display(&args, cx),
            ..Default::default()
        };
        cx.open_window(options, move |window, cx| {
            cx.new(|cx| Lab::new(args, meter, window, cx))
        })
        .expect("open window");
        cx.activate(true);
    });
}
