//! # prism-platform
//!
//! The only PRISM crate that talks to operating-system APIs. It answers two
//! questions for the rest of the design system:
//!
//! 1. **What can this machine do?** [`Capabilities::detect`] reports the OS,
//!    its version, which native materials exist (Liquid Glass, vibrancy, Mica,
//!    compositor blur) and the user's accessibility preferences.
//! 2. **How do I show a native material?** [`NativeBackdrop`] hosts a real
//!    platform view (on macOS an `NSGlassEffectView` or `NSVisualEffectView`)
//!    beneath GPUI content through GPUI's public [`gpui_kit::NativeView`] API.
//!
//! Nothing here simulates a material. When a native implementation is not
//! available, [`NativeBackdrop::new`] returns an error and callers fall back
//! to an explicitly labelled realization (see `prism-materials`).
//!
//! All AppKit / Win32 / Linux specifics stay inside this crate.

mod backdrop;
mod caps;
#[cfg(all(target_os = "macos", feature = "gpui-fast"))]
mod composition;
#[cfg(target_os = "macos")]
mod macos;
mod observe;
mod process;
mod release_ledger;
mod symbols;
mod window;

pub use backdrop::{BackdropKind, GlassStyle, NativeBackdrop, VibrancyMaterial};
pub use caps::{
    AccessibilityPreferences, Backend, Capabilities, LinuxSession, Os, OsVersion,
    WindowBackdropSupport,
};
#[cfg(all(target_os = "macos", feature = "gpui-fast"))]
pub use composition::{CompositedBackdrop, CompositionStats, MAX_STACKED_LAYERS, material_at};
pub use observe::{SystemObserver, observe_system_changes};
pub use process::{ProcessSample, SystemConditions};
pub use symbols::{SymbolImage, sf_symbol};
pub use window::{attach_child_window, detach_child_window, display_refresh_hz};
