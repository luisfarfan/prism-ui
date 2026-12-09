//! Runtime material diagnostics: for every surface, what was **requested**,
//! what the engine **resolved**, and what was **rendered** (a native view
//! that actually exists, or a fallback after a native failure), plus every
//! native error instead of discarding it.
//!
//! Cost (0.3): surfaces are keyed by window and a hash of their element id,
//! so a lookup is O(1) and surfaces with the same id in two windows stay
//! apart. A record is written only when something about the surface
//! changed. Surfaces that resolve to a plain GPUI fill — the common case,
//! hundreds of cards in a list — are recorded only while *detailed*
//! diagnostics are on ([`set_detailed`], or `PRISM_DIAGNOSTICS=1`); native
//! materials and every fallback after a native failure are always
//! recorded, so failures stay observable at zero cost for the rest.
//!
//! Records live on the UI thread; GPUI renders on the main thread only.

use std::cell::{Cell, RefCell};
use std::collections::hash_map::Entry;
use std::collections::{HashMap, VecDeque};

use gpui_kit::{ElementId, WindowId};
use prism_materials::{Material, Placement, Realization, Reason, SurfaceRole};

/// What actually reached the screen for a surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rendered {
    /// A native view exists and is hosted: the realization is on screen.
    Native { view: &'static str },
    /// The engine resolved a native material but creating the view failed;
    /// PRISM painted an emulated fill instead. Carries the error.
    FellBack { error: String },
    /// A GPUI fill (translucent or solid), as resolved.
    Painted,
}

impl Rendered {
    pub fn label(&self) -> String {
        match self {
            Rendered::Native { view } => format!("native {view}"),
            Rendered::FellBack { error } => format!("fallback fill (native failed: {error})"),
            Rendered::Painted => "GPUI fill".into(),
        }
    }
}

/// One surface's last recorded state.
#[derive(Clone, Debug)]
pub struct SurfaceRecord {
    /// The window the surface is in.
    pub window: WindowId,
    pub id: String,
    pub role: SurfaceRole,
    pub placement: Placement,
    pub requested: Material,
    pub resolved: Realization,
    pub reason: Reason,
    pub rendered: Rendered,
}

/// A native call that failed, in the order it happened.
#[derive(Clone, Debug)]
pub struct NativeError {
    pub context: String,
    pub error: String,
}

const MAX_SURFACES: usize = 256;
const MAX_ERRORS: usize = 64;

type Key = (WindowId, u64);

#[derive(Default)]
struct Registry {
    surfaces: HashMap<Key, SurfaceRecord>,
    /// Insertion order, to evict the oldest record (one at a time) when
    /// the registry is full.
    order: VecDeque<Key>,
    /// Detailed records not kept because the registry was full.
    dropped: u64,
    errors: VecDeque<NativeError>,
}

thread_local! {
    static REGISTRY: RefCell<Registry> = RefCell::new(Registry::default());
    static DETAILED: Cell<bool> = Cell::new(
        std::env::var_os("PRISM_DIAGNOSTICS").is_some_and(|v| v != "0"),
    );
}

/// Turns detailed diagnostics (a record for every surface, GPUI fills
/// included) on or off. Native materials and fallbacks are always recorded.
pub fn set_detailed(on: bool) {
    DETAILED.with(|d| d.set(on));
}

/// Whether detailed diagnostics are on.
pub fn detailed() -> bool {
    DETAILED.with(Cell::get)
}

/// The state of a surface this frame, borrowed: nothing is allocated unless
/// it differs from the last record.
pub(crate) struct Observation<'a> {
    pub window: WindowId,
    /// Hash of the surface's global element id (see [`needs_record`]).
    pub key: u64,
    pub id: &'a ElementId,
    pub role: SurfaceRole,
    pub placement: Placement,
    pub requested: Material,
    pub resolved: Realization,
    pub reason: Reason,
    pub rendered: &'a Rendered,
}

/// Whether a surface rendered this way is recorded (so the caller computes
/// its global id only then).
pub(crate) fn needs_record(rendered: &Rendered) -> bool {
    !matches!(rendered, Rendered::Painted) || detailed()
}

pub(crate) fn record_surface(o: Observation<'_>) {
    if !needs_record(o.rendered) {
        return;
    }
    REGISTRY.with(|r| {
        let mut r = r.borrow_mut();
        let k = (o.window, o.key);
        let same = |s: &SurfaceRecord| {
            s.role == o.role
                && s.placement == o.placement
                && s.requested == o.requested
                && s.resolved == o.resolved
                && s.reason == o.reason
                && s.rendered == *o.rendered
        };
        let record = || SurfaceRecord {
            window: o.window,
            id: o.id.to_string(),
            role: o.role,
            placement: o.placement,
            requested: o.requested,
            resolved: o.resolved,
            reason: o.reason,
            rendered: o.rendered.clone(),
        };
        match r.surfaces.entry(k) {
            Entry::Occupied(mut e) => {
                if !same(e.get()) {
                    e.insert(record());
                }
            }
            Entry::Vacant(_) => {
                let painted = matches!(o.rendered, Rendered::Painted);
                if r.order.len() >= MAX_SURFACES {
                    if painted {
                        // Full: a GPUI fill never pushes out another record
                        // (with more surfaces than the bound this would
                        // churn every frame). Counted instead.
                        r.dropped += 1;
                        return;
                    }
                    // A native or failed surface evicts the oldest GPUI
                    // fill, or else the oldest record.
                    let victim = r
                        .order
                        .iter()
                        .position(|k| {
                            r.surfaces
                                .get(k)
                                .is_some_and(|s| matches!(s.rendered, Rendered::Painted))
                        })
                        .unwrap_or(0);
                    if let Some(old) = r.order.remove(victim) {
                        r.surfaces.remove(&old);
                    }
                }
                r.surfaces.insert(k, record());
                r.order.push_back(k);
            }
        }
    });
}

/// Logs a failed native call and keeps it for [`native_errors`].
pub fn report_native_error(context: &str, error: &anyhow::Error) {
    log::warn!("PRISM native {context} failed: {error:#}");
    REGISTRY.with(|r| {
        let mut r = r.borrow_mut();
        if r.errors.len() == MAX_ERRORS {
            r.errors.pop_front();
        }
        r.errors.push_back(NativeError {
            context: context.to_string(),
            error: format!("{error:#}"),
        });
    });
}

/// The last record of every recorded surface on this thread, oldest first
/// seen first (bounded to the 256 most recently first seen).
pub fn surfaces() -> Vec<SurfaceRecord> {
    REGISTRY.with(|r| {
        let r = r.borrow();
        r.order
            .iter()
            .filter_map(|k| r.surfaces.get(k).cloned())
            .collect()
    })
}

/// Forgets the records of `window` (call when it closes).
pub fn forget_window(window: WindowId) {
    REGISTRY.with(|r| {
        let mut r = r.borrow_mut();
        r.surfaces.retain(|(w, _), _| *w != window);
        r.order.retain(|(w, _)| *w != window);
    });
}

/// What PRISM holds in window compositions right now: composited
/// materials, the shared content layers they use, and surfaces of dropped
/// materials still waiting to be removed. All zero on gpui-pre, which does
/// not compose.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Composition {
    pub windows: usize,
    pub materials: usize,
    pub content_layers: usize,
    pub pending_release: usize,
}

/// See [`Composition`].
pub fn composition() -> Composition {
    #[cfg(all(target_os = "macos", feature = "gpui-fast"))]
    {
        let s = prism_platform::CompositionStats::current();
        Composition {
            windows: s.windows,
            materials: s.materials,
            content_layers: s.content_layers,
            pending_release: s.pending_release,
        }
    }
    #[cfg(not(all(target_os = "macos", feature = "gpui-fast")))]
    Composition::default()
}

/// In-window native materials `window` holds against its policy budget.
pub fn native_materials_held(window: WindowId) -> usize {
    crate::budget::held(window)
}

/// Native failures since start (bounded).
pub fn native_errors() -> Vec<NativeError> {
    REGISTRY.with(|r| r.borrow().errors.iter().cloned().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use prism_tokens::Rgba;
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    fn observe(window: WindowId, id: &ElementId, rendered: &Rendered) {
        let mut h = DefaultHasher::new();
        id.hash(&mut h);
        record_surface(Observation {
            window,
            key: h.finish(),
            id,
            role: SurfaceRole::Card,
            placement: Placement::Inline,
            requested: Material::Glass,
            resolved: Realization::Solid {
                fill: Rgba::new(0., 0., 0., 1.),
            },
            reason: Reason::AsRequested,
            rendered,
        });
    }

    #[test]
    fn records_replace_by_window_and_id_and_errors_are_kept() {
        let w1 = WindowId::from(1u64);
        let w2 = WindowId::from(2u64);
        let id = ElementId::from("a");
        set_detailed(true);
        observe(w1, &id, &Rendered::Painted);
        observe(w1, &id, &Rendered::FellBack { error: "x".into() });
        observe(w2, &id, &Rendered::Painted);
        let all: Vec<_> = surfaces().into_iter().filter(|s| s.id == "a").collect();
        assert_eq!(all.len(), 2, "same id in two windows stays apart");
        assert!(matches!(all[0].rendered, Rendered::FellBack { .. }));
        report_native_error("test", &anyhow::anyhow!("boom"));
        assert!(native_errors().iter().any(|e| e.error == "boom"));
        forget_window(w2);
        assert_eq!(surfaces().iter().filter(|s| s.id == "a").count(), 1);
    }

    #[test]
    fn painted_surfaces_cost_nothing_unless_detailed() {
        set_detailed(false);
        let w = WindowId::from(7u64);
        observe(w, &ElementId::from("quiet"), &Rendered::Painted);
        assert!(!surfaces().iter().any(|s| s.id == "quiet"));
        // Failures are always recorded.
        observe(
            w,
            &ElementId::from("loud"),
            &Rendered::FellBack { error: "e".into() },
        );
        assert!(surfaces().iter().any(|s| s.id == "loud"));
    }

    #[test]
    fn full_registry_keeps_native_records_and_never_churns() {
        set_detailed(true);
        let w = WindowId::from(9u64);
        observe(
            w,
            &ElementId::from("chrome"),
            &Rendered::FellBack { error: "e".into() },
        );
        for i in 0..MAX_SURFACES + 10 {
            observe(w, &ElementId::from(("bulk", i)), &Rendered::Painted);
        }
        assert!(surfaces().len() <= MAX_SURFACES);
        assert!(
            surfaces().iter().any(|s| s.id == "chrome"),
            "fills never evict a native or failed surface"
        );
        observe(
            w,
            &ElementId::from("late"),
            &Rendered::FellBack { error: "e".into() },
        );
        assert!(
            surfaces().iter().any(|s| s.id == "late"),
            "a failure evicts a fill"
        );
        assert!(surfaces().len() <= MAX_SURFACES);
    }
}
