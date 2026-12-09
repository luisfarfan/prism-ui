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
}

impl Scenario {
    pub const ALL: [Scenario; 12] = [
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
    table: Option<Entity<TableState<Rows>>>,
    tree: Option<Entity<TreeState>>,
    editor: Option<Entity<EditorState>>,
    editor_focus: Option<FocusHandle>,
    logs: Rc<Vec<SharedString>>,
    list_scroll: UniformListScrollHandle,
    page_scroll: ScrollHandle,
}

impl Lab {
    pub fn new(
        args: Rc<Args>,
        meter: Rc<RefCell<Meter>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let scenario = args.scenario;
        let table = (scenario == Scenario::Table)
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
            table,
            tree,
            editor,
            editor_focus,
            logs,
            list_scroll: UniformListScrollHandle::new(),
            page_scroll: ScrollHandle::new(),
        }
    }

    /// Idle: after the first frame, wait 1 s, then sample CPU/power for 5 s
    /// without requesting any frame.
    fn schedule_idle(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let timer = cx.background_executor().clone();
            timer.timer(Duration::from_secs(1)).await;
            let a = prism_ui::platform::ProcessSample::now();
            let t = std::time::Instant::now();
            timer.timer(Duration::from_secs(5)).await;
            let b = prism_ui::platform::ProcessSample::now();
            let _ = this.update(cx, |lab, cx| {
                let first = lab
                    .meter
                    .borrow()
                    .first_frame
                    .map(|d| (crate::meter::ms(d) * 100.0).round() / 100.0);
                let record = serde_json::json!({
                    "first_frame_ms": first,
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
                dashboard(stack, p, self.frame).into_any_element()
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
                .children((0..400).map(|i| card(stack, p, i, self.frame)))
                .into_any_element(),
            Scenario::Animation => animation(p, self.frame).into_any_element(),
            Scenario::Glass => glass(stack, p, self.frame, window, cx).into_any_element(),
        }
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
        let animate = !matches!(scenario, Scenario::Idle) && !self.done;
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
        if self.done {
            return;
        }
        self.done = true;
        let record = self.meter.borrow_mut().finish();
        emit(&self.args, record);
        cx.defer(|cx| cx.quit());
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

fn card(stack: Stack, p: Palette, i: usize, frame: u64) -> AnyElement {
    let value = format!("{}", (i as u64 * 37 + frame) % 10_000);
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

fn dashboard(stack: Stack, p: Palette, frame: u64) -> impl IntoElement {
    div()
        .size_full()
        .p_4()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_3()
                .children((0..48).map(|i| div().w(px(190.)).child(card(stack, p, i, frame)))),
        )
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

fn glass(
    stack: Stack,
    p: Palette,
    frame: u64,
    _window: &mut Window,
    _cx: &mut Context<Lab>,
) -> impl IntoElement {
    let panels = (0..6).map(move |i| {
        let pos = (
            px(40. + (i % 3) as f32 * 400.),
            px(60. + (i / 3) as f32 * 340.),
        );
        let content = div()
            .size_full()
            .p_4()
            .child(format!("panel {i}"))
            .child(div().text_sm().child(format!("frame {frame}")));
        let panel: AnyElement = match stack {
            Stack::Prism => Surface::new(("lab-glass", i as usize), SurfaceRole::Card)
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
            .left(pos.0)
            .top(pos.1)
            .w(px(360.))
            .h(px(300.))
            .child(panel)
    });
    div()
        .size_full()
        .relative()
        .overflow_hidden()
        .child(stripes(p, frame))
        .children(panels)
}
