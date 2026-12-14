//! The audit finds planted defects and stays quiet on a sound layout.
fn main() {
    #[cfg(target_os = "macos")]
    macos::run();
}

#[cfg(target_os = "macos")]
mod macos {
    use gpui_kit::{
        AppContext as _, Context, InteractiveElement as _, IntoElement, ParentElement, Render,
        Styled, Window, div, px,
    };
    use prism_components::{ActivePrism, Button, IconButton, IconName, Text, ToHsla, Tone};
    use prism_tokens::{ColorMode, VisualLanguage};
    use prism_visual::{Rule, Scene, Severity, Stage, audit::audit};

    #[derive(Clone, Copy, PartialEq)]
    enum Case {
        Sound,
        ClippedGlyphs,
        CutText,
        OverlappingText,
        OverlappingControls,
        CutControl,
        Unnamed,
        LowContrast,
        Truncated,
    }

    struct View(Case);

    impl Render for View {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let c = *cx.prism().colors();
            let body = div()
                .id("root")
                .size_full()
                .p_4()
                .flex()
                .flex_col()
                .items_start()
                .gap_2()
                .bg(c.background.hsla());
            match self.0 {
                Case::Sound => body
                    .child(Text::title("Typography"))
                    .child(Text::secondary(
                        "A quiet description that wraps when it has to",
                    ))
                    .child(Button::new("go", "Apply changes").primary()),
                Case::ClippedGlyphs => body.child(
                    div()
                        .h(px(9.0))
                        .flex()
                        .child(Text::new("gypsy").truncate().h_full_for_test()),
                ),
                Case::CutText => body.child(
                    div()
                        .w(px(40.0))
                        .overflow_hidden()
                        .child(div().w(px(300.0)).child(Text::new("A long cut sentence"))),
                ),
                Case::OverlappingText => body.child(
                    div()
                        .relative()
                        .child(Text::new("Under"))
                        .child(div().absolute().inset_0().child(Text::new("Over"))),
                ),
                Case::OverlappingControls => body.child(
                    div()
                        .flex()
                        .child(Button::new("a", "First"))
                        .child(div().ml(px(-20.0)).child(Button::new("b", "Second"))),
                ),
                Case::CutControl => {
                    body.child(div().ml(px(350.0)).child(Button::new("a", "Past the edge")))
                }
                Case::Unnamed => body.child(IconButton::new("x", IconName::X, "")),
                Case::LowContrast => body.child(
                    div()
                        .p_2()
                        .bg(c.text_tertiary.mix(c.background, 0.3).hsla())
                        .child(Text::new("Grey on grey").tone(Tone::Secondary)),
                ),
                Case::Truncated => body.child(
                    div()
                        .w(px(60.0))
                        .child(Text::new("A name that does not fit").truncate()),
                ),
            }
        }
    }

    trait HeightForTest {
        fn h_full_for_test(self) -> gpui_kit::Div;
    }
    impl HeightForTest for Text {
        fn h_full_for_test(self) -> gpui_kit::Div {
            div().h(px(9.0)).flex().flex_col().child(self)
        }
    }

    fn findings(case: Case) -> Vec<prism_visual::Finding> {
        let scene = Scene::new(VisualLanguage::LiquidGlass, ColorMode::Light).size(400.0, 200.0);
        let mut stage = Stage::open(scene, move |_, cx| cx.new(|_| View(case))).unwrap();
        audit(&stage.shot().unwrap())
    }

    pub fn run() {
        let sound = findings(Case::Sound);
        assert!(sound.is_empty(), "{sound:#?}");
        for (case, rule) in [
            (Case::ClippedGlyphs, Rule::ClippedGlyphs),
            (Case::CutText, Rule::CutText),
            (Case::OverlappingText, Rule::OverlappingText),
            (Case::OverlappingControls, Rule::OverlappingControls),
            (Case::CutControl, Rule::CutControl),
            (Case::Unnamed, Rule::UnnamedControl),
            (Case::LowContrast, Rule::LowContrast),
            (Case::Truncated, Rule::Truncated),
        ] {
            let found = findings(case);
            assert!(
                found.iter().any(|f| f.rule == rule),
                "{} not found in {found:#?}",
                rule.name()
            );
        }
        assert_eq!(Rule::Truncated.severity(), Severity::Notice);
        println!("audit: 8 planted defects found, 0 false positives on a sound layout");
    }
}
