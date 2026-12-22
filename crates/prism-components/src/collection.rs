//! Lists and read-only tables of already-loaded rows. For thousands of rows
//! or editable cells use GPUI Kit's virtualized `DataTable` through
//! [`crate::kit`].

use std::rc::Rc;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, InteractiveElement as _, IntoElement,
    KeyDownEvent, ParentElement, RenderOnce, Role, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled, Window, canvas, div, prelude::FluentBuilder as _, px,
    relative,
};

use crate::controls::{OnValue, focus_ring};
use crate::icon::{Icon, IconName};
use crate::text::{Text, TextRole, Tone, label};
use crate::theme::{ActivePrism, ToHsla};

/// One row of a [`List`]: what it is, a quieter line about it, and facts at
/// the trailing edge.
pub struct ListRow {
    title: SharedString,
    subtitle: Option<SharedString>,
    leading: Option<AnyElement>,
    trailing: Vec<AnyElement>,
}

impl ListRow {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            leading: None,
            trailing: vec![],
        }
    }
    pub fn subtitle(mut self, text: impl Into<SharedString>) -> Self {
        self.subtitle = Some(text.into());
        self
    }
    pub fn icon(self, icon: IconName) -> Self {
        self.leading(Icon::new(icon).size(16.0).tone(Tone::Secondary))
    }
    /// An avatar, a status dot, a checkbox.
    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }
    /// A badge, a date, a shortcut. Added from left to right.
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing.push(element.into_any_element());
        self
    }
}

/// A list of rows, optionally with a single selection driven by the pointer
/// and the keyboard (arrows, Home, End; Return opens).
///
/// The application owns the selection, as with every PRISM control.
///
/// ```ignore
/// List::new("repos", "Repositories")
///     .rows(repos.iter().map(|r| ListRow::new(&r.name).subtitle(&r.branch)))
///     .selected(self.selected)
///     .on_select(cx.listener(...))
/// ```
#[derive(IntoElement)]
pub struct List {
    id: ElementId,
    name: SharedString,
    rows: Vec<ListRow>,
    selected: Option<usize>,
    scroll: bool,
    on_select: Option<OnValue<usize>>,
    on_open: Option<OnValue<usize>>,
}

impl List {
    /// `name` is announced by assistive technologies.
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            rows: vec![],
            selected: None,
            scroll: false,
            on_select: None,
            on_open: None,
        }
    }
    pub fn row(mut self, row: ListRow) -> Self {
        self.rows.push(row);
        self
    }
    pub fn rows(mut self, rows: impl IntoIterator<Item = ListRow>) -> Self {
        self.rows.extend(rows);
        self
    }
    pub fn selected(mut self, index: impl Into<Option<usize>>) -> Self {
        self.selected = index.into();
        self
    }
    /// Fills its parent and scrolls on its own, keeping the selection in
    /// view: the list side of a list and detail layout.
    pub fn scroll(mut self) -> Self {
        self.scroll = true;
        self
    }
    /// Makes rows selectable.
    pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
    /// Runs on double click and Return.
    pub fn on_open(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_open = Some(Rc::new(f));
        self
    }
}

/// The row a navigation key moves to, from `selected` among `count`.
fn next_row(key: &str, selected: Option<usize>, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    match (key, selected) {
        ("down", None) | ("home", _) => Some(0),
        ("up", None) | ("end", _) => Some(last),
        ("down", Some(i)) => Some((i + 1).min(last)),
        ("up", Some(i)) => Some(i.saturating_sub(1).min(last)),
        _ => None,
    }
}

impl RenderOnce for List {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.prism().tokens();
        let (c, g) = (tokens.colors, tokens.geometry);
        let count = self.rows.len();
        let selected = self.selected;
        let interactive = self.on_select.is_some() || self.on_open.is_some();
        let handle = window
            .use_keyed_state((self.id.clone(), "scroll"), cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        let focus = focus_handle((self.id.clone(), "focus"), window, cx);
        let rows: Vec<AnyElement> = self
            .rows
            .into_iter()
            .enumerate()
            .map(|(i, row)| {
                let is_selected = selected == Some(i);
                let two_lines = row.subtitle.is_some();
                let (select, open) = (self.on_select.clone(), self.on_open.clone());
                div()
                    .id(("prism-list-row", i))
                    .test_support()
                    .role(if interactive {
                        Role::ListBoxOption
                    } else {
                        Role::ListItem
                    })
                    .aria_label(match &row.subtitle {
                        Some(sub) => SharedString::from(format!("{}, {sub}", row.title)),
                        None => row.title.clone(),
                    })
                    .aria_position_in_set(i + 1)
                    .aria_size_of_set(count)
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .w_full()
                    .min_h(px(g.row_height + if two_lines { 18.0 } else { 4.0 }))
                    .px(px(10.0))
                    .py(px(if two_lines { 6.0 } else { 3.0 }))
                    .gap(px(10.0))
                    .rounded(px(g.radius_sm))
                    .when(is_selected, |d| d.bg(c.selected.hsla()))
                    .when(interactive, |d| {
                        d.aria_selected(is_selected)
                            .cursor_pointer()
                            .when(!is_selected, |d| d.hover(|s| s.bg(c.hover_layer.hsla())))
                            .on_click(move |event: &ClickEvent, window, cx| {
                                if let Some(select) = &select {
                                    select(i, window, cx);
                                }
                                if event.click_count() == 2
                                    && let Some(open) = &open
                                {
                                    open(i, window, cx);
                                }
                            })
                    })
                    .children(row.leading)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(1.0))
                            .child(
                                Text::new(row.title)
                                    .weight(prism_tokens::Weight::MEDIUM)
                                    .truncate(),
                            )
                            .when_some(row.subtitle, |d, text| {
                                d.child(
                                    Text::new(text)
                                        .role(TextRole::Subheadline)
                                        .tone(Tone::Secondary)
                                        .truncate(),
                                )
                            }),
                    )
                    .when(!row.trailing.is_empty(), |d| {
                        d.child(
                            div()
                                .flex()
                                .flex_shrink_0()
                                .items_center()
                                .gap(px(8.0))
                                .children(row.trailing),
                        )
                    })
                    .into_any_element()
            })
            .collect();
        let list = div()
            .id(self.id)
            .test_support()
            .role(if interactive {
                Role::ListBox
            } else {
                Role::List
            })
            .aria_label(self.name)
            .flex()
            .flex_col()
            .w_full()
            .gap(px(1.0))
            .rounded(px(g.radius_sm))
            .when(self.scroll, |d| {
                d.h_full()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&handle)
            })
            .children(rows);
        if !interactive {
            return list.into_any_element();
        }
        let (select, open) = (self.on_select, self.on_open);
        let scroll = self.scroll;
        let list = list.track_focus(&focus).tab_index(0).on_key_down(
            move |event: &KeyDownEvent, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                let key = event.keystroke.key.as_str();
                if key == "enter" {
                    if let (Some(open), Some(i)) = (&open, selected) {
                        open(i, window, cx);
                        cx.stop_propagation();
                    }
                } else if let Some(i) = next_row(key, selected, count) {
                    if let Some(select) = &select {
                        select(i, window, cx);
                    }
                    if scroll {
                        handle.scroll_to_item(i);
                    }
                    cx.stop_propagation();
                }
            },
        );
        focus_ring(list, cx).into_any_element()
    }
}

/// A focus handle kept for as long as the element `id` is on screen.
fn focus_handle(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> FocusHandle {
    window
        .use_keyed_state(id, cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone()
}

/// The least a column that shares the free width is drawn at.
const MIN_COLUMN: f32 = 96.0;

const ROW_PADDING: f32 = 10.0;

/// A column of a [`Table`].
#[derive(Clone)]
pub struct TableColumn {
    title: SharedString,
    width: Option<f32>,
    grow: f32,
    trailing: bool,
    optional: bool,
}

impl TableColumn {
    /// A column that shares the free width equally with the others.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            width: None,
            grow: 1.0,
            trailing: false,
            optional: false,
        }
    }
    /// Fixed width in points, for dates, counts and states.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
    /// Takes `factor` times the free width of an ordinary column.
    pub fn grow(mut self, factor: f32) -> Self {
        self.grow = factor;
        self
    }
    /// Aligns to the trailing edge, so digits of numbers line up.
    pub fn trailing(mut self) -> Self {
        self.trailing = true;
        self
    }

    /// Leaves the table when it is too narrow for every column. The last
    /// optional column goes first; what identifies a row is never optional.
    pub fn optional(mut self) -> Self {
        self.optional = true;
        self
    }

    fn min_width(&self) -> f32 {
        self.width.unwrap_or(MIN_COLUMN)
    }

    fn cell(&self) -> gpui_kit::Div {
        div()
            .flex()
            .items_center()
            .min_w_0()
            .when(self.trailing, |d| d.justify_end())
            .map(|d| match self.width {
                Some(width) => d.w(px(width)).flex_shrink_0(),
                None => {
                    // Never crushed to an ellipsis: a table too wide for its
                    // window is seen (and audited) as such.
                    let mut d = d.flex_basis(relative(0.0)).min_w(px(MIN_COLUMN));
                    d.style().flex_grow = Some(self.grow);
                    d
                }
            })
    }
}

/// Which columns fit in `width`, dropping optional ones from the last.
fn fitting(columns: &[TableColumn], width: f32, gap: f32) -> Vec<bool> {
    let mut shown = vec![true; columns.len()];
    let mut needed: f32 = columns.iter().map(|c| c.min_width() + gap).sum::<f32>() - gap;
    for (i, column) in columns.iter().enumerate().rev() {
        if needed <= width {
            break;
        }
        if column.optional {
            shown[i] = false;
            needed -= column.min_width() + gap;
        }
    }
    shown
}

/// A dense read-only table: a header, hairlines between rows, columns that
/// line up. Rows can open something.
///
/// ```ignore
/// Table::new("providers", "Providers")
///     .column(TableColumn::new("Name"))
///     .column(TableColumn::new("Items").width(64.0).trailing())
///     .row([Text::new("vault").into_any_element(), Text::new("46").into_any_element()])
/// ```
#[derive(IntoElement)]
pub struct Table {
    id: ElementId,
    name: SharedString,
    columns: Vec<TableColumn>,
    rows: Vec<Vec<AnyElement>>,
    on_open: Option<OnValue<usize>>,
    dividers: bool,
}

impl Table {
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            columns: vec![],
            rows: vec![],
            on_open: None,
            dividers: true,
        }
    }
    /// Whether a hairline separates the rows (default). Without them the
    /// rows are told apart by their spacing alone: for short tables of
    /// figures, where the lines would be most of the ink. The header keeps
    /// its own line.
    pub fn dividers(mut self, dividers: bool) -> Self {
        self.dividers = dividers;
        self
    }
    pub fn column(mut self, column: TableColumn) -> Self {
        self.columns.push(column);
        self
    }
    /// One element per column; missing trailing cells stay empty.
    pub fn row(mut self, cells: impl IntoIterator<Item = AnyElement>) -> Self {
        self.rows.push(cells.into_iter().collect());
        self
    }
    pub fn rows(mut self, rows: impl IntoIterator<Item = Vec<AnyElement>>) -> Self {
        self.rows.extend(rows);
        self
    }
    /// Makes rows clickable.
    pub fn on_open(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_open = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Table {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.prism().tokens();
        let (c, g, space) = (tokens.colors, tokens.geometry, tokens.spacing);
        let caption = tokens.typography.caption.size;
        let state = window.use_keyed_state((self.id.clone(), "width"), cx, |_, _| f32::MAX);
        let width = *state.read(cx);
        // The rows' own padding is not for columns.
        let shown = fitting(&self.columns, width - ROW_PADDING * 2.0, space.md);
        let mut kept = shown.iter();
        let columns: Vec<_> = self
            .columns
            .into_iter()
            .filter(|_| *kept.next().unwrap_or(&true))
            .collect();
        let measure = canvas(
            move |bounds, window, cx| {
                let now = bounds.size.width.as_f32();
                if (now - width).abs() > 0.5 {
                    // Once this frame is drawn: state cannot change under it.
                    window.defer(cx, move |_, cx| {
                        state.update(cx, |width, cx| {
                            *width = now;
                            cx.notify();
                        });
                    });
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();
        let line = move |d: gpui_kit::Stateful<gpui_kit::Div>| {
            d.flex()
                .items_center()
                .w_full()
                .gap(px(space.md))
                .px(px(ROW_PADDING))
        };
        let header = line(div().id("prism-table-head"))
            .role(Role::Row)
            .h(px(g.row_height - 2.0))
            .border_b_1()
            .border_color(c.separator.hsla())
            .children(columns.iter().map(|column| {
                column.cell().child(
                    label(column.title.clone(), caption)
                        .text_size(px(caption))
                        .font_weight(gpui_kit::FontWeight::MEDIUM)
                        .text_color(c.text_secondary.hsla())
                        // A heading gives way like its cells do.
                        .min_w_0()
                        .truncate(),
                )
            }));
        let rows: Vec<AnyElement> = self
            .rows
            .into_iter()
            .enumerate()
            .map(|(i, cells)| {
                let open = self.on_open.clone();
                let row = line(div().id(("prism-table-row", i)))
                    .test_support()
                    .role(Role::Row)
                    .aria_row_index(i + 1)
                    // Cells share their first line: a cell that wraps grows
                    // down, and the others stay level with its first line.
                    .items_start()
                    .min_h(px(g.row_height + 6.0))
                    .py(px(4.0))
                    .when(i > 0 && self.dividers, |d| {
                        d.border_t_1().border_color(c.separator.hsla())
                    })
                    .when(!self.dividers, |d| d.rounded(px(g.radius_sm)))
                    .when_some(open, |d, open| {
                        d.cursor_pointer()
                            .track_focus(&focus_handle(("prism-table-focus", i), window, cx))
                            .tab_index(0)
                            .hover(|s| s.bg(c.hover_layer.hsla()))
                            .on_click(move |_, window, cx| open(i, window, cx))
                    })
                    .children(
                        cells
                            .into_iter()
                            .zip(&shown)
                            .filter_map(|(cell, shown)| shown.then_some(cell))
                            .zip(columns.iter())
                            .map(|(cell, column)| {
                                column.cell().min_h(px(g.row_height - 2.0)).child(cell)
                            }),
                    );
                focus_ring(row, cx).into_any_element()
            })
            .collect();
        div()
            .id(self.id)
            .role(Role::Table)
            .aria_label(self.name)
            .flex()
            .flex_col()
            .w_full()
            .relative()
            .child(measure)
            .child(header)
            .children(rows)
    }
}

#[cfg(test)]
mod tests {
    use super::{TableColumn, fitting, next_row};

    #[test]
    fn a_narrow_table_drops_its_last_optional_columns() {
        let columns = [
            TableColumn::new("Name"),
            TableColumn::new("Seen").width(80.0).optional(),
            TableColumn::new("State").width(100.0),
            TableColumn::new("Size").width(60.0).optional(),
        ];
        assert_eq!(fitting(&columns, 400.0, 10.0), [true; 4]);
        assert_eq!(fitting(&columns, 300.0, 10.0), [true, true, true, false]);
        assert_eq!(fitting(&columns, 100.0, 10.0), [true, false, true, false]);
    }

    #[test]
    fn keyboard_navigation() {
        assert_eq!(next_row("down", None, 3), Some(0));
        assert_eq!(next_row("up", None, 3), Some(2));
        assert_eq!(next_row("down", Some(2), 3), Some(2));
        assert_eq!(next_row("up", Some(0), 3), Some(0));
        assert_eq!(next_row("home", Some(2), 3), Some(0));
        assert_eq!(next_row("end", Some(0), 3), Some(2));
        assert_eq!(next_row("down", None, 0), None);
        // A selection left over from a longer list.
        assert_eq!(next_row("up", Some(9), 3), Some(2));
        assert_eq!(next_row("x", Some(1), 3), None);
    }
}
