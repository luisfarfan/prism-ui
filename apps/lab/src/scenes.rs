//! The lab scenarios, each renderable on the plain GPUI Kit stack or on
//! PRISM. Every scenario keeps the window redrawing (except `idle` and
//! `startup`) and moves something each frame, so the timings measure the
//! steady-state cost of a realistic workload rather than a static frame.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::input::{Editor, EditorState, MovePageDown, MoveToStart};
use gpui_kit::component::list::ListItem;
use gpui_kit::component::table::{Column, DataTable, TableDelegate, TableState};
use gpui_kit::component::tree::{TreeItem, TreeState, tree};
use prism_ui::gpui::{
    self, AnyElement, App, AppContext as _, Context, Entity, FocusHandle, Focusable as _, Hsla,
    IntoElement, ParentElement as _, Render, ScrollHandle, ScrollStrategy, SharedString,
    Styled as _, UniformListScrollHandle, Window, canvas, div, point, px, size, uniform_list,
};
use prism_ui::prelude::*;

use crate::meter::Meter;
use crate::{Args, emit};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stack {
    /// Plain GPUI Kit: its own application, root, theme and widgets.
    Kit,
    /// PRISM on top of GPUI Kit: PRISM window, theme, materials, widgets.
    Prism,
}

impl Stack {
    pub fn name(self) -> &'static str {
        match self {
            Stack::Kit => "kit",
            Stack::Prism => "prism",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario {
    Idle,
    Startup,
    Dashboard,
    Table,
    List,
    Tree,
    Logs,
    Editor,
    Scroll,
    Resize,
    Animation,
    Glass,
    Glass1,
    GlassStack,
    GlassChurn,
    App,
}

impl Scenario {
    pub const ALL: [Scenario; 16] = [
        Scenario::Idle,
        Scenario::Startup,
        Scenario::Dashboard,
        Scenario::Table,
        Scenario::List,
        Scenario::Tree,
        Scenario::Logs,
        Scenario::Editor,
        Scenario::Scroll,
        Scenario::Resize,
        Scenario::Animation,
        Scenario::Glass,
        Scenario::Glass1,
        Scenario::GlassStack,
        Scenario::GlassChurn,
        Scenario::App,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Scenario::Idle => "idle",
            Scenario::Startup => "startup",
            Scenario::Dashboard => "dashboard",
            Scenario::Table => "table",
            Scenario::List => "list",
            Scenario::Tree => "tree",
            Scenario::Logs => "logs",
            Scenario::Editor => "editor",
            Scenario::Scroll => "scroll",
            Scenario::Resize => "resize",
            Scenario::Animation => "animation",
            Scenario::Glass => "glass",
            Scenario::Glass1 => "glass1",
            Scenario::GlassStack => "glass-stack",
            Scenario::GlassChurn => "glass-churn",
            Scenario::App => "app",
        }
    }

    pub fn describe(self) -> &'static str {
        match self {
            Scenario::Idle => "dashboard shown, no redraws; CPU and power over 5 s",
            Scenario::Startup => "process start to first painted frame, then exit",
            Scenario::Dashboard => "48 stat cards and a 12-row activity list, redrawn every frame",
            Scenario::Table => "10,000-row data table, scrolled every frame",
            Scenario::List => "100,000-row virtualized list, scrolled every frame",
            Scenario::Tree => "virtualized tree of 10,000 expanded entries, scrolled every frame",
            Scenario::Logs => "100,000-line monospaced log, scrolled every frame",
            Scenario::Editor => "code editor with 20,000 lines, paged down every frame",
            Scenario::Scroll => "non-virtualized page of 400 cards, scrolled every frame",
            Scenario::Resize => "dashboard while the window is resized every frame",
            Scenario::Animation => "400 independently animated elements",
            Scenario::Glass => "6 material surfaces over moving content",
            Scenario::Glass1 => "1 material surface over moving content",
            Scenario::GlassStack => "3 overlapping material surfaces over moving content",
            Scenario::GlassChurn => {
                "6 material surfaces mounted/unmounted every 15 frames; then all removed: time and memory to release"
            }
            Scenario::App => {
                "productivity app: material sidebar and floating toolbar, 10k-row table, streaming log"
            }
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|x| x.name() == s)
    }
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[(self.next() as usize) % items.len()]
    }
}

const SERVICES: &[&str] = &[
    "api", "auth", "billing", "search", "worker", "gateway", "cdn",
];
const ENVS: &[&str] = &["production", "staging", "preview", "dev"];
const LEVELS: &[&str] = &["TRACE", "DEBUG", "INFO", "INFO", "INFO", "WARN", "ERROR"];

struct Rows {
    columns: Vec<Column>,
    rows: Vec<[SharedString; 4]>,
}

impl TableDelegate for Rows {
    fn columns_count(&self, _: &App) -> usize {
        self.columns.len()
    }
    fn rows_count(&self, _: &App) -> usize {
        self.rows.len()
    }
    fn column(&self, col_ix: usize, _: &App) -> Column {
        self.columns[col_ix].clone()
    }
    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        div().child(self.rows[row_ix][col_ix].clone())
    }
}

fn table_rows(n: usize) -> Rows {
    let mut rng = Rng(7);
    Rows {
        columns: vec![
            Column::new("service", "Service").width(px(180.)),
            Column::new("env", "Environment").width(px(160.)),
            Column::new("version", "Version").width(px(140.)),
            Column::new("duration", "Duration").width(px(140.)),
        ],
        rows: (0..n)
            .map(|i| {
                [
                    format!("{}-{}", rng.pick(SERVICES), i % 97).into(),
                    rng.pick(ENVS).into(),
                    format!("v{}.{}.{}", rng.next() % 4, rng.next() % 30, i % 100).into(),
                    format!("{}m {:02}s", rng.next() % 30, rng.next() % 60).into(),
                ]
            })
            .collect(),
    }
}

fn log_lines(n: usize) -> Rc<Vec<SharedString>> {
    let mut rng = Rng(42);
    Rc::new(
        (0..n)
            .map(|i| {
                format!(
                    "12:{:02}:{:02}.{:03} {:<5} {:<8} request {} completed in {} ms (status {})",
                    (i / 3600) % 60,
                    (i / 60) % 60,
                    i % 1000,
                    rng.pick(LEVELS),
                    rng.pick(SERVICES),
                    rng.next() % 100_000,
                    rng.next() % 900,
                    [200, 201, 204, 304, 404, 500][(rng.next() % 6) as usize],
                )
                .into()
            })
            .collect(),
    )
}

fn tree_items(n: usize) -> Vec<TreeItem> {
    let per = 100;
    (0..n / per)
        .map(|d| {
            TreeItem::new(format!("dir-{d}"), format!("module_{d}"))
                .expanded(true)
                .children(
                    (0..per - 1)
                        .map(|f| TreeItem::new(format!("f-{d}-{f}"), format!("file_{f}.rs"))),
                )
        })
        .collect()
}

fn source(lines: usize) -> String {
    let mut s = String::with_capacity(lines * 48);
    for i in 0..lines {
        match i % 6 {
            0 => s.push_str(&format!("/// Handler number {i}.\n")),
            1 => s.push_str(&format!(
                "pub fn handle_{i}(req: &Request) -> Result<u32> {{\n"
            )),
            2 => s.push_str("    let value = req.body().len() as u32 * 3;\n"),
            3 => s.push_str("    if value > 1024 { return Err(anyhow!(\"too big\")); }\n"),
            4 => s.push_str("    Ok(value)\n"),
            _ => s.push_str("}\n"),
        }
    }
    s
}

/// Shared colors so both stacks draw the same pixels where they can.
#[derive(Clone, Copy)]
struct Palette {
    bg: Hsla,
    fg: Hsla,
    muted: Hsla,
    border: Hsla,
    accent: Hsla,
}

pub struct Lab {
    args: Rc<Args>,
    meter: Rc<RefCell<Meter>>,
    frame: u64,
    done: bool,
    /// glass-churn: the measured record and when every panel was removed.
    teardown: Option<(serde_json::Value, std::time::Instant)>,
    /// Window activity, Low Power Mode and thermal state seen during the
    /// measured frames: GPUI throttles inactive or low-power windows.
    conditions: serde_json::Value,
    /// app: the streaming log.
    stream: Vec<SharedString>,
    stream_scroll: UniformListScrollHandle,
    table: Option<Entity<TableState<Rows>>>,
    tree: Option<Entity<TreeState>>,
    editor: Option<Entity<EditorState>>,
    editor_focus: Option<FocusHandle>,
    logs: Rc<Vec<SharedString>>,
    list_scroll: UniformListScrollHandle,
    page_scroll: ScrollHandle,
    display_hz: Option<u32>,
    /// Viewport size and scale during the measured frames.
    viewport: serde_json::Value,
    /// `--hold`: keep rendering, unmeasured, until then; then quit.
    hold_until: Option<std::time::Instant>,
    /// glass-churn: when PRISM first reported everything released, and
    /// footprint samples at fixed delays after the teardown.
    released_after: Option<Duration>,
    release_samples: Vec<(u64, Option<f64>)>,
}

/// Low Power Mode and thermal state (0 nominal .. 3 critical), read through
/// Foundation so every build of the lab (also the 0.2 baseline) has them.
fn system_conditions() -> (Option<bool>, Option<u8>) {
    #[cfg(target_os = "macos")]
    {
        use objc2_foundation::{NSProcessInfo, NSProcessInfoThermalState};
        let info = NSProcessInfo::processInfo();
        let thermal = match info.thermalState() {
            NSProcessInfoThermalState::Nominal => 0,
            NSProcessInfoThermalState::Fair => 1,
            NSProcessInfoThermalState::Serious => 2,
            _ => 3,
        };
        (Some(info.isLowPowerModeEnabled()), Some(thermal))
    }
    #[cfg(not(target_os = "macos"))]
    {
        (None, None)
    }
}

fn footprint_mb() -> Option<f64> {
    prism_ui::platform::ProcessSample::now()
        .footprint_bytes
        .map(|b| (b as f64 / 1048576.0 * 100.0).round() / 100.0)
}

impl Lab {
    pub fn new(
        args: Rc<Args>,
        meter: Rc<RefCell<Meter>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let scenario = args.scenario;
        let table = matches!(scenario, Scenario::Table | Scenario::App)
            .then(|| cx.new(|cx| TableState::new(table_rows(10_000), window, cx)));
        let tree = (scenario == Scenario::Tree)
            .then(|| cx.new(|cx| TreeState::new(cx).items(tree_items(10_000))));
        let editor = (scenario == Scenario::Editor).then(|| {
            let text: SharedString = source(20_000).into();
            cx.new(|cx| {
                EditorState::new(window, cx)
                    .language("rust")
                    .line_number(true)
                    .default_value(text)
            })
        });
        let editor_focus = editor.as_ref().map(|e| e.focus_handle(cx));
        if let Some(f) = &editor_focus {
            f.focus(window, cx);
        }
        let logs = if matches!(scenario, Scenario::Logs | Scenario::List) {
            log_lines(100_000)
        } else {
            Rc::new(Vec::new())
        };
        if scenario == Scenario::Idle {
            Self::schedule_idle(cx);
        }
        Self {
            args,
            meter,
            frame: 0,
            done: false,
            teardown: None,
            conditions: serde_json::Value::Null,
            stream: Vec::new(),
            stream_scroll: UniformListScrollHandle::new(),
            table,
            tree,
            editor,
            editor_focus,
            logs,
            list_scroll: UniformListScrollHandle::new(),
            page_scroll: ScrollHandle::new(),
            #[cfg(not(feature = "baseline-0-2"))]
            display_hz: prism_ui::platform::display_refresh_hz(window),
            #[cfg(feature = "baseline-0-2")]
            display_hz: None,
            viewport: serde_json::Value::Null,
            hold_until: None,
            released_after: None,
            release_samples: Vec::new(),
        }
    }

    /// Idle: after the first frame, settle 3 s, then sample CPU, wakeups and
    /// power for 15 s without requesting any frame. `frames` must stay 1: a
    /// redraw during the window means the stack is not idle.
    fn schedule_idle(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let timer = cx.background_executor().clone();
            timer.timer(Duration::from_secs(3)).await;
            let a = prism_ui::platform::ProcessSample::now();
            let t = std::time::Instant::now();
            timer.timer(Duration::from_secs(15)).await;
            let b = prism_ui::platform::ProcessSample::now();
            let _ = this.update(cx, |lab, cx| {
                let first = lab
                    .meter
                    .borrow()
                    .first_frame
                    .map(|d| (crate::meter::ms(d) * 100.0).round() / 100.0);
                let record = serde_json::json!({
                    "display_hz": lab.display_hz,
                    "first_frame_ms": first,
                    "first_frame_unix_ms": lab
                        .meter
                        .borrow()
                        .first_frame
                        .map(|d| crate::meter::unix_ms(lab.meter.borrow().started + d)),
                    "frames": lab.frame,
                    "process": crate::meter::process_delta(&a, &b, t.elapsed()),
                });
                emit(&lab.args, record);
                cx.quit();
            });
        })
        .detach();
    }

    fn palette(&self, cx: &App) -> Palette {
        match self.args.stack {
            Stack::Kit => {
                let t = cx.theme();
                Palette {
                    bg: t.background,
                    fg: t.foreground,
                    muted: t.muted_foreground,
                    border: t.border,
                    accent: t.primary,
                }
            }
            Stack::Prism => {
                let c = *cx.prism().colors();
                Palette {
                    bg: c.background.hsla(),
                    fg: c.text.hsla(),
                    muted: c.text_secondary.hsla(),
                    border: c.separator.hsla(),
                    accent: c.accent.hsla(),
                }
            }
        }
    }

    /// Moves the scenario forward one step (scroll, page, resize...).
    fn step(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let f = self.frame;
        match self.args.scenario {
            Scenario::App => {
                if let Some(t) = &self.table {
                    let row = ((f * 7) % 9_900) as usize;
                    t.update(cx, |t, cx| t.scroll_to_row(row, cx));
                }
                let mut rng = Rng(f);
                for k in 0..3 {
                    let line = format!(
                        "{} {:<5} {}: request {} handled in {} ms",
                        f * 3 + k,
                        rng.pick(LEVELS),
                        rng.pick(SERVICES),
                        rng.next() % 100_000,
                        rng.next() % 900
                    );
                    self.stream.push(line.into());
                }
                let last = self.stream.len().saturating_sub(1);
                self.stream_scroll
                    .scroll_to_item(last, ScrollStrategy::Bottom);
            }
            Scenario::Table => {
                if let Some(t) = &self.table {
                    let row = ((f * 7) % 9_900) as usize;
                    t.update(cx, |t, cx| t.scroll_to_row(row, cx));
                }
            }
            Scenario::List | Scenario::Logs => {
                let ix = ((f * 9) % 99_000) as usize;
                self.list_scroll.scroll_to_item(ix, ScrollStrategy::Top);
            }
            Scenario::Tree => {
                if let Some(t) = &self.tree {
                    let ix = ((f * 5) % 9_900) as usize;
                    t.update(cx, |t, _| t.scroll_to_item(ix, ScrollStrategy::Top));
                }
            }
            Scenario::Editor => {
                if let Some(focus) = &self.editor_focus {
                    focus.focus(window, cx);
                }
                if f % 600 == 599 {
                    window.dispatch_action(Box::new(MoveToStart), cx);
                } else {
                    window.dispatch_action(Box::new(MovePageDown), cx);
                }
            }
            Scenario::Scroll => {
                let y = (f as f32 * 23.0) % 30_000.0;
                self.page_scroll.set_offset(point(px(0.), px(-y)));
            }
            Scenario::Resize => {
                let w = 1000. + ((f % 60) as f32 * 5.0);
                let h = 700. + ((f % 40) as f32 * 4.0);
                window.resize(size(px(w), px(h)));
            }
            _ => {}
        }
    }

    fn body(&mut self, p: Palette, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let stack = self.args.stack;
        match self.args.scenario {
            Scenario::Idle | Scenario::Startup | Scenario::Dashboard | Scenario::Resize => {
                dashboard(stack, self.args.equivalent, p, self.frame).into_any_element()
            }
            Scenario::Table => DataTable::new(self.table.as_ref().expect("table"))
                .stripe(true)
                .into_any_element(),
            Scenario::Tree => tree(self.tree.as_ref().expect("tree"), |ix, entry, sel, _, _| {
                ListItem::new(ix)
                    .selected(sel)
                    .pl(px(12. + entry.depth() as f32 * 16.))
                    .child(entry.item().label.clone())
            })
            .into_any_element(),
            Scenario::List | Scenario::Logs => {
                let lines = self.logs.clone();
                let mono = self.args.scenario == Scenario::Logs;
                uniform_list("lab-list", lines.len(), move |range, _, cx| {
                    range
                        .map(|i| row(stack, mono, i, &lines[i], p, cx))
                        .collect::<Vec<_>>()
                })
                .track_scroll(&self.list_scroll)
                .size_full()
                .into_any_element()
            }
            Scenario::Editor => {
                let state = self.editor.as_ref().expect("editor");
                match stack {
                    Stack::Kit => Editor::new(state).size_full().into_any_element(),
                    Stack::Prism => CodeEditor::new(state).into_any_element(),
                }
            }
            Scenario::Scroll => div()
                .id("lab-page")
                .size_full()
                .overflow_y_scroll()
                .track_scroll(&self.page_scroll)
                .p_4()
                .flex()
                .flex_col()
                .gap_2()
                .children((0..400).map(|i| card(stack, self.args.equivalent, p, i, self.frame)))
                .into_any_element(),
            Scenario::Animation => animation(p, self.frame).into_any_element(),
            Scenario::Glass => glass(stack, p, self.frame, &PANELS_6, |_| true).into_any_element(),
            Scenario::Glass1 => {
                glass(stack, p, self.frame, &PANELS_6[..1], |_| true).into_any_element()
            }
            Scenario::GlassStack => {
                glass(stack, p, self.frame, &PANELS_STACKED, |_| true).into_any_element()
            }
            Scenario::GlassChurn => {
                let frame = self.frame;
                let gone = self.teardown.is_some();
                glass(stack, p, frame, &PANELS_6, move |i| {
                    !gone && !(frame / 15 + i as u64).is_multiple_of(3)
                })
                .into_any_element()
            }
            Scenario::App => self.app(stack, p, window, cx),
        }
    }
}

impl Lab {
    /// Accumulates, over the run, whether the window was ever inactive and
    /// the worst Low Power / thermal state seen (sampled every 60 measured
    /// frames).
    fn observe_conditions(&mut self, window: &Window) {
        // Only the measured frames: the window becomes key during warm-up.
        if self.frame % 60 != 1 || self.frame <= self.args.warmup as u64 {
            return;
        }
        let active = window.is_window_active();
        let (low_power, thermal) = system_conditions();
        let viewport = window.viewport_size();
        self.viewport = serde_json::json!({
            "width": viewport.width.as_f32(),
            "height": viewport.height.as_f32(),
            "scale": window.scale_factor(),
        });
        let c = &mut self.conditions;
        if c.is_null() {
            *c = serde_json::json!({"always_active": true, "low_power": false, "max_thermal_state": 0});
        }
        if !active {
            c["always_active"] = false.into();
        }
        if low_power == Some(true) {
            c["low_power"] = true.into();
        }
        if let Some(t) = thermal
            && c["max_thermal_state"].as_u64().unwrap_or(0) < u64::from(t)
        {
            c["max_thermal_state"] = t.into();
        }
    }

    /// A representative productivity window: a material sidebar, a floating
    /// material toolbar over the content, a 10k-row table and a log that
    /// streams three lines per frame.
    fn app(
        &mut self,
        stack: Stack,
        p: Palette,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> AnyElement {
        let nav = div().flex().flex_col().gap_1().p_3().children(
            [
                "Overview",
                "Deployments",
                "Services",
                "Logs",
                "Alerts",
                "Settings",
            ]
            .into_iter()
            .map(|label| div().h(px(28.)).px_2().child(label)),
        );
        let sidebar: AnyElement = match stack {
            Stack::Prism => Surface::new("app-sidebar", SurfaceRole::Sidebar)
                .w(px(220.))
                .h_full()
                .child(nav)
                .into_any_element(),
            Stack::Kit => div()
                .w(px(220.))
                .h_full()
                .bg(gpui::hsla(0., 0., 0.5, 0.08))
                .border_r_1()
                .border_color(p.border)
                .child(nav)
                .into_any_element(),
        };
        let tools = div()
            .flex()
            .items_center()
            .gap_3()
            .px_4()
            .size_full()
            .child("Deployments")
            .child(
                div()
                    .text_color(p.muted)
                    .child(format!("{} events", self.stream.len())),
            );
        let toolbar: AnyElement = match stack {
            Stack::Prism => Surface::new("app-toolbar", SurfaceRole::Toolbar)
                .placement(Placement::Floating)
                .material(Material::Glass)
                .radius(14.)
                .size_full()
                .child(tools)
                .into_any_element(),
            Stack::Kit => div()
                .size_full()
                .rounded(px(14.))
                .bg(gpui::hsla(0., 0., 1., 0.6))
                .border_1()
                .border_color(p.border)
                .child(tools)
                .into_any_element(),
        };
        let table = DataTable::new(self.table.as_ref().expect("table")).stripe(true);
        let lines = self.stream.clone();
        let log = uniform_list("app-log", lines.len(), move |range, _, cx| {
            range
                .map(|i| row(stack, true, i, &lines[i], p, cx))
                .collect::<Vec<_>>()
        })
        .track_scroll(&self.stream_scroll)
        .size_full();
        div()
            .size_full()
            .flex()
            .child(sidebar)
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .relative()
                    .flex()
                    .flex_col()
                    .child(div().h(px(470.)).pt(px(64.)).child(table))
                    .child(
                        div()
                            .flex_1()
                            .border_t_1()
                            .border_color(p.border)
                            .child(log),
                    )
                    .child(
                        div()
                            .absolute()
                            .top(px(10.))
                            .left(px(16.))
                            .right(px(16.))
                            .h(px(44.))
                            .child(toolbar),
                    ),
            )
            .into_any_element()
    }

    /// glass-churn teardown: whether PRISM holds no composition resource.
    /// `None` where it cannot tell (gpui-pre, PRISM 0.2 baseline).
    fn released(&self) -> Option<bool> {
        #[cfg(not(feature = "baseline-0-2"))]
        if self.args.stack == Stack::Prism
            && prism_ui::platform::Backend::current().name() == "gpui-fast"
        {
            let c = prism_ui::components::diagnostics::composition();
            return Some(c.materials == 0 && c.content_layers == 0 && c.pending_release == 0);
        }
        None
    }

    /// glass-churn teardown: every variant samples its footprint at the
    /// same delays (0, 1 s, 3 s after removing the panels); PRISM on
    /// gpui-fast also reports when its own counters showed nothing held
    /// (self-reported, resolution one frame).
    fn check_teardown(&mut self, cx: &mut Context<Self>) {
        let Some((record, started)) = &self.teardown else {
            return;
        };
        if self.done {
            return;
        }
        let elapsed = started.elapsed();
        if self.released_after.is_none() && self.released() == Some(true) {
            self.released_after = Some(elapsed);
        }
        for at in [0u64, 1000, 3000] {
            if elapsed >= Duration::from_millis(at)
                && !self.release_samples.iter().any(|(t, _)| *t == at)
            {
                self.release_samples.push((at, footprint_mb()));
            }
        }
        if elapsed < Duration::from_millis(3000) {
            return;
        }
        let mut record = record.clone();
        let released = self.released();
        let samples: serde_json::Map<String, serde_json::Value> = self
            .release_samples
            .iter()
            .map(|(t, mb)| (format!("{t}ms"), (*mb).into()))
            .collect();
        record["release"] = serde_json::json!({
            "observed": released.map(|_| self.released_after.is_some()),
            "ms": self
                .released_after
                .map(|d| (d.as_secs_f64() * 100_000.0).round() / 100.0),
            "footprint_mb": samples,
        });
        self.done = true;
        emit(&self.args, record);
        cx.defer(|cx| cx.quit());
    }
}

impl Render for Lab {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.meter.borrow_mut().frame_started();
        if self.frame > 0 {
            self.step(window, cx);
        }
        let p = self.palette(cx);
        let body = self.body(p, window, cx);
        self.frame += 1;
        let scenario = self.args.scenario;
        self.check_teardown(cx);
        self.observe_conditions(window);
        if let Some(until) = self.hold_until
            && std::time::Instant::now() >= until
        {
            self.hold_until = None;
            cx.defer(|cx| cx.quit());
        }
        let animate =
            !matches!(scenario, Scenario::Idle) && (!self.done || self.hold_until.is_some());
        if animate {
            window.request_animation_frame();
        }
        let meter = self.meter.clone();
        let entity = cx.entity().downgrade();
        div()
            .size_full()
            .bg(p.bg)
            .text_color(p.fg)
            .flex()
            .flex_col()
            .child(body)
            // Painted last: marks the end of the frame's paint phase.
            .child(
                canvas(
                    |_, _, _| {},
                    move |_, _, _, cx| {
                        let complete = {
                            let mut m = meter.borrow_mut();
                            let done = m.frame_painted();
                            done || (scenario == Scenario::Startup && m.first_frame.is_some())
                        };
                        if complete
                            && scenario != Scenario::Idle
                            && let Some(lab) = entity.upgrade()
                        {
                            lab.update(cx, |lab, cx| lab.finish(cx));
                        }
                    },
                )
                .absolute()
                .size_0(),
            )
    }
}

impl Lab {
    fn finish(&mut self, cx: &mut Context<Self>) {
        if self.done || self.teardown.is_some() {
            return;
        }
        let mut record = self.meter.borrow_mut().finish();
        record["conditions"] = self.conditions.clone();
        record["viewport"] = self.viewport.clone();
        if self.args.scenario == Scenario::GlassChurn {
            // Remove every panel, then measure how long until nothing is held.
            self.teardown = Some((record, std::time::Instant::now()));
            cx.notify();
            return;
        }
        self.done = true;
        record["display_hz"] = self.display_hz.into();
        #[cfg(not(feature = "baseline-0-2"))]
        {
            let c = prism_ui::components::diagnostics::composition();
            record["composition"] = serde_json::json!({
                "materials": c.materials,
                "content_layers": c.content_layers,
                "pending_release": c.pending_release,
            });
        }
        emit(&self.args, record);
        if self.args.hold > 0.0 {
            // Unmeasured from here: the runner samples memory now.
            self.hold_until =
                Some(std::time::Instant::now() + Duration::from_secs_f64(self.args.hold));
            crate::meter::announce("READY");
            cx.notify();
        } else {
            cx.defer(|cx| cx.quit());
        }
    }
}

fn row(
    stack: Stack,
    mono: bool,
    i: usize,
    line: &SharedString,
    p: Palette,
    _cx: &mut App,
) -> AnyElement {
    let base = div()
        .id(i)
        .h(px(22.))
        .px_3()
        .flex()
        .items_center()
        .gap_2()
        .border_b_1()
        .border_color(p.border);
    match (stack, mono) {
        (Stack::Prism, true) => base.child(Text::mono(line.clone())).into_any_element(),
        (Stack::Prism, false) => base
            .child(Text::secondary(format!("#{i}")))
            .child(Text::new(line.clone()))
            .into_any_element(),
        (Stack::Kit, true) => base
            .font_family("Menlo")
            .text_sm()
            .child(line.clone())
            .into_any_element(),
        (Stack::Kit, false) => base
            .text_sm()
            .child(div().text_color(p.muted).child(format!("#{i}")))
            .child(line.clone())
            .into_any_element(),
    }
}

fn card(stack: Stack, equivalent: bool, p: Palette, i: usize, frame: u64) -> AnyElement {
    let value = format!("{}", (i as u64 * 37 + frame) % 10_000);
    if stack == Stack::Kit && equivalent {
        return equivalent_card(p, i, value);
    }
    match stack {
        Stack::Prism => Stat::new(("stat", i), format!("Metric {i}"), value)
            .delta(format!("{}%", i % 9), !i.is_multiple_of(3))
            .into_any_element(),
        Stack::Kit => div()
            .p_3()
            .rounded(px(10.))
            .border_1()
            .border_color(p.border)
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_sm()
                    .text_color(p.muted)
                    .child(format!("Metric {i}")),
            )
            .child(div().text_xl().child(value))
            .child(
                div()
                    .text_xs()
                    .text_color(p.accent)
                    .child(format!("{}%", i % 9)),
            )
            .into_any_element(),
    }
}

/// A Kit card with the element structure and visuals of PRISM's `Stat`
/// (surface with shadow and hairline border, header row, value column with
/// a colored delta), built from plain GPUI Kit elements.
fn equivalent_card(p: Palette, i: usize, value: String) -> AnyElement {
    let shadow = vec![
        gpui::BoxShadow {
            color: gpui::hsla(0., 0., 0., 0.06),
            offset: point(px(0.), px(1.)),
            blur_radius: px(2.),
            spread_radius: px(0.),
            inset: false,
        },
        gpui::BoxShadow {
            color: gpui::hsla(0., 0., 0., 0.04),
            offset: point(px(0.), px(2.)),
            blur_radius: px(8.),
            spread_radius: px(0.),
            inset: false,
        },
    ];
    let positive = !i.is_multiple_of(3);
    div()
        .id(("stat", i))
        .relative()
        .rounded(px(12.))
        .bg(p.bg)
        .shadow(shadow)
        .border_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(12.))
        .p(px(16.))
        .child(
            div().flex().items_center().justify_between().child(
                div()
                    .font_family(".SystemUIFont")
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(p.muted)
                    .child(format!("Metric {i}")),
            ),
        )
        .child(
            div()
                .flex()
                .items_end()
                .justify_between()
                .gap(px(12.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .child(
                            div()
                                .font_family(".SystemUIFont")
                                .text_size(px(22.))
                                .line_height(px(28.))
                                .font_weight(gpui::FontWeight::BOLD)
                                .child(value),
                        )
                        .child(
                            div()
                                .font_family(".SystemUIFont")
                                .text_size(px(12.))
                                .line_height(px(16.))
                                .text_color(if positive { p.accent } else { p.muted })
                                .child(format!("{}%", i % 9)),
                        ),
                ),
        )
        .into_any_element()
}

fn dashboard(stack: Stack, equivalent: bool, p: Palette, frame: u64) -> impl IntoElement {
    div()
        .size_full()
        .p_4()
        .flex()
        .flex_col()
        .gap_3()
        .child(div().flex().flex_wrap().gap_3().children((0..48).map(|i| {
            div()
                .w(px(190.))
                .child(card(stack, equivalent, p, i, frame))
        })))
        .child(div().flex().flex_col().children((0..12).map(|i| {
            div()
                .h(px(26.))
                .border_b_1()
                .border_color(p.border)
                .child(format!(
                    "deploy #{} · {} · {}",
                    frame + i,
                    SERVICES[i as usize % SERVICES.len()],
                    ENVS[i as usize % ENVS.len()]
                ))
        })))
}

fn animation(p: Palette, frame: u64) -> impl IntoElement {
    let t = frame as f32 / 60.0;
    div()
        .size_full()
        .relative()
        .children((0..400).map(move |i| {
            let fi = i as f32;
            let x = 600. + (t * 1.3 + fi * 0.37).sin() * (200. + fi % 7. * 40.);
            let y = 380. + (t * 0.9 + fi * 0.21).cos() * (140. + fi % 5. * 40.);
            let s = 10. + (t * 2.0 + fi).sin().abs() * 18.;
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .size(px(s))
                .rounded(px(s / 2.))
                .bg(if i % 3 == 0 { p.accent } else { p.muted })
                .opacity(0.4 + 0.6 * (t + fi).sin().abs())
        }))
}

fn stripes(p: Palette, frame: u64) -> impl IntoElement {
    let offset = (frame as f32 * 3.0) % 120.0;
    div()
        .absolute()
        .top(px(-offset))
        .left_0()
        .right_0()
        .flex()
        .flex_col()
        .children((0..20).map(move |i| {
            div()
                .h(px(60.))
                .bg(if i % 2 == 0 { p.accent } else { p.bg })
                .child(format!("content row {i}"))
        }))
}

/// Panel positions (x, y) for the glass scenarios: six apart, or three
/// overlapping (each one covers part of the previous one).
const PANELS_6: [(f32, f32); 6] = [
    (40., 60.),
    (440., 60.),
    (840., 60.),
    (40., 400.),
    (440., 400.),
    (840., 400.),
];
const PANELS_STACKED: [(f32, f32); 3] = [(120., 80.), (300., 200.), (480., 320.)];

fn glass(
    stack: Stack,
    p: Palette,
    frame: u64,
    positions: &[(f32, f32)],
    shown: impl Fn(usize) -> bool,
) -> impl IntoElement {
    let panels = positions
        .iter()
        .enumerate()
        .filter(|(i, _)| shown(*i))
        .map(move |(i, &(x, y))| {
            let content = div()
                .size_full()
                .p_4()
                .child(format!("panel {i}"))
                .child(div().text_sm().child(format!("frame {frame}")));
            let panel: AnyElement = match stack {
                Stack::Prism => Surface::new(("lab-glass", i), SurfaceRole::Card)
                    .placement(Placement::Floating)
                    .material(Material::Glass)
                    .radius(18.)
                    .size_full()
                    .child(content)
                    .into_any_element(),
                Stack::Kit => div()
                    .size_full()
                    .rounded(px(18.))
                    .bg(gpui::hsla(0., 0., 1., 0.35))
                    .border_1()
                    .border_color(p.border)
                    .child(content)
                    .into_any_element(),
            };
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .w(px(360.))
                .h(px(300.))
                .child(panel)
        })
        .collect::<Vec<_>>();
    div()
        .size_full()
        .relative()
        .overflow_hidden()
        .child(stripes(p, frame))
        .children(panels)
}
