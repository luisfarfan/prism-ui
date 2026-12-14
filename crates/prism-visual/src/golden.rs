//! Golden images: checked-in captures that later renders must match.

use std::path::Path;

use anyhow::{Context as _, Result, bail};
use image::RgbaImage;

/// Share of pixels allowed to differ: antialiasing noise, not design changes.
pub const MAX_MISMATCH: f64 = 0.001;
/// Per-channel difference below which two pixels count as equal.
pub const TOLERANCE: u8 = 3;

/// Whether `PRISM_UPDATE_GOLDENS` asks to record instead of compare.
pub fn updating() -> bool {
    std::env::var_os("PRISM_UPDATE_GOLDENS").is_some()
}

/// Share of pixels with a channel further apart than `tolerance`, and an
/// image of where they are. Images of different sizes differ completely.
pub fn mismatch(a: &RgbaImage, b: &RgbaImage, tolerance: u8) -> (f64, RgbaImage) {
    if a.dimensions() != b.dimensions() {
        return (1.0, a.clone());
    }
    let mut diff = RgbaImage::new(a.width(), a.height());
    let mut bad = 0u64;
    for (x, y, pa) in a.enumerate_pixels() {
        let pb = b.get_pixel(x, y);
        let off =
            pa.0.iter()
                .zip(pb.0)
                .any(|(p, q)| p.abs_diff(q) > tolerance);
        let shade = if off {
            bad += 1;
            [255, 0, 255, 255]
        } else {
            let l = (pa.0[..3].iter().map(|c| u16::from(*c)).sum::<u16>() / 12) as u8;
            [l, l, l, 255]
        };
        diff.put_pixel(x, y, image::Rgba(shade));
    }
    (bad as f64 / f64::from(a.width() * a.height()), diff)
}

/// Compares `image` with `golden`, or records it under
/// `PRISM_UPDATE_GOLDENS=1`. On mismatch writes `<stem>-diff.png` to `out`.
pub fn check(image: &RgbaImage, golden: &Path, out: &Path) -> Result<()> {
    if updating() {
        if let Some(dir) = golden.parent() {
            std::fs::create_dir_all(dir)?;
        }
        return image
            .save(golden)
            .with_context(|| format!("writing {}", golden.display()));
    }
    if !golden.exists() {
        bail!(
            "no golden at {}; record it with PRISM_UPDATE_GOLDENS=1",
            golden.display()
        );
    }
    let expected = image::open(golden)?.to_rgba8();
    let (share, diff) = mismatch(image, &expected, TOLERANCE);
    if share > MAX_MISMATCH {
        let stem = golden.file_stem().unwrap_or_default().to_string_lossy();
        let path = out.join(format!("{stem}-diff.png"));
        diff.save(&path)?;
        bail!(
            "{:.2}% of pixels differ; see {}",
            share * 100.0,
            path.display()
        );
    }
    Ok(())
}
