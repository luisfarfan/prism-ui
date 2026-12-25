//! The glass a knob turns into while it is held.
//!
//! At rest a switch knob or a segmented indicator is painted. Pressed, it
//! grows a little, becomes a native glass lens over its own track and
//! stretches with its speed; released, it springs back and is painted again.
//! A window shows one lens at a time, so the controls of a whole window
//! spend a single native material. Inside a glass surface, without window
//! composition, or under Reduce Transparency the knob stays painted and
//! only changes size.

use std::cell::RefCell;
use std::collections::HashMap;
use std::time::{Duration, Instant};

use gpui_kit::{
    App, Bounds, ElementId, Entity, EntityId, InteractiveElement, MouseButton, MouseUpEvent,
    ParentElement, Pixels, Point, Styled, Window, WindowId, canvas, div,
};
use prism_materials::{Material, Placement, Realization, SurfaceRole};
use prism_motion::MotionRole;
use prism_tokens::VisualLanguage;

use crate::motion::animated_value;
use crate::surface::Surface;
use crate::theme::ActivePrism;

/// A claim nobody renewed for this long belonged to a control that is gone.
const STALE: Duration = Duration::from_millis(500);

thread_local! {
    /// The control holding each window's lens, and when it last drew.
    static HOLDERS: RefCell<HashMap<WindowId, (EntityId, Instant)>> =
        RefCell::new(HashMap::new());
}

fn claim(window: WindowId, control: EntityId) -> bool {
    HOLDERS.with(|holders| {
        let mut holders = holders.borrow_mut();
        let now = Instant::now();
        match holders.get(&window) {
            Some((holder, seen)) if *holder != control && now.duration_since(*seen) < STALE => {
                false
            }
            _ => {
                holders.insert(window, (control, now));
                true
            }
        }
    })
}

fn release(window: WindowId, control: EntityId) {
    HOLDERS.with(|holders| {
        let mut holders = holders.borrow_mut();
        if holders
            .get(&window)
            .is_some_and(|(holder, _)| *holder == control)
        {
            holders.remove(&window);
        }
    });
}

/// Whether `bounds` lies over a native material of `window`: glass on glass
/// is not a lens.
fn over_material(window: WindowId, bounds: Bounds<Pixels>) -> bool {
    #[cfg(all(target_os = "macos", feature = "gpui-fast"))]
    {
        prism_platform::material_at(window, bounds)
    }
    #[cfg(not(all(target_os = "macos", feature = "gpui-fast")))]
    {
        let _ = (window, bounds);
        false
    }
}

/// How far along control `id`'s width a press began (0 to 1), while the
/// press lasts.
pub(crate) fn held_at(id: &ElementId, window: &mut Window, cx: &mut App) -> Option<f32> {
    let state = window.use_keyed_state((id.clone(), "knob-press"), cx, |_, _| KnobState::default());
    let state = state.read(cx);
    let (at, bounds) = (state.down_at.filter(|_| state.held)?, state.bounds?);
    Some(((at.x - bounds.origin.x) / bounds.size.width).clamp(0.0, 1.0))
}

#[derive(Default)]
struct KnobState {
    held: bool,
    /// Where the press began, while it lasts.
    down_at: Option<Point<Pixels>>,
    /// Where the control was last painted, in window coordinates.
    bounds: Option<Bounds<Pixels>>,
    /// Decided when a press begins and kept until the knob rests.
    glass: Option<bool>,
}

/// How a knob responds to being held, for one frame.
pub(crate) struct Knob {
    /// Points the knob grows on every side.
    pub grow: f32,
    /// Extra width as a share of the knob's own, from its speed.
    pub stretch: f32,
    /// The knob is a native lens this frame.
    pub glass: bool,
    state: Entity<KnobState>,
}

/// The press response of the knob of control `id`. `velocity` is the knob's
/// speed in whole travels per second and `moving` whether it is still
/// travelling; `lens` is false for a control that must stay painted.
pub(crate) fn knob(
    id: &ElementId,
    velocity: f32,
    moving: bool,
    lens: bool,
    window: &mut Window,
    cx: &mut App,
) -> Knob {
    let state = window.use_keyed_state((id.clone(), "knob-press"), cx, |_, _| KnobState::default());
    let glass_language = cx.prism().language() == VisualLanguage::LiquidGlass;
    let held = glass_language && state.read(cx).held;
    let press = animated_value(
        window,
        cx,
        (id.clone(), "knob-press-amount"),
        if held { 1.0 } else { 0.0 },
        MotionRole::Micro,
    );
    let geometry = cx.prism().tokens().geometry;
    let spatial = cx.prism().transition(MotionRole::Micro).spatial;
    let active = glass_language && (held || press.abs() > 0.01 || moving);
    let window_id = window.window_handle().window_id();
    let control = state.entity_id();
    let glass = if !active {
        if state.read(cx).glass.is_some() {
            state.update(cx, |state, _| state.glass = None);
            release(window_id, control);
        }
        false
    } else {
        let decided = state.read(cx).glass;
        let glass = decided.unwrap_or_else(|| {
            let native = matches!(
                lens_material(id.clone(), 0.0).resolution(cx).realization,
                Realization::NativeGlass { .. }
            );
            let glass = lens
                && native
                && state
                    .read(cx)
                    .bounds
                    .is_some_and(|bounds| !over_material(window_id, bounds))
                && claim(window_id, control);
            state.update(cx, |state, _| state.glass = Some(glass));
            glass
        });
        // Renewed every frame, so a control that goes away frees the lens.
        glass && claim(window_id, control)
    };
    Knob {
        grow: if spatial {
            geometry.knob_grow * press.clamp(0.0, 1.5)
        } else {
            0.0
        },
        stretch: if spatial && glass_language {
            geometry.knob_stretch * (velocity.abs() / geometry.knob_stretch_speed).min(1.0)
        } else {
            0.0
        },
        glass,
        state,
    }
}

impl Knob {
    /// Where the control was last painted, in window coordinates.
    pub(crate) fn bounds(&self, cx: &App) -> Option<Bounds<Pixels>> {
        self.state.read(cx).bounds
    }

    /// Ends the press, for a release the control itself never sees.
    pub(crate) fn lift(&self) -> impl Fn(&mut App) + 'static {
        let state = self.state.clone();
        move |cx| {
            state.update(cx, |state, cx| {
                if state.held {
                    state.held = false;
                    state.down_at = None;
                    cx.notify();
                }
            });
        }
    }

    /// Makes `control` report presses and where it is.
    pub(crate) fn track<E>(&self, control: E) -> E
    where
        E: InteractiveElement + ParentElement,
    {
        let (lift, lift_out) = (self.lift(), self.lift());
        let (state, pressed) = (self.state.clone(), self.state.clone());
        control
            .capture_any_mouse_down(move |event, _, cx| {
                pressed.update(cx, |state, cx| {
                    state.held = true;
                    state.down_at = Some(event.position);
                    cx.notify();
                });
            })
            .capture_any_mouse_up(move |_, _, cx| lift(cx))
            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| lift_out(cx))
            .child(
                canvas(
                    move |bounds, _, cx| {
                        state.update(cx, |state, _| state.bounds = Some(bounds));
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
    }
}

/// The lens itself: clear glass over the control's own track.
///
/// On gpui-fast a native surface hides the click targets behind it, so a
/// release over the lens never reaches the control. The lens therefore
/// carries its own target, above the glass, and reports the release through
/// `on_release`.
pub(crate) fn lens_surface(
    id: ElementId,
    radius: f32,
    on_release: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
) -> Surface {
    lens_material(id.clone(), radius).child(
        div()
            .id((id, "knob-lens-target"))
            .absolute()
            .inset_0()
            .on_mouse_up(MouseButton::Left, on_release),
    )
}

fn lens_material(id: ElementId, radius: f32) -> Surface {
    Surface::new((id, "knob-lens"), SurfaceRole::Hud)
        .material(Material::ClearGlass)
        .placement(Placement::Floating)
        .radius(radius)
        .elevation(0)
        .outline(false)
        .pointer_passthrough()
}
