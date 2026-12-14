//! # prism-motion
//!
//! PRISM's motion vocabulary as pure math:
//!
//! - [`Spring`]: an analytic damped harmonic oscillator (no per-frame
//!   integration, so a spring is a deterministic easing function).
//! - [`CubicBezier`]: CSS/Material/Fluent timing curves.
//! - [`MotionScheme`]: maps semantic [`MotionRole`]s to [`Transition`]s per
//!   visual language, and applies the reduced-motion policy.
//! - [`Animated`]: a retargetable value driven by wall-clock time.
//!
//! GPUI adapters live in `prism-components` (`Transition::easing()` returns a
//! closure usable with `gpui::Animation::with_easing`).

use std::time::{Duration, Instant};

use prism_tokens::VisualLanguage;

/// A critically/under/over-damped spring from 0 to 1, parameterised like
/// SwiftUI: `response` is the period of the undamped oscillation in seconds,
/// `damping` the damping ratio (1.0 = critically damped, no overshoot).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    pub response: f32,
    pub damping: f32,
}

impl Spring {
    pub const fn new(response: f32, damping: f32) -> Self {
        Self { response, damping }
    }

    /// Quick, no overshoot. Hover and press feedback.
    pub const SNAPPY: Spring = Spring::new(0.22, 1.0);
    /// Apple's default interactive spring.
    pub const SMOOTH: Spring = Spring::new(0.38, 0.86);
    /// Visible overshoot for playful emphasis.
    pub const BOUNCY: Spring = Spring::new(0.5, 0.65);
    /// Material 3 Expressive "fast spatial".
    pub const EXPRESSIVE: Spring = Spring::new(0.42, 0.72);

    fn omega(&self) -> f32 {
        std::f32::consts::TAU / self.response.max(0.01)
    }

    /// Displacement-normalised position at `t` seconds (starts at 0, rests at 1).
    pub fn value(&self, t: f32) -> f32 {
        if t <= 0.0 {
            return 0.0;
        }
        let w0 = self.omega();
        let z = self.damping.max(0.0);
        if z < 1.0 {
            let wd = w0 * (1.0 - z * z).sqrt();
            let envelope = (-z * w0 * t).exp();
            1.0 - envelope * ((wd * t).cos() + (z * w0 / wd) * (wd * t).sin())
        } else if (z - 1.0).abs() < 1e-4 {
            1.0 - (1.0 + w0 * t) * (-w0 * t).exp()
        } else {
            let s = (z * z - 1.0).sqrt();
            let r1 = -w0 * (z - s);
            let r2 = -w0 * (z + s);
            1.0 - (r2 * (r1 * t).exp() - r1 * (r2 * t).exp()) / (r2 - r1)
        }
    }

    /// Position at `t` seconds when the spring starts with `velocity`, in
    /// distances to the target per second (negative: moving away from it).
    ///
    /// This is what makes an interrupted animation continue instead of
    /// stopping dead and starting again.
    pub fn value_from(&self, t: f32, velocity: f32) -> f32 {
        if t <= 0.0 {
            return 0.0;
        }
        let w0 = self.omega();
        let z = self.damping.max(0.0);
        // Response of the same oscillator to a unit initial velocity.
        let impulse = if z < 1.0 - 1e-4 {
            let wd = w0 * (1.0 - z * z).sqrt();
            (-z * w0 * t).exp() * (wd * t).sin() / wd
        } else if (z - 1.0).abs() <= 1e-4 {
            t * (-w0 * t).exp()
        } else {
            let s = (z * z - 1.0).sqrt();
            let r1 = -w0 * (z - s);
            let r2 = -w0 * (z + s);
            ((r1 * t).exp() - (r2 * t).exp()) / (r1 - r2)
        };
        self.value(t) + velocity * impulse
    }

    /// Time after which the spring stays within `epsilon` of rest.
    pub fn settle_time(&self, epsilon: f32) -> Duration {
        let mut last_outside = 0.0;
        let dt = 1.0 / 240.0;
        let mut t = 0.0;
        while t < 10.0 {
            if (self.value(t) - 1.0).abs() > epsilon {
                last_outside = t;
            }
            t += dt;
            // Past a long quiet window the spring has settled.
            if t - last_outside > self.response * 2.0 {
                break;
            }
        }
        Duration::from_secs_f32(last_outside + dt)
    }

    /// Whether the spring overshoots its target.
    pub fn overshoots(&self) -> bool {
        self.damping < 1.0
    }
}

/// A cubic Bézier timing curve with endpoints (0,0) and (1,1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CubicBezier {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
}

impl CubicBezier {
    pub const fn new(x1: f32, y1: f32, x2: f32, y2: f32) -> Self {
        Self { x1, y1, x2, y2 }
    }

    pub const LINEAR: CubicBezier = CubicBezier::new(0.0, 0.0, 1.0, 1.0);
    /// Material standard / Fluent "ease".
    pub const STANDARD: CubicBezier = CubicBezier::new(0.2, 0.0, 0.0, 1.0);
    pub const EMPHASIZED_DECELERATE: CubicBezier = CubicBezier::new(0.05, 0.7, 0.1, 1.0);
    pub const EMPHASIZED_ACCELERATE: CubicBezier = CubicBezier::new(0.3, 0.0, 0.8, 0.15);
    /// Fluent "fast out, slow in".
    pub const FLUENT_DECELERATE: CubicBezier = CubicBezier::new(0.1, 0.9, 0.2, 1.0);
    pub const EASE_IN_OUT: CubicBezier = CubicBezier::new(0.42, 0.0, 0.58, 1.0);

    fn sample(a1: f32, a2: f32, t: f32) -> f32 {
        let c = 3.0 * a1;
        let b = 3.0 * (a2 - a1) - c;
        let a = 1.0 - c - b;
        ((a * t + b) * t + c) * t
    }

    fn slope(a1: f32, a2: f32, t: f32) -> f32 {
        let c = 3.0 * a1;
        let b = 3.0 * (a2 - a1) - c;
        let a = 1.0 - c - b;
        (3.0 * a * t + 2.0 * b) * t + c
    }

    /// The curve's y for input progress `x` in `0..=1`.
    pub fn y(&self, x: f32) -> f32 {
        let x = x.clamp(0.0, 1.0);
        // Newton-Raphson, then bisection fallback.
        let mut t = x;
        for _ in 0..8 {
            let err = Self::sample(self.x1, self.x2, t) - x;
            if err.abs() < 1e-6 {
                return Self::sample(self.y1, self.y2, t);
            }
            let d = Self::slope(self.x1, self.x2, t);
            if d.abs() < 1e-6 {
                break;
            }
            t -= err / d;
        }
        let (mut lo, mut hi) = (0.0, 1.0);
        t = x;
        for _ in 0..32 {
            let v = Self::sample(self.x1, self.x2, t);
            if (v - x).abs() < 1e-6 {
                break;
            }
            if v < x {
                lo = t;
            } else {
                hi = t;
            }
            t = (lo + hi) * 0.5;
        }
        Self::sample(self.y1, self.y2, t)
    }
}

/// How progress maps to value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Curve {
    Bezier(CubicBezier),
    /// The spring is sampled over the transition's duration, which is its
    /// settle time.
    Spring(Spring),
}

/// A complete transition: a duration and a curve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transition {
    pub duration: Duration,
    pub curve: Curve,
    /// Whether the transition may move, scale or resize things. `false`
    /// under Reduce Motion: components must animate opacity/color only.
    pub spatial: bool,
}

impl Transition {
    pub const INSTANT: Transition = Transition {
        duration: Duration::ZERO,
        curve: Curve::Bezier(CubicBezier::LINEAR),
        spatial: false,
    };

    pub fn bezier(ms: u64, curve: CubicBezier) -> Self {
        Self {
            duration: Duration::from_millis(ms),
            curve: Curve::Bezier(curve),
            spatial: true,
        }
    }

    pub fn spring(spring: Spring) -> Self {
        Self {
            duration: spring.settle_time(0.002),
            curve: Curve::Spring(spring),
            spatial: true,
        }
    }

    /// Value at normalised progress `p` (`0..=1`). Springs may overshoot 1.
    pub fn sample(&self, p: f32) -> f32 {
        let p = p.clamp(0.0, 1.0);
        if p >= 1.0 {
            return 1.0;
        }
        match self.curve {
            Curve::Bezier(b) => b.y(p),
            Curve::Spring(s) => s.value(p * self.duration.as_secs_f32()),
        }
    }

    /// An easing closure for `gpui::Animation::with_easing`.
    pub fn easing(self) -> impl Fn(f32) -> f32 + 'static {
        move |p| self.sample(p)
    }

    pub fn is_instant(&self) -> bool {
        self.duration.is_zero()
    }
}

/// Semantic reasons to animate. Components ask for a role, never a curve.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MotionRole {
    /// Hover and press feedback, focus rings.
    Micro,
    /// Toggles, selection, value changes (switch knob, segmented indicator).
    StateChange,
    /// A surface appears (popover, toast, dialog).
    Enter,
    /// A surface disappears. Faster than Enter.
    Exit,
    /// Disclosure, accordion, sidebar expand.
    Expand,
    Collapse,
    /// Page / tab navigation.
    Navigate,
    /// Attention-drawing emphasis (badge pop, success).
    Emphasis,
}

impl MotionRole {
    pub const ALL: [MotionRole; 8] = [
        MotionRole::Micro,
        MotionRole::StateChange,
        MotionRole::Enter,
        MotionRole::Exit,
        MotionRole::Expand,
        MotionRole::Collapse,
        MotionRole::Navigate,
        MotionRole::Emphasis,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            MotionRole::Micro => "Micro",
            MotionRole::StateChange => "State change",
            MotionRole::Enter => "Enter",
            MotionRole::Exit => "Exit",
            MotionRole::Expand => "Expand",
            MotionRole::Collapse => "Collapse",
            MotionRole::Navigate => "Navigate",
            MotionRole::Emphasis => "Emphasis",
        }
    }
}

/// A repeating (looping) animation, as opposed to a one-shot transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Loop {
    /// One rotation of an activity spinner.
    Spinner,
    /// One sweep of an indeterminate progress bar.
    IndeterminateProgress,
    /// One pulse of a loading skeleton.
    Shimmer,
}

/// A language's motion personality plus the user's reduced-motion setting.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionScheme {
    pub language: VisualLanguage,
    pub reduce_motion: bool,
}

impl MotionScheme {
    pub const fn new(language: VisualLanguage, reduce_motion: bool) -> Self {
        Self {
            language,
            reduce_motion,
        }
    }

    /// The period of a repeating animation. Under Reduce Motion spinners
    /// slow down; progress sweeps and shimmers should not run at all (this
    /// still returns their nominal period).
    pub fn loop_period(&self, kind: Loop) -> Duration {
        Duration::from_millis(match kind {
            Loop::Spinner if self.reduce_motion => 2400,
            Loop::Spinner => 900,
            Loop::IndeterminateProgress => 1400,
            Loop::Shimmer => 1600,
        })
    }

    /// The transition for `role`.
    ///
    /// Under Reduce Motion every transition becomes a short, non-spatial
    /// cross-fade (or instant for micro-interactions), following Apple HIG
    /// and WCAG 2.3.3.
    pub fn transition(&self, role: MotionRole) -> Transition {
        if self.reduce_motion {
            return match role {
                MotionRole::Micro | MotionRole::StateChange => Transition::INSTANT,
                _ => Transition {
                    duration: Duration::from_millis(150),
                    curve: Curve::Bezier(CubicBezier::EASE_IN_OUT),
                    spatial: false,
                },
            };
        }
        use MotionRole as R;
        match self.language {
            VisualLanguage::LiquidGlass => match role {
                R::Micro => Transition::spring(Spring::SNAPPY),
                R::StateChange => Transition::spring(Spring::new(0.3, 0.82)),
                R::Enter | R::Expand | R::Navigate => Transition::spring(Spring::SMOOTH),
                R::Exit | R::Collapse => Transition::spring(Spring::new(0.26, 1.0)),
                R::Emphasis => Transition::spring(Spring::BOUNCY),
            },
            VisualLanguage::MaterialExpressive => match role {
                R::Micro => Transition::bezier(100, CubicBezier::STANDARD),
                R::StateChange => Transition::spring(Spring::EXPRESSIVE),
                R::Enter | R::Expand => Transition::spring(Spring::new(0.5, 0.7)),
                R::Navigate => Transition::bezier(450, CubicBezier::EMPHASIZED_DECELERATE),
                R::Exit | R::Collapse => {
                    Transition::bezier(200, CubicBezier::EMPHASIZED_ACCELERATE)
                }
                R::Emphasis => Transition::spring(Spring::new(0.55, 0.55)),
            },
            // Productivity: short, critically damped, never bouncy.
            VisualLanguage::Professional => match role {
                R::Micro => Transition::bezier(80, CubicBezier::STANDARD),
                R::StateChange => Transition::bezier(120, CubicBezier::STANDARD),
                R::Enter | R::Expand | R::Navigate => {
                    Transition::bezier(160, CubicBezier::FLUENT_DECELERATE)
                }
                R::Exit | R::Collapse => {
                    Transition::bezier(110, CubicBezier::EMPHASIZED_ACCELERATE)
                }
                R::Emphasis => Transition::bezier(200, CubicBezier::STANDARD),
            },
            VisualLanguage::Minimal => match role {
                R::Micro => Transition::bezier(100, CubicBezier::EASE_IN_OUT),
                R::StateChange => Transition::bezier(160, CubicBezier::EASE_IN_OUT),
                R::Enter | R::Expand | R::Navigate => {
                    Transition::bezier(200, CubicBezier::STANDARD)
                }
                R::Exit | R::Collapse => Transition::bezier(140, CubicBezier::EASE_IN_OUT),
                R::Emphasis => Transition::bezier(220, CubicBezier::STANDARD),
            },
        }
    }

    /// Distance in points that entering surfaces travel (0 under Reduce Motion).
    pub fn enter_offset(&self) -> f32 {
        if self.reduce_motion {
            return 0.0;
        }
        match self.language {
            VisualLanguage::LiquidGlass => 10.0,
            VisualLanguage::MaterialExpressive => 16.0,
            VisualLanguage::Professional => 4.0,
            VisualLanguage::Minimal => 6.0,
        }
    }
}

/// A value animated over wall-clock time, retargetable mid-flight.
///
/// ```
/// use prism_motion::{Animated, Transition, CubicBezier};
/// use std::time::{Duration, Instant};
///
/// let t0 = Instant::now();
/// let mut v = Animated::new(0.0);
/// v.animate_to(1.0, Transition::bezier(100, CubicBezier::LINEAR), t0);
/// assert!((v.value(t0 + Duration::from_millis(50)) - 0.5).abs() < 0.01);
/// assert!(v.is_settled(t0 + Duration::from_millis(100)));
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Animated {
    from: f32,
    to: f32,
    start: Option<Instant>,
    transition: Transition,
    /// Speed carried over from the interrupted animation, in distances to
    /// the new target per second. Springs only: a fixed curve has no notion
    /// of incoming speed.
    velocity: f32,
}

/// Carried speed is bounded so that reversing a tiny remaining distance
/// cannot fling a value far past its target.
const MAX_CARRIED_VELOCITY: f32 = 30.0;

impl Animated {
    pub fn new(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            start: None,
            transition: Transition::INSTANT,
            velocity: 0.0,
        }
    }

    pub fn target(&self) -> f32 {
        self.to
    }

    /// Units per second at `now`.
    pub fn velocity(&self, now: Instant) -> f32 {
        if self.is_settled(now) {
            return 0.0;
        }
        let dt = Duration::from_millis(1);
        (self.value(now + dt) - self.value(now)) / dt.as_secs_f32()
    }

    /// Starts animating from the current value toward `to`. A spring also
    /// takes over the current speed, so interrupting it is seamless.
    pub fn animate_to(&mut self, to: f32, transition: Transition, now: Instant) {
        if (to - self.to).abs() < f32::EPSILON {
            return;
        }
        let (from, speed) = (self.value(now), self.velocity(now));
        let distance = to - from;
        self.velocity = match transition.curve {
            Curve::Spring(_) if distance.abs() > 1e-4 => {
                (speed / distance).clamp(-MAX_CARRIED_VELOCITY, MAX_CARRIED_VELOCITY)
            }
            _ => 0.0,
        };
        self.from = from;
        self.to = to;
        self.transition = transition;
        self.start = (!transition.is_instant()).then_some(now);
    }

    /// Jumps to `value` without animation.
    pub fn set(&mut self, value: f32) {
        self.from = value;
        self.to = value;
        self.start = None;
        self.velocity = 0.0;
    }

    pub fn progress(&self, now: Instant) -> f32 {
        match self.start {
            None => 1.0,
            Some(start) => {
                let total = self.transition.duration.as_secs_f32();
                if total <= 0.0 {
                    1.0
                } else {
                    (now.saturating_duration_since(start).as_secs_f32() / total).min(1.0)
                }
            }
        }
    }

    pub fn value(&self, now: Instant) -> f32 {
        let p = self.progress(now);
        let k = match self.transition.curve {
            Curve::Spring(spring) if self.velocity != 0.0 && p < 1.0 => {
                spring.value_from(p * self.transition.duration.as_secs_f32(), self.velocity)
            }
            _ => self.transition.sample(p),
        };
        self.from + (self.to - self.from) * k
    }

    /// Whether the animation finished (callers stop requesting frames).
    pub fn is_settled(&self, now: Instant) -> bool {
        self.progress(now) >= 1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn springs_start_at_zero_and_settle_at_one() {
        for s in [
            Spring::SNAPPY,
            Spring::SMOOTH,
            Spring::BOUNCY,
            Spring::EXPRESSIVE,
            Spring::new(0.4, 1.6),
        ] {
            assert_eq!(s.value(0.0), 0.0);
            let settle = s.settle_time(0.002).as_secs_f32();
            assert!((s.value(settle + 0.05) - 1.0).abs() < 0.003, "{s:?}");
            assert!(settle < 3.0);
        }
    }

    #[test]
    fn overshoot_only_when_underdamped() {
        let max = |s: Spring| {
            (0..400)
                .map(|i| s.value(i as f32 / 200.0))
                .fold(0.0_f32, f32::max)
        };
        assert!(max(Spring::BOUNCY) > 1.02);
        assert!(max(Spring::SNAPPY) <= 1.0001);
        assert!(Spring::BOUNCY.overshoots() && !Spring::SNAPPY.overshoots());
    }

    #[test]
    fn bezier_endpoints_and_monotonic() {
        for b in [
            CubicBezier::STANDARD,
            CubicBezier::EASE_IN_OUT,
            CubicBezier::EMPHASIZED_DECELERATE,
        ] {
            assert!(b.y(0.0).abs() < 1e-4);
            assert!((b.y(1.0) - 1.0).abs() < 1e-4);
            let mut last = -1.0;
            for i in 0..=50 {
                let y = b.y(i as f32 / 50.0);
                assert!(y >= last - 1e-4);
                last = y;
            }
        }
        assert!((CubicBezier::LINEAR.y(0.3) - 0.3).abs() < 1e-4);
    }

    #[test]
    fn reduced_motion_is_non_spatial_and_short() {
        for language in VisualLanguage::ALL {
            let scheme = MotionScheme::new(language, true);
            for role in MotionRole::ALL {
                let t = scheme.transition(role);
                assert!(!t.spatial);
                assert!(t.duration <= Duration::from_millis(150));
            }
            assert_eq!(scheme.enter_offset(), 0.0);
        }
    }

    #[test]
    fn professional_is_fastest_and_never_bounces() {
        let pro = MotionScheme::new(VisualLanguage::Professional, false);
        let glass = MotionScheme::new(VisualLanguage::LiquidGlass, false);
        for role in MotionRole::ALL {
            let t = pro.transition(role);
            assert!(t.duration <= Duration::from_millis(400), "{role:?}");
            if let Curve::Spring(s) = t.curve {
                assert!(!s.overshoots());
            }
        }
        assert!(
            pro.transition(MotionRole::Enter).duration
                < glass.transition(MotionRole::Enter).duration
        );
    }

    /// Interrupting a spring keeps both its position and its speed, whether
    /// the new target is ahead or behind.
    #[test]
    fn interrupted_spring_is_continuous() {
        let t0 = Instant::now();
        let ms = |n| Duration::from_millis(n);
        for spring in [Spring::SNAPPY, Spring::SMOOTH, Spring::BOUNCY] {
            for next in [0.0, 2.0] {
                let mut v = Animated::new(0.0);
                v.animate_to(1.0, Transition::spring(spring), t0);
                let cut = t0 + ms(60);
                let (position, speed) = (v.value(cut), v.velocity(cut));
                assert!(speed > 0.5, "{spring:?} is moving");
                v.animate_to(next, Transition::spring(spring), cut);
                assert!((v.value(cut) - position).abs() < 1e-3);
                assert!(
                    (v.velocity(cut) - speed).abs() < speed * 0.15,
                    "{spring:?} -> {next}: {} then {}",
                    speed,
                    v.velocity(cut)
                );
                let end = cut + Transition::spring(spring).duration;
                assert!((v.value(end) - next).abs() < 1e-3);
                // No visible jump on the last frame either.
                assert!((v.value(end - ms(8)) - next).abs() < 0.02, "{spring:?}");
            }
        }
    }

    #[test]
    fn animated_retargets_from_current_value() {
        let t0 = Instant::now();
        let mut v = Animated::new(0.0);
        let lin = Transition::bezier(100, CubicBezier::LINEAR);
        v.animate_to(1.0, lin, t0);
        let mid = t0 + Duration::from_millis(50);
        v.animate_to(0.0, lin, mid);
        assert!((v.value(mid) - 0.5).abs() < 0.02);
        assert!(v.value(mid + Duration::from_millis(100)).abs() < 1e-4);
    }
}
