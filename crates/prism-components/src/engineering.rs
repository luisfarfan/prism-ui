//! Developer-tool components: log viewer, terminal container, code editor
//! and diff viewer frames.

use std::rc::Rc;

use gpui_kit::component::diff::{Diff, DiffFile, DiffState};
use gpui_kit::component::input::{Editor, EditorState};
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, ElementId, Entity, FontWeight,
    InteractiveElement as _, IntoElement, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled, Window, div, prelude::FluentBuilder as _, px,
    uniform_list,
};

use crate::display::Status;
use crate::icon::{Icon, IconName};
use crate::theme::{ActivePrism, ToHsla};

/// Severity of a log line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

impl LogLevel {
    pub const fn label(self) -> &'static str {
        match self {
            LogLevel::Trace => "TRACE",
            LogLevel::Debug => "DEBUG",
            LogLevel::Info => "INFO",
            LogLevel::Warn => "WARN",
            LogLevel::Error => "ERROR",
        }
    }

    pub fn status(self) -> Status {
        match self {
            LogLevel::Trace | LogLevel::Debug => Status::Neutral,
            LogLevel::Info => Status::Info,
            LogLevel::Warn => Status::Warning,
            LogLevel::Error => Status::Danger,
        }
    }
}

/// One structured log record.
#[derive(Clone, Debug)]
pub struct LogLine {
    pub time: SharedString,
    pub level: LogLevel,
    pub source: SharedString,
    pub message: SharedString,
}

/// A virtualized, monospaced log viewer. Only visible rows are laid out, so
/// it handles hundreds of thousands of lines.
#[derive(IntoElement)]
pub struct LogView {
    id: ElementId,
    lines: Rc<Vec<LogLine>>,
    min_level: LogLevel,
    wrap: bool,
}

impl LogView {
    pub fn new(id: impl Into<ElementId>, lines: Rc<Vec<LogLine>>) -> Self {
        Self {
            id: id.into(),
            lines,
            min_level: LogLevel::Trace,
            wrap: false,
        }
    }
    /// Hides lines below `level`.
    pub fn min_level(mut self, level: LogLevel) -> Self {
        self.min_level = level;
        self
    }
}

struct FilterCache {
    lines: Rc<Vec<LogLine>>,
    min_level: LogLevel,
    visible: Rc<Vec<usize>>,
}

impl RenderOnce for LogView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = *cx.prism().colors();
        let mono = cx.prism().mono_font();
        let size = cx.prism().tokens().typography.mono.size;
        // Filtering 50k lines every frame is wasted work: cache the visible
        // indices until the line buffer (by identity) or the level changes.
        // Callers replace the `Rc` when they append, so identity suffices.
        let cache = window.use_keyed_state((self.id.clone(), "prism-log-filter"), cx, |_, _| {
            None::<FilterCache>
        });
        let cached = cache.read(cx).as_ref().and_then(|f| {
            (Rc::ptr_eq(&f.lines, &self.lines) && f.min_level == self.min_level)
                .then(|| f.visible.clone())
        });
        let filtered = match cached {
            Some(visible) => visible,
            None => {
                let visible: Rc<Vec<usize>> = Rc::new(
                    self.lines
                        .iter()
                        .enumerate()
                        .filter(|(_, l)| l.level >= self.min_level)
                        .map(|(i, _)| i)
                        .collect(),
                );
                let entry = FilterCache {
                    lines: self.lines.clone(),
                    min_level: self.min_level,
                    visible: visible.clone(),
                };
                cache.update(cx, |c, _| *c = Some(entry));
                visible
            }
        };
        let lines = self.lines.clone();
        let statuses = [
            LogLevel::Trace,
            LogLevel::Debug,
            LogLevel::Info,
            LogLevel::Warn,
            LogLevel::Error,
        ]
        .map(|l| (l, l.status().colors(cx)));
        let _ = self.wrap;
        div()
            .size_full()
            .bg(c.code_background.hsla())
            .font_family(mono)
            .text_size(px(size))
            .child(
                uniform_list(self.id, filtered.len(), move |range, _, _| {
                    range
                        .map(|ix| {
                            let line = &lines[filtered[ix]];
                            let s = statuses
                                .iter()
                                .find(|(l, _)| *l == line.level)
                                .map(|(_, s)| *s)
                                .unwrap_or(statuses[2].1);
                            div()
                                .flex()
                                .gap(px(10.0))
                                .px(px(12.0))
                                .h(px(size + 8.0))
                                .items_center()
                                .when(line.level >= LogLevel::Warn, |d| {
                                    d.bg(s.subtle.with_alpha(0.5).hsla())
                                })
                                .child(
                                    div()
                                        .flex_shrink_0()
                                        .text_color(c.text_tertiary.hsla())
                                        .child(line.time.clone()),
                                )
                                .child(
                                    div()
                                        .flex_shrink_0()
                                        .w(px(size * 3.4))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(
                                            if line.level <= LogLevel::Debug {
                                                c.text_tertiary
                                            } else {
                                                s.text
                                            }
                                            .hsla(),
                                        )
                                        .child(line.level.label()),
                                )
                                .child(
                                    div()
                                        .flex_shrink_0()
                                        .text_color(c.accent_text.hsla())
                                        .child(line.source.clone()),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .text_color(c.text.hsla())
                                        .child(line.message.clone()),
                                )
                        })
                        .collect()
                })
                .size_full(),
            )
    }
}

/// Chrome for a terminal emulator or command output: a title bar with a
/// status indicator around app-provided content.
#[derive(IntoElement)]
pub struct TerminalFrame {
    id: ElementId,
    title: SharedString,
    running: bool,
    actions: Vec<AnyElement>,
    children: Vec<AnyElement>,
}

impl TerminalFrame {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            running: false,
            actions: vec![],
            children: vec![],
        }
    }
    pub fn running(mut self, running: bool) -> Self {
        self.running = running;
        self
    }
    pub fn action(mut self, el: impl IntoElement) -> Self {
        self.actions.push(el.into_any_element());
        self
    }
}

impl ParentElement for TerminalFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TerminalFrame {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = *cx.prism().colors();
        let g = cx.prism().tokens().geometry;
        let ty = cx.prism().tokens().typography.clone();
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .size_full()
            .rounded(px(g.radius_md))
            .overflow_hidden()
            .border_1()
            .border_color(c.border.hsla())
            .bg(c.code_background.hsla())
            .child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap(px(8.0))
                    .h(px(32.0))
                    .px(px(10.0))
                    .border_b_1()
                    .border_color(c.separator.hsla())
                    .child(
                        Icon::new(IconName::SquareTerminal)
                            .size(14.0)
                            .color(c.text_secondary),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(ty.callout.size))
                            .text_color(c.text_secondary.hsla())
                            .child(self.title),
                    )
                    .child(
                        div().size(px(7.0)).rounded_full().bg(if self.running {
                            c.success.base
                        } else {
                            c.text_tertiary
                        }
                        .hsla()),
                    )
                    .children(self.actions),
            )
            .child(
                div()
                    .id("prism-terminal-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p(px(10.0))
                    .font_family(cx.prism().mono_font())
                    .text_size(px(ty.mono.size))
                    .line_height(px(ty.mono.line_height))
                    .text_color(c.text.hsla())
                    .children(self.children),
            )
    }
}

/// Creates a code editor state for [`CodeEditor`].
pub fn code_editor_state(
    language: &str,
    value: impl Into<SharedString>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<EditorState> {
    let language: SharedString = language.to_string().into();
    let value = value.into();
    cx.new(|cx: &mut Context<EditorState>| {
        EditorState::new(window, cx)
            .language(language)
            .line_number(true)
            .default_value(value)
    })
}

/// A syntax-highlighted code editor (GPUI Kit's editor) in PRISM chrome.
#[derive(IntoElement)]
pub struct CodeEditor {
    state: Entity<EditorState>,
    readonly: bool,
}

impl CodeEditor {
    pub fn new(state: &Entity<EditorState>) -> Self {
        Self {
            state: state.clone(),
            readonly: false,
        }
    }
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }
}

impl RenderOnce for CodeEditor {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = *cx.prism().colors();
        let g = cx.prism().tokens().geometry;
        div()
            .size_full()
            .rounded(px(g.radius_md))
            .overflow_hidden()
            .border_1()
            .border_color(c.border.hsla())
            .bg(c.code_background.hsla())
            .font_family(cx.prism().mono_font())
            .child(
                Editor::new(&self.state)
                    .bordered(false)
                    .readonly(self.readonly)
                    .h(gpui_kit::relative(1.0)),
            )
    }
}

/// Parses a unified patch into a diff state for [`DiffView`].
pub fn diff_state(patch: &str, cx: &mut App) -> anyhow::Result<Entity<DiffState>> {
    let files = DiffFile::parse(patch).map_err(|e| anyhow::anyhow!("{e:?}"))?;
    Ok(cx.new(|cx| DiffState::new(files, cx)))
}

/// A unified/split diff viewer (GPUI Kit's diff) in PRISM chrome.
#[derive(IntoElement)]
pub struct DiffView {
    state: Entity<DiffState>,
}

impl DiffView {
    pub fn new(state: &Entity<DiffState>) -> Self {
        Self {
            state: state.clone(),
        }
    }
}

impl RenderOnce for DiffView {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = *cx.prism().colors();
        let g = cx.prism().tokens().geometry;
        div()
            .size_full()
            .rounded(px(g.radius_md))
            .overflow_hidden()
            .border_1()
            .border_color(c.border.hsla())
            .child(
                Diff::new(&self.state)
                    .line_number(true)
                    .syntax_highlight(true),
            )
    }
}
