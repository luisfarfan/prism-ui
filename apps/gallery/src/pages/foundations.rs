//! Foundations: overview, tokens, motion, materials and diagnostics.

use prism_ui::gpui::{
    AnyElement, Context, IntoElement, ParentElement, PathBuilder, SharedString, Styled, Window,
    canvas, div, point, px,
};
use prism_ui::prelude::*;
use prism_ui::tokens::{TonalPalette, Weight};

use crate::app::{Gallery, Page};
use crate::story::{code_block, heading, kv, page, row, stack, story};

pub fn overview(_: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let prism = cx.prism();
    let caps = prism.capabilities().clone();
    let language = prism.language();
    let sidebar = prism.resolve_material(
        prism.default_material(SurfaceRole::Sidebar),
        SurfaceRole::Sidebar,
        Placement::Anchored,
        None,
    );
    let tile = |page: Page, title: &'static str, body: &'static str| {
        // The whole card is the target, so it needs no button inside.
        div()
            .id(SharedString::from(format!("tile-hit-{}", page.slug())))
            .role(gpui_kit::Role::Link)
            .aria_label(title)
            .cursor_pointer()
            .on_click(Gallery::click(cx, move |g, _, _| g.page = page))
            .child(
                Card::new(SharedString::from(format!("tile-{}", page.slug()))).child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .child(Icon::new(page.icon()).size(22.).tone(Tone::Accent))
                        .child(Text::headline(title))
                        .child(Text::secondary(body)),
                ),
            )
    };
    page(
        "PRISM UI",
        "A native, adaptive design system for GPUI. One typed Rust API, four visual languages and an Adaptive Material Engine that uses real platform materials — and says so honestly when it can't.",
        vec![
            Banner::new(
                if sidebar.realization.is_liquid_glass() {
                    Status::Success
                } else {
                    Status::Info
                },
                format!(
                    "{} · sidebar resolves to {}",
                    language.name(),
                    sidebar.realization.label()
                ),
            )
            .message(sidebar.reason.explain())
            .into_any_element(),
            Grid::new("tiles", 260.)
                .child(tile(
                    Page::Materials,
                    "Materials",
                    "Liquid Glass, vibrancy and honest fallbacks, side by side.",
                ))
                .child(tile(
                    Page::Colors,
                    "Tokens",
                    "OKLCH palettes, WCAG-checked schemes, type, shape and elevation.",
                ))
                .child(tile(
                    Page::Motion,
                    "Motion",
                    "Springs and curves per language, with Reduce Motion built in.",
                ))
                .child(tile(
                    Page::Buttons,
                    "Components",
                    "Controls on GPUI Kit behaviors with PRISM presentation.",
                ))
                .child(tile(
                    Page::Dashboard,
                    "Applications",
                    "Launcher, operations, runs, workspace, vault and settings.",
                ))
                .child(tile(
                    Page::Diagnostics,
                    "Diagnostics",
                    "What this machine supports and how PRISM adapts.",
                ))
                .into_any_element(),
            heading(
                "Quick start",
                Some("Add the facade crate and open a window."),
            ),
            code_block(
                r#"
prism_ui::run(PrismSettings::default().language(VisualLanguage::LiquidGlass), |cx| {
    prism_ui::open_window("My App", size(1100., 720.), cx, |window, cx| cx.new(|cx| MyApp::new(window, cx)));
});

// In a view:
AppShell::new()
    .sidebar(Sidebar::new("nav").section(SidebarSection::new("Library").item(SidebarItem::new("home", "Home", IconName::House))))
    .toolbar(Toolbar::new("bar").title(Text::headline("Home")))
    .content(Card::new("welcome").title("Welcome").child(Button::new("go", "Get started").primary()))
"#,
                cx,
            ),
            heading("This machine", None),
            Card::new("overview-caps")
                .child(kv(
                    "Operating system",
                    Text::new(format!(
                        "{} {} ({})",
                        caps.os.name(),
                        caps.os_version.map(|v| v.to_string()).unwrap_or_default(),
                        caps.arch
                    )),
                ))
                .child(kv(
                    "Native Liquid Glass",
                    Badge::new(if caps.liquid_glass {
                        "Available"
                    } else {
                        "Unavailable"
                    })
                    .status(if caps.liquid_glass {
                        Status::Success
                    } else {
                        Status::Neutral
                    }),
                ))
                .child(kv(
                    "Native vibrancy",
                    Badge::new(if caps.vibrancy {
                        "Available"
                    } else {
                        "Unavailable"
                    })
                    .status(if caps.vibrancy {
                        Status::Success
                    } else {
                        Status::Neutral
                    }),
                ))
                .child(kv(
                    "Window background",
                    Text::mono(format!("{:?}", prism.window_background())),
                ))
                .into_any_element(),
        ],
    )
}

fn swatch(name: &str, color: Rgba, on: Rgba, cx: &Context<Gallery>) -> AnyElement {
    let c = *cx.prism().colors();
    let ratio = on.contrast(color);
    div()
        .w(px(148.))
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .h(px(56.))
                .rounded(px(cx.prism().tokens().geometry.radius_sm))
                .bg(color.hsla())
                .border_1()
                .border_color(c.border.hsla())
                .flex()
                .items_end()
                .p(px(6.))
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(on.with_alpha(1.0).hsla())
                        .child(format!("{ratio:.1}:1")),
                ),
        )
        .child(
            Text::new(name.to_string())
                .role(TextRole::Footnote)
                .weight(Weight::MEDIUM),
        )
        .child(
            Text::new(color.to_hex())
                .role(TextRole::Caption)
                .tone(Tone::Tertiary),
        )
        .into_any_element()
}

pub fn colors(_: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let prism = cx.prism();
    let c = *prism.colors();
    let named = c.named();
    let config = prism.tokens().config;
    let brand = config
        .brand
        .unwrap_or_else(|| config.language.default_brand(config.appearance));
    let palette = TonalPalette::from_seed(brand);
    let neutral = palette.neutral(0.012);
    let tones = [
        0.0, 10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0, 95.0, 99.0, 100.0,
    ];
    let strip = |p: TonalPalette, label: &str| {
        stack(6.)
            .child(
                Text::new(label.to_string())
                    .role(TextRole::Footnote)
                    .tone(Tone::Secondary),
            )
            .child(
                div()
                    .flex()
                    .rounded(px(8.))
                    .overflow_hidden()
                    .children(tones.iter().map(|t| {
                        let col = p.tone(*t);
                        div()
                            .flex_1()
                            .h(px(44.))
                            .bg(col.hsla())
                            .flex()
                            .items_end()
                            .justify_center()
                            .pb(px(4.))
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(prism_ui::tokens::on_color(col).hsla())
                                    .child(format!("{}", *t as i32)),
                            )
                    })),
            )
    };
    page(
        "Color",
        "Semantic colors are generated from a brand seed in OKLCH and verified against WCAG contrast for every language, appearance and contrast level (see the prism-tokens test suite). Each swatch shows its contrast with primary text.",
        vec![
            heading(
                "Tonal palettes",
                Some("Perceptually uniform tones from the brand seed and its neutral."),
            ),
            strip(palette, &format!("Brand {}", brand.to_hex())).into_any_element(),
            strip(neutral, "Neutral").into_any_element(),
            heading(
                "Semantic roles",
                Some(
                    "What components actually use. Never hard-code colors in apps; use these roles.",
                ),
            ),
            div()
                .flex()
                .flex_wrap()
                .gap(px(16.))
                .children(named.into_iter().map(|(n, col)| {
                    let on = if col.a < 0.5 {
                        c.text
                    } else if col.over(c.background).is_dark() {
                        Rgba::WHITE
                    } else {
                        Rgba::BLACK
                    };
                    swatch(n, col.over(c.background), on, cx)
                }))
                .into_any_element(),
            heading("Status", None),
            row()
                .children(
                    Status::ALL
                        .iter()
                        .map(|s| Badge::new(s.name()).status(*s).dot()),
                )
                .children(
                    Status::ALL
                        .iter()
                        .map(|s| Badge::new(s.name()).status(*s).solid()),
                )
                .into_any_element(),
        ],
    )
}

pub fn typography(_: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = cx.prism().tokens().typography.clone();
    page(
        "Typography",
        "A type scale per language derived from the base text size (Theme ▸ Text size). macOS uses the system font (SF Pro), Windows Segoe UI and Linux Noto Sans.",
        vec![
            Card::new("type-scale")
                .children(TextRole::ALL.iter().map(|role| {
                    let st = role.style(cx);
                    div()
                        .flex()
                        .items_baseline()
                        .gap(px(20.))
                        .py(px(6.))
                        .child(div().w(px(150.)).child(Text::caption(format!(
                            "{} · {}/{} · {}",
                            role.name(),
                            st.size,
                            st.line_height,
                            st.weight.0
                        ))))
                        .child(
                            Text::new("The quick brown fox jumps over the lazy dog")
                                .role(*role)
                                .truncate(),
                        )
                }))
                .into_any_element(),
            heading("Families", None),
            Card::new("type-families")
                .child(kv("Interface", Text::mono(t.families.ui.clone())))
                .child(kv("Monospace", Text::mono(t.families.mono.clone())))
                .into_any_element(),
            story(
                "text",
                "Text",
                "Typography is semantic: pick a role and a tone.",
                stack(6.)
                    .child(Text::title("Deployments"))
                    .child(Text::new("Production is healthy").tone(Tone::Success))
                    .child(Text::secondary("Updated 2 minutes ago"))
                    .child(Text::mono("cargo run -p prism-gallery")),
                r#"Text::title("Deployments")
Text::new("Production is healthy").tone(Tone::Success)
Text::secondary("Updated 2 minutes ago")
Text::mono("cargo run -p prism-gallery")"#,
                cx,
            ),
        ],
    )
}

pub fn shape(_: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let prism = cx.prism();
    let g = prism.tokens().geometry;
    let sp = prism.tokens().spacing;
    let c = *prism.colors();
    let radius_box = |label: &str, r: f32| {
        stack(6.)
            .items_center()
            .child(
                div()
                    .size(px(72.))
                    .rounded(px(r))
                    .bg(c.accent_subtle.hsla())
                    .border_1()
                    .border_color(c.accent.with_alpha(0.5).hsla()),
            )
            .child(Text::caption(format!("{label} · {r}")))
    };
    let space = |label: &str, v: f32| {
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(div().w(px(60.)).child(Text::caption(label.to_string())))
            .child(
                div()
                    .w(px(v * 4.))
                    .h(px(12.))
                    .rounded(px(3.))
                    .bg(c.accent.hsla()),
            )
            .child(Text::caption(format!("{v}")))
    };
    page(
        "Shape & Space",
        "Geometry differs by language: Liquid Glass uses capsules and continuous large radii, Material Expressive bold rounded shapes, Professional tight radii with outlines, Minimal hairlines. Density scales spacing and control heights.",
        vec![
            heading("Corner radius", None),
            row()
                .gap(px(20.))
                .child(radius_box("xs", g.radius_xs))
                .child(radius_box("sm", g.radius_sm))
                .child(radius_box("md", g.radius_md))
                .child(radius_box("lg", g.radius_lg))
                .child(radius_box("xl", g.radius_xl))
                .child(radius_box("card", g.card_radius))
                .child(radius_box("dialog", g.dialog_radius))
                .into_any_element(),
            heading("Spacing", None),
            Card::new("spacing")
                .child(space("xxs", sp.xxs))
                .child(space("xs", sp.xs))
                .child(space("sm", sp.sm))
                .child(space("md", sp.md))
                .child(space("lg", sp.lg))
                .child(space("xl", sp.xl))
                .child(space("xxl", sp.xxl))
                .into_any_element(),
            heading("Control heights", None),
            row()
                .child(Button::new("h-sm", format!("Small {}", g.control_sm)).small())
                .child(Button::new("h-md", format!("Medium {}", g.control_md)))
                .child(Button::new("h-lg", format!("Large {}", g.control_lg)).large())
                .into_any_element(),
            heading(
                "Elevation",
                Some("Shadows deepen with level; native materials draw their own edges instead."),
            ),
            row()
                .gap(px(28.))
                .p(px(12.))
                .children((0..5).map(|lvl| {
                    Surface::new(SharedString::from(format!("elev-{lvl}")), SurfaceRole::Card)
                        .material(Material::Solid)
                        .elevation(lvl)
                        .outline(lvl == 0)
                        .size(px(104.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(Text::secondary(format!("Level {lvl}")))
                }))
                .into_any_element(),
        ],
    )
}

fn curve_plot(id: &str, transition: Transition, cx: &Context<Gallery>) -> AnyElement {
    let c = *cx.prism().colors();
    let line = c.accent;
    let grid = c.separator;
    stack(6.)
        .child(
            div()
                .w(px(220.))
                .h(px(120.))
                .rounded(px(8.))
                .bg(c.surface_sunken.hsla())
                .child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            let (x0, y0) = (bounds.origin.x, bounds.origin.y);
                            let (w, h) = (bounds.size.width, bounds.size.height);
                            let pad = px(12.);
                            let to = |t: f32, v: f32| {
                                point(
                                    x0 + pad + (w - pad * 2.) * t,
                                    y0 + h - pad - (h - pad * 2.) * (v / 1.25),
                                )
                            };
                            let mut base = PathBuilder::stroke(px(1.));
                            base.move_to(to(0., 1.));
                            base.line_to(to(1., 1.));
                            if let Ok(p) = base.build() {
                                window.paint_path(p, grid.hsla());
                            }
                            let mut path = PathBuilder::stroke(px(2.));
                            path.move_to(to(0., 0.));
                            for i in 1..=80 {
                                let t = i as f32 / 80.;
                                path.line_to(to(t, transition.sample(t)));
                            }
                            if let Ok(p) = path.build() {
                                window.paint_path(p, line.hsla());
                            }
                        },
                    )
                    .size_full(),
                ),
        )
        .child(Text::caption(format!(
            "{id} · {} ms{}",
            transition.duration.as_millis(),
            if transition.spatial {
                ""
            } else {
                " · non-spatial"
            }
        )))
        .into_any_element()
}

pub fn motion(g: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let scheme = cx.prism().motion();
    let replay = g.replay;
    let demo = |role: MotionRole, cx: &Context<Gallery>| {
        let card = Surface::new(
            SharedString::from(format!("motion-{}-{replay}", role.name())),
            SurfaceRole::Card,
        )
        .material(Material::Solid)
        .w(px(150.))
        .h(px(84.))
        .flex()
        .items_center()
        .justify_center()
        .child(Text::headline(role.name()));
        appear_with(
            card,
            SharedString::from(format!("anim-{}-{replay}", role.name())),
            role,
            Edge::Bottom,
            cx,
        )
    };
    page(
        "Motion",
        "Every language defines a motion scheme: transitions per role, spring or curve, and spatial offsets. Under Reduce Motion, spatial movement becomes short cross-fades (≤150 ms).",
        vec![
            Banner::new(
                if scheme.reduce_motion {
                    Status::Warning
                } else {
                    Status::Info
                },
                if scheme.reduce_motion {
                    "Reduce Motion is on"
                } else {
                    "Full motion"
                },
            )
            .message("Toggle it in the Theme inspector to preview the accessible variant.")
            .action(
                Button::new("replay", "Replay")
                    .icon(IconName::RotateCcw)
                    .small()
                    .on_click(Gallery::click(cx, |g, _, _| g.replay += 1)),
            )
            .into_any_element(),
            heading(
                "Curves for this language",
                Some("Progress over normalized time; overshoot above the line is spring bounce."),
            ),
            row()
                .gap(px(18.))
                .children(
                    MotionRole::ALL
                        .iter()
                        .map(|r| curve_plot(r.name(), scheme.transition(*r), cx)),
                )
                .into_any_element(),
            heading("Enter transitions", None),
            row()
                .gap(px(16.))
                .children(MotionRole::ALL.iter().map(|r| demo(*r, cx)))
                .into_any_element(),
            story(
                "motion-state",
                "State changes",
                "Switch knobs, segmented indicators and progress animate with the StateChange transition; hover/press feedback is immediate.",
                row()
                    .gap(px(20.))
                    .child(
                        Switch::new("m-switch")
                            .checked(g.switches[0])
                            .on_change(Gallery::on(cx, |g, v, _, _| g.switches[0] = v)),
                    )
                    .child(
                        SegmentedControl::new("m-seg")
                            .options(["Day", "Week", "Month"])
                            .selected(g.segment)
                            .on_select(Gallery::on(cx, |g, v, _, _| g.segment = v)),
                    )
                    .child(div().w(px(200.)).child(ProgressBar::new(
                        "m-progress",
                        [0.2, 0.55, 0.9][g.segment.min(2)],
                    ))),
                r#"// Retargetable, frame-driven values with no work at rest:
let x = animated_value(window, cx, "knob", if on { 1.0 } else { 0.0 }, MotionRole::StateChange);
// One-shot appear animations:
appear(card, "card-in", Edge::Bottom, cx)"#,
                cx,
            ),
        ],
    )
}

pub fn materials(g: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let prism = cx.prism();
    let c = *prism.colors();
    let roles = [
        SurfaceRole::Sidebar,
        SurfaceRole::Card,
        SurfaceRole::Popover,
        SurfaceRole::Hud,
    ];
    let role = roles[g.material_role.min(roles.len() - 1)];
    let tint = g.tinted.then_some(c.accent.with_alpha(0.35));
    let resolution = prism.resolve_material(g.material, role, role.default_placement(), tint);
    let material_ix = Material::ALL
        .iter()
        .position(|m| *m == g.material)
        .unwrap_or(0);
    let playground = Surface::new(
        SharedString::from(format!("playground-{:?}-{:?}", g.material, role)),
        role,
    )
    .material(g.material)
    .when_some(tint, |s, t| s.tint(t))
    .w(px(360.))
    .h(px(220.))
    .p(px(20.))
    .flex()
    .flex_col()
    .justify_between()
    .child(
        stack(4.)
            .child(Text::headline(format!(
                "{} on {}",
                g.material.name(),
                role.name()
            )))
            .child(Text::secondary(resolution.realization.label())),
    )
    .child(
        row()
            .child(Button::new("pg-a", "Action").primary().small())
            .child(Button::new("pg-b", "Cancel").small()),
    );
    let comparison = div()
        .flex()
        .flex_wrap()
        .gap(px(16.))
        .children(Material::ALL.iter().map(|m| {
            let r = prism.resolve_material(*m, SurfaceRole::Card, Placement::Anchored, None);
            stack(8.)
                .w(px(190.))
                .child(
                    Surface::new(
                        SharedString::from(format!("cmp-{:?}", m)),
                        SurfaceRole::Card,
                    )
                    .material(*m)
                    .h(px(110.))
                    .p(px(14.))
                    .child(Text::headline(m.name())),
                )
                .child(Badge::new(r.realization.label()).status(
                    if r.realization.is_liquid_glass() {
                        Status::Success
                    } else if r.realization.is_native() {
                        Status::Info
                    } else {
                        Status::Neutral
                    },
                ))
                .child(Text::caption(r.reason.explain()))
        }));
    page(
        "Materials",
        "Declare intent; the Adaptive Material Engine picks the implementation. Native Liquid Glass (NSGlassEffectView) refracts what is behind the window — the desktop or other apps — because GPUI renders the whole window into a single Metal layer. Overlays drawn inside the window therefore cannot be native glass; PRISM labels them as emulated instead of pretending.",
        vec![
            heading("Playground", None),
            div()
                .flex()
                .flex_wrap()
                .gap(px(24.))
                .child(
                    stack(14.)
                        .w(px(400.))
                        .child(Field::new(
                            "Material",
                            SegmentedControl::new("pg-material")
                                .size(ControlSize::Small)
                                .options(Material::ALL.iter().map(|m| m.name()))
                                .selected(material_ix)
                                .on_select(Gallery::on(cx, |g, ix, _, _| {
                                    g.material = Material::ALL[ix]
                                })),
                        ))
                        .child(Field::new(
                            "Role",
                            SegmentedControl::new("pg-role")
                                .size(ControlSize::Small)
                                .options(roles.iter().map(|r| r.name()))
                                .selected(g.material_role)
                                .on_select(Gallery::on(cx, |g, ix, _, _| g.material_role = ix)),
                        ))
                        .child(
                            Switch::new("pg-tint")
                                .label("Tint with accent")
                                .checked(g.tinted)
                                .on_change(Gallery::on(cx, |g, v, _, _| g.tinted = v)),
                        )
                        .child(
                            Card::new("pg-resolution")
                                .child(kv("Requested", Text::new(resolution.requested.name())))
                                .child(kv(
                                    "Placement",
                                    Text::new(format!("{:?}", resolution.placement)),
                                ))
                                .child(kv(
                                    "Realization",
                                    Text::new(resolution.realization.label())
                                        .weight(Weight::SEMIBOLD),
                                ))
                                .child(Text::caption(resolution.reason.explain())),
                        ),
                )
                .child(div().p(px(24.)).child(playground))
                .into_any_element(),
            heading(
                "Comparison",
                Some(
                    "The same Card role with every material on this machine, with the reason for each result.",
                ),
            ),
            comparison.into_any_element(),
            story(
                "surface",
                "Surface",
                "The primitive every container uses. Corner masks keep rounded native glass clean over the window background.",
                Text::secondary("See the playground above."),
                r#"Surface::new("inspector", SurfaceRole::Inspector)
    .material(Material::Glass)   // or ClearGlass, Vibrant, Translucent, Solid
    .tint(Rgba::hex(0x0A84FF).with_alpha(0.3))
    .w(px(280.))
    .child(content)

// Ask what you'll get, e.g. for diagnostics:
let r = cx.prism().resolve_material(Material::Glass, SurfaceRole::Popover, Placement::Overlay, None);
assert!(!r.realization.is_native()); // overlays are honestly emulated"#,
                cx,
            ),
        ],
    )
}

pub fn diagnostics(_: &mut Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let prism = cx.prism();
    let caps = prism.capabilities().clone();
    let detected = prism.detected_capabilities().clone();
    let report = caps.report();
    let scale = window.scale_factor();
    let resolutions: Vec<_> = SurfaceRole::ALL
        .iter()
        .map(|r| {
            (
                *r,
                prism.resolve_material(prism.default_material(*r), *r, r.default_placement(), None),
            )
        })
        .collect();
    page(
        "Diagnostics",
        "Detected capabilities and the decisions PRISM makes from them. Only behavior executed on this machine is certified; other platforms are compile-checked in CI.",
        {
            let mut sections = vec![
                heading("Capabilities", None),
                Card::new("diag-caps")
                    .children(report.into_iter().map(|(k, v)| kv(k, Text::mono(v))))
                    .child(kv(
                        "Backing scale factor",
                        Text::mono(format!("{scale:.1}x")),
                    ))
                    .child(kv(
                        "System reduce transparency",
                        Text::mono(detected.accessibility.reduce_transparency.to_string()),
                    ))
                    .child(kv(
                        "System reduce motion",
                        Text::mono(detected.accessibility.reduce_motion.to_string()),
                    ))
                    .child(kv(
                        "System increase contrast",
                        Text::mono(detected.accessibility.increase_contrast.to_string()),
                    ))
                    .into_any_element(),
                heading(
                    "Resolved materials",
                    Some("What each surface role becomes with the current language and settings."),
                ),
                Card::new("diag-materials")
                    .children(resolutions.into_iter().map(|(role, r)| {
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.))
                            .py(px(5.))
                            .child(
                                div()
                                    .w(px(110.))
                                    .child(Text::new(role.name()).weight(Weight::MEDIUM)),
                            )
                            .child(div().w(px(110.)).child(Text::secondary(r.requested.name())))
                            .child(div().w(px(190.)).child(
                                Badge::new(r.realization.label()).status(
                                    if r.realization.is_liquid_glass() {
                                        Status::Success
                                    } else if r.realization.is_native() {
                                        Status::Info
                                    } else {
                                        Status::Neutral
                                    },
                                ),
                            ))
                            .child(div().flex_1().child(Text::caption(r.reason.explain())))
                    }))
                    .into_any_element(),
                heading("Window", None),
                Card::new("diag-window")
                    .child(kv(
                        "Background appearance",
                        Text::mono(format!("{:?}", prism.window_background())),
                    ))
                    .child(kv("Visual language", Text::new(prism.language().name())))
                    .child(kv(
                        "Appearance",
                        Text::new(if prism.is_dark() { "Dark" } else { "Light" }),
                    ))
                    .into_any_element(),
            ];
            sections.extend(super::surface_records());
            sections
        },
    )
}
