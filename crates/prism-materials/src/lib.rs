//! # prism-materials
//!
//! The Adaptive Material Engine. Components declare *what* a surface is
//! ([`Material`] + [`SurfaceRole`] + [`Placement`]); the engine decides *how*
//! it is realized on this machine ([`Realization`]) and *why*
//! ([`Reason`]), so diagnostics can always tell the truth.
//!
//! Three strategies exist, and each realization belongs to exactly one
//! ([`Strategy`]):
//! - **Native Glass**: Apple's own materials (`NSGlassEffectView`,
//!   `NSVisualEffectView`) through public AppKit API.
//! - **Rendered Glass**: blur/refraction computed by the GPUI renderer. No
//!   official GPUI backend exposes a backdrop primitive, so the engine never
//!   produces it today (see `docs/adr/0011-material-strategies.md`).
//! - **Portable**: GPUI-painted translucent or solid fills, everywhere.
//!
//! Honesty rules enforced here (and tested):
//! - Only [`Realization::NativeGlass`] is reported as Liquid Glass, and it
//!   always says what it samples ([`Samples`]): what is behind the window, or
//!   the app's own pixels.
//! - A floating surface drawn *inside* the window's GPUI layer
//!   ([`Placement::Overlay`]) never gets native glass: a native view beneath
//!   it could only show the desktop. Hosted in its own child window
//!   ([`Placement::OverlayWindow`]) or between composition layers
//!   ([`Placement::Floating`] on gpui-fast) it samples app content and does.
//! - Reduce Transparency always wins and yields an opaque surface.
//!
//! A [`PerformancePolicy`] (Balanced by default) decides where native
//! materials are worth their cost. Its decisions are deterministic, carry
//! their own [`Reason`] and are therefore visible in diagnostics; the
//! policy never changes a material silently (ADR 0015).

use prism_platform::{BackdropKind, Capabilities, GlassStyle, Os, VibrancyMaterial};
use prism_tokens::{Rgba, SemanticColors, VisualLanguage};

/// The semantic material a surface asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Material {
    /// Liquid Glass, regular variant.
    Glass,
    /// Liquid Glass, clear variant (media-rich backgrounds).
    ClearGlass,
    /// System vibrancy (blurred, desaturated backdrop).
    Vibrant,
    /// A translucent fill. Always emulated, never native.
    Translucent,
    /// An opaque fill.
    Solid,
}

impl Material {
    pub const ALL: [Material; 5] = [
        Material::Glass,
        Material::ClearGlass,
        Material::Vibrant,
        Material::Translucent,
        Material::Solid,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Material::Glass => "Glass",
            Material::ClearGlass => "Clear Glass",
            Material::Vibrant => "Vibrant",
            Material::Translucent => "Translucent",
            Material::Solid => "Solid",
        }
    }
}

/// What the surface is, which decides fallbacks and default materials.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SurfaceRole {
    Window,
    Sidebar,
    Toolbar,
    Inspector,
    Content,
    Card,
    Popover,
    Menu,
    Dialog,
    Sheet,
    Tooltip,
    Hud,
}

impl SurfaceRole {
    pub const ALL: [SurfaceRole; 12] = [
        SurfaceRole::Window,
        SurfaceRole::Sidebar,
        SurfaceRole::Toolbar,
        SurfaceRole::Inspector,
        SurfaceRole::Content,
        SurfaceRole::Card,
        SurfaceRole::Popover,
        SurfaceRole::Menu,
        SurfaceRole::Dialog,
        SurfaceRole::Sheet,
        SurfaceRole::Tooltip,
        SurfaceRole::Hud,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            SurfaceRole::Window => "Window",
            SurfaceRole::Sidebar => "Sidebar",
            SurfaceRole::Toolbar => "Toolbar",
            SurfaceRole::Inspector => "Inspector",
            SurfaceRole::Content => "Content",
            SurfaceRole::Card => "Card",
            SurfaceRole::Popover => "Popover",
            SurfaceRole::Menu => "Menu",
            SurfaceRole::Dialog => "Dialog",
            SurfaceRole::Sheet => "Sheet",
            SurfaceRole::Tooltip => "Tooltip",
            SurfaceRole::Hud => "HUD",
        }
    }

    /// Where such a surface normally sits.
    pub const fn default_placement(self) -> Placement {
        match self {
            SurfaceRole::Window
            | SurfaceRole::Sidebar
            | SurfaceRole::Toolbar
            | SurfaceRole::Inspector => Placement::Anchored,
            SurfaceRole::Content | SurfaceRole::Card => Placement::Inline,
            SurfaceRole::Popover
            | SurfaceRole::Menu
            | SurfaceRole::Dialog
            | SurfaceRole::Sheet
            | SurfaceRole::Tooltip
            | SurfaceRole::Hud => Placement::Overlay,
        }
    }

    fn vibrancy(self) -> VibrancyMaterial {
        match self {
            SurfaceRole::Window | SurfaceRole::Content | SurfaceRole::Card => {
                VibrancyMaterial::UnderWindowBackground
            }
            SurfaceRole::Sidebar | SurfaceRole::Inspector => VibrancyMaterial::Sidebar,
            SurfaceRole::Toolbar => VibrancyMaterial::Titlebar,
            SurfaceRole::Popover => VibrancyMaterial::Popover,
            SurfaceRole::Menu => VibrancyMaterial::Menu,
            SurfaceRole::Dialog | SurfaceRole::Sheet => VibrancyMaterial::Sheet,
            SurfaceRole::Tooltip | SurfaceRole::Hud => VibrancyMaterial::HudWindow,
        }
    }
}

/// Where a surface is composited relative to the GPUI window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Placement {
    /// Attached to the window structure (sidebar, toolbar, window background).
    /// The backdrop behind it is what is behind the window.
    Anchored,
    /// Inside the content flow (cards, panels).
    Inline,
    /// A GPUI overlay drawn inside the window's own layer, above other GPUI
    /// content (in-window popovers, Kit dialogs). Cannot host native glass.
    Overlay,
    /// A floating surface hosted in its own borderless child window (PRISM's
    /// native overlay host). Native materials there sample the app's pixels.
    OverlayWindow,
    /// Chrome floating over scrolling in-window content (a toolbar over a
    /// list). Native glass needs window composition (gpui-fast on macOS).
    Floating,
}

impl Placement {
    pub const fn name(self) -> &'static str {
        match self {
            Placement::Anchored => "Anchored",
            Placement::Inline => "Inline",
            Placement::Overlay => "In-window overlay",
            Placement::OverlayWindow => "Overlay window",
            Placement::Floating => "Floating (composited)",
        }
    }
}

/// What a native material shows through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Samples {
    /// The desktop and other apps' windows behind this window.
    BehindWindow,
    /// This app's own content beneath the surface.
    AppContent,
}

impl Samples {
    pub const fn name(self) -> &'static str {
        match self {
            Samples::BehindWindow => "behind the window",
            Samples::AppContent => "app content",
        }
    }
}

/// The three implementation strategies of the material engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Strategy {
    /// Apple materials through public AppKit API.
    NativeGlass,
    /// Blur and refraction computed by the GPUI renderer. Not available on
    /// any official GPUI backend yet; never produced by [`resolve`].
    RenderedGlass,
    /// GPUI-painted translucent or solid fills, on every platform.
    Portable,
}

impl Strategy {
    pub const ALL: [Strategy; 3] = [
        Strategy::NativeGlass,
        Strategy::RenderedGlass,
        Strategy::Portable,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Strategy::NativeGlass => "Native Glass",
            Strategy::RenderedGlass => "Rendered Glass",
            Strategy::Portable => "Portable",
        }
    }

    /// Whether this strategy can run on the host, and why not.
    pub fn availability(self, caps: &Capabilities) -> Result<(), &'static str> {
        match self {
            Strategy::NativeGlass if caps.liquid_glass || caps.vibrancy => Ok(()),
            Strategy::NativeGlass => Err("needs macOS with native view hosting"),
            Strategy::RenderedGlass => Err(
                "needs a backdrop-sampling primitive in the GPUI renderer; neither gpui-pre nor gpui-fast exposes one (gpui-kit#3598 closed: propose upstream to Zed GPUI)",
            ),
            Strategy::Portable => Ok(()),
        }
    }
}

/// How a material is actually drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Realization {
    /// `NSGlassEffectView`. Authentic Liquid Glass.
    NativeGlass {
        style: GlassStyle,
        tint: Option<Rgba>,
        samples: Samples,
    },
    /// `NSVisualEffectView` (behind-window blending).
    NativeVibrancy {
        material: VibrancyMaterial,
        samples: Samples,
    },
    /// A GPUI-painted translucent fill. Emulation: no blur, no refraction.
    Translucent { fill: Rgba },
    /// A GPUI-painted opaque fill.
    Solid { fill: Rgba },
}

impl Realization {
    /// Whether this is real Liquid Glass. The only `true` case is
    /// `NativeGlass`; everything else must not be labelled as glass.
    pub const fn is_liquid_glass(&self) -> bool {
        matches!(self, Realization::NativeGlass { .. })
    }

    pub const fn is_native(&self) -> bool {
        matches!(
            self,
            Realization::NativeGlass { .. } | Realization::NativeVibrancy { .. }
        )
    }

    /// The strategy this realization belongs to.
    pub const fn strategy(&self) -> Strategy {
        match self {
            Realization::NativeGlass { .. } | Realization::NativeVibrancy { .. } => {
                Strategy::NativeGlass
            }
            Realization::Translucent { .. } | Realization::Solid { .. } => Strategy::Portable,
        }
    }

    /// What a native realization shows through; `None` for GPUI fills.
    pub const fn samples(&self) -> Option<Samples> {
        match self {
            Realization::NativeGlass { samples, .. }
            | Realization::NativeVibrancy { samples, .. } => Some(*samples),
            _ => None,
        }
    }

    /// The native backdrop to host, if any.
    pub fn backdrop(&self) -> Option<BackdropKind> {
        match *self {
            Realization::NativeGlass { style, tint, .. } => Some(BackdropKind::Glass {
                style,
                tint: tint.map(|c| [c.r, c.g, c.b, c.a]),
            }),
            Realization::NativeVibrancy { material, .. } => Some(BackdropKind::Vibrancy {
                material,
                emphasized: false,
            }),
            _ => None,
        }
    }

    /// The fill GPUI paints. Native realizations paint nothing.
    pub fn fill(&self) -> Option<Rgba> {
        match *self {
            Realization::Translucent { fill } | Realization::Solid { fill } => Some(fill),
            _ => None,
        }
    }

    pub const fn label(&self) -> &'static str {
        match self {
            Realization::NativeGlass { .. } => "Native Liquid Glass (NSGlassEffectView)",
            Realization::NativeVibrancy { .. } => "Native vibrancy (NSVisualEffectView)",
            Realization::Translucent { .. } => "Emulated translucency (GPUI fill)",
            Realization::Solid { .. } => "Solid (GPUI fill)",
        }
    }
}

/// Why the engine chose a realization.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The requested material is natively available.
    Native,
    /// The material was requested as a GPUI-painted fill.
    AsRequested,
    /// The user enabled Reduce Transparency.
    ReduceTransparency,
    /// The OS has no `NSGlassEffectView` (macOS < 26); vibrancy used instead.
    GlassUnavailable,
    /// No native material hosting on this platform/window.
    NoNativeHosting,
    /// A GPUI overlay cannot sample the app content beneath it.
    OverlayCannotSampleContent,
    /// Glass over in-window content needs window composition (gpui-fast).
    NeedsWindowComposition,
    /// This platform cannot host floating surfaces in child windows.
    NoOverlayWindows,
    /// The Balanced policy keeps repetitive inline content (cards in lists,
    /// grids, tables) on GPUI fills; native materials stay on chrome.
    RepetitiveContent,
    /// The Performance policy keeps every in-window surface on GPUI fills.
    PerformancePolicy,
    /// The window already holds as many in-window native materials as the
    /// policy's budget allows.
    OverBudget,
}

impl Reason {
    pub const fn explain(self) -> &'static str {
        match self {
            Reason::Native => "Native material available.",
            Reason::AsRequested => "Painted by GPUI as requested.",
            Reason::ReduceTransparency => "Reduce Transparency is enabled: opaque surface.",
            Reason::GlassUnavailable => {
                "NSGlassEffectView needs macOS 26+: using NSVisualEffectView."
            }
            Reason::NoNativeHosting => {
                "This platform cannot host native material views in a GPUI window."
            }
            Reason::OverlayCannotSampleContent => {
                "In-window overlays are drawn in GPUI's single Metal layer; a native view beneath could only show the desktop, so glass is emulated. Use the native overlay host for real glass."
            }
            Reason::NeedsWindowComposition => {
                "Glass over in-window content needs window composition, which only the gpui-fast backend exposes; emulated on this build."
            }
            Reason::NoOverlayWindows => {
                "This platform cannot host floating surfaces in their own child windows; emulated."
            }
            Reason::RepetitiveContent => {
                "Balanced policy: inline cards are repetitive content, so they are emulated; native materials are kept for chrome. Use Visual Fidelity or Placement::Floating to opt in."
            }
            Reason::PerformancePolicy => {
                "Performance policy: in-window surfaces are emulated; native materials only in overlay windows."
            }
            Reason::OverBudget => {
                "This window reached the policy's budget of in-window native materials; emulated until one goes away."
            }
        }
    }
}

/// Where native materials are worth their cost. Independent of the visual
/// language and of the GPUI backend.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PerformancePolicy {
    /// Premium chrome, efficient content: native materials for navigation,
    /// sidebars, toolbars, floating chrome and overlays; inline cards stay
    /// on GPUI fills; at most [`BALANCED_WINDOW_BUDGET`] in-window native
    /// materials per window.
    #[default]
    Balanced,
    /// Minimum graphics cost for intensive productivity: every in-window
    /// surface is a GPUI fill; native materials only in overlay windows.
    Performance,
    /// The highest native fidelity available: every requested native
    /// material, no budget.
    VisualFidelity,
}

/// In-window native materials one window may hold under Balanced.
pub const BALANCED_WINDOW_BUDGET: usize = 8;

impl PerformancePolicy {
    pub const ALL: [PerformancePolicy; 3] = [
        PerformancePolicy::Balanced,
        PerformancePolicy::Performance,
        PerformancePolicy::VisualFidelity,
    ];

    /// Stable identifier for configuration files and CLI flags.
    pub const fn slug(self) -> &'static str {
        match self {
            PerformancePolicy::Balanced => "balanced",
            PerformancePolicy::Performance => "performance",
            PerformancePolicy::VisualFidelity => "visual-fidelity",
        }
    }

    /// Parses a [`slug`](Self::slug), in any case.
    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|v| v.slug().eq_ignore_ascii_case(slug.trim()))
    }

    pub const fn name(self) -> &'static str {
        match self {
            PerformancePolicy::Balanced => "Balanced",
            PerformancePolicy::Performance => "Performance",
            PerformancePolicy::VisualFidelity => "Visual Fidelity",
        }
    }

    /// In-window native materials (anchored, inline or floating) one window
    /// may hold; `None` = unlimited. Overlay windows are not counted.
    pub const fn window_budget(self) -> Option<usize> {
        match self {
            PerformancePolicy::Balanced => Some(BALANCED_WINDOW_BUDGET),
            PerformancePolicy::Performance => Some(0),
            PerformancePolicy::VisualFidelity => None,
        }
    }
}

impl Resolution {
    /// Whether this resolution hosts a native view inside the window (and
    /// therefore counts against a window budget).
    pub fn in_window_native(&self) -> bool {
        self.realization.backdrop().is_some() && self.placement != Placement::OverlayWindow
    }

    /// The same surface, emulated because its window is over budget.
    pub fn over_budget(self, colors: &SemanticColors) -> Self {
        Resolution {
            realization: Realization::Translucent {
                fill: solid_fill(self.role, colors).with_alpha(match self.requested {
                    Material::ClearGlass => 0.62,
                    _ => colors.translucent_fill.a,
                }),
            },
            reason: Reason::OverBudget,
            ..self
        }
    }
}

/// The engine's decision for one surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Resolution {
    pub requested: Material,
    pub role: SurfaceRole,
    pub placement: Placement,
    pub realization: Realization,
    pub reason: Reason,
    /// Hairline edge to draw over the surface, if the language uses one.
    pub edge: Option<Rgba>,
}

/// Inputs that change resolution besides capabilities.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaterialContext<'a> {
    pub language: VisualLanguage,
    pub policy: PerformancePolicy,
    pub colors: &'a SemanticColors,
    pub caps: &'a Capabilities,
    pub tint: Option<Rgba>,
}

/// The default material of `role` in `language`. Liquid Glass uses glass for
/// structural chrome; Professional uses vibrancy only for the sidebar;
/// Minimal never uses translucency.
pub fn default_material(language: VisualLanguage, role: SurfaceRole) -> Material {
    use SurfaceRole as R;
    match language {
        VisualLanguage::LiquidGlass => match role {
            R::Sidebar | R::Toolbar | R::Inspector | R::Hud => Material::Glass,
            R::Popover | R::Menu | R::Tooltip | R::Dialog | R::Sheet => Material::Glass,
            R::Window | R::Content | R::Card => Material::Solid,
        },
        VisualLanguage::MaterialExpressive => match role {
            R::Popover | R::Menu | R::Dialog | R::Sheet | R::Tooltip => Material::Solid,
            _ => Material::Solid,
        },
        VisualLanguage::Professional => match role {
            R::Sidebar => Material::Vibrant,
            _ => Material::Solid,
        },
        VisualLanguage::Minimal => Material::Solid,
    }
}

fn solid_fill(role: SurfaceRole, c: &SemanticColors) -> Rgba {
    match role {
        SurfaceRole::Window => c.background,
        SurfaceRole::Sidebar | SurfaceRole::Inspector | SurfaceRole::Toolbar => c.sidebar,
        SurfaceRole::Content => c.surface,
        SurfaceRole::Card => c.surface_raised,
        SurfaceRole::Popover
        | SurfaceRole::Menu
        | SurfaceRole::Dialog
        | SurfaceRole::Sheet
        | SurfaceRole::Tooltip
        | SurfaceRole::Hud => c.overlay,
    }
}

/// Resolves `material` for a surface. Pure; call it every frame if needed.
pub fn resolve(
    material: Material,
    role: SurfaceRole,
    placement: Placement,
    cx: MaterialContext<'_>,
) -> Resolution {
    let c = cx.colors;
    let caps = cx.caps;
    let solid = Realization::Solid {
        fill: solid_fill(role, c),
    };
    let translucent = Realization::Translucent {
        fill: solid_fill(role, c).with_alpha(match material {
            Material::ClearGlass => 0.62,
            _ => c.translucent_fill.a,
        }),
    };
    let edge = match cx.language {
        VisualLanguage::LiquidGlass if material != Material::Solid => Some(c.glass_edge),
        _ => None,
    };
    let done = |realization, reason| Resolution {
        requested: material,
        role,
        placement,
        realization,
        reason,
        edge: if matches!(realization, Realization::Solid { .. }) && material != Material::Solid {
            None
        } else {
            edge
        },
    };

    match material {
        Material::Solid => return done(solid, Reason::AsRequested),
        Material::Translucent => {
            if caps.accessibility.reduce_transparency {
                return done(solid, Reason::ReduceTransparency);
            }
            return done(translucent, Reason::AsRequested);
        }
        _ => {}
    }
    if caps.accessibility.reduce_transparency {
        return done(solid, Reason::ReduceTransparency);
    }
    let samples = match placement {
        Placement::Overlay => return done(translucent, Reason::OverlayCannotSampleContent),
        Placement::OverlayWindow if !caps.overlay_windows => {
            return done(translucent, Reason::NoOverlayWindows);
        }
        Placement::Floating if !caps.window_composition => {
            return done(translucent, Reason::NeedsWindowComposition);
        }
        Placement::OverlayWindow | Placement::Floating => Samples::AppContent,
        Placement::Anchored | Placement::Inline => Samples::BehindWindow,
    };
    if !caps.native_view_hosting || caps.os != Os::MacOs {
        return done(translucent, Reason::NoNativeHosting);
    }
    match (cx.policy, placement, role) {
        (PerformancePolicy::Performance, p, _) if p != Placement::OverlayWindow => {
            return done(translucent, Reason::PerformancePolicy);
        }
        (PerformancePolicy::Balanced, Placement::Inline, SurfaceRole::Card) => {
            return done(translucent, Reason::RepetitiveContent);
        }
        _ => {}
    }
    match material {
        Material::Glass | Material::ClearGlass if caps.liquid_glass => done(
            Realization::NativeGlass {
                style: if material == Material::ClearGlass {
                    GlassStyle::Clear
                } else {
                    GlassStyle::Regular
                },
                tint: cx.tint,
                samples,
            },
            Reason::Native,
        ),
        Material::Glass | Material::ClearGlass if caps.vibrancy => done(
            Realization::NativeVibrancy {
                material: role.vibrancy(),
                samples,
            },
            Reason::GlassUnavailable,
        ),
        Material::Vibrant if caps.vibrancy => done(
            Realization::NativeVibrancy {
                material: role.vibrancy(),
                samples,
            },
            Reason::Native,
        ),
        _ => done(translucent, Reason::NoNativeHosting),
    }
}

/// The window background mode PRISM asks GPUI for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowBackground {
    Opaque,
    /// Required for in-window native materials on macOS.
    Transparent,
    Blurred,
    Mica,
    MicaAlt,
}

/// Chooses the window background for `language` on this host.
///
/// On macOS a transparent window lets native glass and vibrancy sample the
/// desktop; the app still paints its own opaque background. On Windows the
/// Liquid Glass and Material languages map to Mica / Mica Alt; on KDE Wayland
/// to compositor blur; everywhere else to an opaque window.
pub fn window_background(language: VisualLanguage, caps: &Capabilities) -> WindowBackground {
    if caps.accessibility.reduce_transparency || language == VisualLanguage::Minimal {
        return WindowBackground::Opaque;
    }
    match caps.os {
        Os::MacOs if caps.native_view_hosting => WindowBackground::Transparent,
        Os::Windows if caps.window_backdrop.mica => match language {
            VisualLanguage::LiquidGlass => WindowBackground::MicaAlt,
            _ => WindowBackground::Mica,
        },
        Os::Linux if caps.window_backdrop.blurred && language == VisualLanguage::LiquidGlass => {
            WindowBackground::Blurred
        }
        _ => WindowBackground::Opaque,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use prism_platform::{AccessibilityPreferences, OsVersion};
    use prism_tokens::{Appearance, ThemeConfig};

    fn mac(glass: bool) -> Capabilities {
        let mut caps = Capabilities::fallback();
        caps.os = Os::MacOs;
        caps.os_version = Some(if glass {
            OsVersion::new(26, 0, 0)
        } else {
            OsVersion::new(15, 5, 0)
        });
        caps.liquid_glass = glass;
        caps.vibrancy = true;
        caps.native_view_hosting = true;
        caps.overlay_windows = true;
        caps
    }

    fn colors() -> SemanticColors {
        SemanticColors::generate(&ThemeConfig::new(
            VisualLanguage::LiquidGlass,
            Appearance::Light,
        ))
    }

    fn r(material: Material, role: SurfaceRole, caps: &Capabilities) -> Resolution {
        let c = colors();
        resolve(
            material,
            role,
            role.default_placement(),
            MaterialContext {
                policy: PerformancePolicy::VisualFidelity,
                language: VisualLanguage::LiquidGlass,
                colors: &c,
                caps,
                tint: None,
            },
        )
    }

    fn rpol(
        policy: PerformancePolicy,
        role: SurfaceRole,
        placement: Placement,
        caps: &Capabilities,
    ) -> Resolution {
        let c = colors();
        resolve(
            Material::Glass,
            role,
            placement,
            MaterialContext {
                policy,
                language: VisualLanguage::LiquidGlass,
                colors: &c,
                caps,
                tint: None,
            },
        )
    }

    #[test]
    fn balanced_keeps_chrome_native_and_inline_cards_emulated() {
        let mut caps = mac(true);
        caps.window_composition = true;
        let p = PerformancePolicy::Balanced;
        let sidebar = rpol(p, SurfaceRole::Sidebar, Placement::Anchored, &caps);
        assert!(sidebar.realization.is_liquid_glass());
        let card = rpol(p, SurfaceRole::Card, Placement::Inline, &caps);
        assert_eq!(card.reason, Reason::RepetitiveContent);
        assert!(matches!(card.realization, Realization::Translucent { .. }));
        // Opting in through placement keeps it native.
        let floating = rpol(p, SurfaceRole::Card, Placement::Floating, &caps);
        assert_eq!(floating.reason, Reason::Native);
        assert!(floating.in_window_native());
    }

    #[test]
    fn performance_keeps_native_only_in_overlay_windows() {
        let mut caps = mac(true);
        caps.window_composition = true;
        let p = PerformancePolicy::Performance;
        for placement in [Placement::Anchored, Placement::Inline, Placement::Floating] {
            let res = rpol(p, SurfaceRole::Sidebar, placement, &caps);
            assert_eq!(res.reason, Reason::PerformancePolicy, "{placement:?}");
        }
        let popover = rpol(p, SurfaceRole::Popover, Placement::OverlayWindow, &caps);
        assert!(popover.realization.is_liquid_glass());
        assert!(!popover.in_window_native());
        assert_eq!(p.window_budget(), Some(0));
    }

    #[test]
    fn visual_fidelity_has_no_budget_and_keeps_cards_native() {
        let caps = mac(true);
        let p = PerformancePolicy::VisualFidelity;
        let card = rpol(p, SurfaceRole::Card, Placement::Inline, &caps);
        assert!(card.realization.is_liquid_glass());
        assert_eq!(p.window_budget(), None);
    }

    #[test]
    fn over_budget_is_labelled_and_deterministic() {
        let caps = mac(true);
        let res = rpol(
            PerformancePolicy::Balanced,
            SurfaceRole::Toolbar,
            Placement::Floating,
            &caps,
        );
        let c = colors();
        let a = res.over_budget(&c);
        assert_eq!(a, res.over_budget(&c));
        assert_eq!(a.reason, Reason::OverBudget);
        assert!(!a.realization.is_liquid_glass());
        assert!(!a.in_window_native());
    }

    #[test]
    fn reduce_transparency_beats_every_policy() {
        let mut caps = mac(true);
        caps.accessibility.reduce_transparency = true;
        for p in PerformancePolicy::ALL {
            let res = rpol(p, SurfaceRole::Sidebar, Placement::Anchored, &caps);
            assert_eq!(res.reason, Reason::ReduceTransparency);
        }
    }

    #[test]
    fn glass_is_native_on_macos_26() {
        let res = r(Material::Glass, SurfaceRole::Sidebar, &mac(true));
        assert!(res.realization.is_liquid_glass());
        assert_eq!(res.reason, Reason::Native);
        assert!(res.realization.fill().is_none());
        assert!(res.realization.backdrop().is_some());
    }

    #[test]
    fn glass_falls_back_to_vibrancy_before_26() {
        let res = r(Material::Glass, SurfaceRole::Sidebar, &mac(false));
        assert!(!res.realization.is_liquid_glass());
        assert_eq!(res.reason, Reason::GlassUnavailable);
        assert!(matches!(
            res.realization,
            Realization::NativeVibrancy {
                material: VibrancyMaterial::Sidebar,
                samples: Samples::BehindWindow,
            }
        ));
    }

    #[test]
    fn overlays_never_claim_native_glass() {
        for role in [
            SurfaceRole::Popover,
            SurfaceRole::Menu,
            SurfaceRole::Dialog,
            SurfaceRole::Tooltip,
        ] {
            let res = r(Material::Glass, role, &mac(true));
            assert!(!res.realization.is_native(), "{role:?}");
            assert_eq!(res.reason, Reason::OverlayCannotSampleContent);
            assert!(res.realization.fill().unwrap().a < 1.0);
        }
    }

    #[test]
    fn reduce_transparency_always_wins() {
        let caps = mac(true).with_accessibility(AccessibilityPreferences {
            reduce_transparency: true,
            ..Default::default()
        });
        for m in Material::ALL {
            for role in SurfaceRole::ALL {
                let res = r(m, role, &caps);
                assert!(
                    matches!(res.realization, Realization::Solid { fill } if fill.a == 1.0),
                    "{m:?} {role:?}"
                );
            }
        }
    }

    #[test]
    fn non_mac_platforms_never_report_native() {
        for os in [Os::Windows, Os::Linux, Os::Other] {
            let mut caps = Capabilities::fallback();
            caps.os = os;
            for m in Material::ALL {
                for role in SurfaceRole::ALL {
                    assert!(!r(m, role, &caps).realization.is_native());
                }
            }
        }
    }

    #[test]
    fn only_native_glass_is_labelled_liquid_glass() {
        let c = colors();
        for real in [
            Realization::NativeVibrancy {
                material: VibrancyMaterial::Sidebar,
                samples: Samples::AppContent,
            },
            Realization::Translucent { fill: c.overlay },
            Realization::Solid { fill: c.overlay },
        ] {
            assert!(!real.is_liquid_glass());
            assert!(!real.label().contains("Liquid Glass"));
        }
    }

    fn rp(
        material: Material,
        role: SurfaceRole,
        placement: Placement,
        caps: &Capabilities,
    ) -> Resolution {
        let c = colors();
        resolve(
            material,
            role,
            placement,
            MaterialContext {
                policy: PerformancePolicy::VisualFidelity,
                language: VisualLanguage::LiquidGlass,
                colors: &c,
                caps,
                tint: None,
            },
        )
    }

    #[test]
    fn overlay_windows_get_native_glass_that_samples_app_content() {
        let res = rp(
            Material::Glass,
            SurfaceRole::Popover,
            Placement::OverlayWindow,
            &mac(true),
        );
        assert!(res.realization.is_liquid_glass());
        assert_eq!(res.realization.samples(), Some(Samples::AppContent));
        assert_eq!(res.realization.strategy(), Strategy::NativeGlass);
        // Without child-window hosting the same request is emulated, and says why.
        let mut caps = mac(true);
        caps.overlay_windows = false;
        let res = rp(
            Material::Glass,
            SurfaceRole::Popover,
            Placement::OverlayWindow,
            &caps,
        );
        assert_eq!(res.reason, Reason::NoOverlayWindows);
        assert_eq!(res.realization.strategy(), Strategy::Portable);
    }

    #[test]
    fn floating_glass_needs_window_composition() {
        let res = rp(
            Material::Glass,
            SurfaceRole::Toolbar,
            Placement::Floating,
            &mac(true),
        );
        assert_eq!(res.reason, Reason::NeedsWindowComposition);
        assert!(!res.realization.is_native());
        let mut caps = mac(true);
        caps.window_composition = true;
        let res = rp(
            Material::Glass,
            SurfaceRole::Toolbar,
            Placement::Floating,
            &caps,
        );
        assert!(res.realization.is_liquid_glass());
        assert_eq!(res.realization.samples(), Some(Samples::AppContent));
    }

    #[test]
    fn anchored_glass_samples_behind_the_window() {
        let res = r(Material::Glass, SurfaceRole::Sidebar, &mac(true));
        assert_eq!(res.realization.samples(), Some(Samples::BehindWindow));
    }

    #[test]
    fn rendered_glass_is_never_produced_and_says_why() {
        let caps = mac(true);
        assert!(Strategy::RenderedGlass.availability(&caps).is_err());
        assert!(
            Strategy::Portable
                .availability(&Capabilities::fallback())
                .is_ok()
        );
        for material in Material::ALL {
            for role in SurfaceRole::ALL {
                for placement in [
                    Placement::Anchored,
                    Placement::Inline,
                    Placement::Overlay,
                    Placement::OverlayWindow,
                    Placement::Floating,
                ] {
                    let res = rp(material, role, placement, &caps);
                    assert_ne!(res.realization.strategy(), Strategy::RenderedGlass);
                }
            }
        }
    }

    #[test]
    fn reduce_transparency_beats_overlay_windows() {
        let caps = mac(true).with_accessibility(AccessibilityPreferences {
            reduce_transparency: true,
            ..Default::default()
        });
        let res = rp(
            Material::Glass,
            SurfaceRole::Menu,
            Placement::OverlayWindow,
            &caps,
        );
        assert_eq!(res.reason, Reason::ReduceTransparency);
        assert!(matches!(res.realization, Realization::Solid { .. }));
    }

    #[test]
    fn window_background_per_platform() {
        assert_eq!(
            window_background(VisualLanguage::LiquidGlass, &mac(true)),
            WindowBackground::Transparent
        );
        assert_eq!(
            window_background(VisualLanguage::Minimal, &mac(true)),
            WindowBackground::Opaque
        );
        let mut win = Capabilities::fallback();
        win.os = Os::Windows;
        win.window_backdrop.mica = true;
        assert_eq!(
            window_background(VisualLanguage::LiquidGlass, &win),
            WindowBackground::MicaAlt
        );
        assert_eq!(
            window_background(VisualLanguage::Professional, &win),
            WindowBackground::Mica
        );
        let mut linux = Capabilities::fallback();
        linux.os = Os::Linux;
        assert_eq!(
            window_background(VisualLanguage::LiquidGlass, &linux),
            WindowBackground::Opaque
        );
    }

    #[test]
    fn languages_have_distinct_defaults() {
        assert_eq!(
            default_material(VisualLanguage::LiquidGlass, SurfaceRole::Sidebar),
            Material::Glass
        );
        assert_eq!(
            default_material(VisualLanguage::Professional, SurfaceRole::Sidebar),
            Material::Vibrant
        );
        assert_eq!(
            default_material(VisualLanguage::Minimal, SurfaceRole::Sidebar),
            Material::Solid
        );
    }
}
