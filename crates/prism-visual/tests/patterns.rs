//! The page patterns: no defects at any width, language, mode or density.

fn main() {
    #[cfg(target_os = "macos")]
    run();
    #[cfg(not(target_os = "macos"))]
    println!("patterns: skipped, no offscreen renderer");
}

#[cfg(target_os = "macos")]
fn run() {
    use gpui_kit::AppContext as _;
    use prism_tokens::{ColorMode, Density, VisualLanguage};
    use prism_visual::{Scene, Suite};

    let mut suite = Suite::new("patterns");
    let mut scenes = Scene::matrix(1180.0, 860.0);
    for density in [Density::Compact, Density::Comfortable] {
        scenes.push(
            Scene::new(VisualLanguage::LiquidGlass, ColorMode::Dark)
                .size(1181.0 + density.factor(), 860.0)
                .with(|s| s.density = density),
        );
    }
    scenes.push(Scene::new(VisualLanguage::LiquidGlass, ColorMode::Light).size(760.0, 860.0));
    scenes.push(
        Scene::new(VisualLanguage::Professional, ColorMode::Dark)
            .size(1180.0, 861.0)
            .with(|s| s.increase_contrast = Some(true)),
    );
    for scene in scenes {
        suite.check("shell", scene, |_, cx| cx.new(|_| view::Patterns));
    }
    suite.finish();
}

#[cfg(target_os = "macos")]
mod view {
    use gpui_kit::{Context, IntoElement, ParentElement as _, Render, Styled as _, Window, px};
    use prism_components::navigation::*;
    use prism_components::*;

    pub struct Patterns;

    impl Render for Patterns {
        fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let narrow = window.viewport_size().width < px(900.0);
            let sidebar = Sidebar::new("nav")
                .collapsed(narrow)
                .header(Text::headline("Typography & gypsum"))
                .section(
                    SidebarSection::untitled()
                        .item(SidebarItem::new("o", "Overview", IconName::House).selected(true)),
                )
                .section(
                    SidebarSection::new("Engineering")
                        .item(SidebarItem::new("r", "Repositories", IconName::Folder).badge("12"))
                        .item(SidebarItem::new(
                            "g",
                            "Dependency graph",
                            IconName::GitBranch,
                        ))
                        .item(SidebarItem::new("a", "Agents", IconName::Bot)),
                )
                .footer_section(SidebarSection::untitled().item(SidebarItem::new(
                    "s",
                    "Settings",
                    IconName::Settings,
                )));
            let toolbar = Toolbar::new("bar")
                .title(Text::headline("Overview"))
                .trailing(
                    Picker::new("machine", "Machine")
                        .options(["This Mac", "ci-vm"])
                        .selected(0),
                )
                .trailing(IconButton::new("refresh", IconName::RefreshCw, "Refresh").shortcut("⌘R"))
                .trailing(more_menu("more", |menu, _, _| menu));
            let tiles = Grid::new("tiles", 150.0)
                .child(
                    Stat::new("t1", "Runs", "1,204")
                        .caption("13 only observed")
                        .w_full(),
                )
                .child(
                    Stat::new("t2", "Passed", "1,071")
                        .caption("89% of finished")
                        .w_full(),
                )
                .child(
                    Stat::new("t3", "Failed", "12")
                        .tone(Tone::Danger)
                        .caption("by the code")
                        .w_full(),
                )
                .child(
                    Stat::new("t4", "Queued", "3")
                        .caption("41 s median")
                        .w_full(),
                );
            let list = List::new("repos", "Repositories")
                .row(
                    ListRow::new("payments-api")
                        .subtitle("main, 2 minutes ago")
                        .icon(IconName::Folder)
                        .trailing(Badge::new("passed").status(Status::Success)),
                )
                .row(
                    ListRow::new("storefront-gypsy")
                        .subtitle("feature/typography, 11 minutes ago")
                        .icon(IconName::Folder)
                        .trailing(Badge::new("72 failed").status(Status::Danger)),
                )
                .selected(0)
                .on_select(|_, _, _| {});
            let facts = PropertyList::new()
                .row("Branch", "feature/typography")
                .row("Asked by", "claude-code")
                .row_with("State", Badge::new("running").status(Status::Info).dot())
                .row_with("Commit", Text::mono("64d080fb"));
            let table = Table::new("providers", "Providers")
                .column(TableColumn::new("Name").grow(2.0))
                .column(TableColumn::new("Kind"))
                .column(TableColumn::new("Status").width(90.0))
                .column(TableColumn::new("Items").width(60.0).trailing())
                .rows(
                    [("vault", "local", "11"), ("cloudflare", "remote", "46")].map(
                        |(name, kind, n)| {
                            vec![
                                Text::new(name)
                                    .weight(prism_tokens::Weight::MEDIUM)
                                    .into_any_element(),
                                Text::secondary(kind).into_any_element(),
                                Badge::new("ok").status(Status::Success).into_any_element(),
                                Text::new(n).into_any_element(),
                            ]
                        },
                    ),
                );
            let settings = SettingsGroup::new("appearance", "Appearance")
                .row(SettingsRow::new(
                    "Mode",
                    SegmentedControl::new("mode")
                        .options(["Light", "Dark", "System"])
                        .selected(2),
                ))
                .row(
                    SettingsRow::new(
                        "Reduce motion",
                        Switch::new("motion").accessibility_label("Reduce motion"),
                    )
                    .description("Replaces movement with fades."),
                )
                .footer("Saved on this Mac.");
            let page = Page::new("page", "How is our engineering?")
                .description("Every repository on this machine, as of now.")
                .action(Button::new("new", "New run").primary().icon(IconName::Plus))
                .child(
                    Banner::new(Status::Danger, "Memory pressure")
                        .message("Heavy work waits until memory is available.")
                        .on_click("memory", |_, _, _| {}),
                )
                .child(tiles)
                .child(
                    Grid::new("split", 380.0)
                        .gap(24.0)
                        .child(Section::new("Repositories").child(list))
                        .child(Section::new("Selected run").child(facts)),
                )
                .child(Section::new("Providers").child(table))
                .child(settings);
            AppShell::new()
                .sidebar(sidebar)
                .toolbar(toolbar)
                .content(page)
                .status_bar(
                    ActionBar::new()
                        .child(Text::caption("2 repositories"))
                        .action(
                            Button::new("open", "Open")
                                .ghost()
                                .small()
                                .shortcut("⏎")
                                .show_shortcut(),
                        )
                        .action(
                            Button::new("actions", "Actions")
                                .ghost()
                                .small()
                                .shortcut("⌘K")
                                .show_shortcut(),
                        ),
                )
        }
    }
}
