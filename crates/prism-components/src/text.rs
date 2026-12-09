//! Typography: text elements bound to the PRISM type scale.

use gpui_kit::{
    App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use prism_tokens::{Rgba, TextStyle};

use crate::theme::{ActivePrism, ToHsla};

/// A role in the type scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextRole {
    LargeTitle,
    Title1,
    Title2,
    Title3,
    Headline,
    Body,
    Callout,
    Subheadline,
    Footnote,
    Caption,
    Mono,
}

impl TextRole {
    pub const ALL: [TextRole; 11] = [
        TextRole::LargeTitle,
        TextRole::Title1,
        TextRole::Title2,
        TextRole::Title3,
        TextRole::Headline,
        TextRole::Body,
        TextRole::Callout,
        TextRole::Subheadline,
        TextRole::Footnote,
        TextRole::Caption,
        TextRole::Mono,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            TextRole::LargeTitle => "Large Title",
            TextRole::Title1 => "Title 1",
            TextRole::Title2 => "Title 2",
            TextRole::Title3 => "Title 3",
            TextRole::Headline => "Headline",
            TextRole::Body => "Body",
            TextRole::Callout => "Callout",
            TextRole::Subheadline => "Subheadline",
            TextRole::Footnote => "Footnote",
            TextRole::Caption => "Caption",
            TextRole::Mono => "Mono",
        }
    }

    /// The resolved style of this role in the active theme.
    pub fn style(self, cx: &App) -> TextStyle {
        let t = &cx.prism().tokens().typography;
        match self {
            TextRole::LargeTitle => t.large_title,
            TextRole::Title1 => t.title1,
            TextRole::Title2 => t.title2,
            TextRole::Title3 => t.title3,
            TextRole::Headline => t.headline,
            TextRole::Body => t.body,
            TextRole::Callout => t.callout,
            TextRole::Subheadline => t.subheadline,
            TextRole::Footnote => t.footnote,
            TextRole::Caption => t.caption,
            TextRole::Mono => t.mono,
        }
    }
}

/// Semantic text emphasis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Tone {
    #[default]
    Primary,
    Secondary,
    Tertiary,
    Disabled,
    Accent,
    Success,
    Warning,
    Danger,
    OnAccent,
}

impl Tone {
    pub fn color(self, cx: &App) -> Rgba {
        let c = cx.prism().colors();
        match self {
            Tone::Primary => c.text,
            Tone::Secondary => c.text_secondary,
            Tone::Tertiary => c.text_tertiary,
            Tone::Disabled => c.text_disabled,
            Tone::Accent => c.accent_text,
            Tone::Success => c.success.text,
            Tone::Warning => c.warning.text,
            Tone::Danger => c.danger.text,
            Tone::OnAccent => c.on_accent,
        }
    }
}

/// Converts a CSS weight to GPUI.
pub fn weight(w: prism_tokens::Weight) -> FontWeight {
    FontWeight(w.0 as f32)
}

/// Text in a type-scale role.
///
/// ```ignore
/// Text::new("Settings").role(TextRole::Title2)
/// Text::new("Updated 2 min ago").tone(Tone::Secondary)
/// ```
pub struct Text {
    text: SharedString,
    role: TextRole,
    tone: Tone,
    weight: Option<prism_tokens::Weight>,
    truncate: bool,
}

impl Text {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            role: TextRole::Body,
            tone: Tone::Primary,
            weight: None,
            truncate: false,
        }
    }

    pub fn role(mut self, role: TextRole) -> Self {
        self.role = role;
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn weight(mut self, weight: prism_tokens::Weight) -> Self {
        self.weight = Some(weight);
        self
    }

    /// Single line with an ellipsis.
    pub fn truncate(mut self) -> Self {
        self.truncate = true;
        self
    }

    pub fn large_title(text: impl Into<SharedString>) -> Self {
        Self::new(text).role(TextRole::LargeTitle)
    }
    pub fn title(text: impl Into<SharedString>) -> Self {
        Self::new(text).role(TextRole::Title2)
    }
    pub fn headline(text: impl Into<SharedString>) -> Self {
        Self::new(text).role(TextRole::Headline)
    }
    pub fn body(text: impl Into<SharedString>) -> Self {
        Self::new(text)
    }
    pub fn secondary(text: impl Into<SharedString>) -> Self {
        Self::new(text).tone(Tone::Secondary)
    }
    pub fn caption(text: impl Into<SharedString>) -> Self {
        Self::new(text)
            .role(TextRole::Caption)
            .tone(Tone::Secondary)
    }
    pub fn mono(text: impl Into<SharedString>) -> Self {
        Self::new(text).role(TextRole::Mono)
    }
}

crate::lite::lite_element!(Text);

impl RenderOnce for Text {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let style = self.role.style(cx);
        let color = self.tone.color(cx);
        let prism = cx.prism();
        let family = if self.role == TextRole::Mono {
            prism.mono_font()
        } else {
            prism.ui_font()
        };
        div()
            .font_family(family)
            .text_size(px(style.size))
            .line_height(px(style.line_height))
            .font_weight(weight(self.weight.unwrap_or(style.weight)))
            .text_color(color.hsla())
            .when(self.truncate, |this| this.truncate())
            .child(self.text)
    }
}
