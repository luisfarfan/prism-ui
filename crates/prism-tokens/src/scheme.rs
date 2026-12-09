//! Semantic color roles generated per language, appearance, brand and contrast.

use crate::color::{Oklch, Rgba};
use crate::language::{Appearance, ContrastLevel, ThemeConfig, VisualLanguage};
use crate::palette::{TonalPalette, ensure_contrast, on_color};

/// A status color with its background and foreground companions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StatusColors {
    /// Solid fill (badges, progress, icons).
    pub base: Rgba,
    /// Tinted background for banners and subtle badges.
    pub subtle: Rgba,
    /// Text placed on `subtle` or on the window background.
    pub text: Rgba,
    /// Text placed on `base`.
    pub on_base: Rgba,
}

/// Every color a PRISM component may use. Components must not invent colors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SemanticColors {
    /// Window background behind all content.
    pub background: Rgba,
    /// Default content surface (panels, cards on background).
    pub surface: Rgba,
    /// Surface one step above `surface` (cards on surfaces, inputs).
    pub surface_raised: Rgba,
    /// Recessed surface (wells, code blocks, table headers).
    pub surface_sunken: Rgba,
    /// Solid fallback for sidebars when no material is available.
    pub sidebar: Rgba,
    /// Solid fallback for floating surfaces (popovers, menus).
    pub overlay: Rgba,
    /// Scrim behind modal dialogs.
    pub scrim: Rgba,
    pub border: Rgba,
    pub border_strong: Rgba,
    pub separator: Rgba,
    pub text: Rgba,
    pub text_secondary: Rgba,
    pub text_tertiary: Rgba,
    pub text_disabled: Rgba,
    pub accent: Rgba,
    pub accent_hover: Rgba,
    pub accent_pressed: Rgba,
    /// Low-emphasis accent container (selected rows, tonal buttons).
    pub accent_subtle: Rgba,
    /// Accent used as text/icon on the background (links).
    pub accent_text: Rgba,
    /// Text and icons on `accent`.
    pub on_accent: Rgba,
    /// Thumbs of switches and sliders (white in every language and mode).
    pub knob: Rgba,
    /// Neutral control fill (secondary buttons, segmented tracks).
    pub control: Rgba,
    pub control_hover: Rgba,
    pub control_pressed: Rgba,
    /// Translucent overlay applied on hover by state-layer components.
    pub hover_layer: Rgba,
    pub pressed_layer: Rgba,
    pub selection: Rgba,
    pub focus_ring: Rgba,
    pub success: StatusColors,
    pub warning: StatusColors,
    pub danger: StatusColors,
    pub info: StatusColors,
    /// Tint applied over native glass, and glass edge highlight.
    pub glass_tint: Rgba,
    pub glass_edge: Rgba,
    /// Translucent fill used when glass must be emulated (never labelled
    /// "Liquid Glass").
    pub translucent_fill: Rgba,
    pub shadow: Rgba,
    pub code_background: Rgba,
}

struct Neutrals {
    hue: f32,
    chroma: f32,
}

fn neutrals(language: VisualLanguage, brand: Rgba) -> Neutrals {
    match language {
        // Apple system grays are very slightly cool.
        VisualLanguage::LiquidGlass => Neutrals {
            hue: 265.0,
            chroma: 0.006,
        },
        // Material neutrals carry the seed's hue.
        VisualLanguage::MaterialExpressive => Neutrals {
            hue: brand.to_oklch().h,
            chroma: 0.018,
        },
        // Slate.
        VisualLanguage::Professional => Neutrals {
            hue: 258.0,
            chroma: 0.012,
        },
        VisualLanguage::Minimal => Neutrals {
            hue: 0.0,
            chroma: 0.0,
        },
    }
}

fn status(hue: f32, chroma: f32, appearance: Appearance, bg: Rgba, high: bool) -> StatusColors {
    let p = TonalPalette::new(hue, chroma);
    let dark = appearance.is_dark();
    let ratio = if high { 7.0 } else { 4.5 };
    let base = p.tone(if dark { 70.0 } else { 58.0 });
    // Solid badges put `on_base` text on `base`: that pair is body text.
    let on_base = on_color(base);
    let base = ensure_contrast(base, on_base, ratio);
    let subtle = p.tone(if dark { 26.0 } else { 95.0 });
    let text = ensure_contrast(p.tone(if dark { 82.0 } else { 40.0 }), subtle, ratio);
    let text = ensure_contrast(text, bg, ratio);
    StatusColors {
        base,
        subtle,
        text,
        on_base,
    }
}

impl SemanticColors {
    /// Generates the scheme for `config`.
    pub fn generate(config: &ThemeConfig) -> Self {
        let language = config.language;
        let appearance = config.appearance;
        let dark = appearance.is_dark();
        let high = config.contrast == ContrastLevel::High;
        let brand = config.brand.unwrap_or(language.default_brand(appearance));
        let n = neutrals(language, brand);
        let np = TonalPalette::new(n.hue, n.chroma);

        // Background / surface tones per language (light, dark).
        let (bg_t, surf_t, raised_t, sunken_t, side_t) = match (language, dark) {
            (VisualLanguage::LiquidGlass, false) => (96.5, 99.5, 100.0, 94.0, 94.5),
            (VisualLanguage::LiquidGlass, true) => (14.0, 18.5, 23.0, 11.0, 16.0),
            (VisualLanguage::MaterialExpressive, false) => (98.0, 95.5, 93.0, 91.0, 94.0),
            (VisualLanguage::MaterialExpressive, true) => (12.0, 17.0, 21.0, 9.0, 15.0),
            (VisualLanguage::Professional, false) => (98.0, 100.0, 100.0, 96.0, 96.5),
            (VisualLanguage::Professional, true) => (13.0, 16.0, 19.0, 10.5, 14.5),
            (VisualLanguage::Minimal, false) => (100.0, 100.0, 100.0, 97.0, 98.5),
            (VisualLanguage::Minimal, true) => (9.0, 11.0, 14.0, 7.0, 10.0),
        };
        let background = np.tone(bg_t);
        let surface = np.tone(surf_t);
        let surface_raised = np.tone(raised_t);
        let surface_sunken = np.tone(sunken_t);
        let sidebar = np.tone(side_t);
        let overlay = np.tone(if dark { raised_t + 3.0 } else { 100.0 });

        let ink = np.tone(if dark { 96.0 } else { 12.0 });
        let text = ensure_contrast(ink, background, if high { 12.0 } else { 9.0 });
        let secondary_t = if high {
            if dark { 82.0 } else { 30.0 }
        } else if dark {
            72.0
        } else {
            42.0
        };
        let text_secondary = ensure_contrast(
            np.tone(secondary_t),
            background,
            if high { 7.0 } else { 4.5 },
        );
        let text_tertiary = ensure_contrast(
            np.tone(if dark { 58.0 } else { 56.0 }),
            background,
            if high { 4.5 } else { 3.0 },
        );
        let text_disabled = np.tone(if dark { 40.0 } else { 74.0 });

        let border_alpha = match (language, high) {
            (_, true) => 0.42,
            (VisualLanguage::Professional, _) => 0.16,
            (VisualLanguage::Minimal, _) => 0.12,
            (VisualLanguage::MaterialExpressive, _) => 0.14,
            (VisualLanguage::LiquidGlass, _) => 0.11,
        };
        let line = if dark { Rgba::WHITE } else { Rgba::BLACK };
        let border = line.with_alpha(border_alpha).over(background);
        let border_strong = line
            .with_alpha((border_alpha * 2.0).min(0.6))
            .over(background);
        let separator = line.with_alpha(border_alpha * 0.8).over(background);

        // Accent: keep the brand hue; tune lightness for legibility of
        // `on_accent` (white for saturated brands, ink for very light ones).
        let ap = TonalPalette::from_seed(brand);
        let seed_lch = brand.to_oklch();
        let mut accent = brand;
        if language == VisualLanguage::MaterialExpressive {
            accent = ap.tone(if dark { 78.0 } else { 42.0 });
        }
        let on_accent = on_color(accent);
        let accent = ensure_contrast(accent, on_accent, if high { 7.0 } else { 4.5 });
        let shift = |c: Rgba, dl: f32| {
            let l = c.to_oklch();
            Oklch {
                l: (l.l + dl).clamp(0.0, 1.0),
                ..l
            }
            .to_rgba()
        };
        let toward = if accent.is_dark() { 0.06 } else { -0.06 };
        let accent_hover = shift(accent, toward * 0.6);
        let accent_pressed = shift(accent, toward * 1.2);
        let accent_subtle = accent
            .with_alpha(if dark { 0.24 } else { 0.14 })
            .over(background);
        let accent_text = ensure_contrast(
            if seed_lch.c < 0.03 { text } else { accent },
            background,
            if high { 7.0 } else { 4.5 },
        );

        let (control, control_hover, control_pressed) = match language {
            VisualLanguage::MaterialExpressive => (
                ap.neutral(0.03).tone(if dark { 26.0 } else { 90.0 }),
                ap.neutral(0.03).tone(if dark { 30.0 } else { 86.0 }),
                ap.neutral(0.03).tone(if dark { 34.0 } else { 82.0 }),
            ),
            _ => (
                line.with_alpha(if dark { 0.10 } else { 0.055 })
                    .over(surface),
                line.with_alpha(if dark { 0.15 } else { 0.085 })
                    .over(surface),
                line.with_alpha(if dark { 0.21 } else { 0.12 })
                    .over(surface),
            ),
        };

        let hover_layer = line.with_alpha(if dark { 0.07 } else { 0.045 });
        let pressed_layer = line.with_alpha(if dark { 0.12 } else { 0.09 });
        let selection = accent.with_alpha(if dark { 0.38 } else { 0.24 });
        let focus_ring = accent.with_alpha(if high { 1.0 } else { 0.55 });

        let glass_tint = if dark {
            Rgba::BLACK.with_alpha(0.12)
        } else {
            Rgba::WHITE.with_alpha(0.10)
        };
        let glass_edge = Rgba::WHITE.with_alpha(if dark { 0.16 } else { 0.55 });
        let translucent_fill = surface.with_alpha(if dark { 0.82 } else { 0.78 });

        let mut scheme = Self {
            background,
            surface,
            surface_raised,
            surface_sunken,
            sidebar,
            overlay,
            scrim: Rgba::BLACK.with_alpha(if dark { 0.5 } else { 0.28 }),
            border,
            border_strong,
            separator,
            text,
            text_secondary,
            text_tertiary,
            text_disabled,
            accent,
            accent_hover,
            accent_pressed,
            accent_subtle,
            accent_text,
            on_accent,
            knob: Rgba::WHITE,
            control,
            control_hover,
            control_pressed,
            hover_layer,
            pressed_layer,
            selection,
            focus_ring,
            success: status(150.0, 0.16, appearance, background, high),
            warning: status(75.0, 0.16, appearance, background, high),
            danger: status(25.0, 0.19, appearance, background, high),
            info: status(245.0, 0.14, appearance, background, high),
            glass_tint,
            glass_edge,
            translucent_fill,
            shadow: Rgba::BLACK.with_alpha(if dark { 0.5 } else { 0.16 }),
            code_background: surface_sunken,
        };
        if language == VisualLanguage::MaterialExpressive {
            scheme.apply_material_hct(brand, dark, high);
        }
        scheme
    }

    /// Material Expressive takes its surfaces, text, outlines and accent
    /// from Material 3's own dynamic color (HCT tonal palettes, the 2025
    /// "Expressive" spec), so it matches what Android and Material web
    /// derive from the same seed. Status colors and state layers stay
    /// PRISM's, which keeps them consistent across the four languages.
    fn apply_material_hct(&mut self, brand: Rgba, dark: bool, high: bool) {
        use gpui_kit_material_color::ColorRole as R;
        use gpui_kit_material_color::dynamic::{SeedScheme, SpecVersion, Variant};

        let seed = brand.to_srgb_u32();
        let m = SeedScheme::new(seed)
            .variant(Variant::TonalSpot)
            .spec(SpecVersion::Spec2025)
            .dark(dark)
            .contrast(if high { 1.0 } else { 0.0 })
            .scheme();
        let c = |role| {
            let x = m.get(role);
            Rgba::new(x.r, x.g, x.b, 1.0)
        };
        self.background = c(R::SURFACE);
        self.surface = c(R::SURFACE_CONTAINER_LOW);
        self.surface_raised = c(R::SURFACE_CONTAINER);
        self.surface_sunken = c(R::SURFACE_CONTAINER_HIGH);
        self.sidebar = c(R::SURFACE_CONTAINER);
        self.overlay = c(R::SURFACE_CONTAINER_HIGH);
        self.code_background = self.surface_sunken;
        self.text = c(R::ON_SURFACE);
        self.text_secondary = c(R::ON_SURFACE_VARIANT);
        self.border = c(R::OUTLINE_VARIANT);
        self.separator = c(R::OUTLINE_VARIANT);
        self.border_strong = c(R::OUTLINE);
        self.accent = c(R::PRIMARY);
        self.on_accent = c(R::ON_PRIMARY);
        self.accent_text = c(R::PRIMARY);
        self.accent_subtle = c(R::SECONDARY_CONTAINER);
        self.control = c(R::SURFACE_CONTAINER_HIGHEST);
        self.control_hover = self.hover_layer.over(self.control);
        self.control_pressed = self.pressed_layer.over(self.control);
        self.selection = self.accent.with_alpha(if dark { 0.38 } else { 0.24 });
        self.focus_ring = self.accent.with_alpha(if high { 1.0 } else { 0.55 });
        let toward = if self.accent.is_dark() { 0.06 } else { -0.06 };
        let shift = |x: Rgba, dl: f32| {
            let l = x.to_oklch();
            Oklch {
                l: (l.l + dl).clamp(0.0, 1.0),
                ..l
            }
            .to_rgba()
        };
        self.accent_hover = shift(self.accent, toward * 0.6);
        self.accent_pressed = shift(self.accent, toward * 1.2);
        self.translucent_fill = self.surface.with_alpha(if dark { 0.82 } else { 0.78 });
        // PRISM's own contrast floors still apply on top of Material's.
        let body = if high { 7.0 } else { 4.5 };
        self.text_secondary = ensure_contrast(self.text_secondary, self.background, body);
        self.accent_text = ensure_contrast(self.accent_text, self.background, body);
    }

    /// Named roles for documentation, token viewers and tests.
    pub fn named(&self) -> Vec<(&'static str, Rgba)> {
        vec![
            ("background", self.background),
            ("surface", self.surface),
            ("surface_raised", self.surface_raised),
            ("surface_sunken", self.surface_sunken),
            ("sidebar", self.sidebar),
            ("overlay", self.overlay),
            ("border", self.border),
            ("border_strong", self.border_strong),
            ("separator", self.separator),
            ("text", self.text),
            ("text_secondary", self.text_secondary),
            ("text_tertiary", self.text_tertiary),
            ("text_disabled", self.text_disabled),
            ("accent", self.accent),
            ("accent_hover", self.accent_hover),
            ("accent_pressed", self.accent_pressed),
            ("accent_subtle", self.accent_subtle),
            ("accent_text", self.accent_text),
            ("on_accent", self.on_accent),
            ("knob", self.knob),
            ("control", self.control),
            ("control_hover", self.control_hover),
            ("selection", self.selection),
            ("focus_ring", self.focus_ring),
            ("success", self.success.base),
            ("warning", self.warning.base),
            ("danger", self.danger.base),
            ("info", self.info.base),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language::{ColorMode, Density};

    fn all_configs() -> Vec<ThemeConfig> {
        let mut out = vec![];
        for language in VisualLanguage::ALL {
            for appearance in [Appearance::Light, Appearance::Dark] {
                for contrast in [ContrastLevel::Standard, ContrastLevel::High] {
                    for brand in [
                        None,
                        Some(Rgba::hex(0xFF9F0A)),
                        Some(Rgba::hex(0x00C7BE)),
                        Some(Rgba::hex(0xE0E0E0)),
                    ] {
                        out.push(ThemeConfig {
                            language,
                            appearance,
                            brand,
                            density: Density::Regular,
                            contrast,
                            text_size: 13.0,
                        });
                    }
                }
            }
        }
        let _ = ColorMode::System;
        out
    }

    /// Accessibility gate: every generated scheme meets WCAG AA for text,
    /// and AAA-ish for primary text, in every language/appearance/brand.
    #[test]
    fn every_scheme_meets_wcag() {
        for config in all_configs() {
            let c = SemanticColors::generate(&config);
            let high = config.contrast == ContrastLevel::High;
            let label = format!("{:?}", config);
            assert!(c.text.contrast(c.background) >= 7.0, "text {label}");
            assert!(c.text.contrast(c.surface) >= 7.0, "text/surface {label}");
            assert!(
                c.text_secondary.contrast(c.background) >= if high { 7.0 } else { 4.5 },
                "secondary {label}"
            );
            assert!(c.on_accent.contrast(c.accent) >= 4.5, "on_accent {label}");
            assert!(
                c.accent_text.contrast(c.background) >= 4.5,
                "accent_text {label}"
            );
            for s in [c.success, c.warning, c.danger, c.info] {
                assert!(s.text.contrast(s.subtle) >= 4.5, "status {label}");
                assert!(s.on_base.contrast(s.base) >= 4.5, "status base {label}");
            }
        }
    }

    #[test]
    fn material_expressive_uses_material_hct_roles() {
        use gpui_kit_material_color::ColorRole;
        use gpui_kit_material_color::dynamic::{SeedScheme, SpecVersion};
        for dark in [false, true] {
            let config = ThemeConfig {
                language: VisualLanguage::MaterialExpressive,
                appearance: if dark {
                    Appearance::Dark
                } else {
                    Appearance::Light
                },
                ..ThemeConfig::default()
            };
            let s = SemanticColors::generate(&config);
            let m = SeedScheme::new(0x6750A4)
                .spec(SpecVersion::Spec2025)
                .dark(dark)
                .scheme();
            let hex =
                |c: gpui_kit_material_color::Color| Rgba::new(c.r, c.g, c.b, 1.0).to_srgb_u32();
            assert_eq!(s.background.to_srgb_u32(), hex(m.get(ColorRole::SURFACE)));
            assert_eq!(s.accent.to_srgb_u32(), hex(m.get(ColorRole::PRIMARY)));
            assert_eq!(s.on_accent.to_srgb_u32(), hex(m.get(ColorRole::ON_PRIMARY)));
        }
    }

    #[test]
    fn appearance_inverts_luminance() {
        let light = SemanticColors::generate(&ThemeConfig::new(
            VisualLanguage::LiquidGlass,
            Appearance::Light,
        ));
        let dark = SemanticColors::generate(&ThemeConfig::new(
            VisualLanguage::LiquidGlass,
            Appearance::Dark,
        ));
        assert!(light.background.luminance() > 0.8);
        assert!(dark.background.luminance() < 0.05);
    }

    #[test]
    fn brand_changes_accent_hue() {
        let orange = SemanticColors::generate(
            &ThemeConfig::new(VisualLanguage::Professional, Appearance::Light)
                .brand(Rgba::hex(0xFF6B00)),
        );
        let h = orange.accent.to_oklch().h;
        assert!((30.0..80.0).contains(&h), "hue {h}");
    }

    #[test]
    fn languages_produce_distinct_schemes() {
        let a = SemanticColors::generate(&ThemeConfig::new(
            VisualLanguage::LiquidGlass,
            Appearance::Light,
        ));
        let b = SemanticColors::generate(&ThemeConfig::new(
            VisualLanguage::MaterialExpressive,
            Appearance::Light,
        ));
        let c = SemanticColors::generate(&ThemeConfig::new(
            VisualLanguage::Minimal,
            Appearance::Light,
        ));
        assert_ne!(a.accent, b.accent);
        assert_ne!(a.background, c.background);
    }
}
