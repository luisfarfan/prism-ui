//! An operations overview: what needs attention, then what is normal.

use prism_ui::gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, div, px};
use prism_ui::kit::DataTable;
use prism_ui::prelude::*;
use prism_ui::tokens::Weight;

use crate::app::{Gallery, Page as Route};

/// Service, uptime of the day, p95 latency, its share of the latency
/// objective, status and what to know.
const SERVICES: [(&str, &str, &str, f32, Status, &str); 5] = [
    (
        "media",
        "94.1%",
        "1,240 ms",
        1.0,
        Status::Danger,
        "Degraded",
    ),
    ("search", "98.2%", "310 ms", 0.78, Status::Warning, "Slow"),
    (
        "checkout",
        "99.9%",
        "182 ms",
        0.46,
        Status::Success,
        "Healthy",
    ),
    (
        "identity",
        "100%",
        "64 ms",
        0.16,
        Status::Success,
        "Healthy",
    ),
    ("ledger", "100%", "71 ms", 0.18, Status::Success, "Healthy"),
];

const ACTIVITY: [(&str, &str, &str, Status); 5] = [
    (
        "Kenji Sato",
        "Opened incident 482 in search",
        "14 min",
        Status::Danger,
    ),
    (
        "Ana Ruiz",
        "Deployed checkout 2.4.1",
        "22 min",
        Status::Success,
    ),
    (
        "Maya Cohen",
        "Approved the ledger migration",
        "38 min",
        Status::Info,
    ),
    (
        "Omar Haddad",
        "Rotated the signing secret",
        "1 h",
        Status::Neutral,
    ),
    (
        "Lena Vogel",
        "Rolled back media 1.9.0",
        "3 h",
        Status::Warning,
    ),
];

pub fn dashboard(g: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    // One chart per kind of number, and color only where it says something:
    // the error rate is rising, so it is the tile that takes a color.
    let stats = Grid::new("stats", 190.)
        .child(
            Stat::new("requests", "Requests per minute", "48.2")
                .unit("k")
                .delta("+6.1%", true)
                .chart(StatChart::Area)
                .spark([4., 5., 4.6, 6., 6.4, 7., 7.6, 8.])
                .w_full(),
        )
        .child(
            Stat::new("latency", "p95 latency", "182")
                .unit("ms")
                .delta("−11 ms", true)
                .chart(StatChart::Line)
                .spark([8., 7., 7.4, 6.8, 6., 5.9, 5.5, 5.2])
                .w_full(),
        )
        .child(
            Stat::new("errors", "Error rate", "0.42")
                .unit("%")
                .delta("+0.08", false)
                .chart(StatChart::Area)
                .chart_status(Status::Danger)
                .spark([2., 2.2, 2.1, 2.6, 3., 2.8, 3.3, 3.4])
                .w_full(),
        )
        .child(
            Stat::new("cost", "Cloud spend this month", "$18,940")
                .delta("−3.4%", true)
                .chart(StatChart::Line)
                .spark([5., 5.4, 5.2, 5.1, 4.9, 4.8, 4.9, 4.7])
                .w_full(),
        );
    // Color marks the exceptions: a healthy row is plain text and a gray
    // level, so the two rows that need someone are the ones the eye finds.
    let services = Table::new("services", "Services")
        .dividers(false)
        .column(TableColumn::new("Service").grow(1.4))
        .column(TableColumn::new("Uptime").width(64.).trailing())
        .column(TableColumn::new("p95").width(140.).trailing())
        .column(TableColumn::new("State").width(92.))
        .rows(SERVICES.map(|(name, uptime, p95, level, status, state)| {
            let healthy = status == Status::Success;
            let meter = Meter::new(level);
            vec![
                Text::new(name)
                    .weight(Weight::MEDIUM)
                    .truncate()
                    .into_any_element(),
                Text::secondary(uptime).into_any_element(),
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(if healthy { meter } else { meter.status(status) })
                    .child(
                        div()
                            .w(px(64.))
                            .flex()
                            .justify_end()
                            .child(Text::new(p95).tone(match status {
                                Status::Danger => Tone::Danger,
                                Status::Warning => Tone::Warning,
                                _ => Tone::Secondary,
                            })),
                    )
                    .into_any_element(),
                if healthy {
                    Text::secondary(state).into_any_element()
                } else {
                    Badge::new(state).status(status).dot().into_any_element()
                },
            ]
        }));
    let activity =
        List::new("activity", "Activity").rows(ACTIVITY.map(|(who, what, when, status)| {
            ListRow::new(what)
                .subtitle(who)
                .leading(Avatar::new(who).size(26.).presence(status))
                .trailing(Text::caption(when))
        }));
    Page::new("dashboard", "Operations")
        .track_scroll(&crate::story::page_scroll())
        .description("Five services in three regions. One needs attention.")
        .action(
            Picker::new("range", "Range")
                .value_only()
                .options(["Last hour", "Last 24 hours", "Last 7 days"])
                .selected(g.range)
                .on_select(Gallery::on(cx, |g, i, _, _| g.range = i)),
        )
        .action(
            Button::new("deploy", "Deploy")
                .primary()
                .icon(IconName::Rocket)
                .on_click(|_, window, cx| {
                    toast(
                        window,
                        cx,
                        Status::Info,
                        "Demo only",
                        Some("Nothing was deployed.".into()),
                    )
                }),
        )
        .child(
            Banner::new(Status::Danger, "media is degraded")
                .message("Uploads in eu-west-1 take 1.2 s at p95, four times the objective.")
                .on_click(
                    "incident",
                    Gallery::click(cx, |g, _, _| g.page = Route::Runs),
                ),
        )
        .child(stats)
        .child(
            Grid::new("health", 400.)
                .gap(32.)
                .child(Section::new("Services").child(services))
                .child(Section::new("Activity").child(activity)),
        )
        .child(
            Section::new("Recent deployments")
                .description("2,000 rows, virtualized. Sort by any column.")
                .child(div().h(px(320.)).child(DataTable::new(&g.table))),
        )
        .into_any_element()
}
