//! Transient surfaces over a page: palette, dialog, toast and menus.

fn main() {
    #[cfg(target_os = "macos")]
    run();
    #[cfg(not(target_os = "macos"))]
    println!("overlays: skipped, no offscreen renderer");
}

#[cfg(target_os = "macos")]
fn run() {
    use gpui_kit::component::command::{CommandGroup, CommandItem};
    use gpui_kit::{App, AppContext as _, Window};
    use prism_components::*;
    use prism_visual::{Scene, Stage, Suite, supported};

    if !supported() {
        println!("overlays: skipped, no offscreen renderer");
        return;
    }
    type Open = fn(&mut Window, &mut App);
    let overlays: [(&str, Open); 3] = [
        ("palette", |window, cx| {
            let item = |label: &'static str, icon| CommandItem::new().label(label).icon(icon);
            let groups = vec![
                CommandGroup::new()
                    .label("Navigation")
                    .item(item("Overview", IconName::House))
                    .item(item("Repositories", IconName::Folder))
                    .item(item("Dependency graph", IconName::GitBranch)),
                CommandGroup::new()
                    .label("Actions")
                    .item(item("New run…", IconName::Plus))
                    .item(item("Copy commit", IconName::Copy)),
            ];
            open_command_palette(window, cx, groups, |_, _, _, _| {});
        }),
        ("confirm", |window, cx| {
            confirm(
                window,
                cx,
                "Delete the signing key?",
                "Anything that uses it stops working. This cannot be undone.",
                "Delete",
                true,
                |_, _| {},
            )
        }),
        ("toast", |window, cx| {
            toast(
                window,
                cx,
                Status::Success,
                "Copied to the clipboard",
                Some("It clears in 60 seconds.".into()),
            )
        }),
    ];
    let mut suite = Suite::new("overlays");
    for (name, open) in overlays {
        for scene in Scene::matrix(900.0, 560.0) {
            let mut stage = Stage::open(scene, |_, cx| cx.new(|_| Empty)).expect("the stage opens");
            stage.update(open).expect("the overlay opens");
            std::thread::sleep(std::time::Duration::from_millis(350));
            suite.check_stage(name, &mut stage);
        }
    }
    suite.finish();
}

#[cfg(target_os = "macos")]
struct Empty;

#[cfg(target_os = "macos")]
impl gpui_kit::Render for Empty {
    fn render(
        &mut self,
        _: &mut gpui_kit::Window,
        _: &mut gpui_kit::Context<Self>,
    ) -> impl gpui_kit::IntoElement {
        use gpui_kit::{ParentElement as _, Styled as _};
        prism_components::Page::new("page", "Repositories")
            .description("Every repository on this machine, as of now.")
            .child(
                gpui_kit::div()
                    .h_full()
                    .child(prism_components::Text::secondary(
                        "The page stays readable around a transient surface.",
                    )),
            )
    }
}
