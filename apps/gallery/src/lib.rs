//! PRISM Gallery — the native component explorer for PRISM UI.
//!
//! ```text
//! prism-gallery [--page <slug>] [--language liquid-glass|material-expressive|professional|minimal]
//!               [--mode system|light|dark] [--ambient ember|night|wine|moss] [--backdrop] [--bench]
//!               [--custom-language acme] [--demo-overlay popover|menu|palette|hud|tooltip]
//!               [--scroll <points>] [--open <place>] [--inspector] [--collapsed]
//!               [--size <width>x<height>]
//! ```
//!
//! Everything from `--custom-language` on exists to capture evidence without
//! input automation.
//! ```text
//! ```

pub mod app;
mod backdrop;
mod brand;
mod data;
mod pages;
mod story;

use std::sync::OnceLock;
use std::time::Instant;

use prism_ui::gpui::{AppContext as _, size};
use prism_ui::prelude::*;

static STARTED: OnceLock<Instant> = OnceLock::new();

pub fn started() -> Instant {
    *STARTED.get_or_init(Instant::now)
}

struct Args {
    page: app::Page,
    language: Option<VisualLanguage>,
    mode: ColorMode,
    backdrop: bool,
    bench: bool,
    acme: bool,
    ambient: Option<prism_ui::tokens::Rgba>,
    size: Option<prism_ui::gpui::Size<f32>>,
}

/// The ambient tints the Gallery offers, by slug.
pub(crate) const AMBIENTS: [(&str, prism_ui::tokens::Rgba); 4] = [
    ("ember", prism_ui::tokens::Rgba::hex(0xB8860B)),
    ("night", prism_ui::tokens::Rgba::hex(0x2B3A8C)),
    ("wine", prism_ui::tokens::Rgba::hex(0x8C2B4A)),
    ("moss", prism_ui::tokens::Rgba::hex(0x3F7D4E)),
];

fn parse_args() -> Args {
    let mut args = Args {
        page: app::Page::Overview,
        language: None,
        mode: ColorMode::System,
        backdrop: false,
        bench: false,
        acme: false,
        ambient: None,
        size: None,
    };
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--page" => {
                if let Some(p) = it.next().and_then(|s| app::Page::from_slug(&s)) {
                    args.page = p;
                }
            }
            "--language" => args.language = it.next().and_then(|s| VisualLanguage::from_slug(&s)),
            "--mode" => {
                args.mode = match it.next().as_deref() {
                    Some("light") => ColorMode::Light,
                    Some("dark") => ColorMode::Dark,
                    _ => ColorMode::System,
                }
            }
            "--ambient" => {
                let slug = it.next().unwrap_or_default();
                args.ambient = AMBIENTS.iter().find(|a| a.0 == slug).map(|a| a.1);
            }
            "--backdrop" => args.backdrop = true,
            "--bench" => args.bench = true,
            "--custom-language" => args.acme = it.next().as_deref() == Some("acme"),
            "--scroll" => {
                if let Some(offset) = it.next().and_then(|s| s.parse().ok()) {
                    let _ = app::START_SCROLL.set(offset);
                }
            }
            "--open" => {
                if let Some(place) = it.next().and_then(|s| s.parse().ok()) {
                    let _ = app::START_OPEN.set(place);
                }
            }
            "--inspector" => {
                let _ = app::START_INSPECTOR.set(());
            }
            "--collapsed" => {
                let _ = app::START_COLLAPSED.set(());
            }
            "--size" => {
                if let Some((w, h)) = it.next().and_then(|s| {
                    let (w, h) = s.split_once('x')?;
                    Some((w.parse().ok()?, h.parse().ok()?))
                }) {
                    args.size = Some(size(w, h));
                }
            }
            "--demo-overlay" => {
                if let Some(kind) = it.next() {
                    let _ = app::DEMO_OVERLAY.set(kind);
                }
            }
            "--help" | "-h" => {
                println!(
                    "prism-gallery [--page <slug>] [--language <slug>] [--mode system|light|dark] [--ambient ember|night|wine|moss] [--backdrop] [--bench] [--custom-language acme] [--demo-overlay <kind>] [--scroll <points>] [--open <place>] [--inspector] [--collapsed] [--size <width>x<height>]"
                );
                println!(
                    "pages: {}",
                    app::Page::all()
                        .map(|p| p.slug())
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                std::process::exit(0);
            }
            _ => {}
        }
    }
    args
}

/// Parses the command line and runs the Gallery.
pub fn run() {
    started();
    let args = parse_args();
    let mut settings = PrismSettings::default().color_mode(args.mode);
    if let Some(l) = args.language {
        settings = settings.language(l);
    }
    settings.ambient = args.ambient;
    let (page, bench, with_backdrop, acme) = (args.page, args.bench, args.backdrop, args.acme);
    let window_size = args.size.unwrap_or(size(1320., 860.));
    // The Diagnostics page lists every surface, GPUI fills included.
    prism_ui::diagnostics::set_detailed(true);
    prism_ui::run(settings, move |cx| {
        app::bind_keys(cx);
        if acme {
            Prism::set_custom_language(cx, Some(pages::acme()));
        }
        if with_backdrop {
            backdrop::open(cx);
        }
        prism_ui::open_window("PRISM Gallery", window_size, cx, move |window, cx| {
            cx.new(|cx| app::Gallery::new(page, bench, window, cx))
        });
        cx.activate(true);
    });
}
