//! Work in progress: runs on the left, the selected one live on the right.

use std::time::Duration;

use prism_ui::gpui::{
    AnyElement, Context, ParentElement, SharedString, Styled, Task, Window, div, px,
};
use prism_ui::prelude::*;

use super::master_detail;
use crate::app::Gallery;

struct Run {
    name: &'static str,
    branch: &'static str,
    when: &'static str,
    took: &'static str,
    by: &'static str,
    commit: &'static str,
    status: Status,
    state: &'static str,
    lines: usize,
}

const RUNS: [Run; 7] = [
    Run {
        name: "checkout",
        branch: "release/2.4",
        when: "Now",
        took: "1 min 12 s",
        by: "Ana Ruiz",
        commit: "64d080fb",
        status: Status::Info,
        state: "Running",
        lines: 180,
    },
    Run {
        name: "search",
        branch: "fix/pool-size",
        when: "8 min",
        took: "3 min 40 s",
        by: "Kenji Sato",
        commit: "a91c44e2",
        status: Status::Danger,
        state: "Failed",
        lines: 412,
    },
    Run {
        name: "ledger",
        branch: "main",
        when: "21 min",
        took: "2 min 58 s",
        by: "Maya Cohen",
        commit: "0be7713d",
        status: Status::Success,
        state: "Passed",
        lines: 366,
    },
    Run {
        name: "identity",
        branch: "feature/passkeys",
        when: "34 min",
        took: "4 min 02 s",
        by: "Lena Vogel",
        commit: "f20d9a18",
        status: Status::Success,
        state: "Passed",
        lines: 508,
    },
    Run {
        name: "media",
        branch: "hotfix/1.9.1",
        when: "1 h",
        took: "48 s",
        by: "Omar Haddad",
        commit: "77a0c2fe",
        status: Status::Warning,
        state: "Cancelled",
        lines: 64,
    },
    Run {
        name: "notifications",
        branch: "main",
        when: "2 h",
        took: "1 min 55 s",
        by: "Ana Ruiz",
        commit: "c3b5d014",
        status: Status::Success,
        state: "Passed",
        lines: 241,
    },
    Run {
        name: "edge-router",
        branch: "chore/upgrade-tls",
        when: "3 h",
        took: "2 min 11 s",
        by: "Kenji Sato",
        commit: "5e8812ab",
        status: Status::Success,
        state: "Passed",
        lines: 298,
    },
];

const FILTERS: [&str; 3] = ["All", "Failed", "Running"];

#[derive(Default)]
pub struct RunsState {
    selected: usize,
    filter: usize,
    /// Lines the live run wrote since the page opened.
    written: usize,
    stream: Option<Task<()>>,
}

impl RunsState {
    /// Appends output for a while, to see the log follow its end.
    fn toggle_stream(&mut self, cx: &mut Context<Gallery>) {
        self.stream = match self.stream.take() {
            Some(_) => None,
            None => Some(cx.spawn(async move |g, cx| {
                loop {
                    cx.background_executor()
                        .timer(Duration::from_millis(120))
                        .await;
                    let more = g.update(cx, |g, cx| {
                        g.runs.written += 1;
                        cx.notify();
                        g.runs.written < 2_000
                    });
                    if !matches!(more, Ok(true)) {
                        break;
                    }
                }
            })),
        };
    }
}

pub fn runs(g: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let filter = g.runs.filter;
    let shown: Vec<usize> = (0..RUNS.len())
        .filter(|i| filter == 0 || RUNS[*i].state == FILTERS[filter])
        .collect();
    let position = shown.iter().position(|i| *i == g.runs.selected);
    let pick = {
        let shown = shown.clone();
        Gallery::on(cx, move |g, i: usize, _, _| g.runs.selected = shown[i])
    };
    let list = div()
        .size_full()
        .flex()
        .flex_col()
        .gap(px(10.))
        .p(px(12.))
        .child(
            SegmentedControl::new("filter")
                .size(ControlSize::Small)
                .full_width()
                .options(FILTERS)
                .selected(filter)
                .on_select(Gallery::on(cx, |g, i, _, _| {
                    g.runs.filter = i;
                    if let Some(first) = RUNS.iter().position(|r| i == 0 || r.state == FILTERS[i]) {
                        g.runs.selected = first;
                    }
                })),
        )
        .child(
            div().flex_1().min_h_0().child(
                List::new("runs", "Runs")
                    .scroll()
                    .rows(shown.iter().map(|i| {
                        let run = &RUNS[*i];
                        ListRow::new(run.name)
                            .subtitle(run.branch)
                            .leading(
                                Icon::new(run.status.icon())
                                    .size(16.)
                                    .color(run.status.colors(cx).text),
                            )
                            .trailing(Text::caption(run.when))
                    }))
                    .selected(position)
                    .on_select(pick),
            ),
        );
    let run = &RUNS[g.runs.selected];
    let live = run.state == "Running";
    let lines = g.logs.clone();
    let count = run.lines + if live { g.runs.written } else { 0 };
    let streaming = g.runs.stream.is_some();
    let detail = div()
        .size_full()
        .flex()
        .flex_col()
        .gap(px(20.))
        .p(px(24.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    Text::new(run.name)
                        .role(TextRole::Title2)
                        .heading("run-title", 1),
                )
                .child(Badge::new(run.state).status(run.status).dot())
                .child(div().flex_1())
                .when(live, |d| {
                    d.child(
                        Button::new(
                            "stream",
                            if streaming {
                                "Pause output"
                            } else {
                                "Follow output"
                            },
                        )
                        .icon(if streaming {
                            IconName::Pause
                        } else {
                            IconName::Play
                        })
                        .on_click(Gallery::click(cx, |g, _, cx| g.runs.toggle_stream(cx))),
                    )
                }),
        )
        .child(
            Grid::new("facts", 220.)
                .child(
                    PropertyList::new()
                        .row("Branch", run.branch)
                        .row_with("Commit", Text::mono(run.commit)),
                )
                .child(
                    PropertyList::new()
                        .row("Started by", run.by)
                        .row(if live { "Running for" } else { "Took" }, run.took),
                ),
        )
        .child(
            div().flex_1().min_h_0().child(
                LogView::from_fn(
                    SharedString::from(format!("log-{}", run.name)),
                    count,
                    move |ix| lines[ix % lines.len()].clone(),
                )
                .follow(live),
            ),
        );
    let actions = ActionBar::new()
        .child(Text::caption(format!(
            "{} of {} runs",
            shown.len(),
            RUNS.len()
        )))
        .action(
            Button::new("copy", "Copy commit")
                .ghost()
                .small()
                .icon(IconName::Copy)
                .on_click(|_, window, cx| {
                    cx.write_to_clipboard(prism_ui::gpui::ClipboardItem::new_string(
                        run.commit.into(),
                    ));
                    toast(window, cx, Status::Success, "Commit copied", None)
                }),
        )
        .action(
            Button::new("again", "Run again")
                .ghost()
                .small()
                .icon(IconName::RotateCw)
                .on_click(|_, window, cx| {
                    toast(
                        window,
                        cx,
                        Status::Info,
                        "Demo only",
                        Some("Nothing was started.".into()),
                    )
                }),
        );
    master_detail(290., list, detail, actions, cx)
}
