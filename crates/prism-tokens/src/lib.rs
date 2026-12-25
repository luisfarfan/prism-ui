//! # prism-tokens
//!
//! The single source of truth for PRISM's design decisions, as plain data.
//! This crate has no GPUI dependency so it can be tested, documented and
//! reused (e.g. to export tokens) without a GPU.
//!
//! ```
//! use prism_tokens::{Appearance, ThemeConfig, Tokens, VisualLanguage, Rgba};
//!
//! let tokens = Tokens::resolve(
//!     &ThemeConfig::new(VisualLanguage::LiquidGlass, Appearance::Dark)
//!         .brand(Rgba::hex(0xFF375F)),
//! );
//! assert!(tokens.colors.text.contrast(tokens.colors.background) >= 7.0);
//! // Large controls are capsules; smaller ones are rounded rectangles.
//! assert_eq!(tokens.geometry.control_corner(36.0), 18.0);
//! ```

pub mod color;
pub mod language;
pub mod palette;
pub mod scale;
pub mod scheme;

pub use color::{Oklab, Oklch, Rgba};
pub use language::{Appearance, ColorMode, ContrastLevel, Density, ThemeConfig, VisualLanguage};
pub use palette::{TonalPalette, ensure_contrast, on_color, solid_pair};
pub use scale::{
    ControlShape, Elevation, FontFamilies, Geometry, Shadow, Spacing, TextStyle, TypeScale, Weight,
};
pub use scheme::{SemanticColors, StatusColors};

/// A fully resolved token set for one [`ThemeConfig`].
#[derive(Clone, Debug, PartialEq)]
pub struct Tokens {
    pub config: ThemeConfig,
    pub colors: SemanticColors,
    pub typography: TypeScale,
    pub spacing: Spacing,
    pub geometry: Geometry,
    pub elevation: Elevation,
}

impl Tokens {
    /// Resolves every token for `config`. Pure and deterministic.
    pub fn resolve(config: &ThemeConfig) -> Self {
        Self {
            config: *config,
            colors: SemanticColors::generate(config),
            typography: TypeScale::for_language(config.language, config.text_size),
            spacing: Spacing::new(config.density),
            geometry: Geometry::new(config.language, config.density),
            elevation: Elevation::new(config.language, config.appearance),
        }
    }

    pub fn language(&self) -> VisualLanguage {
        self.config.language
    }

    pub fn is_dark(&self) -> bool {
        self.config.appearance.is_dark()
    }
}
