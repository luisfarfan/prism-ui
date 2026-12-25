//! Typography, spacing, shape, stroke and elevation scales.

use crate::color::Rgba;
use crate::language::{Appearance, Density, VisualLanguage};

/// Font weight on the CSS 100–900 scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Weight(pub u16);

impl Weight {
    pub const REGULAR: Weight = Weight(400);
    pub const MEDIUM: Weight = Weight(500);
    pub const SEMIBOLD: Weight = Weight(600);
    pub const BOLD: Weight = Weight(700);
}

/// One typographic role.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextStyle {
    /// Size in points.
    pub size: f32,
    /// Line height in points.
    pub line_height: f32,
    pub weight: Weight,
    /// Letter spacing in points (negative tightens).
    pub tracking: f32,
}

impl TextStyle {
    const fn new(size: f32, line_height: f32, weight: Weight, tracking: f32) -> Self {
        Self {
            size,
            line_height,
            weight,
            tracking,
        }
    }

    fn scaled(self, factor: f32) -> Self {
        Self {
            size: (self.size * factor * 2.0).round() / 2.0,
            line_height: (self.line_height * factor).round(),
            ..self
        }
    }
}

/// Font families for the UI and code.
#[derive(Clone, Debug, PartialEq)]
pub struct FontFamilies {
    pub ui: String,
    pub mono: String,
}

impl FontFamilies {
    /// The platform's native UI and monospace families.
    pub fn platform() -> Self {
        let (ui, mono) = if cfg!(target_os = "macos") {
            (".SystemUIFont", "Menlo")
        } else if cfg!(target_os = "windows") {
            ("Segoe UI", "Consolas")
        } else {
            ("Noto Sans", "DejaVu Sans Mono")
        };
        Self {
            ui: ui.into(),
            mono: mono.into(),
        }
    }
}

/// The type scale. Role names follow Apple's text styles because they map
/// cleanly onto Material's and Fluent's ramps.
#[derive(Clone, Debug, PartialEq)]
pub struct TypeScale {
    pub families: FontFamilies,
    pub large_title: TextStyle,
    pub title1: TextStyle,
    pub title2: TextStyle,
    pub title3: TextStyle,
    pub headline: TextStyle,
    pub body: TextStyle,
    pub callout: TextStyle,
    pub subheadline: TextStyle,
    pub footnote: TextStyle,
    pub caption: TextStyle,
    pub mono: TextStyle,
}

impl TypeScale {
    /// The scale for a language with `base` body size (13pt on desktop).
    pub fn for_language(language: VisualLanguage, base: f32) -> Self {
        use Weight as W;
        let factor = base / 13.0;
        let (title_w, headline_w) = match language {
            VisualLanguage::LiquidGlass => (W::SEMIBOLD, W::SEMIBOLD),
            VisualLanguage::MaterialExpressive => (W::MEDIUM, W::MEDIUM),
            VisualLanguage::Professional => (W::SEMIBOLD, W::SEMIBOLD),
            VisualLanguage::Minimal => (W::SEMIBOLD, W::MEDIUM),
        };
        // Material Expressive pushes display sizes harder; Professional keeps
        // a flat ramp so dense screens stay calm.
        let (lt, t1, t2) = match language {
            VisualLanguage::MaterialExpressive => (36.0, 28.0, 22.0),
            VisualLanguage::Professional => (24.0, 20.0, 17.0),
            _ => (28.0, 22.0, 17.0),
        };
        let tight = |s: f32| if s >= 20.0 { -0.4 } else { -0.1 };
        Self {
            families: FontFamilies::platform(),
            large_title: TextStyle::new(lt, (lt * 1.22).round(), title_w, tight(lt)),
            title1: TextStyle::new(t1, (t1 * 1.25).round(), title_w, tight(t1)),
            title2: TextStyle::new(t2, (t2 * 1.3).round(), title_w, tight(t2)),
            title3: TextStyle::new(15.0, 20.0, headline_w, -0.1),
            headline: TextStyle::new(13.0, 16.0, W::SEMIBOLD, 0.0),
            body: TextStyle::new(13.0, 18.0, W::REGULAR, 0.0),
            callout: TextStyle::new(12.0, 16.0, W::REGULAR, 0.0),
            subheadline: TextStyle::new(11.0, 14.0, W::REGULAR, 0.0),
            footnote: TextStyle::new(11.0, 15.0, W::REGULAR, 0.0),
            caption: TextStyle::new(11.0, 14.0, W::MEDIUM, 0.0),
            mono: TextStyle::new(12.0, 17.0, W::REGULAR, 0.0),
        }
        .scaled(factor)
    }

    fn scaled(mut self, factor: f32) -> Self {
        if (factor - 1.0).abs() < f32::EPSILON {
            return self;
        }
        for style in [
            &mut self.large_title,
            &mut self.title1,
            &mut self.title2,
            &mut self.title3,
            &mut self.headline,
            &mut self.body,
            &mut self.callout,
            &mut self.subheadline,
            &mut self.footnote,
            &mut self.caption,
            &mut self.mono,
        ] {
            *style = style.scaled(factor);
        }
        self
    }
}

/// The spacing scale on a 4pt grid, already multiplied by density.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spacing {
    pub xxs: f32,
    pub xs: f32,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub xl: f32,
    pub xxl: f32,
    pub xxxl: f32,
}

impl Spacing {
    pub fn new(density: Density) -> Self {
        let f = density.factor();
        let s = |v: f32| (v * f).round();
        Self {
            xxs: 2.0,
            xs: s(4.0),
            sm: s(8.0),
            md: s(12.0),
            lg: s(16.0),
            xl: s(24.0),
            xxl: s(32.0),
            xxxl: s(48.0),
        }
    }
}

/// How button-like controls are shaped.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ControlShape {
    /// Fully rounded ends (capsule).
    Pill,
    /// A rounded rectangle using `Geometry::control_radius`.
    Rounded,
    /// A rounded rectangle up to the medium height and a capsule from the
    /// large one, as macOS 26 shapes its controls.
    BySize,
}

/// Corner radii and component geometry of a visual language.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geometry {
    pub radius_xs: f32,
    pub radius_sm: f32,
    pub radius_md: f32,
    pub radius_lg: f32,
    pub radius_xl: f32,
    pub control_shape: ControlShape,
    /// Radius of rounded (non-pill) controls and inputs.
    pub control_radius: f32,
    /// Radius of chips and tags (clamped to half their height, so large
    /// values give a capsule).
    pub chip_radius: f32,
    /// Radius of checkbox boxes.
    pub checkbox_radius: f32,
    pub card_radius: f32,
    pub popover_radius: f32,
    pub dialog_radius: f32,
    /// Radius of a floating sidebar (0 = edge-to-edge sidebar).
    pub sidebar_radius: f32,
    /// Gap between a floating sidebar and the window edge.
    pub sidebar_inset: f32,
    /// Control heights (small, medium, large) after density.
    pub control_sm: f32,
    pub control_md: f32,
    pub control_lg: f32,
    /// Horizontal padding of medium controls.
    pub control_padding: f32,
    /// Hairline border width.
    pub stroke: f32,
    /// Whether resting surfaces and controls draw outlines (`true`) or rely
    /// on tonal fills (`false`).
    pub outlined: bool,
    pub focus_ring_width: f32,
    pub focus_ring_offset: f32,
    pub row_height: f32,
    /// How far below floating chrome a scroll edge keeps fading out.
    pub scroll_edge_fade: f32,
    /// Opacity of a soft scroll edge where it meets the window edge.
    pub scroll_edge_soft: f32,
    /// Opacity of a hard scroll edge behind loose text such as a title.
    pub scroll_edge_hard: f32,
    /// Scroll distance over which a scroll edge appears.
    pub scroll_edge_reveal: f32,
    /// How far a glass control grows on every side while pressed (0: it
    /// keeps its size).
    pub press_grow: f32,
    /// How far a held knob (switch, segmented indicator) grows on every
    /// side.
    pub knob_grow: f32,
    /// The most a moving knob stretches, as a share of its width.
    pub knob_stretch: f32,
    /// Speed, in whole travels per second, at which the stretch is full.
    pub knob_stretch_speed: f32,
    /// Thickness of a slider's track.
    pub slider_track: f32,
    /// Width of a slider's knob.
    pub slider_knob_width: f32,
    /// Height of a slider's knob.
    pub slider_knob_height: f32,
}

impl Geometry {
    pub fn new(language: VisualLanguage, density: Density) -> Self {
        let f = density.factor();
        let h = |v: f32| (v * f).round();
        match language {
            VisualLanguage::LiquidGlass => Self {
                radius_xs: 4.0,
                radius_sm: 8.0,
                radius_md: 10.0,
                radius_lg: 14.0,
                radius_xl: 22.0,
                control_shape: ControlShape::BySize,
                control_radius: 7.0,
                chip_radius: 999.0,
                checkbox_radius: 5.0,
                card_radius: 14.0,
                popover_radius: 14.0,
                dialog_radius: 22.0,
                sidebar_radius: 18.0,
                sidebar_inset: 8.0,
                control_sm: h(24.0),
                control_md: h(28.0),
                control_lg: h(36.0),
                control_padding: h(13.0),
                stroke: 1.0,
                outlined: false,
                focus_ring_width: 3.0,
                focus_ring_offset: 1.0,
                row_height: h(30.0),
                scroll_edge_fade: 24.0,
                scroll_edge_soft: 0.78,
                scroll_edge_hard: 0.96,
                scroll_edge_reveal: 16.0,
                press_grow: 2.0,
                knob_grow: 2.0,
                knob_stretch: 0.35,
                knob_stretch_speed: 6.0,
                slider_track: 6.0,
                slider_knob_width: 20.0,
                slider_knob_height: 16.0,
            },
            VisualLanguage::MaterialExpressive => Self {
                radius_xs: 6.0,
                radius_sm: 10.0,
                radius_md: 16.0,
                radius_lg: 24.0,
                radius_xl: 32.0,
                control_shape: ControlShape::Pill,
                control_radius: 14.0,
                chip_radius: 8.0,
                checkbox_radius: 3.0,
                card_radius: 24.0,
                popover_radius: 16.0,
                dialog_radius: 28.0,
                sidebar_radius: 0.0,
                sidebar_inset: 0.0,
                control_sm: h(32.0),
                control_md: h(40.0),
                control_lg: h(52.0),
                control_padding: h(22.0),
                stroke: 1.0,
                outlined: false,
                focus_ring_width: 3.0,
                focus_ring_offset: 2.0,
                row_height: h(40.0),
                scroll_edge_fade: 24.0,
                scroll_edge_soft: 0.78,
                scroll_edge_hard: 0.96,
                scroll_edge_reveal: 16.0,
                press_grow: 0.0,
                knob_grow: 0.0,
                knob_stretch: 0.0,
                knob_stretch_speed: 1.0,
                slider_track: 6.0,
                slider_knob_width: 16.0,
                slider_knob_height: 16.0,
            },
            VisualLanguage::Professional => Self {
                radius_xs: 2.0,
                radius_sm: 4.0,
                radius_md: 6.0,
                radius_lg: 8.0,
                radius_xl: 10.0,
                control_shape: ControlShape::Rounded,
                control_radius: 5.0,
                chip_radius: 4.0,
                checkbox_radius: 3.0,
                card_radius: 8.0,
                popover_radius: 8.0,
                dialog_radius: 10.0,
                sidebar_radius: 0.0,
                sidebar_inset: 0.0,
                control_sm: h(22.0),
                control_md: h(26.0),
                control_lg: h(32.0),
                control_padding: h(10.0),
                stroke: 1.0,
                outlined: true,
                focus_ring_width: 2.0,
                focus_ring_offset: 0.0,
                row_height: h(24.0),
                scroll_edge_fade: 24.0,
                scroll_edge_soft: 0.78,
                scroll_edge_hard: 0.96,
                scroll_edge_reveal: 16.0,
                press_grow: 0.0,
                knob_grow: 0.0,
                knob_stretch: 0.0,
                knob_stretch_speed: 1.0,
                slider_track: 6.0,
                slider_knob_width: 16.0,
                slider_knob_height: 16.0,
            },
            VisualLanguage::Minimal => Self {
                radius_xs: 3.0,
                radius_sm: 6.0,
                radius_md: 8.0,
                radius_lg: 12.0,
                radius_xl: 16.0,
                control_shape: ControlShape::Rounded,
                control_radius: 8.0,
                chip_radius: 999.0,
                checkbox_radius: 3.0,
                card_radius: 12.0,
                popover_radius: 10.0,
                dialog_radius: 14.0,
                sidebar_radius: 0.0,
                sidebar_inset: 0.0,
                control_sm: h(26.0),
                control_md: h(32.0),
                control_lg: h(40.0),
                control_padding: h(14.0),
                stroke: 1.0,
                outlined: true,
                focus_ring_width: 2.0,
                focus_ring_offset: 2.0,
                row_height: h(32.0),
                scroll_edge_fade: 24.0,
                scroll_edge_soft: 0.78,
                scroll_edge_hard: 0.96,
                scroll_edge_reveal: 16.0,
                press_grow: 0.0,
                knob_grow: 0.0,
                knob_stretch: 0.0,
                knob_stretch_speed: 1.0,
                slider_track: 6.0,
                slider_knob_width: 16.0,
                slider_knob_height: 16.0,
            },
        }
    }

    /// Height of a toolbar item: a group of controls, or an action that
    /// stands beside one.
    pub fn toolbar_item(&self) -> f32 {
        match self.control_shape {
            // Tall enough to be a capsule, like the toolbar items of macOS.
            ControlShape::BySize => self.control_lg,
            _ => self.control_md + 4.0,
        }
    }

    /// Effective corner radius of a control of `height`.
    pub fn control_corner(&self, height: f32) -> f32 {
        match self.control_shape {
            ControlShape::Pill => height / 2.0,
            ControlShape::Rounded => self.control_radius,
            ControlShape::BySize if height >= self.control_lg => height / 2.0,
            ControlShape::BySize => self.control_radius.min(height / 2.0),
        }
    }
}

/// A drop shadow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: Rgba,
}

/// Elevation levels from resting (0) to modal (4).
#[derive(Clone, Debug, PartialEq)]
pub struct Elevation {
    pub levels: [Vec<Shadow>; 5],
}

impl Elevation {
    pub fn new(language: VisualLanguage, appearance: Appearance) -> Self {
        let base = if appearance.is_dark() { 0.45 } else { 0.12 };
        let strength = match language {
            VisualLanguage::LiquidGlass => 1.0,
            VisualLanguage::MaterialExpressive => 0.9,
            VisualLanguage::Professional => 0.7,
            VisualLanguage::Minimal => 0.45,
        };
        let a = base * strength;
        let s = |y: f32, blur: f32, alpha: f32| Shadow {
            x: 0.0,
            y,
            blur,
            spread: 0.0,
            color: Rgba::BLACK.with_alpha(alpha),
        };
        // A half-point contact line: it keeps the silhouette of a floating
        // surface crisp over content of the same tone, where blur alone
        // looks smeared.
        let contact = |alpha: f32| Shadow {
            x: 0.0,
            y: 0.0,
            blur: 0.0,
            spread: 0.5,
            color: Rgba::BLACK.with_alpha(alpha),
        };
        Self {
            levels: [
                vec![],
                vec![s(1.0, 2.0, a * 0.55), contact(a * 0.45)],
                vec![s(2.0, 8.0, a * 0.7), contact(a * 0.8)],
                vec![s(12.0, 32.0, a * 0.95), s(2.0, 6.0, a * 0.5), contact(a)],
                vec![s(24.0, 64.0, a * 1.2), s(6.0, 16.0, a * 0.6), contact(a)],
            ],
        }
    }

    pub fn level(&self, level: usize) -> &[Shadow] {
        &self.levels[level.min(4)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn density_scales_controls_not_text() {
        let compact = Geometry::new(VisualLanguage::Professional, Density::Compact);
        let comfy = Geometry::new(VisualLanguage::Professional, Density::Comfortable);
        assert!(compact.control_md < comfy.control_md);
        let a = TypeScale::for_language(VisualLanguage::Professional, 13.0);
        assert_eq!(a.body.size, 13.0);
    }

    #[test]
    fn languages_differ_in_geometry() {
        let glass = Geometry::new(VisualLanguage::LiquidGlass, Density::Regular);
        let pro = Geometry::new(VisualLanguage::Professional, Density::Regular);
        assert_eq!(glass.control_shape, ControlShape::BySize);
        assert_eq!(pro.control_shape, ControlShape::Rounded);
        assert!(glass.card_radius > pro.card_radius * 1.5);
        assert!(glass.sidebar_inset > 0.0 && pro.sidebar_inset == 0.0);
        // Small and medium controls are rounded rectangles; large ones and
        // toolbar items are capsules.
        assert_eq!(glass.control_corner(glass.control_sm), glass.control_radius);
        assert_eq!(glass.control_corner(glass.control_md), glass.control_radius);
        assert_eq!(
            glass.control_corner(glass.control_lg),
            glass.control_lg / 2.0
        );
        assert_eq!(glass.toolbar_item(), glass.control_lg);
        let material = Geometry::new(VisualLanguage::MaterialExpressive, Density::Regular);
        assert_eq!(material.control_corner(30.0), 15.0);
    }

    #[test]
    fn text_scaling() {
        let big = TypeScale::for_language(VisualLanguage::LiquidGlass, 19.5);
        assert_eq!(big.body.size, 19.5);
        assert!(big.large_title.size > 40.0);
    }

    #[test]
    fn elevation_increases() {
        let e = Elevation::new(VisualLanguage::LiquidGlass, Appearance::Light);
        assert!(e.level(0).is_empty());
        assert!(e.level(4)[0].blur > e.level(1)[0].blur);
        assert_eq!(e.level(99).len(), e.level(4).len());
    }
}
