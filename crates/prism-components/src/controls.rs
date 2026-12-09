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
use crate::motion::{MotionRole, animated_value};
use crate::text::weight;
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

    fn text_size(self, cx: &App) -> f32 {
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
            hover: c.accent.with_alpha(0.22).over(c.surface),
            pressed: c.accent.with_alpha(0.3).over(c.surface),
            fg: c.accent_text,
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

/// Applies the language's focus ring to a focusable element.
/// Keyboard focus indicator: a double ring drawn with shadows (no layout
/// shift). An inset ring in the background color separates it from filled
/// controls (a Primary button's accent fill); an outer ring in the opaque
/// accent separates it from the surroundings. Visible on any fill.
pub(crate) fn focus_ring<E: Styled + gpui_kit::InteractiveElement>(el: E, cx: &App) -> E {
    let c = cx.prism().colors();
    let ring = c.focus_ring.with_alpha(1.0).hsla();
    let gap = c.background.hsla();
    let width = px(cx.prism().tokens().geometry.focus_ring_width);
    let shadow = |color, spread, inset| gpui_kit::BoxShadow {
        color,
        offset: gpui_kit::point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: spread,
        inset,
    };
    el.focus_visible(move |s| {
        s.shadow(vec![shadow(ring, width, false), shadow(gap, px(1.5), true)])
    })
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
    tooltip_label: Option<SharedString>,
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
            tooltip_label: None,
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
        let height = self.size.height(cx);
        let text_size = self.size.text_size(cx);
        let mut p = paint(self.variant, cx);
        if self.selected {
            let c = cx.prism().colors();
            p = Paint {
                bg: c.accent_subtle,
                hover: c.accent_subtle,
                pressed: c.accent_subtle,
                fg: c.accent_text,
                ..p
            };
        }
        let disabled = self.disabled || self.loading;
        let icon_only = self.label.is_none();
        let radius = g.control_corner(height);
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
        let icon_size = text_size + 2.0;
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
            .when(is_link && !disabled, |b| b.hover(|s| s.underline()))
            .when(disabled, |b| b.opacity(0.45))
            .when_some(on_click, |b, handler| {
                b.on_click(move |e, w, cx| handler(e, w, cx))
            });
        let button = focus_ring(button, cx);

        button
            .when(self.loading, |b| {
                b.child(Spinner::new().size(icon_size).color(p.fg))
            })
            .when_some(self.icon.filter(|_| !self.loading), |b, icon| {
                b.child(Icon::new(icon).size(icon_size).color(p.fg))
            })
            .when_some(self.label, |b, label| b.child(label))
            .when_some(self.trailing_icon, |b, icon| {
                b.child(Icon::new(icon).size(icon_size - 2.0).color(p.fg))
            })
    }
}

/// A square/circular icon-only button. Always provide an accessible label.
#[derive(IntoElement)]
pub struct IconButton(Button);

impl IconButton {
    pub fn new(id: impl Into<ElementId>, icon: IconName, label: impl Into<SharedString>) -> Self {
        Self(
            Button::new(id, "")
                .icon(icon)
                .ghost()
                .accessibility_label(label)
                .icon_only(),
        )
    }
    pub fn variant(self, variant: ButtonVariant) -> Self {
        Self(self.0.variant(variant))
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
            (VisualLanguage::Professional, _) => (32.0, 18.0),
            (_, ControlSize::Small) => (32.0, 19.0),
            (_, ControlSize::Medium) => (40.0, 24.0),
            (_, ControlSize::Large) => (50.0, 30.0),
        };
        let c = *cx.prism().colors();
        let inset = 2.0;
        let t = animated_value(
            window,
            cx,
            (self.id.clone(), "knob"),
            if self.checked { 1.0 } else { 0.0 },
            MotionRole::StateChange,
        );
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
            _ => c.knob,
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
            .child(
                div()
                    .relative()
                    .flex_shrink_0()
                    .w(px(w))
                    .h(px(h))
                    .rounded(px(h / 2.0))
                    .bg(track.hsla())
                    .when_some(border, |d, b| d.border_2().border_color(b.hsla()))
                    .child(
                        div()
                            .absolute()
                            .top(px(
                                (h - knob) / 2.0 - if border.is_some() { 2.0 } else { 0.0 }
                            ))
                            .left(px(knob_offset - if border.is_some() { 2.0 } else { 0.0 }))
                            .size(px(knob))
                            .rounded(px(knob / 2.0))
                            .bg(knob_color.hsla())
                            .shadow(crate::surface::box_shadows(
                                cx.prism().tokens().elevation.level(1),
                            )),
                    ),
            )
            .when_some(self.label, |s, l| {
                s.child(div().text_color(c.text.hsla()).child(l))
            });
        focus_ring(switch, cx)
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
                        d.bg(c.surface_raised.hsla())
                            .border_1()
                            .border_color(c.border_strong.hsla())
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
                s.child(div().text_color(c.text.hsla()).child(l))
            });
        focus_ring(checkbox, cx)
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
                        d.bg(c.surface_raised.hsla())
                            .border_1()
                            .border_color(c.border_strong.hsla())
                    })
                    .when(self.checked, |d| {
                        d.child(div().size(px(6.0)).rounded_full().bg(c.on_accent.hsla()))
                    }),
            )
            .child(div().text_color(c.text.hsla()).child(self.label));
        focus_ring(radio, cx)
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
        let height = self.size.height(cx);
        let n = self.options.len().max(1);
        let thumb_shadow = crate::surface::box_shadows(prism.tokens().elevation.level(1));
        let pos = animated_value(
            window,
            cx,
            (self.id.clone(), "indicator"),
            self.selected as f32,
            MotionRole::StateChange,
        );
        let outer_r = g.control_corner(height);
        let pad = 2.0;
        let inner_r = (outer_r - pad).max(0.0);
        let (track, thumb, thumb_fg) = match language {
            VisualLanguage::MaterialExpressive => (c.surface, c.accent_subtle, c.accent_text),
            VisualLanguage::Professional => (c.surface_sunken, c.surface_raised, c.text),
            _ => (c.control, c.surface_raised, c.text),
        };
        let selected = self.selected;
        let on_select = self.on_select.clone();
        let text_size = self.size.text_size(cx);
        let outlined = language == VisualLanguage::MaterialExpressive
            || language == VisualLanguage::Professional;

        div()
            .id(self.id.clone())
            .role(gpui_kit::Role::RadioGroup)
            .relative()
            .flex()
            .h(px(height))
            .p(px(pad))
            .rounded(px(outer_r))
            .bg(track.hsla())
            .when(outlined, |d| d.border_1().border_color(c.border.hsla()))
            .when(self.full_width, |d| d.w_full())
            .child(
                div()
                    .absolute()
                    .top(px(pad))
                    .bottom(px(pad))
                    .left(relative(pos / n as f32))
                    .w(relative(1.0 / n as f32))
                    .px(px(pad))
                    .child(
                        div()
                            .size_full()
                            .rounded(px(inner_r))
                            .bg(thumb.hsla())
                            .shadow(thumb_shadow),
                    ),
            )
            .children(
                self.options
                    .into_iter()
                    .enumerate()
                    .map(|(i, (label, icon))| {
                        let on_select = on_select.clone();
                        let is_sel = i == selected;
                        let fg = if is_sel { thumb_fg } else { c.text_secondary };
                        let tab = base::Button::new(("prism-segment", i))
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
                            .flex_1()
                            .min_w(px(56.0))
                            .h_full()
                            .px(px(10.0))
                            .gap(px(5.0))
                            .rounded(px(inner_r))
                            .text_size(px(text_size))
                            .font_weight(if is_sel {
                                weight(prism_tokens::Weight::SEMIBOLD)
                            } else {
                                FontWeight::MEDIUM
                            })
                            .text_color(fg.hsla())
                            .cursor_pointer()
                            .when(!is_sel, |b| b.hover(|s| s.text_color(c.text.hsla())))
                            .when_some(on_select, move |b, f| {
                                b.on_click(move |_, w, cx| f(i, w, cx))
                            })
                            .when_some(icon, |b, icon| {
                                b.child(Icon::new(icon).size(text_size + 1.0).color(fg))
                            })
                            .child(label);
                        focus_ring(tab, cx).into_any_element()
                    }),
            )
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
