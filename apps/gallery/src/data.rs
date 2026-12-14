//! Deterministic sample data for the Gallery demos. Nothing here is real.

use std::rc::Rc;

use prism_ui::gpui::{
    App, Context, IntoElement, ParentElement, SharedString, Styled, Window, div, px,
};
use prism_ui::kit::{Column, ColumnSort, TableDelegate, TableState, TreeItem};
use prism_ui::prelude::*;

/// Small deterministic PRNG (xorshift) so demos look the same every run.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len() as u64) as usize]
    }
}

pub fn logs(count: usize) -> Rc<Vec<LogLine>> {
    let mut rng = Rng::new(42);
    let sources = [
        "api",
        "worker",
        "scheduler",
        "auth",
        "billing",
        "gateway",
        "db.pool",
    ];
    let messages = [
        "request completed",
        "cache miss; fetching from origin",
        "job enqueued",
        "token refreshed",
        "retrying after transient error",
        "slow query detected",
        "connection pool saturated",
        "health check passed",
        "config reloaded",
        "upstream returned 503",
    ];
    Rc::new(
        (0..count)
            .map(|i| {
                let roll = rng.below(100);
                let level = match roll {
                    0..=2 => LogLevel::Error,
                    3..=9 => LogLevel::Warn,
                    10..=24 => LogLevel::Debug,
                    25..=29 => LogLevel::Trace,
                    _ => LogLevel::Info,
                };
                let ms = i as u64 * 37;
                LogLine {
                    time: format!(
                        "12:{:02}:{:02}.{:03}",
                        (ms / 60000) % 60,
                        (ms / 1000) % 60,
                        ms % 1000
                    )
                    .into(),
                    level,
                    source: (*rng.pick(&sources)).into(),
                    message: format!(
                        "{} (id={:05x}, {}ms)",
                        rng.pick(&messages),
                        rng.below(0xfffff),
                        rng.below(900) + 3
                    )
                    .into(),
                }
            })
            .collect(),
    )
}

#[derive(Clone)]
pub struct Deploy {
    pub service: SharedString,
    pub env: SharedString,
    pub version: SharedString,
    pub status: Status,
    pub status_label: SharedString,
    pub duration_s: u64,
    pub author: SharedString,
}

pub fn deploys(count: usize) -> Vec<Deploy> {
    let mut rng = Rng::new(7);
    let services = [
        "checkout",
        "search",
        "identity",
        "media",
        "ledger",
        "notifications",
        "edge-router",
        "reports",
    ];
    let envs = ["production", "staging", "preview"];
    let authors = [
        "Ana Ruiz",
        "Kenji Sato",
        "Maya Cohen",
        "Omar Haddad",
        "Lena Vogel",
        "Diego Paz",
    ];
    (0..count)
        .map(|_| {
            let (status, label) = match rng.below(10) {
                0 => (Status::Danger, "Failed"),
                1 => (Status::Warning, "Rolling back"),
                2 => (Status::Info, "In progress"),
                _ => (Status::Success, "Live"),
            };
            Deploy {
                service: (*rng.pick(&services)).into(),
                env: (*rng.pick(&envs)).into(),
                version: format!("v{}.{}.{}", 1 + rng.below(4), rng.below(20), rng.below(30))
                    .into(),
                status,
                status_label: label.into(),
                duration_s: 20 + rng.below(400),
                author: (*rng.pick(&authors)).into(),
            }
        })
        .collect()
}

/// Table delegate for the deployments data grid (virtualized, sortable).
pub struct DeployTable {
    pub rows: Vec<Deploy>,
    original: Vec<Deploy>,
    columns: Vec<Column>,
}

impl DeployTable {
    pub fn new(rows: Vec<Deploy>) -> Self {
        let columns = vec![
            Column::new("service", "Service").width(px(220.)).sortable(),
            Column::new("env", "Environment").width(px(170.)).sortable(),
            Column::new("version", "Version").width(px(130.)).sortable(),
            Column::new("status", "Status").width(px(170.)).sortable(),
            Column::new("duration", "Duration")
                .width(px(120.))
                .sortable()
                .text_right(),
            Column::new("author", "Author").width(px(216.)).sortable(),
        ];
        Self {
            original: rows.clone(),
            rows,
            columns,
        }
    }
}

impl TableDelegate for DeployTable {
    fn columns_count(&self, _: &App) -> usize {
        self.columns.len()
    }
    fn rows_count(&self, _: &App) -> usize {
        self.rows.len()
    }
    fn column(&self, col_ix: usize, _: &App) -> Column {
        self.columns[col_ix].clone()
    }
    fn perform_sort(
        &mut self,
        col_ix: usize,
        sort: ColumnSort,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) {
        if matches!(sort, ColumnSort::Default) {
            self.rows = self.original.clone();
            return;
        }
        let desc = matches!(sort, ColumnSort::Descending);
        self.rows.sort_by(|a, b| {
            let o = match col_ix {
                0 => a.service.cmp(&b.service),
                1 => a.env.cmp(&b.env),
                2 => a.version.cmp(&b.version),
                3 => a.status_label.cmp(&b.status_label),
                4 => a.duration_s.cmp(&b.duration_s),
                _ => a.author.cmp(&b.author),
            };
            if desc { o.reverse() } else { o }
        });
    }
    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let r = &self.rows[row_ix];
        match col_ix {
            0 => div()
                .child(Text::new(r.service.clone()).weight(prism_ui::tokens::Weight::MEDIUM))
                .into_any_element(),
            1 => div()
                .child(Text::secondary(r.env.clone()))
                .into_any_element(),
            2 => div().child(Text::new(r.version.clone())).into_any_element(),
            3 => div()
                .child(Badge::new(r.status_label.clone()).status(r.status).dot())
                .into_any_element(),
            4 => div()
                .child(Text::secondary(format!(
                    "{}m {:02}s",
                    r.duration_s / 60,
                    r.duration_s % 60
                )))
                .into_any_element(),
            _ => div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(Avatar::new(r.author.clone()).size(20.))
                .child(Text::new(r.author.clone()))
                .into_any_element(),
        }
    }
    fn cell_label(&self, row_ix: usize, col_ix: usize, _: &App) -> Option<SharedString> {
        let r = &self.rows[row_ix];
        Some(match col_ix {
            0 => r.service.clone(),
            1 => r.env.clone(),
            2 => r.version.clone(),
            3 => r.status_label.clone(),
            4 => format!("{} seconds", r.duration_s).into(),
            _ => r.author.clone(),
        })
    }
}

pub fn file_tree() -> Vec<TreeItem> {
    vec![
        TreeItem::new("src", "src")
            .expanded(true)
            .child(TreeItem::new("src/main.rs", "main.rs"))
            .child(TreeItem::new("src/app.rs", "app.rs"))
            .child(
                TreeItem::new("src/ui", "ui")
                    .expanded(true)
                    .child(TreeItem::new("src/ui/shell.rs", "shell.rs"))
                    .child(TreeItem::new("src/ui/sidebar.rs", "sidebar.rs"))
                    .child(TreeItem::new("src/ui/inspector.rs", "inspector.rs")),
            )
            .child(
                TreeItem::new("src/store", "store")
                    .child(TreeItem::new("src/store/mod.rs", "mod.rs")),
            ),
        TreeItem::new("tests", "tests").child(TreeItem::new("tests/smoke.rs", "smoke.rs")),
        TreeItem::new("Cargo.toml", "Cargo.toml"),
        TreeItem::new("README.md", "README.md"),
    ]
}

pub const SAMPLE_CODE: &str = r#"use prism_ui::prelude::*;

/// A settings row that adapts to every PRISM visual language.
fn notifications_row(enabled: bool, cx: &App) -> impl IntoElement {
    labeled(
        "Notifications",
        Some("Alerts for deploys and incidents".into()),
        Switch::new("notify").accessibility_label("Notifications").checked(enabled),
        cx,
    )
}

fn main() {
    prism_ui::run(PrismSettings::default(), |cx| {
        prism_ui::open_window("Demo", size(900., 600.), cx, |_, cx| cx.new(|_| Demo));
    });
}
"#;

pub const SAMPLE_PATCH: &str = r#"diff --git a/src/ui/sidebar.rs b/src/ui/sidebar.rs
index 3b18e51..a9c2f07 100644
--- a/src/ui/sidebar.rs
+++ b/src/ui/sidebar.rs
@@ -1,14 +1,16 @@
 use prism_ui::prelude::*;
 
-pub fn sidebar(selected: usize) -> impl IntoElement {
-    div().w(px(240.)).bg(rgb(0xf4f4f5)).children(items(selected))
+/// The navigation sidebar. Material and geometry come from the active
+/// visual language; on macOS 26 it is native Liquid Glass.
+pub fn sidebar(selected: usize) -> impl IntoElement {
+    Sidebar::new("nav")
+        .width(240.)
+        .section(SidebarSection::new("Library").items(items(selected)))
 }
 
 fn items(selected: usize) -> Vec<SidebarItem> {
     ["Inbox", "Drafts", "Archive"]
         .into_iter()
         .enumerate()
-        .map(|(i, l)| item(i, l, i == selected))
+        .map(|(i, l)| SidebarItem::new(i, l, IconName::Inbox).selected(i == selected))
         .collect()
 }
"#;

#[derive(Clone)]
pub struct Secret {
    pub name: SharedString,
    pub kind: SharedString,
    pub env: SharedString,
    pub value: SharedString,
    pub rotated_days: u32,
    pub rotation_days: u32,
    pub owner: SharedString,
    pub used_by: Vec<SharedString>,
}

pub fn secrets() -> Vec<Secret> {
    let s = |name: &str,
             kind: &str,
             env: &str,
             value: &str,
             rotated: u32,
             every: u32,
             owner: &str,
             used: &[&str]| Secret {
        name: name.to_string().into(),
        kind: kind.to_string().into(),
        env: env.to_string().into(),
        value: value.to_string().into(),
        rotated_days: rotated,
        rotation_days: every,
        owner: owner.to_string().into(),
        used_by: used
            .iter()
            .map(|u| SharedString::from(u.to_string()))
            .collect(),
    };
    vec![
        s(
            "DATABASE_URL",
            "Connection string",
            "production",
            "postgres://demo:example@db.internal:5432/app",
            12,
            90,
            "Platform",
            &["api", "worker"],
        ),
        s(
            "PAYMENTS_API_KEY",
            "API key",
            "production",
            "demo_key_51Hx9EXAMPLEONLY",
            84,
            90,
            "Payments",
            &["checkout"],
        ),
        s(
            "SIGNING_SECRET",
            "HMAC secret",
            "production",
            "c2lnbmluZy1leGFtcGxlLW9ubHk=",
            3,
            30,
            "Security",
            &["gateway", "identity"],
        ),
        s(
            "SMTP_PASSWORD",
            "Password",
            "staging",
            "example-password-not-real",
            140,
            180,
            "Growth",
            &["notifications"],
        ),
        s(
            "OAUTH_CLIENT_SECRET",
            "OAuth secret",
            "staging",
            "oauth-example-0000",
            45,
            60,
            "Identity",
            &["identity"],
        ),
        s(
            "CDN_TOKEN",
            "Token",
            "preview",
            "cdn-example-token",
            2,
            30,
            "Edge",
            &["edge-router", "media"],
        ),
    ]
}
