//! Color science: sRGB, OKLab/OKLCH and WCAG 2.x contrast.
//!
//! PRISM generates palettes in OKLCH because its lightness axis is
//! perceptually uniform, so "tone 40" looks equally dark for any hue.

use std::fmt;

/// A non-premultiplied sRGB color with components in `0.0..=1.0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Rgba {
    pub const TRANSPARENT: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.0);
    pub const BLACK: Rgba = Rgba::new(0.0, 0.0, 0.0, 1.0);
    pub const WHITE: Rgba = Rgba::new(1.0, 1.0, 1.0, 1.0);

    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    /// From a `0xRRGGBB` literal, fully opaque.
    pub const fn hex(rgb: u32) -> Self {
        Self::new(
            ((rgb >> 16) & 0xff) as f32 / 255.0,
            ((rgb >> 8) & 0xff) as f32 / 255.0,
            (rgb & 0xff) as f32 / 255.0,
            1.0,
        )
    }

    /// From a `0xRRGGBBAA` literal.
    pub const fn hexa(rgba: u32) -> Self {
        Self::new(
            ((rgba >> 24) & 0xff) as f32 / 255.0,
            ((rgba >> 16) & 0xff) as f32 / 255.0,
            ((rgba >> 8) & 0xff) as f32 / 255.0,
            (rgba & 0xff) as f32 / 255.0,
        )
    }

    /// Parses `#RGB`, `#RRGGBB` or `#RRGGBBAA` (the `#` is optional).
    pub fn parse(text: &str) -> Option<Self> {
        let s = text.trim().trim_start_matches('#');
        let digit = |c: char| c.to_digit(16);
        match s.len() {
            3 => {
                let v: Vec<u32> = s.chars().map(digit).collect::<Option<_>>()?;
                Some(Self::hex(
                    ((v[0] * 17) << 16) | ((v[1] * 17) << 8) | (v[2] * 17),
                ))
            }
            6 => u32::from_str_radix(s, 16).ok().map(Self::hex),
            8 => u32::from_str_radix(s, 16).ok().map(Self::hexa),
            _ => None,
        }
    }

    pub fn with_alpha(self, a: f32) -> Self {
        Self {
            a: a.clamp(0.0, 1.0),
            ..self
        }
    }

    /// Linear interpolation in sRGB space (alpha included).
    pub fn mix(self, other: Rgba, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let l = |a: f32, b: f32| a + (b - a) * t;
        Self::new(
            l(self.r, other.r),
            l(self.g, other.g),
            l(self.b, other.b),
            l(self.a, other.a),
        )
    }

    /// Composites `self` over an opaque `background` (source-over).
    pub fn over(self, background: Rgba) -> Self {
        let a = self.a;
        Self::new(
            self.r * a + background.r * (1.0 - a),
            self.g * a + background.g * (1.0 - a),
            self.b * a + background.b * (1.0 - a),
            1.0,
        )
    }

    /// WCAG 2.x relative luminance of the opaque color.
    pub fn luminance(self) -> f32 {
        0.2126 * srgb_to_linear(self.r)
            + 0.7152 * srgb_to_linear(self.g)
            + 0.0722 * srgb_to_linear(self.b)
    }

    /// WCAG 2.x contrast ratio between two opaque colors (1.0..=21.0).
    pub fn contrast(self, other: Rgba) -> f32 {
        let (a, b) = (self.luminance(), other.luminance());
        let (hi, lo) = if a > b { (a, b) } else { (b, a) };
        (hi + 0.05) / (lo + 0.05)
    }

    pub fn to_oklch(self) -> Oklch {
        Oklab::from_rgba(self).to_oklch(self.a)
    }

    /// `0xRRGGBB`, ignoring alpha.
    pub fn to_srgb_u32(self) -> u32 {
        let c = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
        (c(self.r) << 16) | (c(self.g) << 8) | c(self.b)
    }

    /// `#RRGGBB` (alpha omitted when opaque).
    pub fn to_hex(self) -> String {
        let c = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        if self.a >= 0.999 {
            format!("#{:02X}{:02X}{:02X}", c(self.r), c(self.g), c(self.b))
        } else {
            format!(
                "#{:02X}{:02X}{:02X}{:02X}",
                c(self.r),
                c(self.g),
                c(self.b),
                c(self.a)
            )
        }
    }

    pub fn is_dark(self) -> bool {
        self.luminance() < 0.18
    }
}

impl fmt::Display for Rgba {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}

fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(c: f32) -> f32 {
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// A color in the OKLab space (Björn Ottosson, 2020).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oklab {
    pub l: f32,
    pub a: f32,
    pub b: f32,
}

impl Oklab {
    pub fn from_rgba(c: Rgba) -> Self {
        let (r, g, b) = (
            srgb_to_linear(c.r),
            srgb_to_linear(c.g),
            srgb_to_linear(c.b),
        );
        let l = 0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b;
        let m = 0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b;
        let s = 0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b;
        let (l, m, s) = (l.cbrt(), m.cbrt(), s.cbrt());
        Self {
            l: 0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
            a: 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
            b: 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
        }
    }

    /// Converts to linear sRGB without gamut clipping.
    fn to_linear(self) -> (f32, f32, f32) {
        let l = self.l + 0.396_337_78 * self.a + 0.215_803_76 * self.b;
        let m = self.l - 0.105_561_346 * self.a - 0.063_854_17 * self.b;
        let s = self.l - 0.089_484_18 * self.a - 1.291_485_5 * self.b;
        let (l, m, s) = (l * l * l, m * m * m, s * s * s);
        (
            4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
            -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
            -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
        )
    }

    pub fn to_oklch(self, alpha: f32) -> Oklch {
        let c = (self.a * self.a + self.b * self.b).sqrt();
        let mut h = self.b.atan2(self.a).to_degrees();
        if h < 0.0 {
            h += 360.0;
        }
        Oklch {
            l: self.l,
            c,
            h,
            alpha,
        }
    }
}

/// A color in cylindrical OKLab: lightness `0..1`, chroma `0..~0.4`, hue degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oklch {
    pub l: f32,
    pub c: f32,
    pub h: f32,
    pub alpha: f32,
}

impl Oklch {
    pub const fn new(l: f32, c: f32, h: f32) -> Self {
        Self {
            l,
            c,
            h,
            alpha: 1.0,
        }
    }

    fn lab(self) -> Oklab {
        let h = self.h.to_radians();
        Oklab {
            l: self.l,
            a: self.c * h.cos(),
            b: self.c * h.sin(),
        }
    }

    fn in_gamut(self) -> bool {
        let (r, g, b) = self.lab().to_linear();
        let eps = 1e-4;
        (-eps..=1.0 + eps).contains(&r)
            && (-eps..=1.0 + eps).contains(&g)
            && (-eps..=1.0 + eps).contains(&b)
    }

    /// Converts to sRGB, reducing chroma (keeping lightness and hue) until the
    /// color fits the sRGB gamut — the CSS Color 4 gamut-mapping strategy.
    pub fn to_rgba(self) -> Rgba {
        let l = self.l.clamp(0.0, 1.0);
        let mut color = Oklch { l, ..self };
        if !color.in_gamut() {
            let (mut lo, mut hi) = (0.0_f32, color.c);
            for _ in 0..24 {
                let mid = (lo + hi) * 0.5;
                if (Oklch { c: mid, ..color }).in_gamut() {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            color.c = lo;
        }
        let (r, g, b) = color.lab().to_linear();
        Rgba::new(
            linear_to_srgb(r.clamp(0.0, 1.0)),
            linear_to_srgb(g.clamp(0.0, 1.0)),
            linear_to_srgb(b.clamp(0.0, 1.0)),
            self.alpha,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32, eps: f32) -> bool {
        (a - b).abs() <= eps
    }

    #[test]
    fn parses_hex_forms() {
        assert_eq!(Rgba::parse("#fff"), Some(Rgba::WHITE));
        assert_eq!(Rgba::parse("000000"), Some(Rgba::BLACK));
        assert_eq!(Rgba::parse("#00000000"), Some(Rgba::TRANSPARENT));
        assert_eq!(Rgba::parse("#12"), None);
        assert_eq!(Rgba::hex(0x0A84FF).to_hex(), "#0A84FF");
    }

    #[test]
    fn wcag_contrast_reference_values() {
        assert!(close(Rgba::BLACK.contrast(Rgba::WHITE), 21.0, 0.01));
        assert!(close(Rgba::WHITE.contrast(Rgba::WHITE), 1.0, 0.001));
        // #767676 on white is the canonical 4.54:1 AA threshold color.
        assert!(close(Rgba::hex(0x767676).contrast(Rgba::WHITE), 4.54, 0.02));
    }

    #[test]
    fn oklch_round_trip() {
        for hex in [0x0A84FF, 0xFF453A, 0x30D158, 0x5E5CE6, 0x8E8E93, 0xFFD60A] {
            let c = Rgba::hex(hex);
            let back = c.to_oklch().to_rgba();
            assert!(
                close(c.r, back.r, 0.002) && close(c.g, back.g, 0.002) && close(c.b, back.b, 0.002),
                "{hex:06X} -> {back}"
            );
        }
    }

    #[test]
    fn gamut_mapping_stays_in_range_and_keeps_lightness() {
        let wild = Oklch::new(0.7, 0.5, 145.0).to_rgba();
        for v in [wild.r, wild.g, wild.b] {
            assert!((0.0..=1.0).contains(&v));
        }
        assert!(close(wild.to_oklch().l, 0.7, 0.01));
    }

    #[test]
    fn compositing() {
        let half_black = Rgba::BLACK.with_alpha(0.5);
        let c = half_black.over(Rgba::WHITE);
        assert!(close(c.r, 0.5, 1e-6) && c.a == 1.0);
    }
}
