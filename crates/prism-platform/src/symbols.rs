//! SF Symbols rasterised through public AppKit API.
//!
//! `NSImage(systemSymbolName:)` (macOS 11+) is the documented way for an
//! app to draw Apple's symbols; the glyphs come from the running system and
//! are never bundled, which keeps PRISM inside the SF Symbols license
//! (symbols may be used in apps on Apple platforms only). Elsewhere this
//! returns `None` and callers fall back to Lucide.

/// A rasterised symbol: PNG bytes and their pixel size.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymbolImage {
    pub png: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

/// Renders SF Symbol `name` at `point_size` points × `scale` (device pixels
/// per point), with `weight` as an `NSFontWeight` (0.0 regular, 0.23
/// medium, 0.3 semibold, 0.4 bold) and a single sRGB `color`.
/// `None` when the symbol does not exist on this system or off macOS.
pub fn sf_symbol(
    name: &str,
    point_size: f64,
    weight: f64,
    color: [f32; 4],
    scale: f64,
) -> Option<SymbolImage> {
    imp::render(name, point_size, weight, color, scale)
}

#[cfg(target_os = "macos")]
mod imp {
    use super::SymbolImage;
    use objc2_app_kit::{
        NSBitmapImageFileType, NSBitmapImageRep, NSColor, NSImage, NSImageSymbolConfiguration,
        NSImageSymbolScale,
    };
    use objc2_foundation::{NSArray, NSDictionary, NSString};

    pub fn render(
        name: &str,
        point_size: f64,
        weight: f64,
        color: [f32; 4],
        scale: f64,
    ) -> Option<SymbolImage> {
        let base = NSImage::imageWithSystemSymbolName_accessibilityDescription(
            &NSString::from_str(name),
            None,
        )?;
        let sizing = NSImageSymbolConfiguration::configurationWithPointSize_weight_scale(
            point_size * scale.max(1.0),
            weight,
            NSImageSymbolScale::Medium,
        );
        let [r, g, b, a] = color.map(f64::from);
        let ink = NSColor::colorWithSRGBRed_green_blue_alpha(r, g, b, a);
        let palette = NSImageSymbolConfiguration::configurationWithPaletteColors(
            &NSArray::from_retained_slice(&[ink]),
        );
        let config = sizing.configurationByApplyingConfiguration(&palette);
        let image = base.imageWithSymbolConfiguration(&config)?;
        let tiff = image.TIFFRepresentation()?;
        let rep = NSBitmapImageRep::imageRepWithData(&tiff)?;
        // SAFETY: `properties` is an empty dictionary of the documented
        // key/value types; PNG is a supported file type.
        let png = unsafe {
            rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
        }?;
        Some(SymbolImage {
            png: png.to_vec(),
            width: rep.pixelsWide().max(0) as u32,
            height: rep.pixelsHigh().max(0) as u32,
        })
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use super::SymbolImage;

    pub fn render(_: &str, _: f64, _: f64, _: [f32; 4], _: f64) -> Option<SymbolImage> {
        None
    }
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg(target_os = "macos")]
    fn renders_a_system_symbol_and_rejects_unknown_names() {
        let img = super::sf_symbol("star.fill", 16.0, 0.0, [0.0, 0.0, 0.0, 1.0], 2.0)
            .expect("star.fill exists on macOS 11+");
        assert!(img.png.starts_with(&[0x89, b'P', b'N', b'G']));
        assert!(
            img.width >= 24 && img.height >= 24,
            "{}x{}",
            img.width,
            img.height
        );
        assert!(super::sf_symbol("no.such.symbol.prism", 16.0, 0.0, [0.0; 4], 2.0).is_none());
    }

    #[test]
    #[cfg(not(target_os = "macos"))]
    fn unavailable_off_macos() {
        assert!(super::sf_symbol("star.fill", 16.0, 0.0, [0.0; 4], 1.0).is_none());
    }
}
