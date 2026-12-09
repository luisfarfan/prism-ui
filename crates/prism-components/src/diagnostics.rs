//! Runtime material diagnostics: for every surface, what was **requested**,
//! what the engine **resolved**, and what was **rendered** (a native view
//! that actually exists, or a fallback after a native failure), plus every
//! native error instead of discarding it.
//!
//! Records live on the UI thread; GPUI renders on the main thread only.

use std::cell::RefCell;
use std::collections::VecDeque;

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

/// One surface's last frame.
#[derive(Clone, Debug)]
pub struct SurfaceRecord {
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

#[derive(Default)]
struct Registry {
    surfaces: VecDeque<SurfaceRecord>,
    errors: VecDeque<NativeError>,
}

thread_local! {
    static REGISTRY: RefCell<Registry> = RefCell::new(Registry::default());
}

pub(crate) fn record_surface(record: SurfaceRecord) {
    REGISTRY.with(|r| {
        let mut r = r.borrow_mut();
        if let Some(slot) = r.surfaces.iter_mut().find(|s| s.id == record.id) {
            *slot = record;
            return;
        }
        if r.surfaces.len() == MAX_SURFACES {
            r.surfaces.pop_front();
        }
        r.surfaces.push_back(record);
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

/// The last record of every surface rendered on this thread (most recently
/// first seen last).
pub fn surfaces() -> Vec<SurfaceRecord> {
    REGISTRY.with(|r| r.borrow().surfaces.iter().cloned().collect())
}

/// Native failures since start (bounded).
pub fn native_errors() -> Vec<NativeError> {
    REGISTRY.with(|r| r.borrow().errors.iter().cloned().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use prism_tokens::Rgba;

    #[test]
    fn records_replace_by_id_and_errors_are_kept() {
        let rec = |rendered| SurfaceRecord {
            id: "a".into(),
            role: SurfaceRole::Card,
            placement: Placement::Inline,
            requested: Material::Glass,
            resolved: Realization::Solid {
                fill: Rgba::new(0., 0., 0., 1.),
            },
            reason: Reason::AsRequested,
            rendered,
        };
        record_surface(rec(Rendered::Painted));
        record_surface(rec(Rendered::FellBack { error: "x".into() }));
        let all: Vec<_> = surfaces().into_iter().filter(|s| s.id == "a").collect();
        assert_eq!(all.len(), 1);
        assert!(matches!(all[0].rendered, Rendered::FellBack { .. }));
        report_native_error("test", &anyhow::anyhow!("boom"));
        assert!(native_errors().iter().any(|e| e.error == "boom"));
    }
}
