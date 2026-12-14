//! Structure shared by every application: pages, groups, lists and forms.

use prism_ui::gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, div, px};
use prism_ui::kit::PopupMenuItem;
use prism_ui::prelude::*;

use crate::app::Gallery;
use crate::story::{page, row, story};

pub fn patterns(g: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let fruit = ["Design review", "Release notes", "Incident follow-up"];
    page(
        "Layout & Lists",
        "The structure every application repeats. These fix margins, column counts, label alignment and keyboard behavior, so screens differ in content, not in measurements.",
        vec![
            story(
                "list",
                "List",
                "Arrow keys, Home and End move the selection in the same frame; Return or a double click opens.",
                List::new("demo-list", "Documents")
                    .rows(
                        fruit
                            .iter()
                            .zip(["Today", "Yesterday", "Monday"])
                            .map(|(t, when)| {
                                ListRow::new(*t)
                                    .subtitle("Shared with the team")
                                    .icon(IconName::FileText)
                                    .trailing(Text::caption(when))
                            }),
                    )
                    .selected(g.radio.min(2))
                    .on_select(Gallery::on(cx, |g, i, _, _| g.radio = i))
                    .on_open(|_, window, cx| toast(window, cx, Status::Info, "Opened", None)),
                r#"List::new("documents", "Documents")
    .row(ListRow::new("Design review").subtitle("Shared").icon(IconName::FileText))
    .selected(selected)
    .on_select(|ix, _, cx| { /* … */ })
    .on_open(|ix, _, cx| { /* … */ })"#,
                cx,
            ),
            story(
                "table",
                "Table",
                "For rows already in memory. Columns share widths and alignment between header and rows; numbers align right. Use DataTable for thousands of rows.",
                Table::new("demo-table", "Regions")
                    .column(TableColumn::new("Region").grow(2.))
                    .column(TableColumn::new("State").width(110.))
                    .column(TableColumn::new("Requests").width(90.).trailing())
                    .rows(
                        [
                            ("us-east-1", Status::Success, "Healthy", "31,204"),
                            ("eu-west-1", Status::Danger, "Degraded", "12,880"),
                            ("ap-south-1", Status::Success, "Healthy", "4,112"),
                        ]
                        .map(|(region, status, state, requests)| {
                            vec![
                                Text::new(region).into_any_element(),
                                Badge::new(state).status(status).dot().into_any_element(),
                                Text::secondary(requests).into_any_element(),
                            ]
                        }),
                    ),
                r#"Table::new("regions", "Regions")
    .column(TableColumn::new("Region").grow(2.))
    .column(TableColumn::new("Requests").width(90.).trailing())
    .row([Text::new("us-east-1").into_any_element(), Text::new("31,204").into_any_element()])"#,
                cx,
            ),
            story(
                "grid",
                "Grid",
                "As many equal columns as fit, never a last row with a single orphan. It follows its own width, not the window's.",
                Grid::new("demo-grid", 170.)
                    .child(Stat::new("g1", "Open", "18").w_full())
                    .child(
                        Stat::new("g2", "In review", "6")
                            .caption("2 overdue")
                            .w_full(),
                    )
                    .child(
                        Stat::new("g3", "Merged this week", "41")
                            .delta("+12%", true)
                            .w_full(),
                    )
                    .child(Stat::new("g4", "Failing", "1").tone(Tone::Danger).w_full()),
                r#"Grid::new("totals", 170.).child(stat_a).child(stat_b).child(stat_c).child(stat_d)"#,
                cx,
            ),
            story(
                "properties",
                "Property list",
                "Facts about one thing. Labels share a column, values start on one line.",
                PropertyList::new()
                    .row("Branch", "release/2.4")
                    .row("Started by", "Ana Ruiz")
                    .row_with("Commit", Text::mono("64d080fb"))
                    .row_with("State", Badge::new("Passed").status(Status::Success).dot()),
                r#"PropertyList::new()
    .row("Branch", "release/2.4")
    .row_with("State", Badge::new("Passed").status(Status::Success).dot())"#,
                cx,
            ),
            story(
                "menus",
                "Picker, menu button and overflow menu",
                "A picker states what it changes and its current value. Menus hold the actions that do not deserve a button.",
                row()
                    .child(
                        Picker::new("demo-picker", "Range")
                            .options(["Last hour", "Last 24 hours", "Last 7 days"])
                            .selected(g.range)
                            .on_select(Gallery::on(cx, |g, i, _, _| g.range = i)),
                    )
                    .child(MenuButton::new(
                        "demo-menu",
                        Button::new("demo-menu-button", "New").trailing_icon(IconName::ChevronDown),
                        |menu, _, _| {
                            menu.item(PopupMenuItem::new("Document"))
                                .item(PopupMenuItem::new("Folder"))
                                .separator()
                                .item(PopupMenuItem::new("Import…"))
                        },
                    ))
                    .child(more_menu("demo-more", |menu, _, _| {
                        menu.item(PopupMenuItem::new("Duplicate"))
                            .item(PopupMenuItem::new("Archive"))
                    })),
                r#"Picker::new("range", "Range").options(["Last hour", "Last 24 hours"]).selected(0)
more_menu("more", |menu, _, _| menu.item(PopupMenuItem::new("Duplicate")))"#,
                cx,
            ),
            story(
                "settings",
                "Settings group",
                "One decision per row: what it is on the left, the control on the right, consequences below.",
                div().max_w(px(560.)).child(
                    SettingsGroup::new("demo-settings", "Updates")
                        .row(
                            SettingsRow::new(
                                "Install automatically",
                                Switch::new("demo-auto")
                                    .accessibility_label("Install automatically")
                                    .checked(g.switches[0])
                                    .on_change(Gallery::on(cx, |g, on, _, _| g.switches[0] = on)),
                            )
                            .description("Between 02:00 and 05:00, when the Mac is idle."),
                        )
                        .row(SettingsRow::new(
                            "Channel",
                            SegmentedControl::new("demo-channel")
                                .options(["Stable", "Preview"])
                                .selected(g.view_mode.min(1))
                                .on_select(Gallery::on(cx, |g, i, _, _| g.view_mode = i)),
                        ))
                        .footer("Updates are signed and can be rolled back."),
                ),
                r#"SettingsGroup::new("updates", "Updates")
    .row(SettingsRow::new("Install automatically", switch).description("When the Mac is idle."))
    .footer("Updates are signed.")"#,
                cx,
            ),
            story(
                "action-bar",
                "Action bar",
                "What can be done with the selection, and the keys that do it, always in the same place.",
                ActionBar::new()
                    .child(Text::caption("3 documents"))
                    .action(
                        Button::new("bar-open", "Open")
                            .ghost()
                            .small()
                            .shortcut("⏎")
                            .show_shortcut(),
                    )
                    .action(
                        Button::new("bar-actions", "Actions")
                            .ghost()
                            .small()
                            .shortcut("⌘K")
                            .show_shortcut(),
                    ),
                r#"ActionBar::new()
    .child(Text::caption("3 documents"))
    .action(Button::new("open", "Open").ghost().small().shortcut("⏎").show_shortcut())"#,
                cx,
            ),
        ],
    )
}
