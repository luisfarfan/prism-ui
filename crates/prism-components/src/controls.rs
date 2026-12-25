//! Interactive controls: buttons, toggles and selection controls.
//!
//! Behavior (activation by pointer/Enter/Space, focus, accessibility role and
//! disabled semantics) comes from `gpui-base`; PRISM supplies geometry,
//! color, state layers and motion per visual language.

use std::rc::Rc;

use gpui_kit::base::{self, CheckboxState};
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled, Window, div,
    prelude::FluentBuilder as _, px, relative,
};
use prism_tokens::{Rgba, VisualLanguage};

use crate::icon::{Icon, IconName};
use crate::motion::MotionRole;
use crate::text::{label, weight};
use crate::theme::{ActivePrism, ToHsla};

pub(crate) type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A callback receiving a value (toggle state, selected index...).
pub(crate) type OnValue<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;
/// A callback with no payload.
pub(crate) type OnEvent = Rc<dyn Fn(&mut Window, &mut App)>;

/// Control sizes. Heights come from the language geometry and density.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ControlSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl ControlSize {
    pub const ALL: [ControlSize; 3] = [ControlSize::Small, ControlSize::Medium, ControlSize::Large];

    pub fn height(self, cx: &App) -> f32 {
        let g = &cx.prism().tokens().geometry;
        match self {
            ControlSize::Small => g.control_sm,
            ControlSize::Medium => g.control_md,
            ControlSize::Large => g.control_lg,
        }
    }

    pub fn text_size(self, cx: &App) -> f32 {
        let t = &cx.prism().tokens().typography;
        match self {
            ControlSize::Small => t.callout.size,
            ControlSize::Medium => t.body.size,
            ControlSize::Large => t.title3.size,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            ControlSize::Small => "Small",
            ControlSize::Medium => "Medium",
            ControlSize::Large => "Large",
        }
    }
}

/// Button emphasis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonVariant {
    /// The one main action of a view.
    Primary,
    /// Neutral filled action.
    #[default]
    Secondary,
    /// Accent-tinted low-emphasis fill (Material tonal / Apple tinted).
    Tonal,
    /// Bordered, transparent.
    Outline,
    /// No chrome until hovered.
    Ghost,
    /// Destructive action.
    Destructive,
    /// Inline text action.
    Link,
}

impl ButtonVariant {
    pub const ALL: [ButtonVariant; 7] = [
        ButtonVariant::Primary,
        ButtonVariant::Secondary,
        ButtonVariant::Tonal,
        ButtonVariant::Outline,
        ButtonVariant::Ghost,
        ButtonVariant::Destructive,
        ButtonVariant::Link,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            ButtonVariant::Primary => "Primary",
            ButtonVariant::Secondary => "Secondary",
            ButtonVariant::Tonal => "Tonal",
            ButtonVariant::Outline => "Outline",
            ButtonVariant::Ghost => "Ghost",
            ButtonVariant::Destructive => "Destructive",
            ButtonVariant::Link => "Link",
        }
    }
}

/// The light a raised control or surface catches on its top edge. Drawn as
/// an inset shadow, so it takes no layout space.
pub(crate) fn top_highlight(color: Rgba) -> gpui_kit::BoxShadow {
    gpui_kit::BoxShadow {
        color: color.hsla(),
        offset: gpui_kit::point(px(0.), px(1.)),
        blur_radius: px(0.),
        spread_radius: px(0.),
        inset: true,
    }
}

/// A help tag: what a control does and, when it has one, its shortcut.
pub(crate) fn tooltip(
    text: SharedString,
    shortcut: Option<SharedString>,
) -> impl Fn(&mut Window, &mut App) -> gpui_kit::AnyView + 'static {
    move |window, cx| {
        let (text, shortcut) = (text.clone(), shortcut.clone());
        gpui_kit::component::tooltip::Tooltip::element(move |_, cx| {
            let size = cx.prism().tokens().typography.callout.size;
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(label(text.clone(), size).text_size(px(size)))
                .children(shortcut.clone().map(crate::display::Kbd::new))
        })
        .build(window, cx)
    }
}

#[derive(Clone, Copy)]
struct Paint {
    bg: Rgba,
    hover: Rgba,
    pressed: Rgba,
    fg: Rgba,
    border: Option<Rgba>,
}

fn paint(variant: ButtonVariant, cx: &App) -> Paint {
    let c = cx.prism().colors();
    let t = Rgba::TRANSPARENT;
    match variant {
        ButtonVariant::Primary => Paint {
            bg: c.accent,
            hover: c.accent_hover,
            pressed: c.accent_pressed,
            fg: c.on_accent,
            border: None,
        },
        ButtonVariant::Secondary => Paint {
            bg: c.control,
            hover: c.control_hover,
            pressed: c.control_pressed,
            fg: c.text,
            border: None,
        },
        ButtonVariant::Tonal => Paint {
            bg: c.accent_subtle,
            hover: c.accent.with_alpha(0.24).over(c.surface),
            pressed: c.accent.with_alpha(0.32).over(c.surface),
            fg: c.on_accent_subtle,
            border: None,
        },
        ButtonVariant::Outline => Paint {
            bg: t,
            hover: c.hover_layer,
            pressed: c.pressed_layer,
            fg: c.text,
            border: Some(c.border_strong),
        },
        ButtonVariant::Ghost => Paint {
            bg: t,
            hover: c.hover_layer,
            pressed: c.pressed_layer,
            fg: c.text,
            border: None,
        },
        ButtonVariant::Destructive => Paint {
            bg: c.danger.base,
            hover: c.danger.base.mix(Rgba::BLACK, 0.08),
            pressed: c.danger.base.mix(Rgba::BLACK, 0.16),
            fg: c.danger.on_base,
            border: None,
        },
        ButtonVariant::Link => Paint {
            bg: t,
            hover: t,
            pressed: t,
            fg: c.accent_text,
            border: None,
        },
    }
}

/// Keyboard focus indicator, drawn with shadows (no layout shift) inside the
/// control, where no scrolling parent cuts it: an accent band and a hairline
/// of background.
pub(crate) fn focus_ring<E: Styled + gpui_kit::InteractiveElement + ParentElement>(
    el: E,
    cx: &App,
) -> E {
    ring(el, false, cx)
}

/// Room for a focus ring around a mark and its label, without moving them.
fn breathing_room<E: Styled>(el: E, cx: &App) -> E {
    el.px(px(6.0))
        .mx(px(-6.0))
        .py(px(4.0))
        .my(px(-4.0))
        .rounded(px(cx.prism().tokens().geometry.radius_sm))
}

/// [`focus_ring`] around a control with an opaque fill, which an inner accent
/// band could not be told from. Only for opaque fills: GPUI paints an outer
/// shadow under the whole element, so a transparent one (a list, a ghost
/// button) would turn into a solid accent block.
fn focus_ring_outside<E: Styled + gpui_kit::InteractiveElement + ParentElement>(
    el: E,
    cx: &App,
) -> E {
    ring(el, true, cx)
}

fn ring<E: Styled + gpui_kit::InteractiveElement + ParentElement>(
    el: E,
    outside: bool,
    cx: &App,
) -> E {
    let el = crate::probe::control(el);
    let bands = ring_bands(outside, cx);
    el.focus_visible(move |s| s.shadow(bands))
}

/// The shadows that draw a focus ring, inside the element or around it.
pub(crate) fn ring_bands(outside: bool, cx: &App) -> Vec<gpui_kit::BoxShadow> {
    let c = cx.prism().colors();
    let accent = c.focus_ring.with_alpha(1.0).hsla();
    let gap = c.background.hsla();
    let width = px(cx.prism().tokens().geometry.focus_ring_width);
    let band = |color, spread| gpui_kit::BoxShadow {
        color,
        offset: gpui_kit::point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: spread,
        inset: !outside,
    };
    // Later bands paint over earlier ones.
    if outside {
        vec![band(accent, width + px(1.5)), band(gap, px(1.5))]
    } else {
        vec![band(gap, width + px(1.)), band(accent, width)]
    }
}

/// A push button.
///
/// ```ignore
/// Button::new("save", "Save").primary().icon(IconName::Check).on_click(|_, _, _| save())
/// ```
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: Option<SharedString>,
    icon: Option<IconName>,
    trailing_icon: Option<IconName>,
    variant: ButtonVariant,
    size: ControlSize,
    disabled: bool,
    loading: bool,
    selected: bool,
    full_width: bool,
    toolbar_item: bool,
    tooltip_label: Option<SharedString>,
    tooltip: Option<SharedString>,
    shortcut: Option<SharedString>,
    show_shortcut: bool,
    on_click: Option<ClickHandler>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: Some(label.into()),
            icon: None,
            trailing_icon: None,
            variant: ButtonVariant::Secondary,
            size: ControlSize::Medium,
            disabled: false,
            loading: false,
            selected: false,
            full_width: false,
            toolbar_item: false,
            tooltip_label: None,
            tooltip: None,
            shortcut: None,
            show_shortcut: false,
            on_click: None,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }
    pub fn primary(self) -> Self {
        self.variant(ButtonVariant::Primary)
    }
    pub fn tonal(self) -> Self {
        self.variant(ButtonVariant::Tonal)
    }
    pub fn outline(self) -> Self {
        self.variant(ButtonVariant::Outline)
    }
    pub fn ghost(self) -> Self {
        self.variant(ButtonVariant::Ghost)
    }
    pub fn destructive(self) -> Self {
        self.variant(ButtonVariant::Destructive)
    }
    pub fn link(self) -> Self {
        self.variant(ButtonVariant::Link)
    }
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }
    pub fn small(self) -> Self {
        self.size(ControlSize::Small)
    }
    pub fn large(self) -> Self {
        self.size(ControlSize::Large)
    }
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn trailing_icon(mut self, icon: IconName) -> Self {
        self.trailing_icon = Some(icon);
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Shows a spinner and blocks activation.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }
    /// Toggled appearance (for toolbar toggles).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }
    /// As tall as a [`ToolbarGroup`](crate::ToolbarGroup), for an action that
    /// stands beside one in a toolbar.
    pub fn toolbar_item(mut self) -> Self {
        self.toolbar_item = true;
        self
    }
    /// Help tag shown on hover. Say what the button does, not its label again.
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }
    /// The shortcut that does the same (`"⌘R"`), shown in the help tag. The
    /// application still binds it; this only teaches it.
    pub fn shortcut(mut self, keys: impl Into<SharedString>) -> Self {
        self.shortcut = Some(keys.into());
        self
    }
    /// Also shows the shortcut inside the button, for the main actions of an
    /// [`ActionBar`](crate::ActionBar) or a dialog.
    pub fn show_shortcut(mut self) -> Self {
        self.show_shortcut = true;
        self
    }
    /// Accessible name for icon-only buttons.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.tooltip_label = Some(label.into());
        self
    }
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
    fn icon_only(mut self) -> Self {
        self.label = None;
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let prism = cx.prism();
        let g = prism.tokens().geometry;
        let language = prism.language();
        let height = if self.toolbar_item {
            g.toolbar_item()
        } else {
            self.size.height(cx)
        };
        let text_size = self.size.text_size(cx);
        let mut p = paint(self.variant, cx);
        let colors = *prism.colors();
        if self.selected {
            p = Paint {
                bg: colors.selected,
                hover: colors.selected,
                pressed: colors.pressed_layer,
                fg: colors.text,
                ..p
            };
        }
        if self.disabled {
            let quiet = !matches!(self.variant, ButtonVariant::Ghost | ButtonVariant::Link);
            p = Paint {
                bg: if quiet {
                    colors.hover_layer
                } else {
                    Rgba::TRANSPARENT
                },
                fg: colors.text.with_alpha(0.42),
                border: p
                    .border
                    .filter(|_| self.variant == ButtonVariant::Outline)
                    .map(|b| b.with_alpha(b.a * 0.6)),
                ..p
            };
        }
        // Solid fills are raised: they catch light on top and sit on a
        // contact shadow. Quiet variants stay flat.
        let solid = !self.disabled
            && !self.selected
            && matches!(
                self.variant,
                ButtonVariant::Primary | ButtonVariant::Destructive
            );
        let raised = solid
            && matches!(
                language,
                VisualLanguage::LiquidGlass | VisualLanguage::Professional
            );
        let disabled = self.disabled || self.loading;
        let icon_only = self.label.is_none();
        // An icon alone sits in a circle, whatever its size.
        let radius = if icon_only {
            g.control_corner(height).max(height / 2.0)
        } else {
            g.control_corner(height)
        };
        let pad = if icon_only {
            0.0
        } else {
            g.control_padding
                * if self.size == ControlSize::Small {
                    0.75
                } else {
                    1.0
                }
        };
        let label_weight = match language {
            VisualLanguage::MaterialExpressive => FontWeight::MEDIUM,
            VisualLanguage::Professional => FontWeight::NORMAL,
            _ => FontWeight::MEDIUM,
        };
        // An icon alone carries the meaning, so it is drawn larger.
        let icon_size = text_size + if icon_only { 3.0 } else { 1.0 };
        let icon_fg = if icon_only && !self.selected && self.variant == ButtonVariant::Ghost {
            colors.text_secondary
        } else {
            p.fg
        };
        let shortcut = self.shortcut.clone();
        let help = self.tooltip.clone();
        let inline_shortcut = self.shortcut.filter(|_| self.show_shortcut);
        let is_link = self.variant == ButtonVariant::Link;
        let on_click = self.on_click.clone();

        let button = base::Button::new(self.id.clone())
            .disabled(disabled)
            .when_some(self.tooltip_label.clone().or(self.label.clone()), |b, l| {
                b.accessibility_label(l)
            })
            .h(px(height))
            .when(icon_only, |b| b.w(px(height)))
            .when(!is_link, |b| b.px(px(pad)))
            .when(self.full_width, |b| b.w_full())
            .gap(px(6.0))
            .rounded(px(radius))
            .bg(p.bg.hsla())
            .text_color(p.fg.hsla())
            .text_size(px(text_size))
            .font_weight(label_weight)
            .border_1()
            .border_color(p.border.unwrap_or(Rgba::TRANSPARENT).hsla())
            .when(!disabled, |b| {
                b.cursor_pointer()
                    .hover(|s| s.bg(p.hover.hsla()))
                    .active(|s| s.bg(p.pressed.hsla()))
            })
            .when(raised, |b| {
                let mut shadow =
                    crate::surface::box_shadows(cx.prism().tokens().elevation.level(1));
                shadow.push(top_highlight(Rgba::WHITE.with_alpha(0.22)));
                b.shadow(shadow)
            })
            .when_some(help, |b, text| b.tooltip(tooltip(text, shortcut)))
            .when(is_link && !disabled, |b| b.hover(|s| s.underline()))
            .when(self.loading, |b| b.opacity(0.6))
            .when_some(on_click, |b, handler| {
                b.on_click(move |e, w, cx| handler(e, w, cx))
            });
        let button = if solid {
            focus_ring_outside(button, cx)
        } else {
            focus_ring(button, cx)
        };

        button
            .when(self.loading, |b| {
                b.child(Spinner::new().size(icon_size).color(icon_fg))
            })
            .when_some(self.icon.filter(|_| !self.loading), |b, icon| {
                b.child(Icon::new(icon).size(icon_size).color(icon_fg))
            })
            .when_some(self.label, |b, text| b.child(label(text, text_size)))
            .when_some(self.trailing_icon, |b, icon| {
                b.child(Icon::new(icon).size(icon_size).color(p.fg.with_alpha(0.75)))
            })
            .when_some(inline_shortcut, |b, keys| {
                b.child(crate::display::Kbd::new(keys).on_fill(p.fg))
            })
    }
}

impl gpui_kit::base::Selectable for Button {
    fn selected(self, selected: bool) -> Self {
        Button::selected(self, selected)
    }
    fn is_selected(&self) -> bool {
        self.selected
    }
}

/// A square/circular icon-only button. Its label is the accessible name and,
/// since an icon alone has to be learned, also its help tag.
#[derive(IntoElement)]
pub struct IconButton(Button);

impl IconButton {
    pub fn new(id: impl Into<ElementId>, icon: IconName, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        Self(
            Button::new(id, "")
                .icon(icon)
                .ghost()
                .tooltip(label.clone())
                .accessibility_label(label)
                .icon_only(),
        )
    }
    /// Replaces the help tag, which is the label by default.
    pub fn tooltip(self, text: impl Into<SharedString>) -> Self {
        Self(self.0.tooltip(text))
    }
    /// See [`Button::shortcut`].
    pub fn shortcut(self, keys: impl Into<SharedString>) -> Self {
        Self(self.0.shortcut(keys))
    }
    /// Shows a spinner in place of the icon and blocks activation.
    pub fn loading(self, loading: bool) -> Self {
        Self(self.0.loading(loading))
    }
    pub fn variant(self, variant: ButtonVariant) -> Self {
        Self(self.0.variant(variant))
    }
    /// See [`Button::toolbar_item`].
    pub fn toolbar_item(self) -> Self {
        Self(self.0.toolbar_item())
    }
    pub fn small(self) -> Self {
        self.size(ControlSize::Small)
    }
    pub fn size(self, size: ControlSize) -> Self {
        Self(self.0.size(size))
    }
    pub fn selected(self, selected: bool) -> Self {
        Self(self.0.selected(selected))
    }
    pub fn disabled(self, disabled: bool) -> Self {
        Self(self.0.disabled(disabled))
    }
    pub fn on_click(self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        Self(self.0.on_click(handler))
    }
}

impl gpui_kit::base::Selectable for IconButton {
    fn selected(self, selected: bool) -> Self {
        IconButton::selected(self, selected)
    }
    fn is_selected(&self) -> bool {
        self.0.selected
    }
}

impl From<IconButton> for Button {
    fn from(button: IconButton) -> Self {
        button.0
    }
}

impl RenderOnce for IconButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}

/// An indeterminate activity indicator drawn as a rotating arc.
#[derive(IntoElement)]
pub struct Spinner {
    size: f32,
    color: Option<Rgba>,
}

impl Spinner {
    pub fn new() -> Self {
        Self {
            size: 16.0,
            color: None,
        }
    }
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Spinner {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        use gpui_kit::{Animation, AnimationExt as _, Transformation, percentage};
        let color = self.color.unwrap_or(cx.prism().colors().text_secondary);
        // Under Reduce Motion the spinner still communicates progress but
        // rotates slowly instead of spinning.
        let period = cx.prism().motion().loop_period(prism_motion::Loop::Spinner);
        gpui_kit::svg()
            .path(IconName::LoaderCircle.path())
            .size(px(self.size))
            .text_color(color.hsla())
            .with_animation(
                "prism-spinner",
                Animation::new(period).repeat(),
                |svg, delta| svg.with_transformation(Transformation::rotate(percentage(delta))),
            )
    }
}

/// An on/off switch with an animated knob.
#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    checked: bool,
    disabled: bool,
    label: Option<SharedString>,
    /// Accessible name when there is no visible label.
    name: Option<SharedString>,
    size: ControlSize,
    on_change: Option<OnValue<bool>>,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            checked: false,
            disabled: false,
            label: None,
            name: None,
            size: ControlSize::Medium,
            on_change: None,
        }
    }
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Visible label, also the accessible name.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    /// Accessible name without visible text, for switches placed in a
    /// [`labeled`] row or next to their own heading.
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let language = cx.prism().language();
        let (w, h) = match (language, self.size) {
            (VisualLanguage::MaterialExpressive, _) => (52.0, 32.0),
            (VisualLanguage::Professional, ControlSize::Small) => (26.0, 15.0),
            (VisualLanguage::Professional, ControlSize::Medium) => (32.0, 18.0),
            (VisualLanguage::Professional, ControlSize::Large) => (40.0, 23.0),
            (_, ControlSize::Small) => (30.0, 18.0),
            (_, ControlSize::Medium) => (38.0, 22.0),
            (_, ControlSize::Large) => (48.0, 28.0),
        };
        let c = *cx.prism().colors();
        let inset = 2.0;
        let (t, speed, moving) = crate::motion::animated_motion(
            window,
            cx,
            (self.id.clone(), "knob"),
            if self.checked { 1.0 } else { 0.0 },
            MotionRole::StateChange,
        );
        // Held, a Liquid Glass knob grows, turns into a lens and stretches
        // with its speed (see `lens`).
        let held = crate::lens::knob(&self.id, speed, moving, !self.disabled, window, cx);
        // Material's knob grows when on; Apple's stays constant.
        let knob = match language {
            VisualLanguage::MaterialExpressive => 16.0 + 8.0 * t.clamp(0.0, 1.0),
            _ => h - inset * 2.0,
        };
        let travel = w
            - knob
            - inset * 2.0
            - if language == VisualLanguage::MaterialExpressive {
                4.0
            } else {
                0.0
            };
        let off_track = match language {
            VisualLanguage::MaterialExpressive => c.surface_sunken,
            _ => c.control_pressed,
        };
        let track = off_track.mix(c.accent, t.clamp(0.0, 1.0));
        let knob_color = match language {
            VisualLanguage::MaterialExpressive => {
                c.text_secondary.mix(c.on_accent, t.clamp(0.0, 1.0))
            }
            // A very light accent (Minimal in dark mode) needs a dark knob.
            _ => c.knob.mix(c.on_accent, t.clamp(0.0, 1.0)),
        };
        let border = (language == VisualLanguage::MaterialExpressive && !self.checked)
            .then_some(c.border_strong);
        let on_change = self.on_change.clone();
        let knob_offset = inset
            + travel * t
            + if language == VisualLanguage::MaterialExpressive {
                2.0 + (1.0 - t.clamp(0.0, 1.0)) * 2.0
            } else {
                0.0
            };

        let switch = base::Switch::new(self.id.clone())
            .checked(self.checked)
            .disabled(self.disabled)
            .when_some(self.name.clone().or(self.label.clone()), |s, l| {
                s.accessibility_label(l)
            })
            .flex()
            .items_center()
            .gap(px(8.0))
            .when(!self.disabled, |s| s.cursor_pointer())
            .when(self.disabled, |s| s.opacity(0.45))
            .when_some(on_change, |s, f| {
                s.on_change(move |v, _, w, cx| f(v, w, cx))
            })
            .child({
                let border_inset = if border.is_some() { 2.0 } else { 0.0 };
                let knob_h = knob + held.grow * 2.0;
                let knob_w = knob_h + knob * held.stretch;
                let place = |el: gpui_kit::Div| {
                    el.absolute()
                        .top(px((h - knob_h) / 2.0 - border_inset))
                        .left(px(knob_offset + (knob - knob_w) / 2.0 - border_inset))
                        .w(px(knob_w))
                        .h(px(knob_h))
                };
                let painted = place(div())
                    .rounded(px(knob_h / 2.0))
                    .bg(knob_color.hsla())
                    .shadow(crate::surface::box_shadows(
                        cx.prism().tokens().elevation.level(1),
                    ));
                let knob = if held.glass {
                    let (lift, on_change, checked) =
                        (held.lift(), self.on_change.clone(), self.checked);
                    place(div())
                        .child(
                            crate::lens::lens_surface(
                                self.id.clone(),
                                knob_h / 2.0,
                                move |_, window, cx| {
                                    lift(cx);
                                    if let Some(on_change) = &on_change {
                                        on_change(!checked, window, cx);
                                    }
                                },
                            )
                            .size_full(),
                        )
                        .into_any_element()
                } else {
                    painted.into_any_element()
                };
                held.track(
                    div()
                        .relative()
                        .flex_shrink_0()
                        .w(px(w))
                        .h(px(h))
                        .rounded(px(h / 2.0))
                        .bg(track.hsla())
                        .when_some(border, |d, b| d.border_2().border_color(b.hsla())),
                )
                .child(knob)
            })
            .when_some(self.label, |s, l| {
                s.child(
                    label(l, cx.prism().tokens().typography.body.size).text_color(c.text.hsla()),
                )
            });
        focus_ring(breathing_room(switch, cx), cx)
    }
}

/// A checkbox with optional label and indeterminate state.
#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    state: CheckboxState,
    disabled: bool,
    label: Option<SharedString>,
    /// Accessible name when there is no visible label.
    name: Option<SharedString>,
    on_change: Option<OnValue<bool>>,
}

impl Checkbox {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            state: CheckboxState::Unchecked,
            disabled: false,
            label: None,
            name: None,
            on_change: None,
        }
    }
    pub fn checked(mut self, checked: bool) -> Self {
        self.state = if checked {
            CheckboxState::Checked
        } else {
            CheckboxState::Unchecked
        };
        self
    }
    pub fn indeterminate(mut self) -> Self {
        self.state = CheckboxState::Indeterminate;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Visible label, also the accessible name.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    /// Accessible name without visible text.
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Checkbox {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = *cx.prism().colors();
        let g = cx.prism().tokens().geometry;
        let size = if cx.prism().language() == VisualLanguage::MaterialExpressive {
            18.0
        } else {
            16.0
        };
        let on = !matches!(self.state, CheckboxState::Unchecked);
        let radius = g.checkbox_radius;
        let on_change = self.on_change.clone();
        let checkbox = base::Checkbox::new(self.id.clone())
            .state(self.state)
            .disabled(self.disabled)
            .when_some(self.name.clone().or(self.label.clone()), |s, l| {
                s.accessibility_label(l)
            })
            .flex()
            .items_center()
            .gap(px(8.0))
            .when(!self.disabled, |s| s.cursor_pointer())
            .when(self.disabled, |s| s.opacity(0.45))
            .when_some(on_change, |s, f| {
                s.on_change(move |state, _, w, cx| {
                    f(matches!(state, CheckboxState::Checked), w, cx)
                })
            })
            .child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .size(px(size))
                    .rounded(px(radius))
                    .when(on, |d| d.bg(c.accent.hsla()))
                    .when(!on, |d| {
                        d.bg(c.control.hsla())
                            .border_1()
                            .border_color(c.text_tertiary.hsla())
                    })
                    .when(matches!(self.state, CheckboxState::Checked), |d| {
                        d.child(
                            Icon::new(IconName::Check)
                                .size(size - 4.0)
                                .color(c.on_accent),
                        )
                    })
                    .when(matches!(self.state, CheckboxState::Indeterminate), |d| {
                        d.child(
                            Icon::new(IconName::Minus)
                                .size(size - 4.0)
                                .color(c.on_accent),
                        )
                    }),
            )
            .when_some(self.label, |s, l| {
                s.child(
                    label(l, cx.prism().tokens().typography.body.size).text_color(c.text.hsla()),
                )
            });
        focus_ring(breathing_room(checkbox, cx), cx)
    }
}

/// A single radio option. Group several with a shared selection value.
#[derive(IntoElement)]
pub struct Radio {
    id: ElementId,
    checked: bool,
    disabled: bool,
    label: SharedString,
    position: Option<(usize, usize)>,
    on_select: Option<OnEvent>,
}

impl Radio {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            checked: false,
            disabled: false,
            label: label.into(),
            position: None,
            on_select: None,
        }
    }
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Position in its group, announced to assistive technologies.
    pub fn position(mut self, index: usize, count: usize) -> Self {
        self.position = Some((index, count));
        self
    }
    pub fn on_select(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Radio {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = *cx.prism().colors();
        let size = 16.0;
        let on_select = self.on_select.clone();
        let radio = base::Radio::new(self.id.clone())
            .checked(self.checked)
            .disabled(self.disabled)
            .accessibility_label(self.label.clone())
            .when_some(self.position, |r, (i, n)| r.set_position(i, n))
            .flex()
            .items_center()
            .gap(px(8.0))
            .when(!self.disabled, |s| s.cursor_pointer())
            .when(self.disabled, |s| s.opacity(0.45))
            .when_some(on_select, |r, f| r.on_change(move |_, _, w, cx| f(w, cx)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .size(px(size))
                    .rounded_full()
                    .when(self.checked, |d| d.bg(c.accent.hsla()))
                    .when(!self.checked, |d| {
                        d.bg(c.control.hsla())
                            .border_1()
                            .border_color(c.text_tertiary.hsla())
                    })
                    .when(self.checked, |d| {
                        d.child(div().size(px(6.0)).rounded_full().bg(c.on_accent.hsla()))
                    }),
            )
            .child(
                label(self.label, cx.prism().tokens().typography.body.size)
                    .text_color(c.text.hsla()),
            );
        focus_ring(breathing_room(radio, cx), cx)
    }
}

/// A segmented control: mutually exclusive options with a sliding indicator.
#[derive(IntoElement)]
pub struct SegmentedControl {
    id: ElementId,
    options: Vec<(SharedString, Option<IconName>)>,
    selected: usize,
    size: ControlSize,
    full_width: bool,
    appearance: bool,
    on_select: Option<OnValue<usize>>,
}

impl SegmentedControl {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            options: vec![],
            selected: 0,
            size: ControlSize::Medium,
            full_width: false,
            appearance: true,
            on_select: None,
        }
    }
    pub fn option(mut self, label: impl Into<SharedString>) -> Self {
        self.options.push((label.into(), None));
        self
    }
    pub fn option_with_icon(mut self, label: impl Into<SharedString>, icon: IconName) -> Self {
        self.options.push((label.into(), Some(icon)));
        self
    }
    pub fn options<S: Into<SharedString>>(mut self, labels: impl IntoIterator<Item = S>) -> Self {
        self.options
            .extend(labels.into_iter().map(|l| (l.into(), None)));
        self
    }
    pub fn selected(mut self, index: usize) -> Self {
        self.selected = index;
        self
    }
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }
    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }
    /// `false` drops the track, for a control inside a surface that already
    /// draws its shape, such as a toolbar group.
    pub fn appearance(mut self, appearance: bool) -> Self {
        self.appearance = appearance;
        self
    }
    pub fn on_select(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SegmentedControl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let prism = cx.prism();
        let c = *prism.colors();
        let g = prism.tokens().geometry;
        let language = prism.language();
        let dark = prism.is_dark();
        let height = self.size.height(cx);
        let n = self.options.len().max(1);
        let thumb_shadow = crate::surface::box_shadows(prism.tokens().elevation.level(1));
        // A held indicator travels to the segment under the press.
        let aim = crate::lens::held_at(&self.id, window, cx)
            .map(|share| ((share * n as f32) as usize).min(n - 1))
            .unwrap_or(self.selected);
        let (pos, speed, moving) = crate::motion::animated_motion(
            window,
            cx,
            (self.id.clone(), "indicator"),
            aim as f32,
            MotionRole::StateChange,
        );
        // Inside a surface that draws its shape the indicator stays painted:
        // that surface may be glass already.
        let held = crate::lens::knob(&self.id, speed, moving, self.appearance, window, cx);
        // Without a track of its own the indicator follows the surface the
        // control sits in, a capsule.
        let outer_r = if self.appearance {
            g.control_corner(height)
        } else {
            height / 2.0
        };
        let pad = 2.0;
        let inner_r = (outer_r - pad).max(0.0);
        let (track, thumb, thumb_fg) = match language {
            VisualLanguage::MaterialExpressive => (c.surface, c.accent_subtle, c.accent_text),
            // In dark mode a raised plane is barely lighter than the track,
            // so the thumb is the pressed control fill instead.
            _ if dark => (c.hover_layer, c.control_pressed, c.text),
            VisualLanguage::Professional => (c.surface_sunken, c.surface_raised, c.text),
            _ => (c.control, c.surface_raised, c.text),
        };
        let selected = self.selected;
        let on_select = self.on_select.clone();
        let control_id = self.id.clone();
        let text_size = self.size.text_size(cx);
        let outlined = language == VisualLanguage::MaterialExpressive
            || language == VisualLanguage::Professional;

        // Half the extra width a moving indicator takes, in points. Its own
        // width is not known before layout, so the share is of its height.
        let thumb_stretch = height * held.stretch;
        // Equal columns sized by the widest option, so the indicator, which
        // moves by whole columns, always lines up with its label.
        let segments = div()
            .relative()
            .size_full()
            .grid()
            .grid_cols(n as u16)
            .child({
                // Between two insets, a negative margin grows the indicator
                // outwards.
                let place = |thumb: gpui_kit::Div| {
                    thumb
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(relative(pos / n as f32))
                        .right(relative(1.0 - (pos + 1.0) / n as f32))
                        .my(px(-held.grow))
                        .mx(px(-held.grow - thumb_stretch))
                };
                if held.glass {
                    let (lift, on_select) = (held.lift(), on_select.clone());
                    let control = held.bounds(cx);
                    // Glass hides what is painted beneath it, so the labels
                    // it covers are drawn again above it, in the same place.
                    let labels = control.map(|control| {
                        let width = control.size.width - px(pad * 2.0);
                        div()
                            .absolute()
                            .top(px(held.grow))
                            .left(px(held.grow + thumb_stretch) - width * (pos / n as f32))
                            .w(width)
                            .h(px(height - pad * 2.0))
                            .grid()
                            .grid_cols(n as u16)
                            .children(self.options.iter().map(|(label, icon)| {
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .gap(px(5.0))
                                    .text_size(px(text_size))
                                    .font_weight(weight(prism_tokens::Weight::MEDIUM))
                                    .text_color(thumb_fg.hsla())
                                    .when_some(*icon, |d, icon| {
                                        d.child(
                                            Icon::new(icon).size(text_size + 1.0).color(thumb_fg),
                                        )
                                    })
                                    .child(crate::text::label(label.clone(), text_size))
                            }))
                    });
                    place(div())
                        .child(
                            crate::lens::lens_surface(
                                self.id.clone(),
                                inner_r + held.grow,
                                move |event, window, cx| {
                                    lift(cx);
                                    // The segment under the pointer.
                                    let (Some(on_select), Some(control)) = (&on_select, control)
                                    else {
                                        return;
                                    };
                                    let share =
                                        (event.position.x - control.origin.x) / control.size.width;
                                    let ix = ((share * n as f32) as usize).min(n - 1);
                                    on_select(ix, window, cx);
                                },
                            )
                            .size_full()
                            .overflow_hidden()
                            .children(labels),
                        )
                        .into_any_element()
                } else {
                    place(div())
                        .rounded(px(inner_r + held.grow))
                        .bg(thumb.hsla())
                        .shadow(thumb_shadow)
                        .into_any_element()
                }
            })
            .children(
                self.options
                    .into_iter()
                    .enumerate()
                    .map(|(i, (label, icon))| {
                        let on_select = on_select.clone();
                        let is_sel = i == selected;
                        // The label follows the indicator, also while a press
                        // holds it over another segment.
                        let fg = if i == aim { thumb_fg } else { c.text_secondary };
                        // Named after the control, so a test or a screen
                        // reader can tell the segments of two controls apart.
                        let segment: ElementId = (control_id.clone(), i.to_string()).into();
                        let tab = base::Button::new(segment)
                            .role(gpui_kit::Role::RadioButton)
                            .selected(is_sel)
                            .aria_selected(is_sel)
                            .aria_toggled(if is_sel {
                                gpui_kit::Toggled::True
                            } else {
                                gpui_kit::Toggled::False
                            })
                            .aria_position_in_set(i + 1)
                            .aria_size_of_set(n)
                            .accessibility_label(label.clone())
                            .relative()
                            .min_w(px(48.0))
                            .h_full()
                            .px(px(12.0))
                            .gap(px(5.0))
                            .rounded(px(inner_r))
                            .text_size(px(text_size))
                            .font_weight(weight(prism_tokens::Weight::MEDIUM))
                            .text_color(fg.hsla())
                            .cursor_pointer()
                            .when(!is_sel, |b| b.hover(|s| s.text_color(c.text.hsla())))
                            .when_some(on_select, move |b, f| {
                                b.on_click(move |_, w, cx| f(i, w, cx))
                            })
                            .when_some(icon, |b, icon| {
                                b.child(Icon::new(icon).size(text_size + 1.0).color(fg))
                            })
                            .child(crate::text::label(label, text_size));
                        focus_ring(tab, cx).into_any_element()
                    }),
            );
        held.track(div().id(self.id).relative())
            .role(gpui_kit::Role::RadioGroup)
            .flex_shrink_0()
            .h(px(height))
            .p(px(pad))
            .rounded(px(outer_r))
            .when(self.appearance, |d| {
                d.bg(track.hsla())
                    .when(outlined, |d| d.border_1().border_color(c.border.hsla()))
            })
            .when(self.full_width, |d| d.w_full())
            .child(segments)
    }
}

/// Wraps an element with a leading label and trailing description; the
/// standard row for settings forms.
pub fn labeled(
    label: impl Into<SharedString>,
    description: Option<SharedString>,
    control: impl IntoElement,
    cx: &App,
) -> AnyElement {
    let c = cx.prism().colors();
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(div().text_color(c.text.hsla()).child(label.into()))
                .when_some(description, |d, desc| {
                    d.child(
                        div()
                            .text_size(px(cx.prism().tokens().typography.callout.size))
                            .text_color(c.text_secondary.hsla())
                            .child(desc),
                    )
                }),
        )
        .child(control)
        .into_any_element()
}
