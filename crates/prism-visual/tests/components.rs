//! Visual regression: renders a component sheet in every visual language and
//! appearance with GPUI's real offscreen renderer (Metal on macOS) and compares
//! the pixels with checked-in goldens.
//!
//! Run: `cargo test -p prism-visual --test components`
//! Update goldens after an intended visual change: `PRISM_UPDATE_GOLDENS=1 …`.
//! On mismatch the actual image and a diff are written to
//! `target/prism-visual/`.
//!
//! Goldens are produced on macOS; on other platforms the test only checks
//! that rendering is deterministic and that languages differ, because font
//! rasterization differs by OS.
fn main() {
    #[cfg(target_os = "macos")]
    rendering::run();
    #[cfg(not(target_os = "macos"))]
    println!("rendering: skipped; goldens are recorded with the macOS Metal renderer");
}

#[cfg(target_os = "macos")]
mod rendering {
    use gpui_kit::{
        AppContext as _, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
    };
    use prism_components::*;
    use prism_materials::{Material, SurfaceRole};
    use prism_tokens::{ColorMode, VisualLanguage};
    use prism_visual::{RgbaImage, Scene, Severity, Stage, audit::audit, golden};
    use std::path::PathBuf;

    const W: f32 = 560.;
    const H: f32 = 680.;

    struct Sheet;
    impl Render for Sheet {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let c = *cx.prism().colors();
            div()
                .size_full()
                .bg(c.background.hsla())
                .text_color(c.text.hsla())
                .p_4()
                .flex()
                .flex_col()
                .gap_3()
                .child(Text::title("PRISM visual sheet"))
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(Button::new("b1", "Primary").primary())
                        .child(Button::new("b2", "Tonal").tonal())
                        .child(Button::new("b3", "Outline").outline())
                        .child(Button::new("b4", "Ghost").ghost())
                        .child(
                            Button::new("b5", "Delete")
                                .destructive()
                                .icon(IconName::Trash),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .gap_4()
                        .items_center()
                        .child(Switch::new("s1").accessibility_label("On").checked(true))
                        .child(Switch::new("s2").accessibility_label("Off"))
                        .child(Checkbox::new("c1").checked(true).label("Checked"))
                        .child(Radio::new("r1", "Radio").checked(true))
                        .child(
                            SegmentedControl::new("seg")
                                .options(["Day", "Week", "Month"])
                                .selected(1),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .items_center()
                        .child(Badge::new("Live").status(Status::Success))
                        .child(Badge::new("Degraded").status(Status::Warning))
                        .child(Badge::new("Down").status(Status::Danger).solid())
                        .child(Chip::new("chip", "Filter").selected(true))
                        .child(Avatar::new("Ada Lovelace"))
                        .child(Kbd::new("⌘K")),
                )
                .child(ProgressBar::new("p", 0.62).label("Uploading"))
                .child(
                    Tabs::new("tabs")
                        .tab("General")
                        .tab("Advanced")
                        .tab("About")
                        .selected(0),
                )
                .child(
                    div()
                        .flex()
                        .gap_3()
                        .child(
                            Card::new("card")
                                .title("Card")
                                .subtitle("Solid surface")
                                .w(px(240.))
                                .child(Text::body("Body text")),
                        )
                        .child(
                            Surface::new("glass", SurfaceRole::Popover)
                                .material(Material::Glass)
                                .w(px(240.))
                                .h(px(80.))
                                .p_3()
                                .child(Text::secondary("Overlay glass (emulated)")),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .gap_4()
                        .items_center()
                        .child(
                            PillNav::new("pill")
                                .items(["Clean", "Apps", "Status"])
                                .selected(2),
                        )
                        .child(Meter::new(0.35))
                        .child(Meter::new(0.9).status(Status::Danger)),
                )
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            Stat::new("stat-area", "Load", "42")
                                .unit("%")
                                .chart(StatChart::Area)
                                .spark([4., 5., 4.6, 6., 6.4, 7., 7.6, 8.])
                                .w(px(240.)),
                        )
                        .child(
                            Stat::new("stat-line", "Errors", "0.42")
                                .unit("%")
                                .chart(StatChart::Line)
                                .chart_status(Status::Danger)
                                .spark([2., 2.2, 2.1, 2.6, 3., 2.8, 3.3, 3.4])
                                .w(px(240.)),
                        ),
                )
        }
    }

    /// The ambient tint the sheet is also rendered with.
    const EMBER: prism_tokens::Rgba = prism_tokens::Rgba::hex(0xB8860B);

    fn render(language: VisualLanguage, mode: ColorMode, tinted: bool) -> RgbaImage {
        let mut scene = Scene::new(language, mode).size(W, H).scale(1.0);
        if tinted {
            scene.settings.ambient = Some(EMBER);
        }
        let shot = Stage::open(scene, |_, cx| cx.new(|_| Sheet))
            .and_then(|mut stage| stage.shot())
            .expect("offscreen rendering must be available");
        let defects: Vec<_> = audit(&shot)
            .into_iter()
            .filter(|f| f.severity() == Severity::Defect)
            .collect();
        assert!(defects.is_empty(), "{language:?} {mode:?}: {defects:#?}");
        shot.image
    }

    fn golden_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden")
    }

    fn out_dir() -> PathBuf {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/prism-visual");
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    pub fn run() {
        let comparable = golden::comparable(&golden_dir());
        if !comparable {
            println!(
                "rendering: goldens were recorded on another macOS release; checking determinism and distinctness only (this is {})",
                golden::system()
            );
        }
        let mut failures = Vec::new();
        let mut renders = Vec::new();
        // Every language in both modes, then the tinted canvas where a tint
        // changes the most: Liquid Glass.
        let plain = VisualLanguage::ALL
            .into_iter()
            .flat_map(|l| [(l, ColorMode::Light, false), (l, ColorMode::Dark, false)]);
        let tinted = [ColorMode::Light, ColorMode::Dark]
            .into_iter()
            .map(|mode| (VisualLanguage::LiquidGlass, mode, true));
        for (language, mode, tint) in plain.chain(tinted) {
            let name = format!(
                "{}-{}{}",
                language.slug(),
                if mode == ColorMode::Dark {
                    "dark"
                } else {
                    "light"
                },
                if tint { "-ember" } else { "" }
            );
            let image = render(language, mode, tint);
            let again = render(language, mode, tint);
            assert!(image == again, "{name}: rendering is not deterministic");
            let golden = golden_dir().join(format!("{name}.png"));
            match golden::check(&image, &golden, &out_dir()) {
                Ok(()) if comparable => println!("rendering: {name} ok"),
                Ok(()) => {}
                Err(error) => {
                    let actual = out_dir().join(format!("{name}-actual.png"));
                    image.save(actual).unwrap();
                    failures.push(format!("{name}: {error:#}"));
                }
            }
            renders.push((name, image));
        }
        // Every language/appearance pair must look different from every other.
        for i in 0..renders.len() {
            for j in i + 1..renders.len() {
                let (fraction, _) = golden::mismatch(&renders[i].1, &renders[j].1, 3);
                assert!(
                    fraction > 0.01,
                    "{} and {} render (almost) the same",
                    renders[i].0,
                    renders[j].0
                );
            }
        }
        assert!(
            failures.is_empty(),
            "visual regressions:\n{}",
            failures.join("\n")
        );
        println!("rendering: {} renders verified", renders.len());
    }
}
