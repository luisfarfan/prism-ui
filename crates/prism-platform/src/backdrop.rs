//! Native backdrop hosting: a platform material view composited beneath
//! GPUI content through GPUI's public `NativeView` API.

use gpui_kit::{App, NativeView, Window};

/// The two AppKit Liquid Glass variants.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GlassStyle {
    /// `NSGlassEffectViewStyle::Regular`: legible, adaptive glass.
    #[default]
    Regular,
    /// `NSGlassEffectViewStyle::Clear`: highly transparent glass for media-rich
    /// backgrounds; needs a dimming layer behind text to stay legible.
    Clear,
}

/// The `NSVisualEffectView` materials PRISM maps its surfaces onto.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum VibrancyMaterial {
    #[default]
    Sidebar,
    Titlebar,
    HeaderView,
    Menu,
    Popover,
    Sheet,
    WindowBackground,
    HudWindow,
    UnderWindowBackground,
}

/// What a [`NativeBackdrop`] shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BackdropKind {
    /// Real Liquid Glass (`NSGlassEffectView`, macOS 26+).
    Glass {
        style: GlassStyle,
        /// Optional sRGB tint `[r, g, b, a]`.
        tint: Option<[f32; 4]>,
    },
    /// Behind-window vibrancy (`NSVisualEffectView`, macOS 10.10+).
    Vibrancy {
        material: VibrancyMaterial,
        emphasized: bool,
    },
}

impl BackdropKind {
    /// Whether switching between `self` and `other` needs a different native
    /// view class (and therefore a new backdrop).
    pub fn same_class(&self, other: &Self) -> bool {
        matches!(
            (self, other),
            (BackdropKind::Glass { .. }, BackdropKind::Glass { .. })
                | (BackdropKind::Vibrancy { .. }, BackdropKind::Vibrancy { .. })
        )
    }
}

/// A native material view hosted beneath a GPUI window's content.
///
/// GPUI erases what was painted earlier inside the element's bounds and
/// composites the platform view there; everything painted afterwards (the
/// surface's children) draws on top. The material therefore refracts what is
/// **behind the window** (desktop, other windows), never GPUI pixels of the
/// same window: GPUI renders a whole window into one Metal layer, and PRISM
/// does not modify the renderer.
///
/// Drop the last clone to detach the view. Create it once per surface and
/// keep it in element state (see `prism-components`).
#[derive(Clone)]
pub struct NativeBackdrop {
    view: NativeView,
    #[cfg(target_os = "macos")]
    inner: std::rc::Rc<crate::macos::BackdropView>,
    kind: std::rc::Rc<std::cell::Cell<BackdropKind>>,
}

impl NativeBackdrop {
    /// Creates and attaches a native backdrop to `window`.
    ///
    /// # Errors
    ///
    /// Fails when the platform has no native implementation of `kind`
    /// (any OS but macOS, macOS < 26 for glass, a headless window, or a GPUI
    /// platform that cannot host native views).
    pub fn new(kind: BackdropKind, window: &mut Window, cx: &mut App) -> anyhow::Result<Self> {
        #[cfg(target_os = "macos")]
        {
            let inner = crate::macos::BackdropView::new(kind)?;
            let ptr = inner.ns_view_ptr();
            // SAFETY: `ptr` is a freshly created, retained NSView that is not
            // in any view hierarchy. GPUI retains it and owns its frame,
            // visibility and ordering; `BackdropView` only changes material
            // properties (style, tint, corner radius), never geometry.
            let view = unsafe { NativeView::new(ptr, window, cx)? };
            Ok(Self {
                view,
                inner: std::rc::Rc::new(inner),
                kind: std::rc::Rc::new(std::cell::Cell::new(kind)),
            })
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = (kind, window, cx);
            anyhow::bail!("native backdrops are only implemented on macOS")
        }
    }

    /// Updates material properties. Cheap when nothing changed: AppKit is
    /// only touched for properties that differ from the last call.
    ///
    /// A kind backed by a different AppKit class (glass vs vibrancy) cannot be
    /// applied in place: it is ignored and [`kind`](Self::kind) keeps
    /// reporting the previous kind. Create a new backdrop instead.
    pub fn configure(&self, kind: BackdropKind, corner_radius: f32) {
        #[cfg(target_os = "macos")]
        if self.inner.configure(kind, corner_radius) {
            self.kind.set(kind);
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = corner_radius;
            self.kind.set(kind);
        }
    }

    /// Forces the material's light/dark appearance (`None` follows the
    /// window). PRISM sets this from its resolved appearance so native
    /// materials match app content when the app overrides the system mode.
    pub fn set_appearance(&self, dark: Option<bool>) {
        #[cfg(target_os = "macos")]
        self.inner.set_appearance(dark);
        #[cfg(not(target_os = "macos"))]
        let _ = dark;
    }

    /// The kind this backdrop was last configured with.
    pub fn kind(&self) -> BackdropKind {
        self.kind.get()
    }

    /// The GPUI element handle. Render it as the first child of the surface,
    /// absolutely positioned to fill it, so content paints over it.
    pub fn view(&self) -> NativeView {
        self.view.clone()
    }
}
