//! Icons. PRISM draws the Lucide catalog from GPUI Kit assets on every
//! platform, including macOS (SF Symbols are not used; see ADR 0007).

pub use gpui_kit::assets::IconName;
use gpui_kit::{App, IntoElement, RenderOnce, Styled, Window, px, svg};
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
