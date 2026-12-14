//! Typography: text elements bound to the PRISM type scale.

use gpui_kit::{
    App, FontWeight, InteractiveElement as _, IntoElement, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled, Window, div, prelude::FluentBuilder as _, px,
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

/// A label inside a control: one line, tall enough for its descenders.
///
/// GPUI Kit's headless button sets a line height equal to the font size, so
/// a label that also clips (to show an ellipsis) would lose the bottom of
/// its g, p and y. Every PRISM control draws its label through this.
pub(crate) fn label(text: impl Into<SharedString>, size: f32) -> gpui_kit::Div {
    let text = text.into();
    let el = div()
        .flex_shrink_0()
        .whitespace_nowrap()
        .line_height(px((size * 1.35).ceil()));
    crate::probe::text(el, &text).child(text)
}

/// `text` with its `` `code` `` in the monospace font and without the
/// backticks: for messages that name a command, a file or a setting. Banners
/// and empty states do it by themselves; see also [`Text::code_spans`].
pub fn code_spans(text: &SharedString, cx: &App) -> gpui_kit::StyledText {
    let (plain, spans) = split_code(text);
    let mono = cx.prism().mono_font();
    // The overrides apply to whole runs; the highlights split the text there.
    let runs = spans
        .iter()
        .map(|span| (span.clone(), gpui_kit::HighlightStyle::default()))
        .collect::<Vec<_>>();
    gpui_kit::StyledText::new(plain)
        .with_highlights(runs)
        .with_font_family_overrides(spans.into_iter().map(|span| (span, mono.clone())))
}

/// The text without its backticks, and where the code was. A backtick without
/// its pair stays as it is.
fn split_code(text: &SharedString) -> (SharedString, Vec<std::ops::Range<usize>>) {
    let parts: Vec<&str> = text.split('`').collect();
    if parts.len() < 3 || parts.len().is_multiple_of(2) {
        return (text.clone(), vec![]);
    }
    let mut plain = String::with_capacity(text.len());
    let mut spans = vec![];
    for (i, part) in parts.into_iter().enumerate() {
        let start = plain.len();
        plain.push_str(part);
        if i % 2 == 1 && !part.is_empty() {
            spans.push(start..plain.len());
        }
    }
    (plain.into(), spans)
}

/// Text in an element the application styles itself, recorded for the layout
/// audit like [`Text`] is. Use it where a row of mixed runs or an inherited
/// style keeps you from using `Text`; a string added with `child` is not
/// checked for cuts, overlaps or contrast.
pub fn audited_text(el: gpui_kit::Div, text: impl Into<SharedString>) -> gpui_kit::Div {
    let text = text.into();
    crate::probe::text(el, &text).child(text)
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
    code: bool,
    heading: Option<(gpui_kit::ElementId, usize)>,
}

impl Text {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            role: TextRole::Body,
            tone: Tone::Primary,
            weight: None,
            truncate: false,
            code: false,
            heading: None,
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

    /// Exposes the text as a heading of `level` (1 is the page's title), so
    /// assistive technologies can list and jump between headings. Plain text
    /// is not exposed by GPUI; give controls and lists accessible names.
    pub fn heading(mut self, id: impl Into<gpui_kit::ElementId>, level: usize) -> Self {
        self.heading = Some((id.into(), level));
        self
    }

    /// Shows `` `code` `` in the monospace font, without the backticks.
    pub fn code_spans(mut self) -> Self {
        self.code = true;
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
        let el = div()
            .font_family(family)
            .text_size(px(style.size))
            .line_height(px(style.line_height))
            .font_weight(weight(self.weight.unwrap_or(style.weight)))
            .text_color(color.hsla())
            .when(self.truncate, |this| this.truncate());
        if self.code {
            let code = code_spans(&self.text, cx);
            let (plain, _) = split_code(&self.text);
            return crate::probe::text(el, &plain)
                .child(code)
                .into_any_element();
        }
        let el = crate::probe::text(el, &self.text);
        match self.heading {
            None => el.child(self.text).into_any_element(),
            Some((id, level)) => el
                .id(id)
                .role(gpui_kit::Role::Heading)
                .aria_level(level)
                .aria_label(self.text.clone())
                .child(self.text)
                .into_any_element(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::split_code;

    #[test]
    fn code_is_found_between_pairs_of_backticks() {
        let (plain, spans) = split_code(&"Run `cargo test` now".into());
        assert_eq!(plain, "Run cargo test now");
        assert_eq!((spans.len(), spans[0].clone()), (1, 4..14));
        let odd = "it`s one".into();
        assert_eq!(split_code(&odd), (odd.clone(), vec![]));
        assert!(split_code(&"a `b` c `d".into()).1.is_empty());
    }
}
