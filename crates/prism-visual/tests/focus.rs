//! Keyboard focus on every kind of control: the ring shows, and it is a ring.
//! A fill would hide the content it is meant to point at.

fn main() {
    #[cfg(target_os = "macos")]
    run();
    #[cfg(not(target_os = "macos"))]
    println!("focus: skipped, no offscreen renderer");
}

#[cfg(target_os = "macos")]
fn run() {
    use gpui_kit::AppContext as _;
    use gpui_kit::test::TestWindowExt as _;
    use prism_tokens::{ColorMode, VisualLanguage};
    use prism_visual::{Scene, Stage, Suite, supported};

    if !supported() {
        println!("focus: skipped, no offscreen renderer");
        return;
    }
    let mut suite = Suite::new("focus");
    for language in VisualLanguage::ALL {
        for mode in [ColorMode::Light, ColorMode::Dark] {
            let scene = Scene::new(language, mode).size(760.0, 470.0);
            let mut stage =
                Stage::open(scene, |_, cx| cx.new(|_| view::Controls)).expect("the stage opens");
            let before = stage.shot().expect("a capture").image;
            let mut visited = Vec::new();
            loop {
                stage
                    .update(|window, cx| window.press("tab", cx))
                    .expect("Tab is dispatched");
                let shot = stage.shot().expect("a capture");
                let Some(focused) = shot.elements.iter().find(|e| e.focused() == Some(true)) else {
                    panic!(
                        "{}: Tab {} focused nothing",
                        scene.name(),
                        visited.len() + 1
                    );
                };
                let name = format!("{:?}", focused.path().last());
                if visited.contains(&name) {
                    break;
                }
                let (edge, middle) = changed(&before, &shot.image, focused.bounds(), scene.scale);
                assert!(
                    edge > 0.35,
                    "{}: no ring on {name} ({edge:.2})",
                    scene.name()
                );
                assert!(
                    middle < 0.1,
                    "{}: focus covers {name} ({middle:.2})",
                    scene.name()
                );
                visited.push(name);
                if visited.len() == 10 {
                    suite.check_stage("list", &mut stage);
                }
            }
            assert!(visited.len() >= 10, "only {visited:?} take focus");
        }
    }
    suite.finish();
}

/// Share of pixels that changed around the border of `bounds` (just inside
/// or just outside, whichever shows the ring) and more than five points in.
#[cfg(target_os = "macos")]
fn changed(
    before: &prism_visual::RgbaImage,
    after: &prism_visual::RgbaImage,
    bounds: gpui_kit::Bounds<gpui_kit::Pixels>,
    scale: f32,
) -> (f32, f32) {
    let (left, top) = (bounds.left().as_f32(), bounds.top().as_f32());
    let (right, bottom) = (bounds.right().as_f32(), bounds.bottom().as_f32());
    let (third_w, third_h) = ((right - left) / 3.0, (bottom - top) / 3.0);
    let (mut inside, mut outside, mut middle) = ((0, 0), (0, 0), (0, 0));
    for py in 0..after.height() {
        for px in 0..after.width() {
            let (x, y) = ((px as f32 + 0.5) / scale, (py as f32 + 0.5) / scale);
            let depth = (x - left).min(right - x).min(y - top).min(bottom - y);
            // The straight part of the edges; corners are rounded.
            let straight = (x > left + third_w && x < right - third_w)
                || (y > top + third_h && y < bottom - third_h);
            let zone = match depth {
                d if (0.5..1.5).contains(&d) && straight => &mut inside,
                d if (-2.5..-1.5).contains(&d) && straight => &mut outside,
                d if d > 5.0 => &mut middle,
                _ => continue,
            };
            zone.1 += 1;
            let (a, b) = (before.get_pixel(px, py).0, after.get_pixel(px, py).0);
            if a.iter().zip(b).any(|(a, b)| a.abs_diff(b) > 12) {
                zone.0 += 1;
            }
        }
    }
    let share = |(n, of): (u32, u32)| if of == 0 { 0.0 } else { n as f32 / of as f32 };
    (share(inside).max(share(outside)), share(middle))
}

#[cfg(target_os = "macos")]
mod view {
    use gpui_kit::{
        Context, IntoElement, ParentElement as _, Render, Styled as _, Window, div, px,
    };
    use prism_components::navigation::*;
    use prism_components::*;

    pub struct Controls;

    impl Render for Controls {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let row = || div().flex().items_center().gap(px(12.));
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap(px(14.))
                .p(px(20.))
                .child(row().children(
                    ButtonVariant::ALL.map(|v| Button::new(v.name(), v.name()).variant(v)),
                ))
                .child(
                    row()
                        .child(IconButton::new("icon", IconName::Bell, "Notifications"))
                        .child(Switch::new("switch").label("Switch"))
                        .child(Checkbox::new("check").label("Checkbox"))
                        .child(Radio::new("radio", "Radio"))
                        .child(Chip::new("chip", "Chip").on_click(|_, _, _| {}))
                        .child(
                            Picker::new("picker", "Range")
                                .options(["Day", "Week"])
                                .selected(0),
                        ),
                )
                .child(
                    Tabs::new("tabs")
                        .tab("Overview")
                        .tab("Activity")
                        .selected(0)
                        .on_select(|_, _, _| {}),
                )
                .child(
                    List::new("list", "Documents")
                        .rows(["Design review", "Release notes"].map(ListRow::new))
                        .selected(0)
                        .on_select(|_, _, _| {}),
                )
                .child(
                    SidebarItem::new("side", "Sidebar item", IconName::House)
                        .on_click(|_, _, _| {}),
                )
                .child(
                    Table::new("table", "Regions")
                        .column(TableColumn::new("Region"))
                        .row([Text::new("eu-west-1").into_any_element()])
                        .on_open(|_, _, _| {}),
                )
        }
    }
}
