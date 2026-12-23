//! # PRISM UI
//!
//! A native, adaptive design system for [GPUI](https://www.gpui.rs) desktop
//! applications, built on GPUI Kit. One typed API, four visual languages
//! (Liquid Glass, Material Expressive, Professional, Minimal) and an Adaptive
//! Material Engine that uses real platform materials where they exist —
//! `NSGlassEffectView` on macOS 26+ — and honest fallbacks everywhere else.
//!
//! ```no_run
//! use prism_ui::prelude::*;
//!
//! struct Hello;
//! impl Render for Hello {
//!     fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
//!         AppShell::new().content(
//!             div().p(px(24.)).child(Text::title("Hello, PRISM")).child(Button::new("go", "Continue").primary()),
//!         )
//!     }
//! }
//!
//! fn main() {
//!     prism_ui::run(PrismSettings::default(), |cx| {
//!         prism_ui::open_window("Hello", size(720., 480.), cx, |_, cx| cx.new(|_| Hello));
//!     });
//! }
//! ```
//!
//! ## Crate map
//! - [`tokens`]: color science, palettes, schemes, type, spacing, geometry, elevation.
//! - [`motion`]: springs, curves and per-language motion schemes.
//! - [`materials`]: the Adaptive Material Engine (what a surface *becomes*).
//! - [`platform`]: capability detection and native backdrop hosting.
//! - [`components`]: the component catalog; also re-exported at the root.

pub use prism_components as components;
pub use prism_materials as materials;
pub use prism_motion as motion;
pub use prism_platform as platform;
pub use prism_tokens as tokens;

pub use prism_components::*;
pub use prism_materials::{
    Material, PerformancePolicy, Placement, Realization, Reason, Resolution, Samples, Strategy,
    SurfaceRole,
};
pub use prism_tokens::{ColorMode, ContrastLevel, Density, Rgba, VisualLanguage};

/// The GPUI framework, as re-exported by GPUI Kit.
pub use gpui_kit as gpui;

use gpui_kit::{App, Entity, Render, Size, TaskExt as _, Window};

/// Everything an application view usually needs.
pub mod prelude {
    pub use crate::components::collection::*;
    pub use crate::components::controls::*;
    pub use crate::components::display::*;
    pub use crate::components::engineering::*;
    pub use crate::components::forms::*;
    pub use crate::components::layout::*;
    pub use crate::components::media::*;
    pub use crate::components::motion::{
        Animated, CubicBezier, Edge, MotionRole, MotionScheme, Spring, Transition, animated_value,
        appear, appear_with,
    };
    pub use crate::components::navigation::*;
    pub use crate::components::overlays::*;
    pub use crate::components::shell::*;
    pub use crate::components::slider::*;
    pub use crate::components::{
        ActivePrism, CustomLanguage, Icon, IconName, NativeOverlay, OverlayOptions, Prism,
        PrismSettings, Side, Surface, Symbol, Text, TextRole, ToHsla, Tone, audited_text,
        code_spans, scroll_scope,
    };
    pub use crate::materials::{
        Material, PerformancePolicy, Placement, Realization, Resolution, SurfaceRole,
    };
    pub use crate::tokens::{ColorMode, ContrastLevel, Density, Rgba, VisualLanguage};
    pub use gpui_kit::prelude::*;
    pub use gpui_kit::{
        AnyElement, App, AppContext, Context, ElementId, Entity, InteractiveElement, IntoElement,
        ParentElement, Render, RenderOnce, SharedString, StatefulInteractiveElement, Styled,
        Window, div, px, relative, size,
    };
}

/// Initializes GPUI Kit and PRISM on an existing app context.
pub fn init(settings: PrismSettings, cx: &mut App) {
    gpui_kit::init(cx);
    Prism::init(settings, cx);
    prism_components::overlay_host::init(cx);
    Prism::observe_system_preferences(cx);
}

/// Runs a PRISM application: creates the GPUI app with the full Lucide icon
/// catalog (every [`IconName`] renders), initializes PRISM and calls `setup`.
///
/// Use [`run_with_assets`] to ship a smaller asset bundle.
pub fn run(settings: PrismSettings, setup: impl FnOnce(&mut App) + 'static) {
    run_with_assets(gpui_kit::assets::AllAssets, settings, setup)
}

/// Like [`run`] with an explicit asset source (for example
/// `gpui_kit::assets::Assets`, GPUI Kit's ~100-icon default set, or your own
/// bundle). Icons missing from the bundle render empty.
pub fn run_with_assets(
    assets: impl gpui_kit::AssetSource,
    settings: PrismSettings,
    setup: impl FnOnce(&mut App) + 'static,
) {
    gpui_kit::application().with_assets(assets).run(move |cx| {
        init(settings, cx);
        setup(cx);
    });
}

/// Opens a PRISM window (transparent title bar, material-engine background,
/// GPUI Kit root for dialogs/sheets/notifications) and keeps it in sync
/// with system appearance changes (immediately) and accessibility
/// preference changes (when the window is next activated).
pub fn open_window<V: Render + 'static>(
    title: &str,
    window_size: Size<f32>,
    cx: &mut App,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
) {
    let options = window_options(title, window_size, cx);
    open_window_with_options(options, cx, build);
}

/// [`open_window`] with explicit `WindowOptions` (start from
/// [`window_options`] to keep PRISM's title bar and background), e.g. to
/// pick a display or a size.
pub fn open_window_with_options<V: Render + 'static>(
    options: gpui_kit::WindowOptions,
    cx: &mut App,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
) {
    gpui_kit::open_window(options, cx, move |window, cx| {
        window
            .observe_window_appearance(|window, cx| Prism::sync_system(window, cx))
            .detach();
        Prism::sync_system(window, cx);
        let view = build(window, cx);
        // Accessibility settings (Reduce Transparency/Motion, Increase
        // Contrast) are changed in System Settings, i.e. while this app is in
        // the background: re-read them whenever the window becomes active.
        view.update(cx, |_, cx| {
            cx.observe_window_activation(window, |_, window, cx| Prism::sync_system(window, cx))
                .detach();
        });
        view
    })
    .detach_and_log_err(cx);
}
