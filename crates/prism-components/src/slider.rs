//! A slider drawn by PRISM over GPUI Kit's slider behaviour.
//!
//! `SliderState`, pointer and touch dragging, keyboard steps and the
//! accessibility node are `gpui-base`'s (ADR 0008). PRISM draws the track
//! and the knob from its tokens, and in Liquid Glass a held knob becomes a
//! glass lens (ADR 0021).

use gpui_kit::base::{Slider as BaseSlider, SliderIndicator, SliderThumb, SliderTrack};
use gpui_kit::component::slider::SliderState;
use gpui_kit::{
    App, ElementId, Entity, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, Window, div, prelude::FluentBuilder, px, relative,
};
use prism_motion::MotionRole;
use prism_tokens::VisualLanguage;

use crate::theme::{ActivePrism, ToHsla};

/// Room around the track that still takes a press.
const HIT_SLOP: f32 = 4.0;

/// A horizontal slider for one value.
///
/// A range or a vertical slider is still `kit::Slider`.
///
/// ```ignore
/// let volume = cx.new(|_| SliderState::new().min(0.).max(100.).default_value(60.));
/// Slider::new(&volume).accessibility_label("Volume")
/// ```
#[derive(IntoElement)]
pub struct Slider {
    state: Entity<SliderState>,
    disabled: bool,
    label: Option<SharedString>,
}

impl Slider {
    pub fn new(state: &Entity<SliderState>) -> Self {
        Self {
            state: state.clone(),
            disabled: false,
            label: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The name assistive technology reads.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let prism = cx.prism();
        let c = *prism.colors();
        let g = prism.tokens().geometry;
        let glass = prism.language() == VisualLanguage::LiquidGlass;
        let knob_shadow = crate::surface::box_shadows(prism.tokens().elevation.level(1));
        let entity = self.state.entity_id();
        let id: ElementId = ("prism-slider", entity).into();
        let share = self.state.read(cx).percentage().end.clamp(0.0, 1.0);

        let focus = window
            .use_keyed_state((id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let focused = focus.is_focused(window) && window.last_input_was_keyboard();

        // The knob follows the value at once; the spring only measures how
        // fast it travels, for the stretch.
        let (_, speed, moving) = crate::motion::animated_motion(
            window,
            cx,
            (id.clone(), "travel"),
            share,
            MotionRole::StateChange,
        );
        let held = crate::lens::knob(&id, speed, moving, !self.disabled, window, cx);

        let (track, knob_w, knob_h) = (g.slider_track, g.slider_knob_width, g.slider_knob_height);
        let height = knob_h + HIT_SLOP * 2.0;
        let (w, h) = (
            knob_w + held.grow * 2.0 + knob_w * held.stretch,
            knob_h + held.grow * 2.0,
        );
        let rail = if glass {
            c.control_pressed
        } else {
            c.accent.with_alpha(0.2)
        };

        // Disabled, the fill fades and the knob keeps its edge: fading the
        // whole control would lose a light knob on a light page.
        let (fill, knob_color) = if self.disabled {
            (c.accent.with_alpha(0.4), c.knob.mix(c.control_pressed, 0.5))
        } else {
            (c.accent, c.knob)
        };

        let knob = if held.glass {
            let (lift, state) = (held.lift(), self.state.clone());
            crate::lens::lens_surface(id.clone(), h / 2.0, move |_, _, cx| {
                lift(cx);
                state.update(cx, |state, cx| state.handle_release(cx));
            })
            .size_full()
            .into_any_element()
        } else {
            let mut shadows = Vec::new();
            if focused {
                shadows.extend(crate::controls::ring_bands(true, cx));
            }
            shadows.extend(knob_shadow);
            div()
                .size_full()
                .rounded(px(h / 2.0))
                .bg(knob_color.hsla())
                .shadow(shadows)
                .into_any_element()
        };

        let slider = BaseSlider::new(&self.state)
            .disabled(self.disabled)
            .when(!self.disabled || focus.is_focused(window), |s| {
                s.track_focus(&focus.tab_index(0).tab_stop(!self.disabled))
            })
            .when_some(self.label, |s, label| s.accessibility_label(label))
            .w_full()
            .child(
                SliderTrack::new(&self.state)
                    .disabled(self.disabled)
                    .relative()
                    .flex()
                    .items_center()
                    .w_full()
                    .h(px(height))
                    // The knob stays inside the track's ends, so the value
                    // is mapped over the track less one knob.
                    .px(px(knob_w / 2.0))
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .right_0()
                            .top(px((height - track) / 2.0))
                            .h(px(track))
                            .rounded(px(track / 2.0))
                            .bg(rail.hsla())
                            .child(
                                div()
                                    .absolute()
                                    .top_0()
                                    .bottom_0()
                                    .left(px(knob_w / 2.0))
                                    .right(px(knob_w / 2.0))
                                    .child(
                                        div()
                                            .absolute()
                                            .top_0()
                                            .bottom_0()
                                            .left(px(-knob_w / 2.0))
                                            .right(relative(1.0 - share))
                                            .rounded(px(track / 2.0))
                                            .bg(fill.hsla()),
                                    ),
                            ),
                    )
                    .child(
                        SliderIndicator::new(&self.state)
                            .relative()
                            .w_full()
                            .h(px(track))
                            .child(
                                SliderThumb::new(&self.state)
                                    .disabled(self.disabled)
                                    .absolute()
                                    .top(px((track - h) / 2.0))
                                    .left(relative(share))
                                    .ml(px(-w / 2.0))
                                    .w(px(w))
                                    .h(px(h))
                                    .child(knob),
                            ),
                    ),
            );
        held.track(div().id((id, "press")).relative().w_full().child(slider))
    }
}
