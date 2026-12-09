//! AppKit adapters. Public APIs only: `NSGlassEffectView` (macOS 26),
//! `NSVisualEffectView`, `NSWorkspace` accessibility queries and
//! `NSColor.controlAccentColor`.
//!
//! The glass hosting approach was informed by gpui-macos
//! (<https://github.com/Rhein-Industries/gpui-macos>, MIT), which places an
//! `NSGlassEffectView` beneath GPUI's renderer view. PRISM instead hands the
//! view to GPUI's own `NativeView` compositor (gpui-pre 0.3.16+), which
//! erases GPUI pixels in the element's bounds, applies the content mask and
//! routes hit testing, so ancestors no longer have to stay transparent.

use std::cell::Cell;
use std::ffi::c_void;
use std::ptr::NonNull;

use anyhow::{Context as _, bail};
use objc2::rc::Retained;
use objc2::runtime::AnyClass;
use objc2::{MainThreadMarker, msg_send};
use objc2_app_kit::{
    NSColor, NSColorSpace, NSGlassEffectView, NSGlassEffectViewStyle, NSView,
    NSVisualEffectBlendingMode, NSVisualEffectMaterial, NSVisualEffectState, NSVisualEffectView,
    NSWorkspace,
};
use objc2_foundation::NSProcessInfo;

use crate::backdrop::{BackdropKind, GlassStyle, VibrancyMaterial};
use crate::caps::{AccessibilityPreferences, Capabilities, OsVersion, WindowBackdropSupport};

fn os_version() -> OsVersion {
    let v = NSProcessInfo::processInfo().operatingSystemVersion();
    OsVersion::new(
        v.majorVersion.max(0) as u32,
        v.minorVersion.max(0) as u32,
        v.patchVersion.max(0) as u32,
    )
}

fn glass_class_available() -> bool {
    AnyClass::get(c"NSGlassEffectView").is_some()
}

pub(crate) fn detect() -> Capabilities {
    let version = os_version();
    let on_main = MainThreadMarker::new().is_some();
    let workspace = NSWorkspace::sharedWorkspace();
    let accessibility = AccessibilityPreferences {
        reduce_transparency: workspace.accessibilityDisplayShouldReduceTransparency(),
        reduce_motion: workspace.accessibilityDisplayShouldReduceMotion(),
        increase_contrast: workspace.accessibilityDisplayShouldIncreaseContrast(),
    };
    let accent = NSColor::controlAccentColor()
        .colorUsingColorSpace(&NSColorSpace::sRGBColorSpace())
        .map(|c| {
            [
                c.redComponent() as f32,
                c.greenComponent() as f32,
                c.blueComponent() as f32,
                c.alphaComponent() as f32,
            ]
        });
    Capabilities {
        os: crate::Os::MacOs,
        os_version: Some(version),
        arch: std::env::consts::ARCH,
        liquid_glass: on_main && glass_class_available(),
        vibrancy: on_main,
        // gpui-pre 0.3.16 composites NSViews beneath content on macOS.
        native_view_hosting: on_main,
        overlay_windows: on_main,
        window_composition: on_main && cfg!(feature = "gpui-fast"),
        backend: crate::Backend::current(),
        sf_symbols: true,
        window_backdrop: WindowBackdropSupport {
            blurred: true,
            mica: false,
            mica_alt: false,
            transparent: true,
        },
        linux_session: None,
        accessibility,
        accent_color: accent,
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Applied {
    kind: BackdropKind,
    radius: f64,
}

/// The NSView handed to GPUI, plus the cached material state.
pub(crate) struct BackdropView {
    view: Retained<NSView>,
    glass: Option<Retained<NSGlassEffectView>>,
    vibrancy: Option<Retained<NSVisualEffectView>>,
    applied: Cell<Option<Applied>>,
    appearance: Cell<Option<Option<bool>>>,
}

impl BackdropView {
    pub(crate) fn new(kind: BackdropKind) -> anyhow::Result<Self> {
        let mtm = MainThreadMarker::new().context("native backdrops need the main thread")?;
        let this = match kind {
            BackdropKind::Glass { .. } => {
                if !glass_class_available() {
                    bail!("NSGlassEffectView requires macOS 26 or newer");
                }
                let glass = NSGlassEffectView::new(mtm);
                // Apple's documented relationship: content goes in
                // `contentView`. GPUI content is drawn above in its own
                // layer, so the glass hosts an empty content view.
                glass.setContentView(Some(&NSView::new(mtm)));
                let view: Retained<NSView> = Retained::into_super(glass.clone());
                Self {
                    view,
                    glass: Some(glass),
                    vibrancy: None,
                    applied: Cell::new(None),
                    appearance: Cell::new(None),
                }
            }
            BackdropKind::Vibrancy { .. } => {
                let effect = NSVisualEffectView::new(mtm);
                effect.setBlendingMode(NSVisualEffectBlendingMode::BehindWindow);
                effect.setState(NSVisualEffectState::FollowsWindowActiveState);
                effect.setWantsLayer(true);
                let view: Retained<NSView> = Retained::into_super(effect.clone());
                Self {
                    view,
                    glass: None,
                    vibrancy: Some(effect),
                    applied: Cell::new(None),
                    appearance: Cell::new(None),
                }
            }
        };
        let _ = this.configure(kind, 0.0);
        Ok(this)
    }

    /// Forces the material's appearance: `Some(true)` dark, `Some(false)`
    /// light, `None` inherit from the window (system appearance). Needed when
    /// the app's color mode differs from the system's, or native glass would
    /// render dark under light content (or vice versa).
    pub(crate) fn set_appearance(&self, dark: Option<bool>) {
        if self.appearance.get() == Some(dark) {
            return;
        }
        apply_appearance(&self.view, dark);
        self.appearance.set(Some(dark));
    }

    #[cfg_attr(not(feature = "gpui-fast"), allow(dead_code))]
    pub(crate) fn view(&self) -> &NSView {
        &self.view
    }

    pub(crate) fn ns_view_ptr(&self) -> NonNull<c_void> {
        NonNull::from(&*self.view).cast()
    }

    /// Applies `kind`; returns `false` (changing nothing) when `kind` needs a
    /// different AppKit class than this view was created with.
    pub(crate) fn configure(&self, kind: BackdropKind, radius: f32) -> bool {
        let radius = if radius.is_finite() {
            f64::from(radius.max(0.0))
        } else {
            0.0
        };
        let next = Applied { kind, radius };
        let previous = self.applied.get();
        if previous == Some(next) {
            return true;
        }
        match (kind, &self.glass, &self.vibrancy) {
            (BackdropKind::Glass { style, tint }, Some(glass), _) => {
                let prev = previous.and_then(|p| match p.kind {
                    BackdropKind::Glass { style, tint } => Some((style, tint, p.radius)),
                    _ => None,
                });
                if prev.is_none_or(|(s, _, _)| s != style) {
                    glass.setStyle(match style {
                        GlassStyle::Regular => NSGlassEffectViewStyle::Regular,
                        GlassStyle::Clear => NSGlassEffectViewStyle::Clear,
                    });
                }
                if prev.is_none_or(|(_, t, _)| t != tint) {
                    let color = tint.map(ns_color);
                    glass.setTintColor(color.as_deref());
                }
                if prev.is_none_or(|(_, _, r)| r != radius) {
                    glass.setCornerRadius(radius);
                }
            }
            (
                BackdropKind::Vibrancy {
                    material,
                    emphasized,
                },
                _,
                Some(effect),
            ) => {
                effect.setMaterial(vibrancy_material(material));
                effect.setEmphasized(emphasized);
                if previous.is_none_or(|p| p.radius != radius) {
                    // SAFETY: `wantsLayer` was set at creation, so the view is
                    // layer-backed; `layer` returns its CALayer (or nil) and
                    // `setCornerRadius:` / `setMasksToBounds:` are public
                    // CALayer API called on the main thread.
                    unsafe {
                        let layer: *mut objc2::runtime::AnyObject = msg_send![&**effect, layer];
                        if let Some(layer) = layer.as_ref() {
                            let _: () = msg_send![layer, setCornerRadius: radius];
                            let _: () = msg_send![layer, setMasksToBounds: radius > 0.0];
                        }
                    }
                }
            }
            // A kind of a different class: the caller must create a new
            // backdrop. Keep the old state rather than half-applying.
            _ => return false,
        }
        self.applied.set(Some(next));
        true
    }
}

fn ns_color([r, g, b, a]: [f32; 4]) -> Retained<NSColor> {
    NSColor::colorWithSRGBRed_green_blue_alpha(
        f64::from(r),
        f64::from(g),
        f64::from(b),
        f64::from(a),
    )
}

fn vibrancy_material(material: VibrancyMaterial) -> NSVisualEffectMaterial {
    match material {
        VibrancyMaterial::Sidebar => NSVisualEffectMaterial::Sidebar,
        VibrancyMaterial::Titlebar => NSVisualEffectMaterial::Titlebar,
        VibrancyMaterial::HeaderView => NSVisualEffectMaterial::HeaderView,
        VibrancyMaterial::Menu => NSVisualEffectMaterial::Menu,
        VibrancyMaterial::Popover => NSVisualEffectMaterial::Popover,
        VibrancyMaterial::Sheet => NSVisualEffectMaterial::Sheet,
        VibrancyMaterial::WindowBackground => NSVisualEffectMaterial::WindowBackground,
        VibrancyMaterial::HudWindow => NSVisualEffectMaterial::HUDWindow,
        VibrancyMaterial::UnderWindowBackground => NSVisualEffectMaterial::UnderWindowBackground,
    }
}

/// The `NSWindow` behind a GPUI window, through its raw window handle.
fn ns_window(window: &gpui_kit::Window) -> anyhow::Result<Retained<objc2_app_kit::NSWindow>> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let handle = HasWindowHandle::window_handle(window)
        .map_err(|e| anyhow::anyhow!("window has no native handle: {e}"))?;
    let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
        bail!("not an AppKit window");
    };
    // SAFETY: an AppKit raw window handle holds the window's live content
    // NSView, valid while the GPUI window exists (it does for this call).
    let view: &NSView = unsafe { appkit.ns_view.cast::<NSView>().as_ref() };
    view.window()
        .context("the window's view is not in a window")
}

pub(crate) fn attach_child_window(
    parent: &gpui_kit::Window,
    child: &gpui_kit::Window,
) -> anyhow::Result<()> {
    MainThreadMarker::new().context("child windows need the main thread")?;
    let parent = ns_window(parent)?;
    let child = ns_window(child)?;
    // SAFETY: both are live NSWindows on the main thread; this is public
    // AppKit API that retains nothing beyond the parent/child relationship.
    unsafe { parent.addChildWindow_ordered(&child, objc2_app_kit::NSWindowOrderingMode::Above) };
    Ok(())
}

/// The maximum refresh rate of the screen `window` is on
/// (`-[NSScreen maximumFramesPerSecond]`).
pub(crate) fn display_refresh_hz(window: &gpui_kit::Window) -> Option<u32> {
    MainThreadMarker::new()?;
    let screen = ns_window(window).ok()?.screen()?;
    u32::try_from(screen.maximumFramesPerSecond()).ok()
}

pub(crate) fn detach_child_window(parent: &gpui_kit::Window, child: &gpui_kit::Window) {
    if let (Ok(parent), Ok(child)) = (ns_window(parent), ns_window(child)) {
        parent.removeChildWindow(&child);
    }
}

/// Forces a view's light/dark appearance (`None` inherits from the window).
pub(crate) fn apply_appearance(view: &NSView, dark: Option<bool>) {
    use objc2_app_kit::{
        NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua, NSAppearanceNameDarkAqua,
    };
    let appearance = dark.and_then(|dark| {
        // SAFETY: reading AppKit's immutable, always-initialized
        // appearance-name constants.
        let name = unsafe {
            if dark {
                NSAppearanceNameDarkAqua
            } else {
                NSAppearanceNameAqua
            }
        };
        NSAppearance::appearanceNamed(name)
    });
    view.setAppearance(appearance.as_deref());
}
