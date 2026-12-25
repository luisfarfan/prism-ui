//! Page structure: pages, responsive grids, sections, property lists and
//! action bars. They fix the measurements that applications otherwise
//! improvise: margins, reading width, column count, label alignment.

use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement, RenderOnce,
    ScrollHandle, SharedString, StatefulInteractiveElement as _, Styled, Window, canvas, div,
    prelude::FluentBuilder as _, px,
};

use crate::text::{Text, TextRole, Tone};
use crate::theme::{ActivePrism, ToHsla};

/// A scrolling page: a title block and content in one column, with the
/// margins, rhythm and reading width of the active density.
///
/// ```ignore
/// Page::new("machines", "Machines")
///     .description("Memory, disk and queue of every machine.")
///     .action(Button::new("add", "Add machine").primary())
///     .child(Section::new("Online").child(list))
/// ```
#[derive(IntoElement)]
pub struct Page {
    id: ElementId,
    title: Option<SharedString>,
    description: Option<SharedString>,
    actions: Vec<AnyElement>,
    max_width: f32,
    scroll: Option<ScrollHandle>,
    hero: Option<AnyElement>,
    children: Vec<AnyElement>,
}

impl Page {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            title: Some(title.into()),
            ..Self::untitled(id)
        }
    }
    /// For content that brings its own heading.
    pub fn untitled(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            title: None,
            description: None,
            actions: vec![],
            max_width: 1120.0,
            scroll: None,
            hero: None,
            children: vec![],
        }
    }
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }
    /// A control at the trailing edge of the title.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }
    /// The widest the content gets (default 1120); it is centered beyond.
    /// Forms and settings read best at 640 to 720.
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = width;
        self
    }
    /// A picture across the top of the page, from edge to edge: it is not
    /// kept inside the page's margins or its width and, in a full-bleed
    /// shell, it runs beneath the sidebar and the toolbar. It scrolls with
    /// the page. Give it a height ([`Picture::full_bleed`](crate::Picture)).
    pub fn hero(mut self, hero: impl IntoElement) -> Self {
        self.hero = Some(hero.into_any_element());
        self
    }
    /// Uses the application's scroll handle, to restore or drive scrolling.
    pub fn track_scroll(mut self, handle: &ScrollHandle) -> Self {
        self.scroll = Some(handle.clone());
        self
    }
}

impl ParentElement for Page {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Page {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let space = cx.prism().tokens().spacing;
        let scroll = match self.scroll {
            Some(handle) => handle,
            None => window
                .use_keyed_state((self.id.clone(), "scroll"), cx, |_, _| ScrollHandle::new())
                .read(cx)
                .clone(),
        };
        let header = self.title.map(|title| {
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap(px(space.xl))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .gap(px(space.xs))
                        .child(
                            Text::new(title)
                                .role(TextRole::Title1)
                                .heading("prism-page-title", 1),
                        )
                        .when_some(self.description, |d, text| {
                            d.child(
                                // A measure of about 80 characters.
                                div()
                                    .max_w(px(620.0))
                                    .child(Text::new(text).tone(Tone::Secondary)),
                            )
                        }),
                )
                .when(!self.actions.is_empty(), |d| {
                    d.child(
                        div()
                            .flex()
                            .flex_shrink_0()
                            .gap(px(space.sm))
                            .children(self.actions),
                    )
                })
        });
        let column = div()
            .flex()
            .flex_col()
            .w_full()
            .max_w(px(self.max_width))
            .mx_auto()
            .gap(px(space.xl))
            .children(header)
            .children(self.children);
        // In a full-bleed shell the page fills the window: its text starts
        // clear of the chrome and scrolls beneath it.
        let area = crate::shell::claim_safe_area();
        crate::shell::track_content_scroll(&scroll);
        // A hero takes the top of the page, chrome included.
        let top = if self.hero.is_some() {
            space.xl
        } else {
            space.md + area.top
        };
        crate::scroll_scope(
            &scroll,
            div()
                .id(self.id)
                .size_full()
                .min_w_0()
                .overflow_y_scroll()
                .track_scroll(&scroll)
                .children(self.hero)
                .child(
                    div()
                        .w_full()
                        .pl(px(space.xl + area.left))
                        .pr(px(space.xl + area.right))
                        .pt(px(top))
                        .pb(px(space.xxl + area.bottom))
                        .child(column),
                ),
        )
    }
}

/// A titled group of content on a page, separated by space, not by a box.
#[derive(IntoElement)]
pub struct Section {
    title: SharedString,
    description: Option<SharedString>,
    actions: Vec<AnyElement>,
    children: Vec<AnyElement>,
}

impl Section {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            actions: vec![],
            children: vec![],
        }
    }
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }
}

impl ParentElement for Section {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Section {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let space = cx.prism().tokens().spacing;
        div()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .gap(px(space.sm))
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .gap(px(space.md))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w_0()
                            .gap(px(2.0))
                            .child(Text::new(self.title).role(TextRole::Headline))
                            .when_some(self.description, |d, text| {
                                d.child(
                                    Text::new(text)
                                        .role(TextRole::Callout)
                                        .tone(Tone::Secondary),
                                )
                            }),
                    )
                    .children(self.actions),
            )
            .children(self.children)
    }
}

/// How many equal columns hold `count` items when `max` fit: the widest
/// count between half of `max` and `max` that leaves the fewest gaps in the
/// last row, so nine tiles make 3×3 instead of 5 + 4.
pub fn balanced_columns(count: usize, max: usize) -> usize {
    let max = max.clamp(1, count.max(1));
    (max / 2 + 1..=max)
        .rev()
        .min_by_key(|columns| (columns - count % columns) % columns)
        .unwrap_or(max)
}

/// Equal-width, equal-height cells that fill the available width. The number
/// of columns follows the width, so edges line up at any window size.
#[derive(IntoElement)]
pub struct Grid {
    id: ElementId,
    min_column: f32,
    gap: Option<f32>,
    children: Vec<AnyElement>,
}

impl Grid {
    /// Columns are never narrower than `min_column` points while more than
    /// one fits.
    pub fn new(id: impl Into<ElementId>, min_column: f32) -> Self {
        Self {
            id: id.into(),
            min_column: min_column.max(1.0),
            gap: None,
            children: vec![],
        }
    }
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
        self
    }
}

impl ParentElement for Grid {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Grid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let gap = self.gap.unwrap_or(cx.prism().tokens().spacing.md);
        let min = self.min_column;
        let count = self.children.len();
        let columns_for = move |width: f32| {
            let fit = ((width + gap) / (min + gap)).floor().max(1.0) as usize;
            balanced_columns(count, fit)
        };
        // The width is only known after layout: the first frame estimates it
        // from the window, and a resize that crosses a column boundary
        // corrects itself on the next frame. The cells always fill the row.
        let width = window.use_keyed_state((self.id, "width"), cx, |window, _| {
            window.viewport_size().width.as_f32() * 0.75
        });
        let columns = columns_for(*width.read(cx));
        div()
            .relative()
            .w_full()
            .grid()
            .grid_cols(columns as u16)
            .gap(px(gap))
            .child(
                canvas(
                    move |bounds, window, cx| {
                        let measured = bounds.size.width.as_f32();
                        if columns_for(measured) != columns {
                            width.update(cx, |w, _| *w = measured);
                            window.refresh();
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .children(self.children)
    }
}

/// Facts about one thing: labels in a fixed column, values beside them.
/// The layout of inspectors and detail panes.
///
/// ```ignore
/// PropertyList::new().row("Branch", "main").row_with("State", Badge::new("passed"))
/// ```
#[derive(IntoElement)]
pub struct PropertyList {
    label_width: f32,
    rows: Vec<(SharedString, AnyElement)>,
}

impl PropertyList {
    pub fn new() -> Self {
        Self {
            label_width: 104.0,
            rows: vec![],
        }
    }
    pub fn label_width(mut self, width: f32) -> Self {
        self.label_width = width;
        self
    }
    pub fn row(self, label: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        self.row_with(label, Text::new(value))
    }
    /// Any element as the value: a badge, a link, monospaced text.
    pub fn row_with(mut self, label: impl Into<SharedString>, value: impl IntoElement) -> Self {
        self.rows.push((label.into(), value.into_any_element()));
        self
    }
}

impl Default for PropertyList {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for PropertyList {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let space = cx.prism().tokens().spacing;
        let width = self.label_width;
        div()
            .flex()
            .flex_col()
            .w_full()
            .gap(px(space.sm))
            .children(self.rows.into_iter().map(|(label, value)| {
                div()
                    .flex()
                    .items_start()
                    .gap(px(space.md))
                    .child(
                        div()
                            .w(px(width))
                            .flex_shrink_0()
                            .child(Text::new(label).tone(Tone::Secondary)),
                    )
                    .child(div().flex_1().min_w_0().child(value))
            }))
    }
}

/// The strip at the bottom of a window or a pane that always shows what can
/// be done now: context at the leading edge, the main action and its
/// shortcut at the trailing edge.
///
/// ```ignore
/// ActionBar::new()
///     .child(Text::caption("3 selected"))
///     .action(Button::new("open", "Open").ghost().shortcut("⏎").show_shortcut())
/// ```
#[derive(IntoElement)]
pub struct ActionBar {
    context: Vec<AnyElement>,
    actions: Vec<AnyElement>,
}

impl ActionBar {
    pub fn new() -> Self {
        Self {
            context: vec![],
            actions: vec![],
        }
    }
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }
}

impl Default for ActionBar {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for ActionBar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.context.extend(elements);
    }
}

impl RenderOnce for ActionBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.prism().tokens();
        let (c, space) = (tokens.colors, tokens.spacing);
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_between()
            .gap(px(space.md))
            .w_full()
            .h(px(tokens.geometry.control_md + 12.0))
            .px(px(space.md))
            .border_t_1()
            .border_color(c.separator.hsla())
            .child(
                div()
                    .flex()
                    .items_center()
                    .min_w_0()
                    // Plain context starts at the page margin, where the
                    // labels of the borderless actions opposite end.
                    .pl(px(space.xl - space.md))
                    .gap(px(space.sm))
                    .children(self.context),
            )
            .child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap(px(space.xs))
                    .children(self.actions),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::balanced_columns;

    #[test]
    fn columns_avoid_orphans() {
        assert_eq!(balanced_columns(9, 5), 3);
        assert_eq!(balanced_columns(5, 5), 5);
        assert_eq!(balanced_columns(8, 5), 4);
        assert_eq!(balanced_columns(4, 3), 2);
        assert_eq!(balanced_columns(7, 5), 4);
        assert_eq!(balanced_columns(2, 6), 2);
        assert_eq!(balanced_columns(1, 1), 1);
        assert_eq!(balanced_columns(0, 4), 1);
    }
}
