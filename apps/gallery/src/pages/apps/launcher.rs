//! A keyboard-first launcher: type, move, read the detail, press Return.

use prism_ui::gpui::{
    AnyElement, App, AppContext as _, Context, Entity, IntoElement, ParentElement, SharedString,
    Styled, Window, div, px, relative,
};
use prism_ui::kit::{
    Command, CommandGroup, CommandItem, CommandState, IndexPath, PopupMenuItem, Sizable as _,
};
use prism_ui::prelude::*;

use super::master_detail;
use crate::app::Gallery;

struct Entry {
    title: &'static str,
    context: &'static str,
    icon: IconName,
    /// Of its tile: one per application.
    hue: f32,
    about: &'static str,
    action: &'static str,
    facts: &'static [(&'static str, &'static str)],
}

/// Title of the group, what each row is, and the rows.
const GROUPS: [(&str, &str, &[Entry]); 3] = [
    (
        "Suggestions",
        "Suggested",
        &[
            Entry {
                title: "Deploy checkout",
                context: "Operations",
                icon: IconName::Rocket,
                hue: 265.,
                about: "Builds the release branch, runs the canary for ten minutes and promotes it if errors stay under the objective.",
                action: "Deploy",
                facts: &[
                    ("Version", "2.4.2"),
                    ("Environment", "Production"),
                    ("Last run", "Yesterday, 18:04"),
                    ("Usually takes", "14 min"),
                ],
            },
            Entry {
                title: "Open incident 482",
                context: "Search",
                icon: IconName::TriangleAlert,
                hue: 35.,
                about: "Search latency crossed its objective at 14:20. Kenji Sato is investigating a saturated connection pool.",
                action: "Open incident",
                facts: &[
                    ("Severity", "2"),
                    ("Started", "14:20"),
                    ("Owner", "Kenji Sato"),
                    ("Affected", "eu-west-1"),
                ],
            },
            Entry {
                title: "Join design review",
                context: "Calendar",
                icon: IconName::Calendar,
                hue: 20.,
                about: "Weekly review of the desktop applications. The agenda has three items.",
                action: "Join",
                facts: &[
                    ("Starts", "In 12 minutes"),
                    ("Duration", "45 min"),
                    ("Guests", "6 people"),
                ],
            },
        ],
    ),
    (
        "Commands",
        "Command",
        &[
            Entry {
                title: "Search logs",
                context: "Observability",
                icon: IconName::ScrollText,
                hue: 200.,
                about: "Full-text search over the last 30 days of structured logs from every service.",
                action: "Search",
                facts: &[("Retention", "30 days"), ("Indexed", "1.2 TB")],
            },
            Entry {
                title: "Rotate a secret",
                context: "Vault",
                icon: IconName::KeyRound,
                hue: 75.,
                about: "Issues a new version, updates the services that use it and retires the previous one after a day.",
                action: "Choose secret",
                facts: &[("Due soon", "1 secret"), ("Policy", "Every 90 days")],
            },
            Entry {
                title: "Create a branch",
                context: "Repositories",
                icon: IconName::GitBranch,
                hue: 305.,
                about: "Creates a branch from the default one and opens it in a new worktree.",
                action: "Create",
                facts: &[("Repository", "payments-api"), ("From", "main")],
            },
        ],
    ),
    (
        "Files",
        "File",
        &[
            Entry {
                title: "Release checklist",
                context: "Notes",
                icon: IconName::FileText,
                hue: 235.,
                about: "What to verify before a release: migrations, dashboards, feature flags and the rollback plan.",
                action: "Open",
                facts: &[
                    ("Edited", "Today, 09:12"),
                    ("Size", "4 KB"),
                    ("Where", "Notes/Operations"),
                ],
            },
            Entry {
                title: "architecture.md",
                context: "payments-api",
                icon: IconName::FileCode,
                hue: 155.,
                about: "Boundaries between the ledger, the gateway and the workers, with the decisions behind them.",
                action: "Open",
                facts: &[
                    ("Edited", "12 September"),
                    ("Size", "18 KB"),
                    ("Where", "payments-api/docs"),
                ],
            },
        ],
    ),
];

pub struct LauncherState {
    command: Entity<CommandState>,
    selected: IndexPath,
}

impl LauncherState {
    pub fn new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            command: cx.new(|cx| CommandState::new(window, cx)),
            selected: IndexPath::default(),
        }
    }
}

fn row(entry: &'static Entry, kind: &'static str) -> impl IntoElement {
    div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap(px(10.))
        .child(IconTile::new(entry.icon, entry.hue))
        .child(Text::new(entry.title).truncate())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(Text::secondary(entry.context).truncate()),
        )
        .child(Text::caption(kind))
}

fn run(entry: &'static Entry, window: &mut Window, cx: &mut App) {
    toast(
        window,
        cx,
        Status::Info,
        entry.action,
        Some(entry.title.into()),
    );
}

pub fn launcher(g: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let at = |ix: IndexPath| {
        GROUPS
            .get(ix.section)
            .and_then(|(_, _, rows)| rows.get(ix.row))
    };
    let entry = at(g.launcher.selected).unwrap_or(&GROUPS[0].2[0]);
    let select = Gallery::on(cx, |g, ix: IndexPath, _, _| g.launcher.selected = ix);
    let mut command = Command::new(&g.launcher.command)
        .large()
        .bordered(false)
        .bg(prism_ui::gpui::transparent_black())
        .placeholder("Search apps, commands and files…")
        .max_h(relative(1.))
        .size_full()
        .on_select(select)
        .on_confirm(move |ix, window, cx| {
            if let Some(entry) = at(ix) {
                run(entry, window, cx)
            }
        });
    for (title, kind, entries) in GROUPS {
        command = command.group(CommandGroup::new().label(title).items(entries.iter().map(
            |entry| {
                CommandItem::new()
                    .label(entry.title)
                    .keywords([entry.context])
                    .child(move |_, _| row(entry, kind))
            },
        )));
    }
    let detail = Page::untitled(SharedString::from(entry.title))
        .max_width(520.)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .pt(px(20.))
                .child(IconTile::new(entry.icon, entry.hue).size(56.))
                .child(Text::new(entry.title).role(TextRole::Title2))
                .child(Text::new(entry.about).tone(Tone::Secondary)),
        )
        .child(
            entry
                .facts
                .iter()
                .fold(PropertyList::new(), |list, (k, v)| list.row(*k, *v)),
        );
    let actions = ActionBar::new()
        .child(IconTile::new(entry.icon, entry.hue).size(16.))
        .child(Text::caption(entry.context))
        .action(
            Button::new("run", entry.action)
                .ghost()
                .small()
                .shortcut("⏎")
                .show_shortcut()
                .on_click(move |_, window, cx| run(entry, window, cx)),
        )
        .action(more_menu("more", |menu, _, _| {
            menu.item(PopupMenuItem::new("Copy link"))
                .item(PopupMenuItem::new("Add to favorites"))
                .separator()
                .item(PopupMenuItem::new("Hide suggestion"))
        }));
    // Rows keep the inset of every other list: their icons on the margin.
    let list = div().size_full().px(px(12.)).child(command);
    master_detail(380., list, detail, actions, cx)
}
