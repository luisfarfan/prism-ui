//! Token playground: change brand, density, contrast and an application
//! defined visual language live, and compare SF Symbols with Lucide.

use prism_ui::gpui::{
    AnyElement, Context, IntoElement, ParentElement as _, Styled as _, Window, div, px,
};
use prism_ui::prelude::*;
use prism_ui::tokens::ControlShape;
use prism_ui::{CustomLanguage, Prism};

use crate::app::Gallery;
use crate::story::{heading, page, row, stack};

const BRANDS: [(&str, u32); 6] = [
    ("Default", 0),
    ("Indigo", 0x4F46E5),
    ("Teal", 0x0D9488),
    ("Amber", 0xD97706),
    ("Rose", 0xE11D48),
    ("Graphite", 0x52525B),
];

/// "Acme": Professional with square controls, tighter radii and a teal
/// brand, defined entirely by the app through `CustomLanguage`.
/// The "Acme" example language: Professional with squarer corners and a teal
/// accent.
pub fn acme() -> CustomLanguage {
    CustomLanguage::new(
        "Acme (custom)",
        VisualLanguage::Professional,
        |config, t| {
            let g = &mut t.geometry;
            g.control_shape = ControlShape::Rounded;
            g.control_radius = 3.0;
            g.radius_sm = 2.0;
            g.radius_md = 3.0;
            g.radius_lg = 4.0;
            g.card_radius = 4.0;
            if config.brand.is_none() {
                let dark = config.appearance.is_dark();
                t.colors.accent = Rgba::hex(if dark { 0x2DD4BF } else { 0x0F766E });
                t.colors.accent_text = t.colors.accent;
                t.colors.on_accent = Rgba::hex(if dark { 0x042F2E } else { 0xFFFFFF });
                t.colors.focus_ring = t.colors.accent.with_alpha(0.55);
            }
        },
    )
}

pub fn playground(g: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let prism = cx.prism();
    let settings = *prism.settings();
    let custom = prism.custom_language().map(|c| c.name().clone());
    let c = *prism.colors();
    let brand_ix = BRANDS
        .iter()
        .position(|(_, hex)| match settings.brand {
            None => *hex == 0,
            Some(b) => *hex != 0 && b.to_srgb_u32() == *hex,
        })
        .unwrap_or(0);
    let density_ix = match settings.density {
        Density::Compact => 0,
        Density::Regular => 1,
        Density::Comfortable => 2,
    };
    let contrast_ix = match settings.increase_contrast {
        None => 0,
        Some(false) => 1,
        Some(true) => 2,
    };

    let controls = Card::new("pg-controls")
        .title("Tokens")
        .subtitle("Every change re-resolves the token set and re-themes GPUI Kit widgets.")
        .child(
            stack(14.)
                .child(labeled(
                    "Brand seed",
                    None,
                    SegmentedControl::new("pg-brand")
                        .options(BRANDS.map(|(n, _)| n))
                        .selected(brand_ix)
                        .on_select(Gallery::on(cx, |_, ix: usize, _, cx| {
                            let hex = BRANDS[ix].1;
                            Prism::update(cx, |s| s.brand = (hex != 0).then(|| Rgba::hex(hex)));
                        })),
                    cx,
                ))
                .child(labeled(
                    "Density",
                    None,
                    SegmentedControl::new("pg-density")
                        .options(["Compact", "Regular", "Comfortable"])
                        .selected(density_ix)
                        .on_select(Gallery::on(cx, |_, ix: usize, _, cx| {
                            let d = [Density::Compact, Density::Regular, Density::Comfortable][ix];
                            Prism::update(cx, |s| s.density = d);
                        })),
                    cx,
                ))
                .child(labeled(
                    "Contrast",
                    None,
                    SegmentedControl::new("pg-contrast")
                        .options(["System", "Standard", "High"])
                        .selected(contrast_ix)
                        .on_select(Gallery::on(cx, |_, ix: usize, _, cx| {
                            let v = [None, Some(false), Some(true)][ix];
                            Prism::update(cx, |s| s.increase_contrast = v);
                        })),
                    cx,
                ))
                .child(labeled(
                    "Custom language",
                    None,
                    row()
                        .gap(px(8.))
                        .child(
                            Button::new("pg-acme", "Apply “Acme”")
                                .tonal()
                                .on_click(|_, _, cx| Prism::set_custom_language(cx, Some(acme()))),
                        )
                        .child(
                            Button::new("pg-acme-off", "Remove")
                                .ghost()
                                .on_click(|_, _, cx| Prism::set_custom_language(cx, None)),
                        )
                        .child(Text::secondary(match &custom {
                            Some(name) => format!("Active: {name}"),
                            None => format!("Active: {}", settings.language.name()),
                        })),
                    cx,
                )),
        );

    let preview = Card::new("pg-preview").title("Live preview").child(
        stack(14.)
            .child(
                row()
                    .gap(px(8.))
                    .child(Button::new("pg-p", "Primary").primary())
                    .child(Button::new("pg-t", "Tonal").tonal())
                    .child(Button::new("pg-o", "Outline").outline())
                    .child(Badge::new("Live").status(Status::Success).dot())
                    .child(Chip::new("pg-chip", "Filter").selected(true)),
            )
            .child(
                row()
                    .gap(px(12.))
                    .child(
                        div()
                            .w(px(220.))
                            .child(Stat::new("pg-stat", "Deploys", "1,284").delta("+12%", true)),
                    )
                    .child(
                        stack(6.)
                            .child(Text::new("Body text on the background"))
                            .child(Text::secondary("Secondary text"))
                            .child(Text::new(format!(
                                "accent {} · on-accent contrast {:.1}:1",
                                c.accent.to_hex(),
                                c.accent.contrast(c.on_accent)
                            ))),
                    ),
            ),
    );

    let symbols = [
        ("magnifyingglass", IconName::Search),
        ("gearshape", IconName::Settings),
        ("folder", IconName::Folder),
        ("bell", IconName::Bell),
        ("trash", IconName::Trash),
        ("star.fill", IconName::Star),
        ("person.crop.circle", IconName::CircleUser),
        ("chart.bar", IconName::ChartBar),
    ];
    let available =
        prism_ui::platform::sf_symbol("star.fill", 16.0, 0.0, [0., 0., 0., 1.], 1.0).is_some();
    let icons = Card::new("pg-icons")
        .title("SF Symbols (optional) vs Lucide")
        .subtitle(if available {
            "Top: SF Symbols drawn by macOS at runtime (never bundled). Bottom: Lucide, PRISM's default on every platform."
        } else {
            "SF Symbols are only available on macOS; both rows show the Lucide fallback here."
        })
        .child(
            stack(12.)
                .child(row().gap(px(18.)).children(
                    symbols.map(|(name, fallback)| Symbol::new(name, fallback).size(20.)),
                ))
                .child(row().gap(px(18.)).children(symbols.map(|(_, icon)| Icon::new(icon).size(20.)))),
        );

    let _ = g;
    page(
        "Token Playground",
        "Change the inputs of token generation and watch every component follow. A custom language starts from a built-in one and edits its resolved tokens; nothing in PRISM is forked.",
        vec![
            controls.into_any_element(),
            preview.into_any_element(),
            heading("Icons", None),
            icons.into_any_element(),
        ],
    )
}
