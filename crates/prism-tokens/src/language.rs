//! Visual languages, appearance and theme configuration.

use crate::color::Rgba;

/// One of PRISM's four visual languages. All share the same components and
/// behavior; each changes color, geometry, materials, density and motion.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum VisualLanguage {
    /// Apple-inspired: native Liquid Glass surfaces, continuous large radii,
    /// pill controls, spring motion. PRISM's flagship language.
    #[default]
    LiquidGlass,
    /// Inspired by Material 3 Expressive: tonal color roles from a seed,
    /// expressive shapes, bouncy springs, prominent state layers.
    MaterialExpressive,
    /// Dense productivity UI for engineering tools: small radii, hairline
    /// borders, compact controls, restrained and fast motion.
    Professional,
    /// Clean solid surfaces, monochrome accents, almost no elevation.
    Minimal,
}

impl VisualLanguage {
    pub const ALL: [VisualLanguage; 4] = [
        VisualLanguage::LiquidGlass,
        VisualLanguage::MaterialExpressive,
        VisualLanguage::Professional,
        VisualLanguage::Minimal,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            VisualLanguage::LiquidGlass => "Liquid Glass",
            VisualLanguage::MaterialExpressive => "Material Expressive",
            VisualLanguage::Professional => "Professional",
            VisualLanguage::Minimal => "Minimal",
        }
    }

    /// Stable identifier for configuration files and CLI flags.
    pub const fn slug(self) -> &'static str {
        match self {
            VisualLanguage::LiquidGlass => "liquid-glass",
            VisualLanguage::MaterialExpressive => "material",
            VisualLanguage::Professional => "professional",
            VisualLanguage::Minimal => "minimal",
        }
    }

    /// Parses a slug; also accepts `material-expressive` and the display
    /// name in any case.
    pub fn from_slug(slug: &str) -> Option<Self> {
        let s = slug.trim().to_ascii_lowercase().replace([' ', '_'], "-");
        if s == "material-expressive" {
            return Some(VisualLanguage::MaterialExpressive);
        }
        Self::ALL
            .into_iter()
            .find(|l| l.slug() == s || l.name().to_ascii_lowercase().replace(' ', "-") == s)
    }

    /// The default brand seed of the language.
    pub const fn default_brand(self, appearance: Appearance) -> Rgba {
        match (self, appearance) {
            (VisualLanguage::LiquidGlass, Appearance::Light) => Rgba::hex(0x007AFF),
            (VisualLanguage::LiquidGlass, Appearance::Dark) => Rgba::hex(0x0A84FF),
            (VisualLanguage::MaterialExpressive, _) => Rgba::hex(0x6750A4),
            (VisualLanguage::Professional, _) => Rgba::hex(0x3E63DD),
            (VisualLanguage::Minimal, Appearance::Light) => Rgba::hex(0x18181B),
            (VisualLanguage::Minimal, Appearance::Dark) => Rgba::hex(0xFAFAFA),
        }
    }
}

/// A resolved light or dark appearance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Appearance {
    #[default]
    Light,
    Dark,
}

impl Appearance {
    pub const fn is_dark(self) -> bool {
        matches!(self, Appearance::Dark)
    }
}

/// The user's choice: a fixed appearance or follow the system.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ColorMode {
    Light,
    Dark,
    #[default]
    System,
}

impl ColorMode {
    pub const ALL: [ColorMode; 3] = [ColorMode::Light, ColorMode::Dark, ColorMode::System];

    /// Stable identifier for configuration files and CLI flags.
    pub const fn slug(self) -> &'static str {
        match self {
            ColorMode::Light => "light",
            ColorMode::Dark => "dark",
            ColorMode::System => "system",
        }
    }

    /// Parses a [`slug`](Self::slug), in any case.
    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|v| v.slug().eq_ignore_ascii_case(slug.trim()))
    }

    /// Resolves against the current system appearance.
    pub const fn resolve(self, system: Appearance) -> Appearance {
        match self {
            ColorMode::Light => Appearance::Light,
            ColorMode::Dark => Appearance::Dark,
            ColorMode::System => system,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            ColorMode::Light => "Light",
            ColorMode::Dark => "Dark",
            ColorMode::System => "System",
        }
    }
}

/// Visual density. Scales control heights and paddings, never text size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Density {
    Compact,
    #[default]
    Regular,
    Comfortable,
}

impl Density {
    pub const ALL: [Density; 3] = [Density::Compact, Density::Regular, Density::Comfortable];

    /// Stable identifier for configuration files and CLI flags.
    pub const fn slug(self) -> &'static str {
        match self {
            Density::Compact => "compact",
            Density::Regular => "regular",
            Density::Comfortable => "comfortable",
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
            Density::Compact => "Compact",
            Density::Regular => "Regular",
            Density::Comfortable => "Comfortable",
        }
    }

    /// Multiplier for paddings and control heights.
    pub const fn factor(self) -> f32 {
        match self {
            Density::Compact => 0.84,
            Density::Regular => 1.0,
            Density::Comfortable => 1.16,
        }
    }
}

/// Contrast level. `High` follows the system "Increase contrast" setting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ContrastLevel {
    #[default]
    Standard,
    High,
}

impl ContrastLevel {
    pub const ALL: [ContrastLevel; 2] = [ContrastLevel::Standard, ContrastLevel::High];

    /// Stable identifier for configuration files and CLI flags.
    pub const fn slug(self) -> &'static str {
        match self {
            ContrastLevel::Standard => "standard",
            ContrastLevel::High => "high",
        }
    }

    /// Parses a [`slug`](Self::slug), in any case.
    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|v| v.slug().eq_ignore_ascii_case(slug.trim()))
    }
}

/// Everything needed to resolve a complete token set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeConfig {
    pub language: VisualLanguage,
    pub appearance: Appearance,
    /// Brand seed color; `None` uses the language default.
    pub brand: Option<Rgba>,
    pub density: Density,
    pub contrast: ContrastLevel,
    /// Base text size in points (accessibility text scaling). Default 13.
    pub text_size: f32,
    /// Ambient tint: a color whose hue the window canvas and its surfaces
    /// take on. `None` (the default) keeps the language's own neutrals.
    /// Material Expressive ignores it: its neutrals already follow the brand.
    pub ambient: Option<Rgba>,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            language: VisualLanguage::default(),
            appearance: Appearance::Light,
            brand: None,
            density: Density::default(),
            contrast: ContrastLevel::default(),
            text_size: 13.0,
            ambient: None,
        }
    }
}

impl ThemeConfig {
    pub fn new(language: VisualLanguage, appearance: Appearance) -> Self {
        Self {
            language,
            appearance,
            ..Default::default()
        }
    }

    pub fn brand(mut self, brand: Rgba) -> Self {
        self.brand = Some(brand);
        self
    }

    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    pub fn contrast(mut self, contrast: ContrastLevel) -> Self {
        self.contrast = contrast;
        self
    }

    /// Tints the canvas and surfaces toward `ambient`'s hue.
    pub fn ambient(mut self, ambient: Rgba) -> Self {
        self.ambient = Some(ambient);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs_round_trip() {
        for l in VisualLanguage::ALL {
            assert_eq!(VisualLanguage::from_slug(l.slug()), Some(l));
        }
        assert_eq!(VisualLanguage::from_slug("nope"), None);
    }

    #[test]
    fn color_mode_resolution() {
        assert_eq!(
            ColorMode::System.resolve(Appearance::Dark),
            Appearance::Dark
        );
        assert_eq!(
            ColorMode::Light.resolve(Appearance::Dark),
            Appearance::Light
        );
    }
}
