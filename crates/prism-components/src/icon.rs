//! Icons. PRISM draws the Lucide catalog from GPUI Kit assets on every
//! platform (ADR 0007). [`Symbol`] optionally uses Apple's SF Symbols on
//! macOS, rendered by the system at runtime, with a Lucide fallback.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

pub use gpui_kit::assets::IconName;
use gpui_kit::{
    App, Hsla, Image, ImageFormat, ImageSource, IntoElement, ObjectFit, RenderImage, RenderOnce,
    SharedString, Styled, StyledImage as _, Window, img, px, svg,
};
use prism_tokens::Rgba;

use crate::text::Tone;
use crate::theme::{ActivePrism, ToHsla};

/// A themed vector icon.
#[derive(IntoElement)]
pub struct Icon {
    name: IconName,
    size: Option<f32>,
    tone: Option<Tone>,
    color: Option<Rgba>,
}

impl Icon {
    pub fn new(name: IconName) -> Self {
        Self {
            name,
            size: None,
            tone: None,
            color: None,
        }
    }

    /// Size in points. Defaults to the body text size + 3.
    pub fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }

    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }
}

impl From<IconName> for Icon {
    fn from(name: IconName) -> Self {
        Icon::new(name)
    }
}

impl RenderOnce for Icon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let size = self
            .size
            .unwrap_or(cx.prism().tokens().typography.body.size + 3.0);
        let color = self
            .color
            .or_else(|| self.tone.map(|t| t.color(cx)))
            .map(|c| c.hsla())
            .unwrap_or_else(|| window.text_style().color);
        svg()
            .path(self.name.path())
            .flex_shrink_0()
            .size(px(size))
            .text_color(color)
    }
}

/// An SF Symbol on macOS (drawn by the system through public AppKit API,
/// never bundled) and the given Lucide icon everywhere else, or when the
/// symbol does not exist on the running macOS version.
///
/// ```ignore
/// Symbol::new("magnifyingglass", IconName::Search).size(16.)
/// ```
#[derive(IntoElement)]
pub struct Symbol {
    name: SharedString,
    fallback: IconName,
    size: Option<f32>,
    tone: Option<Tone>,
    color: Option<Rgba>,
    weight: f64,
}

impl Symbol {
    pub fn new(name: impl Into<SharedString>, fallback: IconName) -> Self {
        Self {
            name: name.into(),
            fallback,
            size: None,
            tone: None,
            color: None,
            weight: 0.0,
        }
    }
    pub fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }
    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }
    /// `NSFontWeight`: 0.0 regular, 0.23 medium, 0.3 semibold, 0.4 bold.
    pub fn weight(mut self, weight: f64) -> Self {
        self.weight = weight;
        self
    }
}

type SymbolKey = (SharedString, u32, u64, [u32; 4], u32);

thread_local! {
    static SYMBOLS: RefCell<HashMap<SymbolKey, Option<Arc<RenderImage>>>> = RefCell::new(HashMap::new());
}

/// Rasterises (AppKit) and decodes (GPUI) a symbol synchronously, once per
/// key. Decoding here instead of handing `img` an `Image` avoids GPUI's
/// asynchronous asset path, which can leave the symbol unpainted until
/// something else redraws the view.
fn symbol_image(
    name: &SharedString,
    size: f32,
    weight: f64,
    color: Hsla,
    scale: f32,
    window: &mut Window,
    cx: &App,
) -> Option<Arc<RenderImage>> {
    let rgba = color.to_rgb();
    let c = [rgba.r, rgba.g, rgba.b, rgba.a];
    let key = (
        name.clone(),
        size.to_bits(),
        weight.to_bits(),
        c.map(f32::to_bits),
        scale.to_bits(),
    );
    let evicted = SYMBOLS.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.contains_key(&key) || cache.len() < 512 {
            Vec::new()
        } else {
            cache.drain().filter_map(|(_, image)| image).collect()
        }
    });
    // Free the evicted sprites from the atlas, not only our references.
    for image in evicted {
        let _ = window.drop_image(image);
    }
    SYMBOLS.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some(hit) = cache.get(&key) {
            return hit.clone();
        }
        let made =
            prism_platform::sf_symbol(name, size as f64, weight, c, scale as f64).and_then(|s| {
                Image::from_bytes(ImageFormat::Png, s.png)
                    .to_image_data(cx.svg_renderer())
                    .ok()
            });
        cache.insert(key, made.clone());
        made
    })
}

impl RenderOnce for Symbol {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let size = self
            .size
            .unwrap_or(cx.prism().tokens().typography.body.size + 3.0);
        let color = self
            .color
            .or_else(|| self.tone.map(|t| t.color(cx)))
            .map(|c| c.hsla())
            .unwrap_or_else(|| window.text_style().color);
        let scale = window.scale_factor();
        match symbol_image(&self.name, size, self.weight, color, scale, window, cx) {
            // Square box like the Lucide icon it stands in for; the
            // symbol keeps its own aspect ratio inside it.
            Some(image) => img(ImageSource::Render(image))
                .flex_shrink_0()
                .size(px(size))
                .object_fit(ObjectFit::Contain)
                .into_any_element(),
            None => svg()
                .path(self.fallback.path())
                .flex_shrink_0()
                .size(px(size))
                .text_color(color)
                .into_any_element(),
        }
    }
}
