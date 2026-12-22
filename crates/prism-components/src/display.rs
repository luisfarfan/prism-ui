//! Display components: badges, chips, avatars, cards, progress, skeletons,
//! banners, empty states, stats, keyboard hints and separators.

use std::rc::Rc;

use gpui_kit::base;
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement, PathBuilder, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled,
    Window, canvas, div, point, prelude::FluentBuilder as _, px, relative,
};
use prism_materials::{Material, SurfaceRole};
use prism_tokens::{Rgba, StatusColors, VisualLanguage};

use crate::controls::focus_ring;
use crate::icon::{Icon, IconName};
use crate::motion::{MotionRole, animated_value};
use crate::surface::Surface;
use crate::text::{Text, TextRole, Tone, label};
use crate::theme::{ActivePrism, ToHsla};

/// Semantic status used by badges, banners, toasts and logs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Status {
    #[default]
    Neutral,
    Accent,
    Info,
    Success,
    Warning,
    Danger,
}

impl Status {
    pub const ALL: [Status; 6] = [
        Status::Neutral,
        Status::Accent,
        Status::Info,
        Status::Success,
        Status::Warning,
        Status::Danger,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Status::Neutral => "Neutral",
            Status::Accent => "Accent",
            Status::Info => "Info",
            Status::Success => "Success",
            Status::Warning => "Warning",
            Status::Danger => "Danger",
        }
    }

    /// Colors of the status in the active theme.
    pub fn colors(self, cx: &App) -> StatusColors {
        let c = cx.prism().colors();
        match self {
            Status::Neutral => StatusColors {
                base: c.text_secondary,
                subtle: c.control,
                text: c.text,
                on_base: c.background,
            },
            Status::Accent => StatusColors {
                base: c.accent,
                subtle: c.accent_subtle,
                text: c.accent_text,
                on_base: c.on_accent,
            },
            Status::Info => c.info,
            Status::Success => c.success,
            Status::Warning => c.warning,
            Status::Danger => c.danger,
        }
    }

    pub fn icon(self) -> IconName {
        match self {
            Status::Neutral | Status::Accent | Status::Info => IconName::Info,
            Status::Success => IconName::CircleCheck,
            Status::Warning => IconName::TriangleAlert,
            Status::Danger => IconName::CircleX,
        }
    }
}

/// A small status label.
pub struct Badge {
    label: SharedString,
    status: Status,
    solid: bool,
    dot: bool,
    plain: bool,
}

impl Badge {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            status: Status::Neutral,
            solid: false,
            dot: false,
            plain: false,
        }
    }
    pub fn status(mut self, status: Status) -> Self {
        self.status = status;
        self
    }
    /// Filled with the status color instead of tinted.
    pub fn solid(mut self) -> Self {
        self.solid = true;
        self
    }
    /// Leading status dot.
    pub fn dot(mut self) -> Self {
        self.dot = true;
        self
    }
    /// No fill: the dot and the word alone, in secondary ink. For states
    /// repeated down a list or kept in a status bar, where a column of tinted
    /// capsules would shout; the dot still says which is which.
    pub fn plain(mut self) -> Self {
        self.plain = true;
        self.dot = true;
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let s = self.status.colors(cx);
        let ty = cx.prism().tokens().typography.caption;
        let pill = cx.prism().language() != VisualLanguage::Professional;
        let (bg, fg) = if self.solid {
            (s.base, s.on_base)
        } else {
            (s.subtle, s.text)
        };
        let badge = div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(5.0))
            .h(px(ty.line_height + 5.0))
            .rounded(px(if pill { 999.0 } else { 4.0 }))
            .map(|d| {
                if self.plain {
                    d.text_color(cx.prism().colors().text_secondary.hsla())
                } else {
                    d.px(px(if pill { 8.0 } else { 6.0 }))
                        .bg(bg.hsla())
                        .text_color(fg.hsla())
                }
            })
            .text_size(px(ty.size))
            .font_weight(FontWeight::MEDIUM)
            .when(self.dot, |d| {
                d.child(
                    div()
                        .size(px(6.0))
                        .rounded_full()
                        .bg(if self.solid { fg } else { s.base }.hsla()),
                )
            })
            .child(label(self.label, ty.size));
        // A badge hugs its text. The wrapper takes the stretch a column or a
        // grid cell applies to its children.
        div().flex().flex_shrink_0().child(badge)
    }
}

/// A compact, optionally selectable or removable token (filters, tags).
pub struct Chip {
    id: ElementId,
    label: SharedString,
    icon: Option<IconName>,
    selected: bool,
    on_click: Option<crate::controls::ClickHandler>,
    on_remove: Option<crate::controls::ClickHandler>,
}

impl Chip {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            selected: false,
            on_click: None,
            on_remove: None,
        }
    }
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
    pub fn on_remove(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_remove = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Chip {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = *cx.prism().colors();
        let g = cx.prism().tokens().geometry;
        let ty = cx.prism().tokens().typography.callout;
        let h = (g.control_sm).max(24.0);
        let radius = g.chip_radius.min(h / 2.0);
        let (bg, fg, border) = if self.selected {
            (c.selected, c.text, c.border_strong)
        } else {
            (Rgba::TRANSPARENT, c.text_secondary, c.border)
        };
        let on_click = self.on_click.clone();
        let on_remove = self.on_remove.clone();
        let remove_label = SharedString::from(format!("Remove {}", self.label));
        let remove_id: ElementId = (self.id.clone(), "remove").into();
        let chip = base::Button::new(self.id.clone())
            .selected(self.selected)
            .aria_toggled(if self.selected {
                gpui_kit::Toggled::True
            } else {
                gpui_kit::Toggled::False
            })
            .accessibility_label(self.label.clone())
            .h(px(h))
            .px(px(10.0))
            .gap(px(6.0))
            .rounded(px(radius))
            .bg(bg.hsla())
            .border_1()
            .border_color(border.hsla())
            .text_color(fg.hsla())
            .text_size(px(ty.size))
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .when(!self.selected, |b| {
                b.hover(|s| s.bg(c.hover_layer.hsla()).text_color(c.text.hsla()))
            })
            .when_some(on_click, |b, f| b.on_click(move |e, w, cx| f(e, w, cx)))
            .when_some(self.icon, |b, i| {
                b.child(Icon::new(i).size(ty.size + 1.0).color(fg))
            })
            .child(label(self.label, ty.size))
            .when_some(on_remove, |b, f| {
                // A real, focusable, labelled button so keyboard and
                // VoiceOver users can remove the chip too.
                let remove = base::Button::new(remove_id)
                    .accessibility_label(remove_label)
                    .rounded_full()
                    .cursor_pointer()
                    .hover(|s| s.bg(c.pressed_layer.hsla()))
                    .on_click(move |e, w, cx| {
                        cx.stop_propagation();
                        f(e, w, cx)
                    })
                    .child(Icon::new(IconName::X).size(ty.size).color(fg));
                b.child(focus_ring(remove, cx))
            });
        focus_ring(chip, cx)
    }
}

/// A circular avatar with initials fallback and presence dot.
pub struct Avatar {
    name: SharedString,
    size: f32,
    presence: Option<Status>,
}

impl Avatar {
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            size: 32.0,
            presence: None,
        }
    }
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
    pub fn presence(mut self, status: Status) -> Self {
        self.presence = Some(status);
        self
    }
}

/// An icon on a colored tile: the mark of an application, a command or a file
/// type, so rows are told apart before they are read. For objects, not for
/// navigation or status.
#[derive(IntoElement)]
pub struct IconTile {
    icon: IconName,
    hue: f32,
    size: f32,
}

impl IconTile {
    /// `hue` in degrees (OKLCH). Give each kind of object its own and keep it.
    pub fn new(icon: IconName, hue: f32) -> Self {
        Self {
            icon,
            hue,
            size: 20.0,
        }
    }
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for IconTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        // The same in both modes, like an application's icon.
        let p = prism_tokens::TonalPalette::new(self.hue, 0.15);
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .size(px(self.size))
            .rounded(px((self.size * 0.26).round()))
            .bg(gpui_kit::linear_gradient(
                180.0,
                gpui_kit::linear_color_stop(p.tone(62.0).hsla(), 0.0),
                gpui_kit::linear_color_stop(p.tone(48.0).hsla(), 1.0),
            ))
            .child(
                Icon::new(self.icon)
                    .size((self.size * 0.62).round())
                    .color(prism_tokens::Rgba::WHITE),
            )
    }
}

fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect()
}

impl RenderOnce for Avatar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = *cx.prism().colors();
        // Deterministic hue per name so avatars are stable across runs.
        let hue = self
            .name
            .bytes()
            .fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32))
            % 360;
        let p = prism_tokens::TonalPalette::new(hue as f32, 0.11);
        let (bg, fg) = if cx.prism().is_dark() {
            (p.tone(40.0), p.tone(92.0))
        } else {
            (p.tone(88.0), p.tone(30.0))
        };
        let square = cx.prism().language() == VisualLanguage::Professional;
        div()
            .relative()
            .flex_shrink_0()
            .size(px(self.size))
            .child(
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(if square {
                        self.size * 0.25
                    } else {
                        self.size / 2.0
                    }))
                    .bg(bg.hsla())
                    .text_color(fg.hsla())
                    .text_size(px(self.size * 0.4))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(initials(&self.name)),
            )
            .when_some(self.presence, |d, s| {
                let dot = (self.size * 0.3).max(8.0);
                d.child(
                    div()
                        .absolute()
                        .right(px(-1.0))
                        .bottom(px(-1.0))
                        .size(px(dot))
                        .rounded_full()
                        .bg(s.colors(cx).base.hsla())
                        .border_2()
                        .border_color(c.background.hsla()),
                )
            })
    }
}

/// A content card. In Liquid Glass it is a raised rounded surface; in
/// Professional and Minimal an outlined panel; in Material a tonal container.
pub struct Card {
    surface: Surface,
    title: Option<SharedString>,
    subtitle: Option<SharedString>,
    actions: Vec<AnyElement>,
    padding: Option<f32>,
    children: Vec<AnyElement>,
}

impl Card {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            surface: Surface::new(id, SurfaceRole::Card),
            title: None,
            subtitle: None,
            actions: vec![],
            padding: None,
            children: vec![],
        }
    }
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }
    /// Trailing header element (button, menu).
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }
    /// See [`Surface::scroll_passthrough`].
    pub fn scroll_passthrough(mut self, handle: &gpui_kit::ScrollHandle) -> Self {
        self.surface = self.surface.scroll_passthrough(handle);
        self
    }
    pub fn material(mut self, material: Material) -> Self {
        self.surface = self.surface.material(material);
        self
    }
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = Some(padding);
        self
    }
}

impl ParentElement for Card {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Card {
    fn style(&mut self) -> &mut gpui_kit::StyleRefinement {
        self.surface.style()
    }
}

impl RenderOnce for Card {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let prism = cx.prism();
        let pad = self.padding.unwrap_or(prism.tokens().spacing.lg);
        let has_header = self.title.is_some() || !self.actions.is_empty();
        self.surface
            .flex()
            .flex_col()
            .gap(px(prism.tokens().spacing.md))
            .p(px(pad))
            .when(has_header, |s| {
                s.child(
                    div()
                        .flex()
                        .items_start()
                        .justify_between()
                        .gap(px(12.0))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .when_some(self.title, |d, t| {
                                    d.child(Text::new(t).role(TextRole::Headline))
                                })
                                .when_some(self.subtitle, |d, t| {
                                    d.child(
                                        Text::new(t).role(TextRole::Callout).tone(Tone::Secondary),
                                    )
                                }),
                        )
                        .child(div().flex().gap(px(6.0)).children(self.actions)),
                )
            })
            .children(self.children)
    }
}

/// A thin divider.
pub struct Separator {
    vertical: bool,
    inset: f32,
}

impl Separator {
    pub fn horizontal() -> Self {
        Self {
            vertical: false,
            inset: 0.0,
        }
    }
    pub fn vertical() -> Self {
        Self {
            vertical: true,
            inset: 0.0,
        }
    }
    pub fn inset(mut self, inset: f32) -> Self {
        self.inset = inset;
        self
    }
}

impl RenderOnce for Separator {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = cx.prism().colors().separator.hsla();
        div()
            .flex_shrink_0()
            .bg(color)
            .when(self.vertical, |d| d.w(px(1.0)).h_full().my(px(self.inset)))
            .when(!self.vertical, |d| d.h(px(1.0)).w_full().mx(px(self.inset)))
    }
}

/// A keyboard shortcut hint, one cap per key: `Kbd::new("⇧⌘K")`.
pub struct Kbd {
    keys: SharedString,
    on_fill: Option<Rgba>,
}

impl Kbd {
    pub fn new(keys: impl Into<SharedString>) -> Self {
        Self {
            keys: keys.into(),
            on_fill: None,
        }
    }

    /// For a hint inside a solid control whose text color is `fg`.
    pub(crate) fn on_fill(mut self, fg: Rgba) -> Self {
        self.on_fill = Some(fg);
        self
    }
}

/// Splits `⇧⌘K` into `⇧`, `⌘`, `K`, and `Ctrl+Shift+F5` into its names.
fn key_caps(keys: &str) -> Vec<SharedString> {
    let mut caps = Vec::new();
    let mut word = String::new();
    for ch in keys.chars() {
        let symbol = matches!(
            ch,
            '⌘' | '⌥' | '⇧' | '⌃' | '⏎' | '↩' | '⎋' | '⌫' | '⇥' | '␣'
        ) || ('←'..='↓').contains(&ch);
        let separator = ch == '+' || ch.is_whitespace();
        if symbol || separator {
            if !word.is_empty() {
                caps.push(std::mem::take(&mut word).into());
            }
            if symbol {
                caps.push(ch.to_string().into());
            }
        } else {
            word.push(ch);
        }
    }
    if !word.is_empty() {
        caps.push(word.into());
    }
    caps
}

impl RenderOnce for Kbd {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = *cx.prism().colors();
        let ty = cx.prism().tokens().typography.caption;
        let radius = cx.prism().tokens().geometry.radius_xs.max(4.0);
        let height = ty.line_height + 3.0;
        let (bg, fg) = match self.on_fill {
            Some(fg) => (fg.with_alpha(0.16), fg),
            None => (c.control, c.text_secondary),
        };
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(2.0))
            // The interface font has every modifier symbol; monospaced fonts
            // usually lack them.
            .font_family(cx.prism().ui_font())
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(ty.size))
            .text_color(fg.hsla())
            .children(key_caps(&self.keys).into_iter().map(|key| {
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(px(height))
                    .min_w(px(height))
                    .px(px(4.0))
                    .rounded(px(radius))
                    .bg(bg.hsla())
                    .child(label(key, ty.size))
            }))
    }
}

/// Determinate or indeterminate linear progress.
pub struct ProgressBar {
    id: ElementId,
    value: Option<f32>,
    status: Status,
    label: Option<SharedString>,
    animate: bool,
}

impl ProgressBar {
    /// `value` in `0.0..=1.0`.
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
        Self {
            id: id.into(),
            value: Some(value.clamp(0.0, 1.0)),
            status: Status::Accent,
            label: None,
            animate: true,
        }
    }
    pub fn indeterminate(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            status: Status::Accent,
            label: None,
            animate: true,
        }
    }
    pub fn status(mut self, status: Status) -> Self {
        self.status = status;
        self
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    /// Whether a new value glides into place (default). Turn it off for
    /// gauges that change on every refresh, such as memory or load: each
    /// glide redraws the window, which an otherwise idle dashboard pays for.
    pub fn animate(mut self, animate: bool) -> Self {
        self.animate = animate;
        self
    }
}

impl RenderOnce for ProgressBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        use gpui_kit::{Animation, AnimationExt as _};
        let c = *cx.prism().colors();
        let language = cx.prism().language();
        let h = match language {
            VisualLanguage::MaterialExpressive => 6.0,
            VisualLanguage::Professional => 3.0,
            _ => 5.0,
        };
        let color = self.status.colors(cx).base;
        let reduce = cx.prism().motion().reduce_motion;
        let shown = self.value.map(|v| {
            if !self.animate {
                return v;
            }
            animated_value(
                window,
                cx,
                (self.id.clone(), "value"),
                v,
                MotionRole::StateChange,
            )
        });
        let track = div()
            .relative()
            .w_full()
            .h(px(h))
            .rounded(px(h / 2.0))
            .bg(c.control_pressed.hsla())
            .overflow_hidden();
        let bar = match shown {
            Some(v) => track
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .top_0()
                        .bottom_0()
                        .w(relative(v.clamp(0.0, 1.0)))
                        .rounded(px(h / 2.0))
                        .bg(color.hsla()),
                )
                .into_any_element(),
            None if reduce => track
                .child(div().size_full().bg(color.with_alpha(0.5).hsla()))
                .into_any_element(),
            None => track
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .w(relative(0.35))
                        .rounded(px(h / 2.0))
                        .bg(color.hsla())
                        .with_animation(
                            (self.id.clone(), "indeterminate"),
                            Animation::new(
                                cx.prism()
                                    .motion()
                                    .loop_period(prism_motion::Loop::IndeterminateProgress),
                            )
                            .repeat(),
                            |d, t| d.left(relative(-0.35 + 1.35 * t)),
                        ),
                )
                .into_any_element(),
        };
        let progress = base::Progress::new(self.id.clone())
            .value(self.value.unwrap_or(0.0) * 100.0)
            .indeterminate(self.value.is_none())
            .when_some(self.label.clone(), |p, l| p.accessibility_label(l))
            .w_full()
            .flex()
            .flex_col()
            .gap(px(6.0));
        progress
            .when_some(self.label, |p, l| {
                p.child(
                    div()
                        .flex()
                        .justify_between()
                        .child(Text::new(l).role(TextRole::Callout).tone(Tone::Secondary))
                        .when_some(self.value, |d, v| {
                            d.child(
                                Text::new(format!("{:.0}%", v * 100.0))
                                    .role(TextRole::Callout)
                                    .tone(Tone::Secondary),
                            )
                        }),
                )
            })
            .child(bar)
    }
}

/// A small level gauge for a table cell or a list row, beside its number.
/// Neutral unless given a status, so a column of them shows only the
/// exceptions in color.
///
/// ```ignore
/// Meter::new(0.87).status(Status::Danger)
/// ```
pub struct Meter {
    value: f32,
    width: f32,
    status: Option<Status>,
}

impl Meter {
    /// `value` in `0.0..=1.0`.
    pub fn new(value: f32) -> Self {
        Self {
            value: value.clamp(0.0, 1.0),
            width: 48.0,
            status: None,
        }
    }
    /// Width in points (default 48).
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
    /// Colors the level: keep it for the values that need attention.
    pub fn status(mut self, status: Status) -> Self {
        self.status = Some(status);
        self
    }
}

impl RenderOnce for Meter {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = *cx.prism().colors();
        let fill = match self.status {
            Some(status) => status.colors(cx).base,
            None => c.text_tertiary,
        };
        let height = 4.0;
        div()
            .flex_shrink_0()
            .w(px(self.width))
            .h(px(height))
            .rounded(px(height / 2.0))
            .bg(c.control_pressed.hsla())
            .child(
                div()
                    .h_full()
                    // A level of zero still shows where the gauge starts.
                    .w(px((self.width * self.value).max(height)))
                    .rounded(px(height / 2.0))
                    .bg(fill.hsla()),
            )
    }
}

/// A shimmering placeholder for loading content.
pub struct Skeleton {
    width: Option<f32>,
    height: f32,
    circle: bool,
}

impl Skeleton {
    pub fn line(width: f32) -> Self {
        Self {
            width: Some(width),
            height: 12.0,
            circle: false,
        }
    }
    pub fn block(height: f32) -> Self {
        Self {
            width: None,
            height,
            circle: false,
        }
    }
    pub fn circle(size: f32) -> Self {
        Self {
            width: Some(size),
            height: size,
            circle: true,
        }
    }
}

impl RenderOnce for Skeleton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        use gpui_kit::{Animation, AnimationExt as _};
        let c = *cx.prism().colors();
        let reduce = cx.prism().motion().reduce_motion;
        let r = if self.circle {
            self.height / 2.0
        } else {
            cx.prism().tokens().geometry.radius_xs.max(4.0)
        };
        let el = div()
            .h(px(self.height))
            .map(|d| match self.width {
                Some(w) => d.w(px(w)),
                None => d.w_full(),
            })
            .rounded(px(r))
            .bg(c.control.hsla());
        if reduce {
            return el.into_any_element();
        }
        let (a, b) = (c.control, c.control_pressed);
        el.with_animation(
            "prism-skeleton",
            Animation::new(cx.prism().motion().loop_period(prism_motion::Loop::Shimmer)).repeat(),
            move |d, t| {
                let k = 1.0 - (t * std::f32::consts::TAU).cos();
                d.bg(a.mix(b, k * 0.5).hsla())
            },
        )
        .into_any_element()
    }
}

/// An inline message banner.
#[derive(IntoElement)]
pub struct Banner {
    status: Status,
    title: SharedString,
    message: Option<SharedString>,
    action: Option<AnyElement>,
    on_click: Option<(ElementId, crate::controls::ClickHandler)>,
}

impl Banner {
    pub fn new(status: Status, title: impl Into<SharedString>) -> Self {
        Self {
            status,
            title: title.into(),
            message: None,
            action: None,
            on_click: None,
        }
    }
    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = Some(message.into());
        self
    }
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
    /// Makes the whole banner open what it is about, with a trailing chevron.
    pub fn on_click(
        mut self,
        id: impl Into<ElementId>,
        f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some((id.into(), Rc::new(f)));
        self
    }
}

impl RenderOnce for Banner {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let s = self.status.colors(cx);
        let g = cx.prism().tokens().geometry;
        let ty = cx.prism().tokens().typography.clone();
        let c = *cx.prism().colors();
        let name = self.title.clone();
        let content = [
            div()
                .pt(px(1.0))
                .child(
                    Icon::new(self.status.icon())
                        .size(ty.body.size + 3.0)
                        .color(s.text),
                )
                .into_any_element(),
            div()
                .flex()
                .flex_col()
                .flex_1()
                // Let long titles wrap instead of widening the banner.
                .min_w_0()
                .gap(px(2.0))
                .child(Text::new(self.title).weight(prism_tokens::Weight::SEMIBOLD))
                .when_some(self.message, |d, m| {
                    d.child(
                        Text::new(m)
                            .role(TextRole::Callout)
                            .tone(Tone::Secondary)
                            .code_spans(),
                    )
                })
                .into_any_element(),
        ];
        let frame = |gap: f32| {
            div()
                .flex()
                .items_start()
                .w_full()
                .gap(px(gap))
                .p(px(12.0))
                .rounded(px(g.radius_md))
        };
        // A quiet wash: the icon and the title carry the status.
        let fill = s.base.with_alpha(0.08);
        let border = s.base.with_alpha(0.24);
        match self.on_click {
            None => frame(10.0)
                .id("prism-banner")
                .role(gpui_kit::Role::Alert)
                .bg(fill.hsla())
                .border_1()
                .border_color(border.hsla())
                .children(content)
                .children(self.action)
                .into_any_element(),
            Some((id, f)) => {
                let button = base::Button::new(id)
                    .w_full()
                    .items_start()
                    .justify_start()
                    .text_left()
                    .gap(px(10.0))
                    .p(px(12.0))
                    .rounded(px(g.radius_md))
                    .bg(fill.hsla())
                    .border_1()
                    .border_color(border.hsla())
                    .cursor_pointer()
                    .hover(|st| st.border_color(s.base.with_alpha(0.6).hsla()))
                    .on_click(move |e, w, cx| f(e, w, cx))
                    .accessibility_label(name)
                    .children(content)
                    .children(self.action)
                    .child(
                        div().pt(px(1.0)).child(
                            Icon::new(IconName::ChevronRight)
                                .size(ty.body.size + 2.0)
                                .color(c.text_tertiary),
                        ),
                    );
                focus_ring(button, cx).into_any_element()
            }
        }
    }
}

/// A centered placeholder for empty or error states.
pub struct EmptyState {
    icon: IconName,
    title: SharedString,
    message: Option<SharedString>,
    actions: Vec<AnyElement>,
}

impl EmptyState {
    pub fn new(icon: IconName, title: impl Into<SharedString>) -> Self {
        Self {
            icon,
            title: title.into(),
            message: None,
            actions: vec![],
        }
    }
    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = Some(message.into());
        self
    }
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }
}

impl RenderOnce for EmptyState {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = *cx.prism().colors();
        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(10.0))
            .p(px(32.0))
            .child(
                div()
                    .size(px(52.0))
                    .rounded_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(c.control.hsla())
                    .child(Icon::new(self.icon).size(24.0).color(c.text_secondary)),
            )
            .child(Text::new(self.title).role(TextRole::Title3))
            .when_some(self.message, |d, m| {
                d.child(
                    div()
                        .max_w(px(360.0))
                        .text_center()
                        .child(Text::new(m).tone(Tone::Secondary).code_spans()),
                )
            })
            .when(!self.actions.is_empty(), |d| {
                d.child(div().flex().gap(px(8.0)).pt(px(6.0)).children(self.actions))
            })
    }
}

/// How a [`Stat`] draws its series.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StatChart {
    /// A few bars beside the value: discrete periods (days, releases).
    #[default]
    Bars,
    /// A filled curve across the tile: a level over time (load, memory).
    Area,
    /// A curve across the tile: a rate over time (traffic, latency).
    Line,
}

/// A metric tile for dashboards.
pub struct Stat {
    card: Card,
    label: SharedString,
    value: SharedString,
    unit: Option<SharedString>,
    delta: Option<(SharedString, bool)>,
    icon: Option<IconName>,
    spark: Vec<f32>,
    chart: StatChart,
    chart_status: Option<Status>,
    caption: Option<SharedString>,
    tone: Tone,
}

impl Stat {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        Self {
            card: Card::new(id),
            label: label.into(),
            value: value.into(),
            unit: None,
            delta: None,
            icon: None,
            spark: vec![],
            chart: StatChart::default(),
            chart_status: None,
            caption: None,
            tone: Tone::Primary,
        }
    }
    /// The unit of the value ("ms", "%", "GB"), set smaller and quieter
    /// beside it so the number is what the eye lands on.
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = Some(unit.into());
        self
    }
    /// What the number covers ("89% of finished runs").
    pub fn caption(mut self, caption: impl Into<SharedString>) -> Self {
        self.caption = Some(caption.into());
        self
    }
    /// Colors the value. Keep it for values that need attention: if every
    /// tile is colored, none is.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// Change indicator; `positive` colors it success or danger.
    pub fn delta(mut self, delta: impl Into<SharedString>, positive: bool) -> Self {
        self.delta = Some((delta.into(), positive));
        self
    }
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
    /// The series behind the value, oldest first. Drawn as [`StatChart::Bars`]
    /// unless [`chart`](Self::chart) says otherwise.
    pub fn spark(mut self, values: impl IntoIterator<Item = f32>) -> Self {
        self.spark = values.into_iter().collect();
        self
    }
    /// How the series is drawn.
    pub fn chart(mut self, chart: StatChart) -> Self {
        self.chart = chart;
        self
    }
    /// Colors the series by what it says (a healthy level, a rising error
    /// rate). Without it the series is neutral, so color stays a signal.
    pub fn chart_status(mut self, status: Status) -> Self {
        self.chart_status = Some(status);
        self
    }
}

impl Styled for Stat {
    fn style(&mut self) -> &mut gpui_kit::StyleRefinement {
        self.card.style()
    }
}

/// Height of a curve drawn across a tile.
const STAT_CURVE_HEIGHT: f32 = 40.0;

/// A smooth curve through `values`, filled down to the baseline when `fill`.
fn stat_curve(values: Vec<f32>, color: Rgba, fill: bool) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            if values.len() < 2 {
                return;
            }
            let (min, max) = values
                .iter()
                .fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
            let span = (max - min).max(1e-6);
            let stroke = px(1.5);
            let (left, top) = (bounds.origin.x, bounds.origin.y + stroke);
            let (width, height) = (bounds.size.width, bounds.size.height - stroke * 2.);
            let bottom = bounds.origin.y + bounds.size.height;
            let last = (values.len() - 1) as f32;
            // The lowest value keeps a fifth of the height, so a flat series
            // still reads as a level and not as an empty tile.
            let points: Vec<_> = values
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    let level = 0.2 + 0.8 * (v - min) / span;
                    point(
                        left + width * (i as f32 / last),
                        top + height * (1.0 - level),
                    )
                })
                .collect();
            let trace = |path: &mut PathBuilder| {
                for pair in points.windows(2) {
                    let mid = (pair[0].x + pair[1].x) / 2.;
                    path.cubic_bezier_to(pair[1], point(mid, pair[0].y), point(mid, pair[1].y));
                }
            };
            if fill {
                let mut area = PathBuilder::fill();
                area.move_to(point(left, bottom));
                area.line_to(points[0]);
                trace(&mut area);
                area.line_to(point(left + width, bottom));
                area.close();
                if let Ok(area) = area.build() {
                    // One even wash: a gradient on a path is laid out by
                    // each backend in its own way, and the curve above
                    // already says where the level is.
                    window.paint_path(area, color.with_alpha(0.16).hsla());
                }
            }
            let mut line = PathBuilder::stroke(stroke);
            line.move_to(points[0]);
            trace(&mut line);
            if let Ok(line) = line.build() {
                window.paint_path(line, color.hsla());
            }
        },
    )
    .w_full()
    .h(px(STAT_CURVE_HEIGHT))
}

impl RenderOnce for Stat {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = *cx.prism().colors();
        let radius_xs = cx.prism().tokens().geometry.radius_xs;
        let max = self
            .spark
            .iter()
            .cloned()
            .fold(f32::MIN, f32::max)
            .max(1e-6);
        // Neutral unless the series says something: color is the signal.
        let series = match self.chart_status {
            Some(status) => status.colors(cx).base,
            None if self.chart == StatChart::Bars => c.accent.with_alpha(0.75),
            None => c.text_secondary,
        };
        let bars = self.chart == StatChart::Bars && !self.spark.is_empty();
        let curve = self.chart != StatChart::Bars && self.spark.len() > 1;
        let fill = self.chart == StatChart::Area;
        let spark = self.spark;
        // The unit sits on the number's baseline: lift it by the difference
        // between where each line box puts its baseline.
        let baseline = |role: TextRole| {
            let style = role.style(cx);
            (style.line_height - style.size) / 2.0 + style.size * 0.21
        };
        let unit_lift = (baseline(TextRole::Title1) - baseline(TextRole::Callout)).max(0.0);
        self.card
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        Text::new(self.label)
                            .role(TextRole::Callout)
                            .tone(Tone::Secondary),
                    )
                    .when_some(self.icon, |d, i| {
                        d.child(Icon::new(i).size(16.0).color(c.text_tertiary))
                    }),
            )
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .gap(px(12.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .flex()
                                    .items_end()
                                    .gap(px(3.0))
                                    .child(
                                        Text::new(self.value)
                                            .role(TextRole::Title1)
                                            .tone(self.tone),
                                    )
                                    .when_some(self.unit, |d, unit| {
                                        d.child(
                                            div().pb(px(unit_lift)).child(
                                                Text::new(unit)
                                                    .role(TextRole::Callout)
                                                    .tone(Tone::Secondary),
                                            ),
                                        )
                                    }),
                            )
                            .when_some(self.delta, |d, (delta, pos)| {
                                d.child(Text::new(delta).role(TextRole::Callout).tone(if pos {
                                    Tone::Success
                                } else {
                                    Tone::Danger
                                }))
                            })
                            .when_some(self.caption, |d, caption| {
                                d.child(
                                    Text::new(caption)
                                        .role(TextRole::Footnote)
                                        .tone(Tone::Secondary),
                                )
                            }),
                    )
                    .when(bars, |d| {
                        d.child(div().flex().items_end().gap(px(2.0)).h(px(36.0)).children(
                            spark.iter().map(|v| {
                                div()
                                    .w(px(5.0))
                                    .h(px((v / max * 36.0).max(2.0)))
                                    .rounded(px(radius_xs / 2.0))
                                    .bg(series.hsla())
                            }),
                        ))
                    }),
            )
            .when(curve, |card| card.child(stat_curve(spark, series, fill)))
    }
}

crate::lite::lite_element!(
    Badge,
    Chip,
    Avatar,
    Card,
    Separator,
    Kbd,
    ProgressBar,
    Meter,
    Skeleton,
    EmptyState,
    Stat,
);

#[cfg(test)]
mod tests {
    use super::key_caps;

    #[test]
    fn shortcuts_split_into_caps() {
        assert_eq!(key_caps("⇧⌘K"), ["⇧", "⌘", "K"]);
        assert_eq!(key_caps("⌘↑"), ["⌘", "↑"]);
        assert_eq!(key_caps("Ctrl+Shift+F5"), ["Ctrl", "Shift", "F5"]);
        assert_eq!(key_caps("esc"), ["esc"]);
    }
}
