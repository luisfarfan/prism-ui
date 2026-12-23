//! Landscapes painted by code, so Atlas has pictures without shipping any
//! photograph: a sky, a sun or stars, ridges fading into haze and, for some,
//! water that mirrors them. Every scene is a pure function of its numbers.

/// A color in sRGB, 0 to 1 per channel.
pub type Rgb = [f32; 3];

const fn rgb(hex: u32) -> Rgb {
    [
        ((hex >> 16) & 0xFF) as f32 / 255.0,
        ((hex >> 8) & 0xFF) as f32 / 255.0,
        (hex & 0xFF) as f32 / 255.0,
    ]
}

/// What the ridges are made of.
#[derive(Clone, Copy, PartialEq)]
pub enum Relief {
    /// Sharp summits.
    Peaks,
    /// Rounded hills.
    Hills,
    /// Long, smooth crests.
    Dunes,
}

#[derive(Clone, Copy)]
pub struct Scene {
    seed: u32,
    /// Zenith, middle and horizon.
    sky: [Rgb; 3],
    /// Position (0 to 1), radius relative to the height, and color.
    sun: Option<(f32, f32, f32, Rgb)>,
    /// The farthest ridge takes this color, the nearest `ground`.
    haze: Rgb,
    ground: Rgb,
    relief: Relief,
    layers: usize,
    /// Where the farthest ridge starts, from the top (0 to 1).
    horizon: f32,
    /// Height of the water from the bottom (0 to 1).
    water: Option<f32>,
    stars: bool,
    aurora: Option<Rgb>,
    clouds: f32,
}

const BASE: Scene = Scene {
    seed: 1,
    sky: [rgb(0x1B2A4A), rgb(0x4A6FA5), rgb(0xF2C6A0)],
    sun: None,
    haze: rgb(0x9FB4CC),
    ground: rgb(0x0E1622),
    relief: Relief::Hills,
    layers: 5,
    horizon: 0.5,
    water: None,
    stars: false,
    aurora: None,
    clouds: 0.0,
};

/// One scene per place, in the order of `PLACES`.
pub const SCENES: [Scene; 12] = [
    // Lofoten: a fjord at dusk.
    Scene {
        seed: 11,
        sky: [rgb(0x1D2B53), rgb(0x7B6C9C), rgb(0xF6B48F)],
        sun: Some((0.68, 0.5, 0.05, rgb(0xFFE3B8))),
        haze: rgb(0x8E86A8),
        ground: rgb(0x10142A),
        relief: Relief::Peaks,
        layers: 4,
        horizon: 0.3,
        water: Some(0.3),
        clouds: 0.5,
        ..BASE
    },
    // Torres del Paine: a clear morning.
    Scene {
        seed: 23,
        sky: [rgb(0x2E6FB7), rgb(0x8CC1EA), rgb(0xE8F1F5)],
        haze: rgb(0xA9C3D9),
        ground: rgb(0x16283A),
        relief: Relief::Peaks,
        layers: 5,
        horizon: 0.32,
        clouds: 0.7,
        ..BASE
    },
    // Wadi Rum: late afternoon.
    Scene {
        seed: 37,
        sky: [rgb(0x7A4B6A), rgb(0xE08A5B), rgb(0xFAD9A1)],
        sun: Some((0.3, 0.42, 0.06, rgb(0xFFF1CF))),
        haze: rgb(0xE2A476),
        ground: rgb(0x3A1712),
        relief: Relief::Hills,
        layers: 5,
        horizon: 0.45,
        ..BASE
    },
    // Tromsø: aurora.
    Scene {
        seed: 41,
        sky: [rgb(0x050B1A), rgb(0x0B1F33), rgb(0x16404A)],
        haze: rgb(0x1D3A4A),
        ground: rgb(0x03060C),
        relief: Relief::Peaks,
        layers: 3,
        horizon: 0.6,
        water: Some(0.2),
        stars: true,
        aurora: Some(rgb(0x4DF0A6)),
        ..BASE
    },
    // Isle of Skye: mist.
    Scene {
        seed: 53,
        sky: [rgb(0x7E8F9A), rgb(0xB6C2C4), rgb(0xE3E6DF)],
        haze: rgb(0xB9C6BF),
        ground: rgb(0x16261B),
        relief: Relief::Hills,
        layers: 6,
        horizon: 0.38,
        clouds: 0.9,
        ..BASE
    },
    // Kawaguchiko: the lake before sunrise.
    Scene {
        seed: 67,
        sky: [rgb(0x35407A), rgb(0xC97B9B), rgb(0xFFD0A6)],
        haze: rgb(0xB08AA6),
        ground: rgb(0x1A1730),
        relief: Relief::Hills,
        layers: 3,
        horizon: 0.5,
        water: Some(0.34),
        ..BASE
    },
    // Sossusvlei: dunes at noon.
    Scene {
        seed: 71,
        sky: [rgb(0x2F7FC1), rgb(0x8DC4E8), rgb(0xF3E2C0)],
        sun: Some((0.8, 0.16, 0.035, rgb(0xFFFFFF))),
        haze: rgb(0xF0B070),
        ground: rgb(0x8A2E12),
        relief: Relief::Dunes,
        layers: 5,
        horizon: 0.46,
        ..BASE
    },
    // Dolomites: alpenglow.
    Scene {
        seed: 83,
        sky: [rgb(0x3B4C8C), rgb(0xD98BA0), rgb(0xFFD9B0)],
        haze: rgb(0xE9A7A0),
        ground: rgb(0x231A2E),
        relief: Relief::Peaks,
        layers: 5,
        horizon: 0.28,
        clouds: 0.3,
        ..BASE
    },
    // Big Sur: the sun on the water.
    Scene {
        seed: 97,
        sky: [rgb(0x254A7C), rgb(0xF08A4B), rgb(0xFFD27A)],
        sun: Some((0.42, 0.45, 0.07, rgb(0xFFF4D6))),
        haze: rgb(0xC9805A),
        ground: rgb(0x1B0F14),
        relief: Relief::Hills,
        layers: 3,
        horizon: 0.5,
        water: Some(0.3),
        clouds: 0.4,
        ..BASE
    },
    // Atacama: a moonless night.
    Scene {
        seed: 101,
        sky: [rgb(0x070714), rgb(0x1B1440), rgb(0x5A2E5E)],
        haze: rgb(0x4A2B55),
        ground: rgb(0x0A0610),
        relief: Relief::Dunes,
        layers: 4,
        horizon: 0.62,
        stars: true,
        ..BASE
    },
    // Banff: a glacial lake.
    Scene {
        seed: 113,
        sky: [rgb(0x3F86C4), rgb(0xA6D4EE), rgb(0xEAF4F2)],
        haze: rgb(0x9DC2C9),
        ground: rgb(0x0E2A2A),
        relief: Relief::Peaks,
        layers: 4,
        horizon: 0.3,
        water: Some(0.32),
        clouds: 0.5,
        ..BASE
    },
    // Serengeti: sunset over the plain.
    Scene {
        seed: 127,
        sky: [rgb(0x5B2A5E), rgb(0xE8622F), rgb(0xFFC65A)],
        sun: Some((0.6, 0.6, 0.1, rgb(0xFFE9A8))),
        haze: rgb(0xC65A2A),
        ground: rgb(0x1A0B08),
        relief: Relief::Dunes,
        layers: 3,
        horizon: 0.68,
        ..BASE
    },
];

fn hash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^ (x >> 16)
}

/// 0 to 1.
fn unit(x: u32) -> f32 {
    (hash(x) >> 8) as f32 / 16_777_216.0
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn noise1(x: f32, seed: u32) -> f32 {
    let i = x.floor();
    let f = smooth(x - i);
    let i = i as i32 as u32;
    let a = unit(i.wrapping_add(seed.wrapping_mul(0x9E37_79B9)));
    let b = unit(
        i.wrapping_add(1)
            .wrapping_add(seed.wrapping_mul(0x9E37_79B9)),
    );
    a + (b - a) * f
}

fn noise2(x: f32, y: f32, seed: u32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (smooth(x - ix), smooth(y - iy));
    let (ix, iy) = (ix as i32 as u32, iy as i32 as u32);
    let at = |dx: u32, dy: u32| {
        unit(
            ix.wrapping_add(dx)
                .wrapping_mul(0x27D4_EB2D)
                .wrapping_add(iy.wrapping_add(dy).wrapping_mul(0x1656_67B1))
                .wrapping_add(seed),
        )
    };
    let top = at(0, 0) + (at(1, 0) - at(0, 0)) * fx;
    let bottom = at(0, 1) + (at(1, 1) - at(0, 1)) * fx;
    top + (bottom - top) * fy
}

/// The crest of ridge `layer` (0 is the farthest) at `x` (0 to 1), as a
/// fraction of the height from the top.
fn crest(scene: &Scene, layer: usize, x: f32) -> f32 {
    let depth = layer as f32 / scene.layers.max(2).saturating_sub(1) as f32;
    let floor = scene.water.map_or(1.0, |w| 1.0 - w);
    let base = scene.horizon + (floor - scene.horizon) * depth * 0.82;
    let seed = scene.seed.wrapping_add(layer as u32 * 31);
    let (octaves, frequency, height) = match scene.relief {
        Relief::Peaks => (5, 2.2 + depth * 1.6, 0.26 * (1.0 - depth * 0.55)),
        Relief::Hills => (4, 1.6 + depth * 1.4, 0.16 * (1.0 - depth * 0.4)),
        Relief::Dunes => (2, 1.1 + depth * 0.9, 0.12 * (1.0 - depth * 0.3)),
    };
    let (mut sum, mut amplitude, mut f, mut total) = (0.0, 1.0, frequency, 0.0);
    for octave in 0..octaves {
        let n = noise1(x * f + seed as f32 * 0.37, seed.wrapping_add(octave));
        // Folding the noise makes summits; leaving it makes slopes.
        let n = if scene.relief == Relief::Peaks {
            1.0 - (2.0 * n - 1.0).abs()
        } else {
            n
        };
        sum += n * amplitude;
        total += amplitude;
        amplitude *= 0.5;
        f *= 2.03;
    }
    base - (sum / total - 0.35) * height
}

fn sky(scene: &Scene, x: f32, y: f32, aspect: f32, px: u32) -> Rgb {
    let [zenith, middle, horizon] = scene.sky;
    let t = (y / scene.horizon.max(0.2)).clamp(0.0, 1.0);
    let mut c = if t < 0.55 {
        mix(zenith, middle, t / 0.55)
    } else {
        mix(middle, horizon, (t - 0.55) / 0.45)
    };
    if scene.stars {
        let h = hash(px.wrapping_mul(0x9E37_79B9).wrapping_add(scene.seed));
        if h.is_multiple_of(700) {
            let bright = 0.35 + 0.65 * unit(h);
            c = mix(c, [1.0, 1.0, 1.0], bright * (1.0 - t * 0.8));
        }
    }
    if let Some(color) = scene.aurora {
        let sway = noise1(x * 3.0, scene.seed) * 0.18 + noise1(x * 9.0, scene.seed + 5) * 0.05;
        let band = y - (0.2 + sway);
        let curtain = (-band * band / 0.012).exp() * (0.5 + 0.5 * noise1(x * 40.0, scene.seed + 9));
        let veil = if band > 0.0 {
            (-band / 0.16).exp() * 0.35
        } else {
            0.0
        };
        c = mix(
            c,
            color,
            (curtain * 0.85 + veil * noise1(x * 22.0, scene.seed + 3)).min(0.9),
        );
    }
    if scene.clouds > 0.0 {
        let n = noise2(x * 3.0 * aspect, y * 9.0, scene.seed + 17) * 0.6
            + noise2(x * 7.0 * aspect, y * 20.0, scene.seed + 19) * 0.3
            + noise2(x * 15.0 * aspect, y * 44.0, scene.seed + 23) * 0.1;
        let cover = ((n - (0.62 - scene.clouds * 0.2)) / 0.22).clamp(0.0, 1.0);
        let lit = mix(horizon, [1.0, 1.0, 1.0], 0.45);
        c = mix(c, lit, smooth(cover) * 0.55 * (0.35 + 0.65 * t));
    }
    if let Some((sx, sy, radius, color)) = scene.sun {
        let (dx, dy) = ((x - sx) * aspect, y - sy);
        let d = (dx * dx + dy * dy).sqrt();
        let glow = (-d / (radius * 3.5)).exp() * 0.55;
        let disc = ((radius - d) / 0.004).clamp(0.0, 1.0);
        c = mix(c, color, (glow + disc).min(1.0));
    }
    c
}

/// The scene at `x`, `y` (0 to 1), before water.
fn land(scene: &Scene, crests: &[Vec<f32>], col: usize, x: f32, y: f32, h: f32, px: u32) -> Rgb {
    let aspect = crests[0].len() as f32 / h;
    let mut c = sky(scene, x, y, aspect, px);
    let last = scene.layers.saturating_sub(1).max(1) as f32;
    for (layer, crest) in crests.iter().enumerate() {
        let edge = ((y - crest[col]) * h + 0.5).clamp(0.0, 1.0);
        if edge > 0.0 {
            let depth = layer as f32 / last;
            let mut ridge = mix(scene.haze, scene.ground, depth.powf(0.8));
            // Haze gathers at the foot of each ridge.
            let below = ((y - crest[col]) / 0.25).clamp(0.0, 1.0);
            ridge = mix(ridge, scene.haze, (1.0 - depth) * below * 0.35);
            c = mix(c, ridge, edge);
        }
    }
    c
}

/// Paints `scene` and returns it as a 24-bit BMP file, which GPUI decodes.
pub fn paint(scene: &Scene, width: u32, height: u32) -> Vec<u8> {
    let (w, h) = (width as usize, height as usize);
    let crests: Vec<Vec<f32>> = (0..scene.layers)
        .map(|layer| {
            (0..w)
                .map(|col| crest(scene, layer, col as f32 / w as f32))
                .collect()
        })
        .collect();
    let shore = scene.water.map(|water| 1.0 - water);
    let row = (w * 3).div_ceil(4) * 4;
    let mut file = Vec::with_capacity(54 + row * h);
    file.extend_from_slice(b"BM");
    file.extend_from_slice(&((54 + row * h) as u32).to_le_bytes());
    file.extend_from_slice(&[0; 4]);
    file.extend_from_slice(&54u32.to_le_bytes());
    file.extend_from_slice(&40u32.to_le_bytes());
    file.extend_from_slice(&(width as i32).to_le_bytes());
    // A negative height stores the rows top to bottom.
    file.extend_from_slice(&(-(height as i32)).to_le_bytes());
    file.extend_from_slice(&1u16.to_le_bytes());
    file.extend_from_slice(&24u16.to_le_bytes());
    file.extend_from_slice(&[0; 24]);
    for line in 0..h {
        let y = line as f32 / h as f32;
        for col in 0..w {
            let x = col as f32 / w as f32;
            let px = (line * w + col) as u32;
            let c = match shore {
                Some(shore) if y > shore => {
                    // The mirror image, broken by ripples that lengthen
                    // toward the viewer.
                    let depth = (y - shore) / (1.0 - shore);
                    let ripple =
                        (noise2(x * 6.0, y * 160.0, scene.seed + 29) - 0.5) * 0.02 * (0.3 + depth);
                    let sx = (x + ripple).clamp(0.0, 0.9999);
                    let sy = (2.0 * shore - y + ripple * 0.5).clamp(0.0, shore);
                    let mirrored = land(
                        scene,
                        &crests,
                        (sx * w as f32) as usize,
                        sx,
                        sy,
                        h as f32,
                        px,
                    );
                    mix(mirrored, scene.ground, 0.18 + depth * 0.3)
                }
                _ => land(scene, &crests, col, x, y, h as f32, px),
            };
            // A little grain hides the banding of smooth gradients.
            let grain = (unit(px ^ scene.seed.rotate_left(13)) - 0.5) * (3.0 / 255.0);
            for channel in [2, 1, 0] {
                file.push(((c[channel] + grain).clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
            }
        }
        file.resize(54 + row * (line + 1), 0);
    }
    file
}
