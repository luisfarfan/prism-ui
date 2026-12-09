//! In-window native glass through gpui-fast's public window composition.
//!
//! The window's root scene draws on GPUI's base surface. A native surface
//! holding an `NSGlassEffectView` is stacked above it, and a dedicated GPUI
//! surface above that receives the floating element's own content. The glass
//! therefore samples — and refracts — the app's pixels beneath it, while its
//! content stays crisp above it. Official GPUI only; no renderer changes.
//!
//! Only compiled for macOS with the `gpui-fast` backend: gpui-pre has no
//! composition API.

use std::cell::Cell;

use anyhow::Context as _;
use gpui_kit::{
    Bounds, CompositionSurfaceId, DevicePixels, Pixels, Window, WindowCompositionSurface, point,
    size,
};
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::NSView;
use objc2_foundation::{NSPoint, NSRect, NSSize};

use crate::backdrop::BackdropKind;
use crate::macos::BackdropView;

/// Extra space around the glass inside its clipping host so the glass's own
/// edge highlight and shadow are not cut into a square.
const MARGIN: f32 = 24.0;

/// A native material (glass or vibrancy) composited between GPUI layers of
/// one window.
///
/// On gpui-fast, a window that composes presents `NativeView`s on their own
/// layers above the base GPUI surface, so content painted after a
/// `NativeView` would end up *under* it. PRISM therefore hosts every native
/// material through this type on gpui-fast: the material's content is
/// painted on its own GPUI surface above it.
pub struct CompositedBackdrop {
    native: WindowCompositionSurface,
    content: WindowCompositionSurface,
    host: Retained<NSView>,
    view: BackdropView,
    kind: Cell<BackdropKind>,
}

impl CompositedBackdrop {
    /// Enables composition on `window` and creates a glass surface plus a
    /// GPUI content surface above it.
    ///
    /// # Errors
    ///
    /// Fails when composition or `NSGlassEffectView` is unavailable.
    pub fn new(kind: BackdropKind, window: &mut Window) -> anyhow::Result<Self> {
        MainThreadMarker::new().context("native materials need the main thread")?;
        let view = BackdropView::new(kind)?;
        let composition = window.enable_window_composition()?;
        let native = composition.create_native_surface()?;
        let content = composition.create_gpui_surface(None)?;
        composition.place_above(content.id(), native.id())?;
        let handle = native.platform_surface()?.platform_handle()?;
        let ptr = *handle
            .downcast::<usize>()
            .map_err(|_| anyhow::anyhow!("composition handle is not an NSView pointer"))?;
        anyhow::ensure!(ptr != 0, "composition handle is null");
        // SAFETY: on macOS `platform_handle` returns the native surface's
        // live container `NSView` (documented in gpui-fast). We retain it and
        // only add one subview to it, on the main thread.
        let host: Retained<NSView> = unsafe {
            Retained::retain(ptr as *mut NSView).context("composition host view is gone")?
        };
        host.addSubview(view.view());
        Ok(Self {
            native,
            content,
            host,
            view,
            kind: Cell::new(kind),
        })
    }

    /// The GPUI surface the floating element's content must be painted on
    /// (`Window::with_composition_surface`), above the glass.
    pub fn content_surface(&self) -> CompositionSurfaceId {
        self.content.id()
    }

    /// Updates material properties (cheap when unchanged). A kind of a
    /// different AppKit class is ignored, as with `NativeBackdrop`.
    pub fn configure(&self, kind: BackdropKind, radius: f32) {
        if self.view.configure(kind, radius) {
            self.kind.set(kind);
        }
    }

    /// The kind last applied.
    pub fn kind(&self) -> BackdropKind {
        self.kind.get()
    }

    /// Forces light/dark (`None` follows the window).
    pub fn set_appearance(&self, dark: Option<bool>) {
        self.view.set_appearance(dark);
    }

    /// Places the glass at `bounds`, clipped to `clip`, both in window
    /// coordinates. Call from the element's prepaint, every frame.
    pub fn set_frame(&self, bounds: Bounds<Pixels>, clip: Bounds<Pixels>, window: &Window) {
        let scale = window.scale_factor();
        let margin = gpui_kit::px(MARGIN);
        let grown = Bounds::new(
            bounds.origin - point(margin, margin),
            bounds.size + size(margin * 2.0, margin * 2.0),
        );
        let host = grown.intersect(&clip);
        let platform = match self.native.platform_surface() {
            Ok(p) => p,
            Err(_) => return,
        };
        if host.is_empty() {
            let _ = platform.set_visible(false);
            return;
        }
        let _ = platform.set_visible(true);
        let device = |v: Pixels| DevicePixels((v.as_f32() * scale).round() as i32);
        let _ = platform.set_bounds(Bounds::new(
            point(device(host.origin.x), device(host.origin.y)),
            size(device(host.size.width), device(host.size.height)),
        ));
        // The glass keeps its true geometry inside the clipping host.
        let x = f64::from((bounds.origin.x - host.origin.x).as_f32());
        let top = f64::from((bounds.origin.y - host.origin.y).as_f32());
        let w = f64::from(bounds.size.width.as_f32());
        let h = f64::from(bounds.size.height.as_f32());
        let y = if self.host.isFlipped() {
            top
        } else {
            f64::from(host.size.height.as_f32()) - top - h
        };
        let frame = NSRect::new(NSPoint::new(x, y), NSSize::new(w, h));
        let view = self.view.view();
        if view.frame() != frame {
            view.setFrame(frame);
        }
    }

    /// Hides the glass (used when the element is not painted this frame).
    pub fn hide(&self) {
        if let Ok(platform) = self.native.platform_surface() {
            let _ = platform.set_visible(false);
        }
    }
}

impl Drop for CompositedBackdrop {
    fn drop(&mut self) {
        // The composition tree keeps the (now invisible, empty) surface until
        // the window closes: removing it needs the window, which is not
        // reachable from `Drop`. Surfaces are created once per element.
        self.view.view().removeFromSuperview();
        self.hide();
    }
}
