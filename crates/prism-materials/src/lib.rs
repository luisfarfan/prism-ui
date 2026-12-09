//! # prism-materials
//!
//! The Adaptive Material Engine. Components declare *what* a surface is
//! ([`Material`] + [`SurfaceRole`] + [`Placement`]); the engine decides *how*
//! it is realized on this machine ([`Realization`]) and *why*
//! ([`Reason`]), so diagnostics can always tell the truth.
//!
//! Honesty rules enforced here (and tested):
//! - Only [`Realization::NativeGlass`] is reported as Liquid Glass.
//! - In-window floating surfaces (popovers, menus, dialogs drawn by GPUI)
//!   never get native glass: GPUI renders a window into a single Metal layer,
//!   so a native view beneath it could only show the desktop, not the app
//!   content under the overlay. They resolve to an explicitly *emulated*
//!   translucent surface instead.
//! - Reduce Transparency always wins and yields an opaque surface.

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
    /// A GPUI overlay above other GPUI content in the same window.
    Overlay,
}

/// How a material is actually drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Realization {
    /// `NSGlassEffectView` beneath GPUI content. Authentic Liquid Glass.
    NativeGlass {
        style: GlassStyle,
        tint: Option<Rgba>,
    },
    /// `NSVisualEffectView` beneath GPUI content.
    NativeVibrancy { material: VibrancyMaterial },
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

    /// The native backdrop to host, if any.
    pub fn backdrop(&self) -> Option<BackdropKind> {
        match *self {
            Realization::NativeGlass { style, tint } => Some(BackdropKind::Glass {
                style,
                tint: tint.map(|c| [c.r, c.g, c.b, c.a]),
            }),
            Realization::NativeVibrancy { material } => Some(BackdropKind::Vibrancy {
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
                "In-window overlays are drawn in GPUI's single Metal layer; a native view beneath could only show the desktop, so glass is emulated."
            }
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
    if placement == Placement::Overlay {
        return done(translucent, Reason::OverlayCannotSampleContent);
    }
    if !caps.native_view_hosting || caps.os != Os::MacOs {
        return done(translucent, Reason::NoNativeHosting);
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
            },
            Reason::Native,
        ),
        Material::Glass | Material::ClearGlass if caps.vibrancy => done(
            Realization::NativeVibrancy {
                material: role.vibrancy(),
            },
            Reason::GlassUnavailable,
        ),
        Material::Vibrant if caps.vibrancy => done(
            Realization::NativeVibrancy {
                material: role.vibrancy(),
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
                language: VisualLanguage::LiquidGlass,
                colors: &c,
                caps,
                tint: None,
            },
        )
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
                material: VibrancyMaterial::Sidebar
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
            },
            Realization::Translucent { fill: c.overlay },
            Realization::Solid { fill: c.overlay },
        ] {
            assert!(!real.is_liquid_glass());
            assert!(!real.label().contains("Liquid Glass"));
        }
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
