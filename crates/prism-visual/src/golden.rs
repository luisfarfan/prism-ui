//! Golden images: checked-in captures that later renders must match.

use std::path::Path;

use anyhow::{Context as _, Result, bail};
use image::RgbaImage;

/// Share of pixels allowed to differ: antialiasing noise, not design changes.
pub const MAX_MISMATCH: f64 = 0.001;
/// Per-channel difference below which two pixels count as equal.
pub const TOLERANCE: u8 = 3;

/// The file, next to the goldens, naming the system they were recorded on.
pub const SYSTEM_FILE: &str = "SYSTEM";

/// This system, as goldens are keyed: the macOS major version, else the OS.
/// Text rasterization changes between macOS releases, so pixels recorded on
/// one are not a reference for another.
pub fn system() -> String {
    if cfg!(target_os = "macos")
        && let Ok(out) = std::process::Command::new("sw_vers")
            .arg("-productVersion")
            .output()
        && let Some(major) = String::from_utf8_lossy(&out.stdout)
            .trim()
            .split('.')
            .next()
        && !major.is_empty()
    {
        return format!("macos-{major}");
    }
    std::env::consts::OS.to_owned()
}

/// Whether the goldens in `dir` were recorded on this system and can be
/// compared pixel for pixel. Goldens with no record of their system always are.
pub fn comparable(dir: &Path) -> bool {
    std::fs::read_to_string(dir.join(SYSTEM_FILE)).map_or(true, |s| s.trim() == system())
}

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
/// Goldens recorded on another system (see [`comparable`]) are not compared.
pub fn check(image: &RgbaImage, golden: &Path, out: &Path) -> Result<()> {
    if updating() {
        if let Some(dir) = golden.parent() {
            std::fs::create_dir_all(dir)?;
            std::fs::write(dir.join(SYSTEM_FILE), format!("{}\n", system()))?;
        }
        return image
            .save(golden)
            .with_context(|| format!("writing {}", golden.display()));
    }
    if golden.parent().is_some_and(|dir| !comparable(dir)) {
        return Ok(());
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
