//! Component catalog pages.

use prism_ui::gpui::{
    AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, Window, div, px,
};
use prism_ui::kit::{DataTable, Input, ListItem, Select, Textarea, WindowExt as _, tree};
use prism_ui::prelude::*;

use crate::app::Gallery;
use crate::story::{heading, page, row, stack, story};

pub fn buttons(g: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    page(
        "Buttons",
        "Push buttons on GPUI Kit's accessible button behavior (Enter/Space activation, focus ring, button role). Shape, weight and color follow the visual language.",
        vec![
            story(
                "variants",
                "Variants",
                "One primary action per view; tonal and outline for secondary emphasis; ghost for toolbars; destructive for irreversible actions.",
                row().children(ButtonVariant::ALL.iter().map(|v| {
                    Button::new(SharedString::from(format!("v-{}", v.name())), v.name()).variant(*v)
                })),
                r#"Button::new("save", "Save").primary()
Button::new("more", "More").tonal()
Button::new("delete", "Delete").destructive()"#,
                cx,
            ),
            story(
                "sizes",
                "Sizes & icons",
                "Heights come from the language and density.",
                stack(12.)
                    .child(row().children(ControlSize::ALL.iter().map(|s| {
                        Button::new(SharedString::from(format!("s-{}", s.name())), s.name())
                            .primary()
                            .size(*s)
                            .icon(IconName::Plus)
                    })))
                    .child(
                        row()
                            .child(
                                Button::new("i-trailing", "Continue")
                                    .trailing_icon(IconName::ArrowRight),
                            )
                            .child(
                                Button::new("i-full", "Upload")
                                    .icon(IconName::Upload)
                                    .outline(),
                            )
                            .child(IconButton::new("i-1", IconName::Bell, "Notifications"))
                            .child(
                                IconButton::new("i-2", IconName::Settings, "Settings")
                                    .variant(ButtonVariant::Secondary),
                            )
                            .child(
                                IconButton::new("i-3", IconName::Heart, "Favorite")
                                    .variant(ButtonVariant::Tonal),
                            ),
                    ),
                r#"Button::new("add", "Add").primary().size(ControlSize::Large).icon(IconName::Plus)
IconButton::new("bell", IconName::Bell, "Notifications") // label is the accessible name"#,
                cx,
            ),
            story(
                "states",
                "States",
                "Disabled, loading and toggled. Loading blocks activation and shows a spinner (slowed under Reduce Motion).",
                row()
                    .child(
                        Button::new("st-disabled", "Disabled")
                            .primary()
                            .disabled(true),
                    )
                    .child(
                        Button::new("st-loading", if g.loading { "Saving…" } else { "Save" })
                            .primary()
                            .loading(g.loading)
                            .on_click(Gallery::click(cx, |g, _, _| g.loading = true)),
                    )
                    .child(
                        Button::new("st-reset", "Reset")
                            .ghost()
                            .on_click(Gallery::click(cx, |g, _, _| g.loading = false)),
                    )
                    .child(
                        Button::new("st-toggle", "Bold")
                            .icon(IconName::Bold)
                            .ghost()
                            .selected(g.switches[3])
                            .on_click(Gallery::click(cx, |g, _, _| g.switches[3] = !g.switches[3])),
                    )
                    .child(Spinner::new()),
                r#"Button::new("save", "Save").primary().loading(saving)
Button::new("bold", "Bold").ghost().selected(is_bold)"#,
                cx,
            ),
        ],
    )
}

pub fn selection(g: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    page(
        "Selection",
        "Switches, checkboxes, radios, segmented controls, chips and sliders. All expose roles, checked state and labels to assistive technology.",
        vec![
            story(
                "switch",
                "Switch",
                "Animated knob; Material grows the knob when on, Apple keeps it constant.",
                stack(12.)
                    .child(
                        Switch::new("sw-1")
                            .label("Wi-Fi")
                            .checked(g.switches[0])
                            .on_change(Gallery::on(cx, |g, v, _, _| g.switches[0] = v)),
                    )
                    .child(
                        Switch::new("sw-2")
                            .label("Bluetooth")
                            .checked(g.switches[1])
                            .on_change(Gallery::on(cx, |g, v, _, _| g.switches[1] = v)),
                    )
                    .child(row().children(ControlSize::ALL.iter().map(|s| {
                        Switch::new(SharedString::from(format!("sw-s-{}", s.name())))
                            .accessibility_label(format!("{} switch", s.name()))
                            .size(*s)
                            .checked(g.switches[2])
                            .on_change(Gallery::on(cx, |g, v, _, _| g.switches[2] = v))
                    })))
                    .child(
                        Switch::new("sw-d")
                            .label("Disabled")
                            .checked(true)
                            .disabled(true),
                    ),
                r#"Switch::new("wifi").label("Wi-Fi").checked(on).on_change(|on, _, cx| { /* … */ })"#,
                cx,
            ),
            story(
                "checkbox",
                "Checkbox & radio",
                "Checkboxes support an indeterminate state; radios announce their position in the group.",
                div()
                    .flex()
                    .gap(px(48.))
                    .child(
                        stack(10.)
                            .child(
                                Checkbox::new("cb-all")
                                    .label("Select all")
                                    .when(g.checks.iter().all(|c| *c), |c| c.checked(true))
                                    .when(
                                        g.checks.iter().any(|c| *c) && !g.checks.iter().all(|c| *c),
                                        |c| c.indeterminate(),
                                    )
                                    .on_change(Gallery::on(cx, |g, v, _, _| g.checks = [v; 3])),
                            )
                            .children((0..3).map(|i| {
                                Checkbox::new(SharedString::from(format!("cb-{i}")))
                                    .label(["Email", "Push", "SMS"][i])
                                    .checked(g.checks[i])
                                    .on_change(Gallery::on(cx, move |g, v, _, _| g.checks[i] = v))
                            })),
                    )
                    .child(
                        stack(10.).children(
                            ["Automatic", "Every hour", "Daily", "Manual"]
                                .iter()
                                .enumerate()
                                .map(|(i, l)| {
                                    Radio::new(SharedString::from(format!("radio-{i}")), *l)
                                        .checked(g.radio == i)
                                        .position(i + 1, 4)
                                        .disabled(i == 3)
                                        .on_select(Gallery::act(cx, move |g, _, _| g.radio = i))
                                }),
                        ),
                    ),
                r#"Checkbox::new("all").label("Select all").indeterminate()
Radio::new("daily", "Daily").checked(sel == 2).position(3, 4).on_select(|_, cx| { /* … */ })"#,
                cx,
            ),
            story(
                "segmented",
                "Segmented control",
                "A sliding indicator with the StateChange transition.",
                stack(12.)
                    .max_w(px(520.))
                    .child(
                        SegmentedControl::new("seg-1")
                            .options(["Day", "Week", "Month", "Year"])
                            .selected(g.segment)
                            .on_select(Gallery::on(cx, |g, v, _, _| g.segment = v)),
                    )
                    .child(
                        SegmentedControl::new("seg-2")
                            .option_with_icon("List", IconName::List)
                            .option_with_icon("Grid", IconName::LayoutGrid)
                            .option_with_icon("Columns", IconName::Columns3)
                            .selected(g.view_mode)
                            .on_select(Gallery::on(cx, |g, v, _, _| g.view_mode = v)),
                    ),
                r#"SegmentedControl::new("range").options(["Day", "Week", "Month"]).selected(ix).on_select(|ix, _, cx| { /* … */ })"#,
                cx,
            ),
            story(
                "chips",
                "Chips",
                "Filter chips toggle; input chips can be removed.",
                row()
                    .children(
                        ["Rust", "GPUI", "macOS", "Windows", "Linux"]
                            .iter()
                            .enumerate()
                            .map(|(i, l)| {
                                Chip::new(SharedString::from(format!("chip-{i}")), *l)
                                    .selected(g.chips[i])
                                    .on_click(Gallery::click(cx, move |g, _, _| {
                                        g.chips[i] = !g.chips[i]
                                    }))
                            }),
                    )
                    .child(
                        Chip::new("chip-remove", "owner:platform")
                            .icon(IconName::User)
                            .on_remove(|_, _, _| {}),
                    ),
                r#"Chip::new("rust", "Rust").selected(on).on_click(|_, _, cx| { /* … */ })"#,
                cx,
            ),
            story(
                "slider",
                "Slider",
                "Drawn by PRISM on GPUI Kit's slider behavior (dragging, keyboard steps, accessible value). In Liquid Glass a held knob turns into glass.",
                stack(12.0)
                    .w(px(320.))
                    .child(Slider::new(&g.volume).accessibility_label("Volume"))
                    .child(
                        Slider::new(&g.volume)
                            .accessibility_label("Volume, disabled")
                            .disabled(true),
                    ),
                r#"let volume = cx.new(|_| SliderState::new().min(0.).max(100.).default_value(60.));
Slider::new(&volume).accessibility_label("Volume")"#,
                cx,
            ),
        ],
    )
}

pub fn inputs(g: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    page(
        "Inputs",
        "Text input, multi-line text, selects and form fields. Text editing (IME, selection, undo, accessibility) is GPUI Kit's; PRISM supplies layout and tokens.",
        vec![
            story(
                "fields",
                "Form fields",
                "Field adds a label, description and validation message to any control.",
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(20.))
                    .child(
                        div().w(px(300.)).child(
                            Field::new(
                                "Full name",
                                control_sized(Input::new(&g.name), ControlSize::Medium, cx),
                            )
                            .required()
                            .description("As it appears on your ID."),
                        ),
                    )
                    .child(
                        div().w(px(300.)).child(
                            Field::new(
                                "Email",
                                control_sized(Input::new(&g.email), ControlSize::Medium, cx),
                            )
                            .error(Some("Enter a valid email address.")),
                        ),
                    )
                    .child(div().w(px(300.)).child(Field::new(
                        "Region",
                        control_sized(
                            Select::new(&g.region).placeholder("Choose a region"),
                            ControlSize::Medium,
                            cx,
                        ),
                    )))
                    .child(
                        div()
                            .w(px(620.))
                            .child(Field::new("Notes", Textarea::new(&g.notes))),
                    ),
                r#"let name = cx.new(|cx| InputState::new(window, cx).placeholder("Ada Lovelace"));
Field::new("Full name", control_sized(Input::new(&name), ControlSize::Medium, cx)).required().description("As it appears on your ID.")
Field::new("Email", control_sized(Input::new(&email), ControlSize::Medium, cx)).error(Some("Enter a valid email address."))"#,
                cx,
            ),
            story(
                "search",
                "Search",
                "A search field with leading icon.",
                div().w(px(360.)).child(
                    control_sized(Input::new(&g.search), ControlSize::Medium, cx)
                        .prefix(Icon::new(IconName::Search).tone(Tone::Tertiary)),
                ),
                r#"control_sized(Input::new(&search), ControlSize::Medium, cx).prefix(Icon::new(IconName::Search).tone(Tone::Tertiary))"#,
                cx,
            ),
        ],
    )
}

pub fn display(g: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    page(
        "Display",
        "Cards, badges, avatars, banners, progress, skeletons, empty states, stats and keyboard hints.",
        vec![
            story(
                "cards",
                "Card",
                "The default container; Liquid Glass raises it, Professional outlines it, Material tints it.",
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(16.))
                    .child(
                        Card::new("card-1")
                            .title("Weekly report")
                            .subtitle("Generated every Monday")
                            .action(IconButton::new("card-more", IconName::Ellipsis, "More"))
                            .w(px(300.))
                            .child(Text::secondary(
                                "Throughput rose 12% while p95 latency stayed under 180 ms.",
                            ))
                            .child(
                                row()
                                    .child(Button::new("card-open", "Open").primary().small())
                                    .child(Button::new("card-share", "Share").small()),
                            ),
                    )
                    .child(
                        Stat::new("stat-1", "Active users", "12,480")
                            .delta("+4.2% vs last week", true)
                            .icon(IconName::Users)
                            .spark([3., 4., 3.5, 5., 6., 5.5, 7.])
                            .w(px(260.)),
                    ),
                r#"Card::new("report").title("Weekly report").subtitle("Generated every Monday").action(menu).child(body)
Stat::new("users", "Active users", "12,480").delta("+4.2%", true).spark(values)"#,
                cx,
            ),
            pictures(g, cx),
            story(
                "badges",
                "Badges, avatars & keys",
                "Status is semantic and color-blind safe (dot + label).",
                stack(12.)
                    .child(
                        row()
                            .children(
                                Status::ALL
                                    .iter()
                                    .map(|s| Badge::new(s.name()).status(*s).dot()),
                            )
                            .children(
                                Status::ALL
                                    .iter()
                                    .map(|s| Badge::new(s.name()).status(*s).plain()),
                            ),
                    )
                    .child(
                        row()
                            .child(Avatar::new("Ada Lovelace").presence(Status::Success))
                            .child(Avatar::new("Grace Hopper").size(40.))
                            .child(
                                Avatar::new("Alan Turing")
                                    .size(48.)
                                    .presence(Status::Warning),
                            )
                            .child(Kbd::new("⌘K"))
                            .child(Kbd::new("⇧⌘P")),
                    )
                    .child(
                        row()
                            .child(IconTile::new(IconName::Rocket, 265.).size(28.))
                            .child(IconTile::new(IconName::Calendar, 25.).size(28.))
                            .child(IconTile::new(IconName::FileText, 150.).size(28.)),
                    ),
                r#"Badge::new("Live").status(Status::Success).dot()
Avatar::new("Ada Lovelace").presence(Status::Success)
IconTile::new(IconName::Rocket, 265.)
Kbd::new("⌘K")"#,
                cx,
            ),
            story(
                "feedback",
                "Banners & progress",
                "Inline messages use the alert role; progress exposes its value.",
                stack(12.)
                    .child(
                        Banner::new(Status::Success, "Deployment complete")
                            .message("checkout v2.4.1 is live in production."),
                    )
                    .child(
                        Banner::new(Status::Warning, "Certificate expires in 6 days")
                            .action(Button::new("renew", "Renew").small()),
                    )
                    .child(
                        Banner::new(Status::Danger, "Build failed")
                            .message("3 tests failed in identity::tokens."),
                    )
                    .child(ProgressBar::new("p-1", 0.68).label("Uploading assets"))
                    .child(ProgressBar::indeterminate("p-2").status(Status::Info)),
                r#"Banner::new(Status::Warning, "Certificate expires in 6 days").action(Button::new("renew", "Renew"))
ProgressBar::new("upload", 0.68).label("Uploading assets")"#,
                cx,
            ),
            story(
                "loading",
                "Skeletons & empty states",
                "Skeletons shimmer (static under Reduce Motion).",
                div()
                    .flex()
                    .gap(px(32.))
                    .child(
                        stack(10.)
                            .w(px(260.))
                            .child(
                                row().child(Skeleton::circle(36.)).child(
                                    stack(6.)
                                        .child(Skeleton::line(140.))
                                        .child(Skeleton::line(90.)),
                                ),
                            )
                            .child(Skeleton::block(80.)),
                    )
                    .child(
                        EmptyState::new(IconName::Inbox, "No messages")
                            .message("When teammates mention you, it shows up here.")
                            .action(Button::new("es-compose", "Compose").primary().small()),
                    ),
                r#"Skeleton::circle(36.)
EmptyState::new(IconName::Inbox, "No messages").message("…").action(Button::new("compose", "Compose").primary())"#,
                cx,
            ),
            story(
                "separator",
                "Separator",
                "Hairlines in the separator color.",
                stack(10.)
                    .child(Text::secondary("Above"))
                    .child(Separator::horizontal())
                    .child(Text::secondary("Below")),
                r#"Separator::horizontal()"#,
                cx,
            ),
            div().h(px(1.)).when(g.expanded, |d| d).into_any_element(),
        ],
    )
}

pub fn navigation(g: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    page(
        "Navigation",
        "Sidebars, toolbars, tabs, breadcrumbs and pagination. This window's own sidebar and toolbar are these components.",
        vec![
            story(
                "tabs",
                "Tabs",
                "Capsule tabs in Liquid Glass and Minimal; underline tabs in Material and Professional.",
                stack(16.)
                    .child(
                        Tabs::new("tabs-1")
                            .tab_with("Overview", Some(IconName::LayoutDashboard), None)
                            .tab_with("Activity", Some(IconName::Activity), Some("12".into()))
                            .tab_with("Settings", Some(IconName::Settings), None)
                            .selected(g.tab)
                            .on_select(Gallery::on(cx, |g, v, _, _| g.tab = v)),
                    )
                    .child(Text::secondary(
                        ["Overview content", "Activity content", "Settings content"][g.tab.min(2)],
                    )),
                r#"Tabs::new("tabs").tab("Overview").tab_with("Activity", Some(IconName::Activity), Some("12".into())).selected(ix)"#,
                cx,
            ),
            story(
                "pill-nav",
                "Pill navigation",
                "The sections of an app with no sidebar, as one floating pill. The current one is neutral and at full contrast; the accent stays for actions.",
                stack(16.)
                    .child(
                        div().flex().justify_center().child(
                            PillNav::new("pill-1")
                                .items(["Clean", "Apps", "Optimize", "Analyze", "Status"])
                                .selected(g.pill)
                                .on_select(Gallery::on(cx, |g, v, _, _| g.pill = v)),
                        ),
                    )
                    .child(div().flex().justify_center().child(Text::secondary(
                        ["Clean", "Apps", "Optimize", "Analyze", "Status"][g.pill.min(4)],
                    ))),
                r#"PillNav::new("sections").items(["Clean", "Apps", "Status"]).selected(ix).on_select(|ix, _, cx| { /* … */ })"#,
                cx,
            ),
            story(
                "breadcrumbs",
                "Breadcrumbs & pagination",
                "",
                stack(16.)
                    .child(
                        Breadcrumbs::new("crumbs")
                            .crumb("Workspace")
                            .crumb("Services")
                            .crumb("checkout")
                            .crumb("Deployments"),
                    )
                    .child(
                        Pagination::new("pages", g.page_num, 24)
                            .on_change(Gallery::on(cx, |g, p, _, _| g.page_num = p)),
                    ),
                r#"Breadcrumbs::new("crumbs").crumb("Workspace").crumb("Services").crumb("checkout")
Pagination::new("pages", page, 24).on_change(|p, _, cx| { /* … */ })"#,
                cx,
            ),
            story(
                "toolbar",
                "Toolbar",
                "Toolbars move the window from empty areas and zoom on double click, like a native title bar. Groups become glass capsules in Liquid Glass.",
                div().w_full().child(
                    Toolbar::new("demo-toolbar")
                        .draggable(false)
                        .leading(IconButton::new("tb-back", IconName::ChevronLeft, "Back"))
                        .title(Text::headline("Inbox"))
                        .trailing(
                            ToolbarGroup::new("tb-group")
                                .child(
                                    IconButton::new("tb-1", IconName::Archive, "Archive")
                                        .size(ControlSize::Small),
                                )
                                .child(
                                    IconButton::new("tb-2", IconName::Trash, "Delete")
                                        .size(ControlSize::Small),
                                )
                                .child(
                                    IconButton::new("tb-3", IconName::Reply, "Reply")
                                        .size(ControlSize::Small),
                                ),
                        ),
                ),
                r#"Toolbar::new("bar").title(Text::headline("Inbox"))
    .trailing(ToolbarGroup::new("actions").child(IconButton::new("archive", IconName::Archive, "Archive")))"#,
                cx,
            ),
            story(
                "sidebar",
                "Sidebar",
                "See this window. In Liquid Glass the sidebar is an inset native glass panel.",
                Text::secondary("Sidebar::new(…) with SidebarSection and SidebarItem."),
                r#"Sidebar::new("nav").width(240.)
    .section(SidebarSection::new("Library")
        .item(SidebarItem::new("home", "Home", IconName::House).selected(true).badge("3")))"#,
                cx,
            ),
        ],
    )
}

pub fn overlays(_: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    page(
        "Overlays",
        "Dialogs, sheets, toasts and the command palette. Overlays render inside the window, where native glass cannot sample app content, so they use the emulated translucent material (see Materials).",
        vec![
            story(
                "dialogs",
                "Dialogs",
                "Modal, focus-trapped, Escape to dismiss.",
                row()
                    .child(
                        Button::new("open-confirm", "Delete project…")
                            .destructive()
                            .on_click(|_, window, cx| {
                                confirm(
                                    window,
                                    cx,
                                    "Delete project?",
                                    "This permanently removes 14 environments and their history.",
                                    "Delete",
                                    true,
                                    |window, cx| {
                                        toast(window, cx, Status::Success, "Project deleted", None)
                                    },
                                )
                            }),
                    )
                    .child(
                        Button::new("open-sheet", "Open sheet").on_click(|_, window, cx| {
                            window.open_sheet(cx, |sheet, _, _| {
                                sheet.title("Filters").child(
                                    stack(12.)
                                        .child(
                                            Checkbox::new("f-1")
                                                .label("Only failures")
                                                .checked(true),
                                        )
                                        .child(Checkbox::new("f-2").label("Include previews"))
                                        .child(Text::secondary("Sheets slide in from the edge.")),
                                )
                            })
                        }),
                    ),
                r#"confirm(window, cx, "Delete project?", "This permanently removes…", "Delete", true, |window, cx| { /* … */ });
window.open_sheet(cx, |sheet, _, _| sheet.title("Filters").child(filters));"#,
                cx,
            ),
            story(
                "toasts",
                "Toasts",
                "Transient notifications stack at the window edge.",
                row().children(Status::ALL.iter().skip(2).map(|s| {
                    let s = *s;
                    Button::new(SharedString::from(format!("toast-{}", s.name())), s.name())
                        .on_click(move |_, window, cx| {
                            toast(
                                window,
                                cx,
                                s,
                                format!("{} notification", s.name()),
                                Some("Sent from the PRISM Gallery.".into()),
                            )
                        })
                })),
                r#"toast(window, cx, Status::Success, "Saved", Some("All changes synced.".into()));"#,
                cx,
            ),
            story(
                "palette",
                "Command palette",
                "Press ⌘K anywhere in the Gallery.",
                row()
                    .child(Kbd::new("⌘K"))
                    .child(Text::secondary("Search pages and switch visual languages")),
                r#"open_command_palette(window, cx, groups, |group, item, window, cx| { /* … */ });"#,
                cx,
            ),
        ],
    )
}

pub fn data(g: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let c = *cx.prism().colors();
    page(
        "Data",
        "Virtualized data grid (2,000 rows; sortable, resizable columns) and tree, from GPUI Kit, themed by PRISM.",
        vec![
            story(
                "grid",
                "Data grid",
                "Only visible rows are rendered.",
                div()
                    .h(px(360.))
                    .w_full()
                    .child(DataTable::new(&g.table).stripe(true)),
                r#"let table = cx.new(|cx| TableState::new(MyDelegate::new(rows), window, cx));
DataTable::new(&table).stripe(true)"#,
                cx,
            ),
            story(
                "tree",
                "Tree",
                "Keyboard navigable; folders expand and collapse.",
                div().h(px(240.)).w(px(320.)).child(tree(
                    &g.tree,
                    move |ix, entry, selected, _, _| {
                        let icon = if entry.is_folder() {
                            if entry.is_expanded() {
                                IconName::FolderOpen
                            } else {
                                IconName::Folder
                            }
                        } else {
                            IconName::File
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
                    },
                )),
                r#"tree(&state, |ix, entry, selected, _, _| ListItem::new(ix).selected(selected).child(entry.item().label.clone()))"#,
                cx,
            ),
        ],
    )
}

pub fn developer(g: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let levels = [
        LogLevel::Trace,
        LogLevel::Info,
        LogLevel::Warn,
        LogLevel::Error,
    ];
    let level_ix = levels.iter().position(|l| *l == g.log_level).unwrap_or(0);
    page(
        "Developer Tools",
        "Building blocks for engineering apps: virtualized logs, terminal chrome, a code editor and a diff viewer.",
        vec![
            story(
                "logs",
                "Log viewer",
                "50,000 lines, virtualized. Filter by level.",
                stack(10.)
                    .child(
                        SegmentedControl::new("log-level")
                            .size(ControlSize::Small)
                            .options(["All", "Info+", "Warn+", "Errors"])
                            .selected(level_ix)
                            .on_select(Gallery::on(cx, move |g, ix, _, _| {
                                g.log_level = levels[ix]
                            })),
                    )
                    .child(
                        div()
                            .h(px(260.))
                            .rounded(px(8.))
                            .overflow_hidden()
                            .child(LogView::new("logs", g.logs.clone()).min_level(g.log_level)),
                    ),
                r#"LogView::new("logs", lines.clone()).min_level(LogLevel::Warn)"#,
                cx,
            ),
            story(
                "terminal",
                "Terminal frame",
                "Chrome around a terminal emulator or command output.",
                div().h(px(170.)).child(
                    TerminalFrame::new("term", "cargo test — prism-tokens")
                        .running(true)
                        .child(Text::mono("$ cargo test -p prism-tokens"))
                        .child(Text::mono("running 19 tests"))
                        .child(
                            Text::new("test scheme::tests::every_scheme_meets_wcag ... ok")
                                .role(TextRole::Mono)
                                .tone(Tone::Success),
                        )
                        .child(Text::mono("test result: ok. 19 passed; 0 failed")),
                ),
                r#"TerminalFrame::new("term", "cargo test").running(true).child(output)"#,
                cx,
            ),
            story(
                "editor",
                "Code editor",
                "Syntax highlighting, line numbers, IME and undo from GPUI Kit's editor.",
                div().h(px(300.)).child(CodeEditor::new(&g.editor)),
                r#"let state = code_editor_state("rust", source, window, cx);
CodeEditor::new(&state)"#,
                cx,
            ),
            story(
                "diff",
                "Diff viewer",
                "Unified diff with syntax highlighting.",
                div().h(px(360.)).child(match &g.diff {
                    Some(d) => DiffView::new(d).into_any_element(),
                    None => Banner::new(Status::Danger, "Could not parse the sample patch")
                        .into_any_element(),
                }),
                r#"let diff = diff_state(patch, cx)?;
DiffView::new(&diff)"#,
                cx,
            ),
        ],
    )
}

#[allow(dead_code)]
fn _heading() -> AnyElement {
    heading("", None)
}

/// Pictures of several sizes, and one that grows to fill its view.
fn pictures(g: &mut Gallery, cx: &mut Context<Gallery>) -> AnyElement {
    let names = ["Torres del Paine", "Wadi Rum", "Tromsø", "Isle of Skye"];
    let spans = [(2, 2), (1, 1), (1, 1), (2, 1)];
    let this = cx.entity().downgrade();
    let mut mosaic = Mosaic::new("picture-mosaic", 120.0);
    for (ix, (name, (columns, rows))) in names.into_iter().zip(spans).enumerate() {
        let Some(image) = super::apps::atlas_sample(g, ix + 1, cx) else {
            continue;
        };
        let this = this.clone();
        mosaic = mosaic.tile_spanning(
            columns,
            rows,
            Picture::new(("picture", ix), image, name)
                .title(name)
                .on_open(move |from, _, cx| {
                    let _ = this.update(cx, |g, cx| {
                        g.picture_open = Some((from, false));
                        cx.notify();
                    });
                })
                .size_full(),
        );
    }
    let open = g.picture_open.and_then(|(from, closing)| {
        let image = super::apps::atlas_sample(g, 1, cx)?;
        let (close, closed) = (this.clone(), this.clone());
        Some(
            Expand::new("picture-expand", from, !closing, move |progress, _, _| {
                Picture::new("picture-open", image, names[0])
                    .title(names[0])
                    .subtitle("Chile")
                    .legend_opacity(progress)
                    .on_open(move |_, _, cx| {
                        let _ = close.update(cx, |g, cx| {
                            if let Some(open) = &mut g.picture_open {
                                open.1 = true;
                            }
                            cx.notify();
                        });
                    })
                    .size_full()
                    .into_any_element()
            })
            .on_closed(move |_, cx| {
                let _ = closed.update(cx, |g, cx| {
                    g.picture_open = None;
                    cx.notify();
                });
            }),
        )
    });
    story(
        "pictures",
        "Picture, Mosaic & Expand",
        "Pictures cover their box and carry a legend. A mosaic gives a collection a protagonist; the one you choose grows out of its tile. Choose it again to send it back.",
        div()
            .relative()
            .w_full()
            .max_w(px(640.))
            .child(mosaic)
            .children(open),
        r#"Mosaic::new("places", 240.0)
    .tile_spanning(2, 2, Picture::new("paine", image, "Granite towers").title("Torres del Paine").on_open(open))
    .tile(Picture::new("rum", image, "Sandstone hills").title("Wadi Rum"))
// Last in a relative parent, while a picture is open or closing:
Expand::new("detail", from, open, |progress, _, _| detail(progress)).on_closed(forget)"#,
        cx,
    )
}
