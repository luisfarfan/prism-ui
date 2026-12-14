//! What PRISM text actually painted, for tests and layout audits.
//!
//! Only compiled with the `test-support` feature; without it [`text`] returns
//! the element untouched, so shipped applications pay nothing. The
//! `prism-visual` crate turns these facts into findings.

#[cfg(not(feature = "test-support"))]
#[inline(always)]
pub(crate) fn text(el: gpui_kit::Div, _: &gpui_kit::SharedString) -> gpui_kit::Div {
    el
}

#[cfg(not(feature = "test-support"))]
#[inline(always)]
pub(crate) fn control<E>(el: E) -> E {
    el
}

#[cfg(not(feature = "test-support"))]
#[inline(always)]
pub(crate) fn layer<E>(el: E, _modal: bool) -> E {
    el
}

#[cfg(feature = "test-support")]
pub use enabled::{ControlFact, TextFact, take_control_facts, take_text_facts};
#[cfg(feature = "test-support")]
pub(crate) use enabled::{control, layer, text};

#[cfg(feature = "test-support")]
mod enabled {
    use std::cell::RefCell;

    use gpui_kit::{
        Bounds, Div, Hsla, ParentElement as _, Pixels, SharedString, Styled as _, TextRun, canvas,
    };

    /// One painted text element.
    #[derive(Clone, Debug)]
    pub struct TextFact {
        pub text: SharedString,
        /// The box laid out for the text.
        pub bounds: Bounds<Pixels>,
        /// The clip in effect inside the text's own box.
        pub clip: Bounds<Pixels>,
        /// Height from the highest ascender to the lowest descender.
        pub glyph_height: Pixels,
        /// Width of the text on one line.
        pub natural_width: Pixels,
        /// Whether the text may not wrap.
        pub single_line: bool,
        pub font_size: Pixels,
        pub weight: f32,
        pub color: Hsla,
    }

    /// Where a control was painted and what clipped it.
    #[derive(Clone, Copy, Debug)]
    pub struct ControlFact {
        pub bounds: Bounds<Pixels>,
        pub clip: Bounds<Pixels>,
    }

    thread_local! {
        static CONTROLS: RefCell<Vec<ControlFact>> = const { RefCell::new(Vec::new()) };
        static FACTS: RefCell<Vec<TextFact>> = const { RefCell::new(Vec::new()) };
    }

    /// Returns and clears everything recorded since the last call.
    pub fn take_text_facts() -> Vec<TextFact> {
        FACTS.with(|facts| std::mem::take(&mut *facts.borrow_mut()))
    }

    /// [`take_text_facts`] for controls.
    pub fn take_control_facts() -> Vec<ControlFact> {
        CONTROLS.with(|facts| std::mem::take(&mut *facts.borrow_mut()))
    }

    /// Marks `el` as a surface above everything laid out before it, which
    /// stops being readable: all of it under a modal, the covered part
    /// otherwise. Call it before adding children.
    pub(crate) fn layer<E: gpui_kit::ParentElement>(el: E, modal: bool) -> E {
        el.child(
            canvas(
                move |bounds, _, _| {
                    let hidden = |b: &Bounds<Pixels>| modal || b.intersects(&bounds);
                    FACTS.with(|facts| facts.borrow_mut().retain(|f| !hidden(&f.bounds)));
                    CONTROLS.with(|facts| facts.borrow_mut().retain(|f| !hidden(&f.bounds)));
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0(),
        )
    }

    pub(crate) fn control<E: gpui_kit::ParentElement>(el: E) -> E {
        el.child(
            canvas(
                |bounds, window, _| {
                    let clip = window.content_mask().bounds;
                    CONTROLS.with(|facts| facts.borrow_mut().push(ControlFact { bounds, clip }));
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0(),
        )
    }

    pub(crate) fn text(el: Div, text: &SharedString) -> Div {
        let text = text.clone();
        el.child(
            canvas(
                move |bounds, window, _| {
                    let style = window.text_style();
                    let size = style.font_size.to_pixels(window.rem_size());
                    let system = window.text_system().clone();
                    let font = system.resolve_font(&style.font());
                    let line: SharedString =
                        text.lines().next().unwrap_or_default().to_string().into();
                    let run = TextRun {
                        len: line.len(),
                        font: style.font(),
                        color: style.color,
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    };
                    let natural_width = system.shape_line(line, size, &[run], None).width;
                    let fact = TextFact {
                        glyph_height: system.ascent(font, size) + system.descent(font, size).abs(),
                        natural_width,
                        single_line: style.white_space == gpui_kit::WhiteSpace::Nowrap,
                        font_size: size,
                        weight: style.font_weight.0,
                        color: style.color,
                        clip: window.content_mask().bounds,
                        bounds,
                        text,
                    };
                    FACTS.with(|facts| facts.borrow_mut().push(fact));
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0(),
        )
    }
}
