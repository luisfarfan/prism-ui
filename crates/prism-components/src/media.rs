//! Pictures: an image that fills its box, a mosaic of tiles of several
//! sizes, and the growth of one tile into a whole view.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use gpui_kit::base;
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, ImageSource, InteractiveElement as _, IntoElement,
    ObjectFit, ParentElement, Pixels, RenderOnce, SharedString, Styled, StyledImage as _, Window,
    canvas, div, img, point, prelude::FluentBuilder as _, px,
};
use prism_motion::Animated;

use crate::controls::focus_ring;
use crate::motion::MotionRole;
use crate::text::{TextRole, audited_text, weight};
use crate::theme::{ActivePrism, ToHsla};

type OpenHandler = Rc<dyn Fn(Bounds<Pixels>, &mut Window, &mut App)>;

/// An image that covers its box, with an optional legend over its lower
/// edge. Size it like any element.
///
/// ```ignore
/// Picture::new("lofoten", image, "Reine at dusk, Lofoten")
///     .title("Lofoten")
///     .subtitle("Norway")
///     .on_open(|from, window, cx| { /* grow from `from` */ })
/// ```
#[derive(IntoElement)]
pub struct Picture {
    id: ElementId,
    image: ImageSource,
    label: SharedString,
    title: Option<SharedString>,
    subtitle: Option<SharedString>,
    note: Option<SharedString>,
    title_role: TextRole,
    radius: Option<f32>,
    full_bleed: bool,
    legend_opacity: f32,
    on_open: Option<OpenHandler>,
    base: gpui_kit::Div,
}

impl Picture {
    /// `label` is what the picture shows, for people who cannot see it.
    pub fn new(
        id: impl Into<ElementId>,
        image: impl Into<ImageSource>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            image: image.into(),
            label: label.into(),
            title: None,
            subtitle: None,
            note: None,
            title_role: TextRole::Headline,
            radius: None,
            full_bleed: false,
            legend_opacity: 1.0,
            on_open: None,
            base: div(),
        }
    }
    /// A name over the lower edge of the picture.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }
    /// A second line under the title.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }
    /// A sentence under the subtitle, for a picture large enough to carry it.
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }
    /// The type role of the title (default `Headline`).
    pub fn title_role(mut self, role: TextRole) -> Self {
        self.title_role = role;
        self
    }
    /// Corner radius in points. Defaults to the language's card radius.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }
    /// For a picture that runs to the edges of the window, beneath the
    /// chrome: square corners, and a legend that stays in the safe area.
    pub fn full_bleed(mut self) -> Self {
        self.full_bleed = true;
        self
    }
    /// Fades the legend, for a picture that is appearing (0 to 1).
    pub fn legend_opacity(mut self, opacity: f32) -> Self {
        self.legend_opacity = opacity.clamp(0.0, 1.0);
        self
    }
    /// Makes the picture a button. The handler receives the bounds the
    /// picture has in the window, for a view that grows out of it
    /// ([`Expand`]).
    pub fn on_open(mut self, f: impl Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static) -> Self {
        self.on_open = Some(Rc::new(f));
        self
    }
}

impl Styled for Picture {
    fn style(&mut self) -> &mut gpui_kit::StyleRefinement {
        self.base.style()
    }
}

impl RenderOnce for Picture {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let prism = cx.prism();
        let c = *prism.colors();
        let space = prism.tokens().spacing;
        let radius = self.radius.unwrap_or(if self.full_bleed {
            0.0
        } else {
            prism.tokens().geometry.card_radius
        });
        let area = if self.full_bleed {
            crate::shell::safe_area()
        } else {
            Default::default()
        };
        let title_style = self.title_role.style(cx);
        let detail_style = if title_style.size > TextRole::Title2.style(cx).size {
            TextRole::Title3.style(cx)
        } else {
            TextRole::Subheadline.style(cx)
        };
        let inset = if self.full_bleed { space.xl } else { space.md };
        let line = |text: SharedString, style: prism_tokens::TextStyle, alpha: f32| {
            audited_text(
                div()
                    .text_size(px(style.size))
                    .line_height(px(style.line_height))
                    .font_weight(weight(style.weight))
                    .text_color(c.on_media.with_alpha(alpha).hsla())
                    .truncate(),
                text,
            )
        };
        let legend = self.title.map(|title| {
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .flex()
                .flex_col()
                .gap(px(space.xxs))
                .pt(px(space.xxl + title_style.line_height))
                .pl(px(inset + area.left))
                .pr(px(inset + area.right))
                .pb(px(inset + area.bottom))
                .rounded_b(px(radius))
                .opacity(self.legend_opacity)
                .bg(gpui_kit::linear_gradient(
                    180.0,
                    gpui_kit::linear_color_stop(c.media_scrim.with_alpha(0.0).hsla(), 0.0),
                    gpui_kit::linear_color_stop(c.media_scrim.hsla(), 1.0),
                ))
                .child(line(title, title_style, 1.0))
                .when_some(self.subtitle, |d, subtitle| {
                    d.child(line(subtitle, detail_style, 0.86))
                })
                .when_some(self.note, |d, note| {
                    d.child(div().pt(px(space.xs)).child(line(
                        note,
                        TextRole::Body.style(cx),
                        0.86,
                    )))
                })
        });
        let picture = img(self.image)
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .object_fit(ObjectFit::Cover)
            .rounded(px(radius));
        let mut base = self.base;
        let Some(on_open) = self.on_open else {
            return base
                .relative()
                .overflow_hidden()
                .rounded(px(radius))
                .child(picture)
                .children(legend)
                .into_any_element();
        };
        // The bounds are known once the picture is laid out; the click that
        // opens it comes later.
        let bounds = Rc::new(Cell::new(Bounds::default()));
        let seen = bounds.clone();
        let mut button = base::Button::new(self.id);
        // The size and position the caller gave the picture.
        *button.style() = base.style().clone();
        let button = button
            .accessibility_label(self.label)
            .cursor_pointer()
            .on_click(move |_, window, cx| on_open(bounds.get(), window, cx));
        focus_ring(
            button
                .relative()
                .overflow_hidden()
                .rounded(px(radius))
                .child(picture)
                .children(legend)
                .child(
                    canvas(move |bounds, _, _| seen.set(bounds), |_, _, _, _| {})
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full(),
                ),
            cx,
        )
        .into_any_element()
    }
}

/// Where each tile of a mosaic goes: `(column, row, columns, rows)` per
/// tile, in order, and the number of rows used. A tile takes the first free
/// place that fits it, reading left to right and top to bottom, so a small
/// tile fills the gap a large one leaves. A span wider than the mosaic is
/// narrowed to it and keeps its shape.
pub fn mosaic_layout(
    spans: &[(usize, usize)],
    columns: usize,
) -> (Vec<(usize, usize, usize, usize)>, usize) {
    let columns = columns.max(1);
    let mut taken: Vec<Vec<bool>> = vec![];
    let mut placed = Vec::with_capacity(spans.len());
    for &(w, h) in spans {
        let (wide, tall) = (w.max(1), h.max(1));
        let w = wide.min(columns);
        let h = (tall * w).div_ceil(wide);
        let mut row = 0;
        let (column, row) = 'search: loop {
            while taken.len() < row + h {
                taken.push(vec![false; columns]);
            }
            for column in 0..=columns - w {
                if (row..row + h).all(|r| (column..column + w).all(|c| !taken[r][c])) {
                    break 'search (column, row);
                }
            }
            row += 1;
        };
        for line in &mut taken[row..row + h] {
            line[column..column + w].fill(true);
        }
        placed.push((column, row, w, h));
    }
    let rows = placed.iter().map(|p| p.1 + p.3).max().unwrap_or(0);
    (placed, rows)
}

/// Tiles of several sizes on one grid: a few large ones give a collection a
/// protagonist and a rhythm that equal cells ([`Grid`](crate::Grid)) do not.
/// Each tile is sized by the mosaic; give it something that fills its box.
///
/// ```ignore
/// Mosaic::new("places", 220.0)
///     .tile_spanning(2, 2, favorite)
///     .tile(a)
///     .tile(b)
/// ```
#[derive(IntoElement)]
pub struct Mosaic {
    id: ElementId,
    min_column: f32,
    gap: Option<f32>,
    aspect: f32,
    tiles: Vec<(usize, usize, AnyElement)>,
}

impl Mosaic {
    /// Columns are never narrower than `min_column` points while more than
    /// one fits.
    pub fn new(id: impl Into<ElementId>, min_column: f32) -> Self {
        Self {
            id: id.into(),
            min_column: min_column.max(1.0),
            gap: None,
            aspect: 0.75,
            tiles: vec![],
        }
    }
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
        self
    }
    /// Height of a cell relative to its width (default 0.75).
    pub fn aspect(mut self, aspect: f32) -> Self {
        self.aspect = aspect.max(0.1);
        self
    }
    /// A tile of one cell.
    pub fn tile(self, tile: impl IntoElement) -> Self {
        self.tile_spanning(1, 1, tile)
    }
    /// A tile of `columns` by `rows` cells.
    pub fn tile_spanning(mut self, columns: usize, rows: usize, tile: impl IntoElement) -> Self {
        self.tiles.push((columns, rows, tile.into_any_element()));
        self
    }
}

impl RenderOnce for Mosaic {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let gap = self.gap.unwrap_or(cx.prism().tokens().spacing.md);
        // The width is only known after layout: the first frame estimates it
        // from the window and the next one corrects it.
        let width = window.use_keyed_state((self.id, "width"), cx, |window, _| {
            window.viewport_size().width.as_f32() * 0.75
        });
        let available = *width.read(cx);
        let columns = (((available + gap) / (self.min_column + gap)).floor() as usize).max(1);
        let cell = (available - gap * (columns - 1) as f32) / columns as f32;
        let row = cell * self.aspect;
        let spans: Vec<_> = self.tiles.iter().map(|t| (t.0, t.1)).collect();
        let (placed, rows) = mosaic_layout(&spans, columns);
        let height = rows as f32 * row + rows.saturating_sub(1) as f32 * gap;
        div()
            .relative()
            .w_full()
            .h(px(height.max(0.0)))
            .child(
                canvas(
                    move |bounds, window, cx| {
                        let measured = bounds.size.width.as_f32();
                        if (measured - available).abs() > 0.5 {
                            width.update(cx, |w, _| *w = measured);
                            window.refresh();
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .children(self.tiles.into_iter().zip(placed).map(
                |((_, _, tile), (column, at, w, h))| {
                    div()
                        .absolute()
                        .left(px(column as f32 * (cell + gap)))
                        .top(px(at as f32 * (row + gap)))
                        .w(px(w as f32 * cell + (w - 1) as f32 * gap))
                        .h(px(h as f32 * row + (h - 1) as f32 * gap))
                        .flex()
                        .child(tile)
                },
            ))
    }
}

type ExpandContent = Box<dyn FnOnce(f32, &mut Window, &mut App) -> AnyElement>;
type ClosedHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A view that grows out of something the person chose, until it fills its
/// parent, and shrinks back into it. Under Reduce Motion it only fades.
///
/// Put it last in a `relative` parent, which it covers. Render it while the
/// view is open or closing; `on_closed` says when it can go.
///
/// ```ignore
/// Expand::new("detail", from, open, |progress, _, _| detail(progress))
///     .on_closed(|_, cx| { /* forget the selection */ })
/// ```
#[derive(IntoElement)]
pub struct Expand {
    id: ElementId,
    from: Bounds<Pixels>,
    open: bool,
    content: ExpandContent,
    on_closed: Option<ClosedHandler>,
}

impl Expand {
    /// `from` is where the view starts, in window coordinates
    /// ([`Picture::on_open`] gives it). `content` receives the progress, 0
    /// to 1, to fade or round what it draws.
    pub fn new(
        id: impl Into<ElementId>,
        from: Bounds<Pixels>,
        open: bool,
        content: impl FnOnce(f32, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            from,
            open,
            content: Box::new(content),
            on_closed: None,
        }
    }
    /// Runs once the view has shrunk back.
    pub fn on_closed(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_closed = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Expand {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let role = if self.open {
            MotionRole::Expand
        } else {
            MotionRole::Collapse
        };
        let transition = cx.prism().transition(role);
        let target = if self.open { 1.0 } else { 0.0 };
        let state =
            window.use_keyed_state((self.id.clone(), "progress"), cx, |_, _| Animated::new(0.0));
        let now = Instant::now();
        let (progress, settled) = state.update(cx, |a, _| {
            a.animate_to(target, transition, now);
            (a.value(now), a.is_settled(now))
        });
        if !settled {
            window.request_animation_frame();
        } else if !self.open
            && let Some(on_closed) = self.on_closed
        {
            window.defer(cx, move |window, cx| on_closed(window, cx));
        }
        // The parent's bounds are known after layout; until then, the window.
        let parent = window.use_keyed_state((self.id, "parent"), cx, |window, _| Bounds {
            origin: point(px(0.0), px(0.0)),
            size: window.viewport_size(),
        });
        let within = *parent.read(cx);
        let content = (self.content)(progress.clamp(0.0, 1.0), window, cx);
        let frame = if transition.spatial {
            let lerp = |a: Pixels, b: Pixels| a + (b - a) * progress;
            let origin = self.from.origin - within.origin;
            div()
                .absolute()
                .left(lerp(origin.x, px(0.0)))
                .top(lerp(origin.y, px(0.0)))
                .w(lerp(self.from.size.width, within.size.width))
                .h(lerp(self.from.size.height, within.size.height))
        } else {
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .opacity(progress.clamp(0.0, 1.0))
        };
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .when(self.open, |d| d.occlude())
            .child(
                canvas(
                    move |bounds, window, cx| {
                        if bounds != within {
                            parent.update(cx, |p, _| *p = bounds);
                            window.refresh();
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .child(frame.flex().overflow_hidden().child(content))
    }
}

#[cfg(test)]
mod tests {
    use super::mosaic_layout;

    #[test]
    fn small_tiles_fill_the_gap_beside_a_large_one() {
        let (placed, rows) = mosaic_layout(&[(2, 2), (1, 1), (1, 1), (2, 1), (1, 1)], 4);
        assert_eq!(
            placed,
            vec![
                (0, 0, 2, 2),
                (2, 0, 1, 1),
                (3, 0, 1, 1),
                (2, 1, 2, 1),
                (0, 2, 1, 1)
            ]
        );
        assert_eq!(rows, 3);
    }

    #[test]
    fn a_span_wider_than_the_mosaic_is_narrowed() {
        let (placed, rows) = mosaic_layout(&[(2, 2), (1, 1), (2, 1)], 1);
        assert_eq!(placed, vec![(0, 0, 1, 1), (0, 1, 1, 1), (0, 2, 1, 1)]);
        assert_eq!(rows, 3);
        assert_eq!(mosaic_layout(&[], 3), (vec![], 0));
    }

    #[test]
    fn no_two_tiles_share_a_cell() {
        let spans = [
            (2, 2),
            (1, 1),
            (1, 2),
            (3, 1),
            (1, 1),
            (2, 1),
            (1, 1),
            (2, 2),
        ];
        for columns in 1..=6 {
            let (placed, rows) = mosaic_layout(&spans, columns);
            let mut seen = vec![vec![false; columns]; rows];
            for (column, row, w, h) in placed {
                for line in &mut seen[row..row + h] {
                    for cell in &mut line[column..column + w] {
                        assert!(!*cell, "{columns} columns");
                        *cell = true;
                    }
                }
            }
        }
    }
}
