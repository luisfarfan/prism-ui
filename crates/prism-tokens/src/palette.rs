//! Tonal palettes and contrast-aware color selection.

use crate::color::{Oklch, Rgba};

/// A hue/chroma family addressable by perceptual tone (`0` black … `100` white).
///
/// Similar in spirit to Material's tonal palettes, but computed in OKLCH
/// instead of HCT (PRISM does not claim HCT compatibility).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TonalPalette {
    pub hue: f32,
    pub chroma: f32,
}

impl TonalPalette {
    pub const fn new(hue: f32, chroma: f32) -> Self {
        Self { hue, chroma }
    }

    /// The palette of a seed color, keeping its hue and chroma.
    pub fn from_seed(seed: Rgba) -> Self {
        let lch = seed.to_oklch();
        Self {
            hue: lch.h,
            chroma: lch.c,
        }
    }

    /// A neutral (low chroma) palette tinted toward this palette's hue.
    pub fn neutral(self, chroma: f32) -> Self {
        Self {
            hue: self.hue,
            chroma,
        }
    }

    /// The color at `tone` (`0.0..=100.0`). Chroma tapers toward black and
    /// white so extreme tones stay in gamut and read as neutral.
    pub fn tone(self, tone: f32) -> Rgba {
        let t = (tone / 100.0).clamp(0.0, 1.0);
        let taper = (1.0 - (2.0 * t - 1.0).powi(4)).max(0.0);
        Oklch::new(t, self.chroma * taper.sqrt(), self.hue).to_rgba()
    }
}

/// Moves `fg`'s OKLCH lightness away from `bg` until the WCAG contrast is at
/// least `ratio`, or the extreme is reached. Hue and chroma are preserved.
pub fn ensure_contrast(fg: Rgba, bg: Rgba, ratio: f32) -> Rgba {
    if fg.with_alpha(1.0).contrast(bg) >= ratio {
        return fg;
    }
    let lch = fg.to_oklch();
    let darker = bg.luminance() > 0.18;
    let mut l = lch.l;
    for _ in 0..100 {
        l = if darker { l - 0.01 } else { l + 0.01 };
        let candidate = Oklch {
            l: l.clamp(0.0, 1.0),
            ..lch
        }
        .to_rgba();
        if candidate.contrast(bg) >= ratio || !(0.0..=1.0).contains(&l) {
            return candidate.with_alpha(fg.a);
        }
    }
    if darker { Rgba::BLACK } else { Rgba::WHITE }
}

/// Picks black-ish or white-ish text for an opaque background, whichever
/// contrasts more.
pub fn on_color(bg: Rgba) -> Rgba {
    if Rgba::WHITE.contrast(bg) >= Rgba::BLACK.contrast(bg) {
        Rgba::WHITE
    } else {
        Rgba::hex(0x111114)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tones_are_monotonic_in_luminance() {
        let p = TonalPalette::from_seed(Rgba::hex(0x0A84FF));
        let mut last = -1.0;
        for t in (0..=100).step_by(5) {
            let l = p.tone(t as f32).luminance();
            assert!(l >= last - 1e-4, "tone {t} not monotonic");
            last = l;
        }
        assert!(p.tone(0.0).luminance() < 0.01);
        assert!(p.tone(100.0).luminance() > 0.98);
    }

    #[test]
    fn ensure_contrast_reaches_target() {
        let bg = Rgba::WHITE;
        let fg = ensure_contrast(Rgba::hex(0x66B2FF), bg, 4.5);
        assert!(fg.contrast(bg) >= 4.5);
        let dark_bg = Rgba::hex(0x1C1C1E);
        let fg = ensure_contrast(Rgba::hex(0x0040A0), dark_bg, 4.5);
        assert!(fg.contrast(dark_bg) >= 4.5);
    }

    #[test]
    fn on_color_is_readable() {
        for bg in [0x0A84FF, 0xFFD60A, 0x30D158, 0x1C1C1E, 0xF2F2F7] {
            let bg = Rgba::hex(bg);
            assert!(on_color(bg).contrast(bg) >= 3.0);
        }
    }
}
