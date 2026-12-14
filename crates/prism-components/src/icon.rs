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

/// An icon that is not in the application's asset bundle draws nothing, which
/// is easy to miss: say so once per icon in debug builds.
#[cfg(debug_assertions)]
fn warn_if_missing(name: IconName, cx: &App) {
    thread_local! {
        static CHECKED: RefCell<std::collections::HashSet<SharedString>> = RefCell::default();
    }
    let path: SharedString = name.path();
    if CHECKED.with(|checked| !checked.borrow_mut().insert(path.clone())) {
        return;
    }
    if !matches!(cx.asset_source().load(&path), Ok(Some(_))) {
        log::error!("prism: icon {path} is not in the asset bundle and draws nothing");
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
        #[cfg(debug_assertions)]
        warn_if_missing(self.name, cx);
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

/// Symbols kept rasterised. A screen rarely shows more than a few dozen
/// distinct (symbol, size, color) combinations; 512 leaves room for theme
/// switches and several windows.
const SYMBOL_CAPACITY: usize = 512;

struct CachedSymbol {
    image: Option<Arc<RenderImage>>,
    last_used: u64,
}

#[derive(Default)]
struct SymbolCache {
    entries: HashMap<SymbolKey, CachedSymbol>,
    clock: u64,
}

thread_local! {
    static SYMBOLS: RefCell<SymbolCache> = RefCell::new(SymbolCache::default());
}

/// Rasterises (AppKit) and decodes (GPUI) a symbol synchronously, once per
/// key. Decoding here instead of handing `img` an `Image` avoids GPUI's
/// asynchronous asset path, which can leave the symbol unpainted until
/// something else redraws the view.
///
/// The cache is bounded and evicts the least recently used symbol, one at a
/// time (0.2 cleared all 512 entries at once, so every visible symbol was
/// rasterised again on the next frame).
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
    let (hit, evicted) = SYMBOLS.with(|cache| {
        let mut cache = cache.borrow_mut();
        cache.clock += 1;
        let now = cache.clock;
        if let Some(entry) = cache.entries.get_mut(&key) {
            entry.last_used = now;
            return (Some(entry.image.clone()), None);
        }
        let evicted = if cache.entries.len() >= SYMBOL_CAPACITY {
            let oldest = cache
                .entries
                .iter()
                .min_by_key(|(_, e)| e.last_used)
                .map(|(k, _)| k.clone());
            oldest
                .and_then(|k| cache.entries.remove(&k))
                .and_then(|e| e.image)
        } else {
            None
        };
        (None, evicted)
    });
    // Free the evicted sprite from this window's atlas, not only our reference.
    if let Some(image) = evicted {
        let _ = window.drop_image(image);
    }
    if let Some(hit) = hit {
        return hit;
    }
    let made =
        prism_platform::sf_symbol(name, size as f64, weight, c, scale as f64).and_then(|s| {
            Image::from_bytes(ImageFormat::Png, s.png)
                .to_image_data(cx.svg_renderer())
                .ok()
        });
    SYMBOLS.with(|cache| {
        let mut cache = cache.borrow_mut();
        let last_used = cache.clock;
        cache.entries.insert(
            key,
            CachedSymbol {
                image: made.clone(),
                last_used,
            },
        );
    });
    made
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
