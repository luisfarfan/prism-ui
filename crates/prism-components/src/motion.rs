//! GPUI adapters for `prism-motion`.

use std::time::Duration;

use gpui_kit::{Animation, AnimationExt as _, AnyElement, App, ElementId, IntoElement, Styled, px};
pub use prism_motion::{
    Animated, CubicBezier, Curve, MotionRole, MotionScheme, Spring, Transition,
};

use crate::theme::ActivePrism;

/// Converts a PRISM transition to a GPUI animation.
pub fn animation(transition: Transition) -> Animation {
    Animation::new(transition.duration.max(Duration::from_millis(1)))
        .with_easing(transition.easing())
}

/// The direction an appearing surface travels from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Edge {
    #[default]
    Bottom,
    Top,
    Leading,
    Trailing,
}

/// Animates `element` in with the language's Enter transition: a fade plus a
/// short slide (fade only under Reduce Motion). The animation runs once per
/// `id`; change the id to replay it.
pub fn appear<E>(element: E, id: impl Into<ElementId>, from: Edge, cx: &App) -> AnyElement
where
    E: IntoElement + Styled + 'static,
{
    appear_with(element, id, MotionRole::Enter, from, cx)
}

/// Like [`appear`] with an explicit motion role.
pub fn appear_with<E>(
    element: E,
    id: impl Into<ElementId>,
    role: MotionRole,
    from: Edge,
    cx: &App,
) -> AnyElement
where
    E: IntoElement + Styled + 'static,
{
    let scheme = cx.prism().motion();
    let transition = scheme.transition(role);
    if transition.is_instant() {
        return element.into_any_element();
    }
    let offset = if transition.spatial {
        scheme.enter_offset()
    } else {
        0.0
    };
    element
        .with_animation(id, animation(transition), move |el, t| {
            let d = px((1.0 - t) * offset);
            let el = el.opacity(t.clamp(0.0, 1.0));
            match from {
                Edge::Bottom => el.relative().top(d),
                Edge::Top => el.relative().top(-d),
                Edge::Leading => el.relative().left(-d),
                Edge::Trailing => el.relative().left(d),
            }
        })
        .into_any_element()
}

/// Like [`animated_value`], with the value's speed in units per second and
/// whether it is still moving.
pub fn animated_motion(
    window: &mut gpui_kit::Window,
    cx: &mut App,
    key: impl Into<ElementId>,
    target: f32,
    role: MotionRole,
) -> (f32, f32, bool) {
    let transition = cx.prism().transition(role);
    let state = window.use_keyed_state(key, cx, move |_, _| Animated::new(target));
    let now = std::time::Instant::now();
    let (value, velocity, settled) = state.update(cx, |a, _| {
        a.animate_to(target, transition, now);
        (a.value(now), a.velocity(now), a.is_settled(now))
    });
    if !settled {
        window.request_animation_frame();
    }
    (value, velocity, !settled)
}

/// A retargetable animated scalar kept in element state.
///
/// Returns the current value for `target`, animating with the role's
/// transition whenever `target` changes, and requests frames only while the
/// animation runs (no work at rest).
pub fn animated_value(
    window: &mut gpui_kit::Window,
    cx: &mut App,
    key: impl Into<ElementId>,
    target: f32,
    role: MotionRole,
) -> f32 {
    let transition = cx.prism().transition(role);
    let state = window.use_keyed_state(key, cx, move |_, _| Animated::new(target));
    let now = std::time::Instant::now();
    let (value, settled) = state.update(cx, |a, _| {
        a.animate_to(target, transition, now);
        (a.value(now), a.is_settled(now))
    });
    if !settled {
        window.request_animation_frame();
    }
    value
}
