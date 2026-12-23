//! The full-bleed shell, forced: content beneath floating chrome, with the
//! chrome drawn as fills.
//!
//! A headless renderer has no window composition, so glass never floats
//! there and the full-bleed layout would go unaudited. This suite forces it
//! (`AppShell::force_floating_chrome`) and checks what does not depend on
//! glass: that text starts clear of the chrome, that the edges of the page
//! and of the toolbar coincide, and the usual text and control audits.
//!
//! It does not test glass. What glass shows through, and whether text stays
//! legible over it, is only visible in the real app: capture it with
//! `scripts/capture-gallery.sh`.

fn main() {
    #[cfg(target_os = "macos")]
    run();
    #[cfg(not(target_os = "macos"))]
    println!("bleed: skipped, no offscreen renderer");
}

#[cfg(target_os = "macos")]
fn run() {
    use gpui_kit::AppContext as _;
    use gpui_kit::test::TestWindowExt as _;
    use prism_components::ActivePrism as _;
    use prism_tokens::{ColorMode, Density, VisualLanguage};
    use prism_visual::{Scene, Stage, Suite, supported};

    if !supported() {
        println!("bleed: skipped, no offscreen renderer");
        return;
    }
    let mut suite = Suite::new("bleed");
    let mut scenes = vec![
        Scene::new(VisualLanguage::LiquidGlass, ColorMode::Light).size(1180.0, 860.0),
        Scene::new(VisualLanguage::LiquidGlass, ColorMode::Dark).size(1180.0, 860.0),
        // Narrow: the sidebar is a rail and the page has one column.
        Scene::new(VisualLanguage::LiquidGlass, ColorMode::Light).size(760.0, 860.0),
        // The layout is the language's own; the other languages only dock.
        Scene::new(VisualLanguage::Professional, ColorMode::Light).size(1180.0, 861.0),
    ];
    for density in [Density::Compact, Density::Comfortable] {
        scenes.push(
            Scene::new(VisualLanguage::LiquidGlass, ColorMode::Dark)
                .size(1181.0 + density.factor(), 860.0)
                .with(|s| s.density = density),
        );
    }
    let mut failures = Vec::new();
    for scene in scenes {
        let name = scene.name();
        let width = scene.width;
        let mut stage =
            Stage::open(scene, |_, cx| cx.new(|_| view::Library)).expect("the stage opens");
        let (edge, safe, share, add) = stage
            .update(|window, cx| {
                window.render_frame(cx);
                (
                    cx.prism().tokens().spacing.xl,
                    view::safe_area(),
                    window.find("share").bounds(),
                    window.find("add").bounds(),
                )
            })
            .expect("the view renders");
        let shot = stage.shot().expect("a capture");
        let text = |what: &str| {
            shot.texts
                .iter()
                .find(|t| t.text.as_ref() == what)
                .unwrap_or_else(|| panic!("{name}: no text {what:?}"))
                .bounds
        };
        let (title, section) = (text("Field notes"), text("Recent"));
        let px = |v: gpui_kit::Pixels| f32::from(v);
        let mut expect = |what: &str, got: f32, want: f32| {
            if (got - want).abs() > 0.5 {
                failures.push(format!("{name}: {what} at {got}, expected {want}"));
            }
        };
        // Text keeps the page margin, measured from where the chrome ends.
        expect("the title's left edge", px(title.left()), safe.left + edge);
        expect(
            "a section's left edge",
            px(section.left()),
            safe.left + edge,
        );
        // The page's right edge is the toolbar's.
        expect("the toolbar's right edge", px(share.right()), width - edge);
        expect(
            "the page action's right edge",
            px(add.right()),
            width - edge,
        );
        // Nothing starts under the toolbar.
        if title.top() < share.bottom() {
            failures.push(format!(
                "{name}: the title starts at {:?}, under a toolbar that ends at {:?}",
                title.top(),
                share.bottom()
            ));
        }
        if safe.top <= 0.0 {
            failures.push(format!("{name}: the chrome did not float: {safe:?}"));
        }
        suite.check_stage("library", &mut stage);
    }
    for failure in &failures {
        println!("bleed: {failure}");
    }
    suite.finish();
    if !failures.is_empty() {
        std::process::exit(1);
    }
}

#[cfg(target_os = "macos")]
mod view {
    use std::cell::Cell;

    use gpui_kit::{Context, IntoElement, ParentElement as _, Render, Styled as _, Window, px};
    use prism_components::navigation::*;
    use prism_components::shell::SafeArea;
    use prism_components::*;

    thread_local! {
        static SAFE: Cell<SafeArea> = Cell::new(SafeArea::default());
    }

    /// The safe area the shell published for the last frame.
    pub fn safe_area() -> SafeArea {
        SAFE.with(Cell::get)
    }

    /// Reads the safe area where content reads it: inside the shell.
    #[derive(IntoElement)]
    struct Probe;

    impl gpui_kit::RenderOnce for Probe {
        fn render(self, _: &mut Window, _: &mut gpui_kit::App) -> impl IntoElement {
            SAFE.with(|safe| safe.set(prism_components::shell::safe_area()));
            gpui_kit::div()
        }
    }

    pub struct Library;

    impl Render for Library {
        fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let narrow = window.viewport_size().width < px(900.0);
            let sidebar = Sidebar::new("nav")
                .collapsed(narrow)
                .header(Text::headline("Notebook"))
                .section(
                    SidebarSection::untitled()
                        .item(SidebarItem::new("all", "All notes", IconName::House).selected(true)),
                )
                .section(
                    SidebarSection::new("Collections")
                        .item(SidebarItem::new("trips", "Trips", IconName::Folder).badge("12"))
                        .item(SidebarItem::new("drafts", "Drafts", IconName::Folder)),
                );
            let toolbar = Toolbar::new("bar")
                .trailing(
                    ToolbarGroup::new("tools")
                        .child(IconButton::new("find", IconName::Search, "Search").toolbar_item())
                        .child(
                            IconButton::new("sort", IconName::List, "Sort by date").toolbar_item(),
                        ),
                )
                .trailing(Button::new("share", "Share").toolbar_item());
            let tiles = Grid::new("tiles", 150.0)
                .child(
                    Stat::new("t1", "Notes", "1,204")
                        .caption("13 this week")
                        .w_full(),
                )
                .child(
                    Stat::new("t2", "Places", "71")
                        .caption("9 countries")
                        .w_full(),
                )
                .child(
                    Stat::new("t3", "Words", "88,410")
                        .caption("since March")
                        .w_full(),
                );
            let list = List::new("recent", "Recent notes")
                .row(
                    ListRow::new("Granite and weather")
                        .subtitle("Torres del Paine, two days ago")
                        .icon(IconName::FileText),
                )
                .row(
                    ListRow::new("A long typography of dunes")
                        .subtitle("Wadi Rum, last week")
                        .icon(IconName::FileText),
                )
                .selected(0)
                .on_select(|_, _, _| {});
            let table = Table::new("places", "Places")
                .column(TableColumn::new("Place").grow(2.0))
                .column(TableColumn::new("Region"))
                .column(TableColumn::new("Notes").width(60.0).trailing())
                .rows(
                    [
                        ("Tromsø", "Arctic", "11"),
                        ("Isle of Skye", "Hebrides", "46"),
                    ]
                    .map(|(place, region, n)| {
                        vec![
                            Text::new(place).into_any_element(),
                            Text::secondary(region).into_any_element(),
                            Text::new(n).into_any_element(),
                        ]
                    }),
                );
            let page = Page::new("page", "Field notes")
                .description("Everything written on the road, newest first.")
                .action(
                    Button::new("add", "New note")
                        .primary()
                        .icon(IconName::Plus),
                )
                .child(gpui_kit::div().child(Probe).child(tiles))
                .child(Section::new("Recent").child(list))
                .child(Section::new("Places").child(table));
            AppShell::new()
                .sidebar(sidebar)
                .toolbar(toolbar)
                .full_bleed_content(page)
                .force_floating_chrome()
        }
    }
}
