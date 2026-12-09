//! PRISM Lab — a reproducible comparison of GPUI Kit and PRISM on the
//! `gpui-pre` and `gpui-fast` backends.
//!
//! One process measures one scenario on one stack and prints (or writes) a
//! JSON record. `scripts/lab.sh` builds both backends and runs every
//! variant several times; `scripts/lab_report.py` aggregates the records.
//!
//! ```text
//! prism-lab --scenario <name> [--stack kit|prism] [--warmup N] [--frames N]
//!           [--out FILE] [--smoke] [--list]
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
}

fn parse_args() -> Args {
    let mut args = Args {
        scenario: Scenario::Dashboard,
        stack: Stack::Prism,
        warmup: 120,
        frames: 600,
        out: None,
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
                    "prism-lab --scenario <name> [--stack kit|prism] [--warmup N] [--frames N] [--out FILE] [--smoke] [--list]"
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
    record["stack"] = args.stack.name().into();
    record["backend"] = prism_ui::platform::Backend::current().name().into();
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

fn main() {
    let started = Instant::now();
    let args = Rc::new(parse_args());
    let meter = Rc::new(RefCell::new(Meter::new(started, args.warmup, args.frames)));
    let window_size = size(1280., 820.);
    match args.stack {
        Stack::Prism => {
            let settings = PrismSettings::default();
            prism_ui::run(settings, move |cx| {
                prism_ui::open_window("PRISM Lab", window_size, cx, move |window, cx| {
                    cx.new(|cx| Lab::new(args, meter, window, cx))
                });
                cx.activate(true);
            });
        }
        Stack::Kit => {
            gpui_kit::application()
                .with_assets(gpui_kit::assets::AllAssets)
                .run(move |cx| {
                    gpui_kit::init(cx);
                    let bounds = gpui::Bounds::centered(None, window_size.map(gpui::px), cx);
                    let options = gpui::WindowOptions {
                        window_bounds: Some(gpui::WindowBounds::Windowed(bounds)),
                        ..Default::default()
                    };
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
