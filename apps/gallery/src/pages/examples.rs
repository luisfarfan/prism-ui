//! Example applications composed only from PRISM components.

use prism_ui::gpui::{
    AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, Window, div, px,
};
use prism_ui::kit::{
    DataTable, Input, ListItem, Select, h_resizable, resizable_panel, tree, v_resizable,
};
use prism_ui::prelude::*;
use prism_ui::tokens::Weight;

use crate::app::Gallery;
use crate::story::{kv, page, row, stack};

pub fn dashboard(g: &mut Gallery, _: &mut Window, _cx: &mut Context<Gallery>) -> AnyElement {
    let activity = [
        (
            "Ana Ruiz",
            "deployed checkout v2.4.1 to production",
            "2m",
            Status::Success,
        ),
        (
            "Kenji Sato",
            "opened incident #482 in search",
            "14m",
            Status::Danger,
        ),
        (
            "Maya Cohen",
            "approved the ledger migration",
            "38m",
            Status::Info,
        ),
        (
            "Omar Haddad",
            "rotated SIGNING_SECRET",
            "1h",
            Status::Neutral,
        ),
        (
            "Lena Vogel",
            "rolled back media v1.9.0",
            "3h",
            Status::Warning,
        ),
    ];
    page(
        "Dashboard",
        "An operations overview: metrics, health, activity and recent deployments.",
        vec![
            row()
                .gap(px(16.))
                .child(
                    Stat::new("d-req", "Requests / min", "48.2k")
                        .delta("+6.1%", true)
                        .icon(IconName::Activity)
                        .spark([4., 5., 4.6, 6., 6.4, 7., 7.6, 8.])
                        .w(px(240.)),
                )
                .child(
                    Stat::new("d-lat", "p95 latency", "182 ms")
                        .delta("−11 ms", true)
                        .icon(IconName::Timer)
                        .spark([8., 7., 7.4, 6.8, 6., 5.9, 5.5, 5.2])
                        .w(px(240.)),
                )
                .child(
                    Stat::new("d-err", "Error rate", "0.42%")
                        .delta("+0.08 pts", false)
                        .icon(IconName::TriangleAlert)
                        .spark([2., 2.2, 2.1, 2.6, 3., 2.8, 3.3, 3.4])
                        .w(px(240.)),
                )
                .child(
                    Stat::new("d-cost", "Cloud spend (MTD)", "$18,940")
                        .delta("−3.4%", true)
                        .icon(IconName::Wallet)
                        .spark([5., 5.4, 5.2, 5.1, 4.9, 4.8, 4.9, 4.7])
                        .w(px(240.)),
                )
                .into_any_element(),
            div()
                .flex()
                .flex_wrap()
                .gap(px(16.))
                .child(
                    Card::new("d-health")
                        .title("Service health")
                        .subtitle("Last 24 hours")
                        .w(px(460.))
                        .children(
                            [
                                ("checkout", 0.999, Status::Success),
                                ("search", 0.982, Status::Warning),
                                ("identity", 1.0, Status::Success),
                                ("media", 0.941, Status::Danger),
                            ]
                            .into_iter()
                            .map(|(name, up, st)| {
                                stack(6.)
                                    .child(
                                        div()
                                            .flex()
                                            .justify_between()
                                            .child(Text::new(name).weight(Weight::MEDIUM))
                                            .child(
                                                Badge::new(format!("{:.1}% uptime", up * 100.))
                                                    .status(st)
                                                    .dot(),
                                            ),
                                    )
                                    .child(
                                        ProgressBar::new(
                                            SharedString::from(format!("up-{name}")),
                                            up as f32,
                                        )
                                        .status(st),
                                    )
                            }),
                        ),
                )
                .child(
                    Card::new("d-activity")
                        .title("Activity")
                        .action(Button::new("d-all", "View all").ghost().small())
                        .w(px(500.))
                        .children(activity.iter().map(|(who, what, when, st)| {
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.))
                                .py(px(4.))
                                .child(Avatar::new(*who).size(28.).presence(*st))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .child(Text::new(format!("{who} {what}")).truncate()),
                                )
                                .child(Text::caption(*when))
                        })),
                )
                .into_any_element(),
            Card::new("d-deploys")
                .title("Recent deployments")
                .subtitle("2,000 rows · virtualized")
                .child(
                    div()
                        .h(px(300.))
                        .child(DataTable::new(&g.table).stripe(true)),
                )
                .into_any_element(),
        ],
    )
}

pub fn settings(g: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let sections = ["General", "Notifications", "Privacy", "Advanced"];
    let body: AnyElement = match g.settings_tab {
        0 => stack(16.)
            .child(
                Card::new("s-profile")
                    .title("Profile")
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(14.))
                            .child(Avatar::new("Ada Lovelace").size(52.))
                            .child(
                                stack(2.)
                                    .child(Text::headline("Ada Lovelace"))
                                    .child(Text::secondary("ada@example.com")),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(16.))
                            .child(
                                div()
                                    .flex_1()
                                    .child(Field::new("Display name", Input::new(&g.name))),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .child(Field::new("Region", Select::new(&g.region))),
                            ),
                    ),
            )
            .child(
                Card::new("s-appearance")
                    .title("Appearance")
                    .child(labeled(
                        "Sidebar icons",
                        Some("Show icons next to navigation labels".into()),
                        Switch::new("s-icons")
                            .accessibility_label("Sidebar icons")
                            .checked(g.switches[0])
                            .on_change(Gallery::on(cx, |g, v, _, _| g.switches[0] = v)),
                        cx,
                    ))
                    .child(Separator::horizontal())
                    .child(labeled(
                        "Start page",
                        None,
                        SegmentedControl::new("s-start")
                            .size(ControlSize::Small)
                            .options(["Home", "Recent", "Last"])
                            .selected(g.segment.min(2))
                            .on_select(Gallery::on(cx, |g, v, _, _| g.segment = v)),
                        cx,
                    )),
            )
            .into_any_element(),
        1 => Card::new("s-notify")
            .title("Notifications")
            .child(labeled(
                "Deploy finished",
                Some("When a deployment you started completes".into()),
                Switch::new("n-1")
                    .accessibility_label("Deploy finished")
                    .checked(g.switches[1])
                    .on_change(Gallery::on(cx, |g, v, _, _| g.switches[1] = v)),
                cx,
            ))
            .child(Separator::horizontal())
            .child(labeled(
                "Incidents",
                Some("Pages for services you own".into()),
                Switch::new("n-2")
                    .accessibility_label("Incidents")
                    .checked(g.switches[2])
                    .on_change(Gallery::on(cx, |g, v, _, _| g.switches[2] = v)),
                cx,
            ))
            .child(Separator::horizontal())
            .child(labeled(
                "Weekly digest",
                None,
                Switch::new("n-3")
                    .accessibility_label("Weekly digest")
                    .checked(g.switches[3])
                    .on_change(Gallery::on(cx, |g, v, _, _| g.switches[3] = v)),
                cx,
            ))
            .into_any_element(),
        2 => stack(16.)
            .child(
                Banner::new(Status::Info, "Telemetry is off by default")
                    .message("PRISM apps never collect data unless you enable it."),
            )
            .child(
                Card::new("s-privacy")
                    .title("Data")
                    .children((0..3).map(|i| {
                        Checkbox::new(SharedString::from(format!("p-{i}")))
                            .label(
                                [
                                    "Share crash reports",
                                    "Share usage statistics",
                                    "Allow personalized tips",
                                ][i],
                            )
                            .checked(g.checks[i])
                            .on_change(Gallery::on(cx, move |g, v, _, _| g.checks[i] = v))
                    })),
            )
            .into_any_element(),
        _ => Card::new("s-advanced")
            .title("Danger zone")
            .child(labeled(
                "Reset workspace",
                Some("Removes local caches and preferences".into()),
                Button::new("s-reset", "Reset…")
                    .destructive()
                    .on_click(|_, window, cx| {
                        confirm(
                            window,
                            cx,
                            "Reset workspace?",
                            "Local caches and preferences will be removed.",
                            "Reset",
                            true,
                            |window, cx| {
                                toast(window, cx, Status::Success, "Workspace reset", None)
                            },
                        )
                    }),
                cx,
            ))
            .into_any_element(),
    };
    page(
        "Settings",
        "A preferences window built from labeled rows, cards and form fields.",
        vec![
            div()
                .flex()
                .gap(px(24.))
                .child(
                    stack(2.)
                        .w(px(180.))
                        .children(sections.iter().enumerate().map(|(i, s)| {
                            SidebarItem::new(
                                SharedString::from(format!("set-{i}")),
                                *s,
                                [
                                    IconName::Settings,
                                    IconName::Bell,
                                    IconName::Shield,
                                    IconName::Wrench,
                                ][i],
                            )
                            .selected(g.settings_tab == i)
                            .on_click(Gallery::click(cx, move |g, _, _| g.settings_tab = i))
                        })),
                )
                .child(div().flex_1().child(body))
                .into_any_element(),
        ],
    )
}

pub fn workspace(g: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let c = *cx.prism().colors();
    let main: AnyElement = match g.workspace_tab {
        0 => div()
            .size_full()
            .p(px(8.))
            .child(CodeEditor::new(&g.editor))
            .into_any_element(),
        _ => div()
            .size_full()
            .p(px(8.))
            .child(match &g.diff {
                Some(d) => DiffView::new(d).into_any_element(),
                None => EmptyState::new(IconName::GitCompare, "No changes").into_any_element(),
            })
            .into_any_element(),
    };
    let files = tree(&g.tree, move |ix, entry, selected, _, _| {
        let icon = if entry.is_folder() {
            if entry.is_expanded() {
                IconName::FolderOpen
            } else {
                IconName::Folder
            }
        } else {
            IconName::FileCode
        };
        ListItem::new(ix)
            .selected(selected)
            .pl(px(8. + entry.depth() as f32 * 14.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(Icon::new(icon).size(14.).color(c.text_secondary))
                    .child(entry.item().label.clone()),
            )
    });
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .px(px(16.))
                .py(px(6.))
                .child(
                    Breadcrumbs::new("ws-crumbs")
                        .crumb("prism-demo")
                        .crumb("src")
                        .crumb("ui")
                        .crumb("sidebar.rs"),
                )
                .child(div().flex_1())
                .child(
                    Tabs::new("ws-tabs")
                        .tab_with("Editor", Some(IconName::Code), None)
                        .tab_with("Changes", Some(IconName::GitCompare), Some("1".into()))
                        .selected(g.workspace_tab)
                        .on_select(Gallery::on(cx, |g, v, _, _| g.workspace_tab = v)),
                )
                .child(
                    Button::new("ws-run", "Run")
                        .primary()
                        .small()
                        .icon(IconName::Play),
                ),
        )
        .child(
            div().flex_1().min_h_0().child(
                h_resizable("ws-split")
                    .child(
                        resizable_panel()
                            .size(px(240.))
                            .child(div().size_full().p(px(6.)).child(files)),
                    )
                    .child(
                        resizable_panel().child(
                            v_resizable("ws-vsplit")
                                .child(resizable_panel().child(main))
                                .child(
                                    resizable_panel().size(px(220.)).child(
                                        div().size_full().p(px(8.)).child(
                                            TerminalFrame::new("ws-term", "Output — cargo run")
                                                .running(true)
                                                .child(
                                                    div().h(px(150.)).child(
                                                        LogView::new("ws-logs", g.logs.clone())
                                                            .min_level(LogLevel::Info),
                                                    ),
                                                ),
                                        ),
                                    ),
                                ),
                        ),
                    ),
            ),
        )
        .child(
            StatusBar::new()
                .child(Badge::new("main").status(Status::Accent))
                .child(Text::caption("Rust · UTF-8 · LF"))
                .child(div().flex_1())
                .child(Text::caption("Ln 12, Col 4")),
        )
        .into_any_element()
}

pub fn secrets(g: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let c = *cx.prism().colors();
    let ix = g.secret.min(g.secrets.len().saturating_sub(1));
    let s = g.secrets[ix].clone();
    let progress = s.rotated_days as f32 / s.rotation_days as f32;
    let due = progress >= 0.85;
    let env_status = |env: &str| match env {
        "production" => Status::Danger,
        "staging" => Status::Warning,
        _ => Status::Info,
    };
    let masked: SharedString = if g.reveal {
        s.value.clone()
    } else {
        "•".repeat(24).into()
    };
    let value_for_copy = s.value.clone();
    div()
        .size_full()
        .flex()
        .child(
            div()
                .id("secret-list")
                .w(px(300.))
                .h_full()
                .overflow_y_scroll()
                .border_r_1()
                .border_color(c.separator.hsla())
                .p(px(10.))
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(div().px(px(6.)).pb(px(6.)).child(Text::new("Demo data — not real secrets").role(TextRole::Caption).tone(Tone::Tertiary)))
                .children(g.secrets.iter().enumerate().map(|(i, item)| {
                    let selected = i == ix;
                    div()
                        .id(SharedString::from(format!("secret-{i}")))
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .p(px(8.))
                        .rounded(px(cx.prism().tokens().geometry.radius_sm))
                        .cursor_pointer()
                        .when(selected, |d| d.bg(c.selection.hsla()))
                        .when(!selected, |d| d.hover(|s| s.bg(c.hover_layer.hsla())))
                        .on_click(Gallery::click(cx, move |g, _, _| {
                            g.secret = i;
                            g.reveal = false;
                        }))
                        .child(Icon::new(IconName::KeyRound).size(16.).tone(Tone::Secondary))
                        .child(stack(2.).flex_1().min_w_0().child(Text::mono(item.name.clone()).truncate()).child(Text::caption(item.kind.clone())))
                        .child(Badge::new(item.env.clone()).status(env_status(&item.env)))
                })),
        )
        .child(
            div().id("secret-detail").flex_1().h_full().overflow_y_scroll().child(page(
                &s.name,
                &format!("{} · owned by {}", s.kind, s.owner),
                vec![
                    if due {
                        Banner::new(Status::Warning, "Rotation due soon")
                            .message(format!("Rotated {} days ago; policy is every {} days.", s.rotated_days, s.rotation_days))
                            .action(Button::new("rotate", "Rotate now").small().on_click(|_, window, cx| toast(window, cx, Status::Success, "Rotation scheduled", Some("A new version will be issued.".into()))))
                            .into_any_element()
                    } else {
                        div().into_any_element()
                    },
                    Card::new("secret-value")
                        .title("Value")
                        .action(
                            row()
                                .child(
                                    IconButton::new("reveal", if g.reveal { IconName::EyeOff } else { IconName::Eye }, if g.reveal { "Hide value" } else { "Reveal value" })
                                        .on_click(Gallery::click(cx, |g, _, _| g.reveal = !g.reveal)),
                                )
                                .child(IconButton::new("copy", IconName::Copy, "Copy value").on_click(move |_, window, cx| {
                                    cx.write_to_clipboard(prism_ui::gpui::ClipboardItem::new_string(value_for_copy.to_string()));
                                    toast(window, cx, Status::Success, "Copied to clipboard", Some("Clears in 60 seconds.".into()))
                                })),
                        )
                        .child(div().p(px(12.)).rounded(px(8.)).bg(c.code_background.hsla()).child(Text::mono(masked)))
                        .into_any_element(),
                    Card::new("secret-meta")
                        .title("Details")
                        .child(kv("Environment", Badge::new(s.env.clone()).status(env_status(&s.env)).dot()))
                        .child(kv("Owner", Text::new(s.owner.clone())))
                        .child(kv("Used by", row().children(s.used_by.iter().map(|u| Badge::new(u.clone())))))
                        .child(stack(6.).pt(px(6.)).child(ProgressBar::new("rotation", progress.min(1.)).status(if due { Status::Warning } else { Status::Success }).label(format!("Rotation · {} of {} days", s.rotated_days, s.rotation_days))))
                        .into_any_element(),
                    row()
                        .child(Button::new("s-edit", "New version").icon(IconName::Plus).primary())
                        .child(Button::new("s-delete", "Delete…").destructive().on_click(move |_, window, cx| {
                            confirm(window, cx, "Delete secret?", "Services using it will fail to start. This cannot be undone.", "Delete", true, |window, cx| {
                                toast(window, cx, Status::Info, "Demo only", Some("Nothing was deleted.".into()))
                            })
                        }))
                        .into_any_element(),
                ],
            )),
        )
        .into_any_element()
}
