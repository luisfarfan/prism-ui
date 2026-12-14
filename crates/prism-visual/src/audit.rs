//! Deterministic findings over one rendered frame.

use std::fmt;

use gpui_kit::test::ElementSnapshot;
use gpui_kit::{Bounds, Pixels, Role, px};
use image::RgbaImage;
use prism_components::probe::TextFact;
use prism_tokens::Rgba;

use crate::Shot;

/// What a finding is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Rule {
    /// Ascenders or descenders are cut by the text's own box.
    ClippedGlyphs,
    /// Text is cut sideways by a container, without an ellipsis.
    CutText,
    /// Two texts are painted over each other.
    OverlappingText,
    /// A control is cut sideways by its container or the window.
    CutControl,
    /// Two controls overlap without one containing the other.
    OverlappingControls,
    /// A control has no accessible name.
    UnnamedControl,
    /// Text below WCAG AA against the pixels behind it.
    LowContrast,
    /// Text is shortened with an ellipsis: fine for data, not for labels.
    Truncated,
    /// A pointer target smaller than 18 pt.
    SmallTarget,
}

/// `Defect` fails a suite; `Notice` is listed for the reviewer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Defect,
    Notice,
}

impl Rule {
    pub const fn severity(self) -> Severity {
        match self {
            Rule::Truncated | Rule::SmallTarget => Severity::Notice,
            _ => Severity::Defect,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Rule::ClippedGlyphs => "clipped-glyphs",
            Rule::CutText => "cut-text",
            Rule::OverlappingText => "overlapping-text",
            Rule::CutControl => "cut-control",
            Rule::OverlappingControls => "overlapping-controls",
            Rule::UnnamedControl => "unnamed-control",
            Rule::LowContrast => "low-contrast",
            Rule::Truncated => "truncated",
            Rule::SmallTarget => "small-target",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Finding {
    pub rule: Rule,
    /// What is affected: the text, or the control's name.
    pub subject: String,
    pub detail: String,
    /// `x, y, width, height` in points.
    pub bounds: [f32; 4],
}

impl Finding {
    fn new(rule: Rule, subject: &str, bounds: Bounds<Pixels>, detail: String) -> Self {
        Self {
            rule,
            subject: subject.chars().take(80).collect(),
            detail,
            bounds: [
                bounds.origin.x.as_f32(),
                bounds.origin.y.as_f32(),
                bounds.size.width.as_f32(),
                bounds.size.height.as_f32(),
            ],
        }
    }

    pub fn severity(&self) -> Severity {
        self.rule.severity()
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [x, y, w, h] = self.bounds;
        write!(
            f,
            "{} “{}” at {x:.0},{y:.0} {w:.0}×{h:.0}: {}",
            self.rule.name(),
            self.subject,
            self.detail
        )
    }
}

/// Sub-pixel differences are layout rounding, not defects.
const SLACK: f32 = 1.0;
const MIN_TARGET: f32 = 18.0;

/// Every finding in a frame, defects first.
pub fn audit(shot: &Shot) -> Vec<Finding> {
    let mut findings = Vec::new();
    let texts: Vec<&TextFact> = shot
        .texts
        .iter()
        .filter(|t| !t.text.trim().is_empty() && is_visible(t.bounds, t.clip))
        .collect();
    for text in &texts {
        audit_text(text, shot, &mut findings);
    }
    for (i, a) in texts.iter().enumerate() {
        for b in &texts[i + 1..] {
            if overlaps(a.bounds.intersect(&a.clip), b.bounds.intersect(&b.clip)) {
                findings.push(Finding::new(
                    Rule::OverlappingText,
                    &a.text,
                    a.bounds,
                    format!("painted over “{}”", b.text),
                ));
            }
        }
    }
    audit_controls(shot, &mut findings);
    findings.sort_by(|a, b| {
        (a.severity(), a.rule)
            .cmp(&(b.severity(), b.rule))
            .then(a.bounds[1].total_cmp(&b.bounds[1]))
    });
    findings
}

fn is_visible(bounds: Bounds<Pixels>, clip: Bounds<Pixels>) -> bool {
    let shown = bounds.intersect(&clip).size;
    shown.width > px(SLACK) && shown.height > px(SLACK)
}

fn overlaps(a: Bounds<Pixels>, b: Bounds<Pixels>) -> bool {
    let shared = a.intersect(&b).size;
    shared.width > px(2.0) && shared.height > px(2.0)
}

fn audit_text(text: &TextFact, shot: &Shot, findings: &mut Vec<Finding>) {
    let (bounds, clip) = (text.bounds, text.clip);
    let slack = px(SLACK);
    // Clipped by itself, not merely scrolled halfway out of a viewport.
    let own_clip = clip.top() >= bounds.top() - slack && clip.bottom() <= bounds.bottom() + slack;
    if own_clip && bounds.size.height + px(0.5) < text.glyph_height {
        findings.push(Finding::new(
            Rule::ClippedGlyphs,
            &text.text,
            bounds,
            format!(
                "the box is {:.1} pt tall, the glyphs need {:.1}",
                bounds.size.height.as_f32(),
                text.glyph_height.as_f32()
            ),
        ));
    }
    if text.single_line && text.natural_width > bounds.size.width + slack {
        findings.push(Finding::new(
            Rule::Truncated,
            &text.text,
            bounds,
            format!(
                "{:.0} of {:.0} pt fit",
                bounds.size.width.as_f32(),
                text.natural_width.as_f32()
            ),
        ));
    }
    let ink_right = bounds.left() + bounds.size.width.min(text.natural_width);
    let window_right = px(shot.width);
    if ink_right > clip.right().min(window_right) + slack || bounds.left() < clip.left() - slack {
        findings.push(Finding::new(
            Rule::CutText,
            &text.text,
            bounds,
            "its container cuts it sideways".into(),
        ));
    }
    // What cannot be used may recede; WCAG exempts it too.
    let disabled = shot
        .elements
        .iter()
        .any(|e| e.disabled() == Some(true) && e.bounds().intersect(&bounds).size == bounds.size);
    if let Some((ratio, needed)) = low_contrast(text, shot).filter(|_| !disabled) {
        findings.push(Finding::new(
            Rule::LowContrast,
            &text.text,
            bounds,
            format!("{ratio:.1}:1, needs {needed}:1"),
        ));
    }
}

/// Contrast of the text color against the most common color under its box.
fn low_contrast(text: &TextFact, shot: &Shot) -> Option<(f32, f32)> {
    let shown = text.bounds.intersect(&text.clip);
    let background = dominant_color(&shot.image, shown, shot.image.width() as f32 / shot.width)?;
    let c = gpui_kit::Rgba::from(text.color);
    let color = Rgba {
        r: c.r,
        g: c.g,
        b: c.b,
        a: c.a,
    }
    .over(background);
    let size = text.font_size.as_f32();
    let large = size >= 18.0 || (size >= 14.0 && text.weight >= 700.0);
    let needed = if large { 3.0 } else { 4.5 };
    let ratio = color.contrast(background);
    // Below 2:1 the dominant color is the text itself or a disabled control,
    // which WCAG exempts; a live label that faint fails the token tests.
    (ratio < needed - 0.05 && ratio >= 2.0).then_some((ratio, needed))
}

fn dominant_color(image: &RgbaImage, area: Bounds<Pixels>, scale: f32) -> Option<Rgba> {
    let edge = |v: Pixels, max: u32| ((v.as_f32() * scale).max(0.0) as u32).min(max);
    let (x0, x1) = (
        edge(area.left(), image.width()),
        edge(area.right(), image.width()),
    );
    let (y0, y1) = (
        edge(area.top(), image.height()),
        edge(area.bottom(), image.height()),
    );
    let mut counts = std::collections::HashMap::<[u8; 3], u32>::new();
    for y in y0..y1 {
        for x in x0..x1 {
            let p = image.get_pixel(x, y).0;
            *counts.entry([p[0], p[1], p[2]]).or_default() += 1;
        }
    }
    let ([r, g, b], _) = counts.into_iter().max_by_key(|(color, n)| (*n, *color))?;
    Some(Rgba::hex(
        (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b),
    ))
}

fn is_control(role: Role) -> bool {
    matches!(
        role,
        Role::Button
            | Role::Link
            | Role::Tab
            | Role::CheckBox
            | Role::RadioButton
            | Role::Switch
            | Role::Slider
            | Role::ComboBox
            | Role::MenuItem
            | Role::TextInput
    )
}

/// The clip a control was painted under; unknown for controls that are not
/// PRISM's, which then count as unclipped.
fn clip_of(element: &ElementSnapshot, shot: &Shot) -> Bounds<Pixels> {
    let close = |a: Pixels, b: Pixels| (a - b).abs() <= px(2.5);
    let b = element.bounds();
    shot.controls
        .iter()
        .find(|fact| {
            close(fact.bounds.left(), b.left())
                && close(fact.bounds.top(), b.top())
                && close(fact.bounds.right(), b.right())
                && close(fact.bounds.bottom(), b.bottom())
        })
        .map_or(b, |fact| fact.clip)
}

fn audit_controls(shot: &Shot, findings: &mut Vec<Finding>) {
    let controls: Vec<&ElementSnapshot> = shot
        .elements
        .iter()
        .filter(|e| e.visible() && e.role().is_some_and(is_control))
        .filter(|e| is_visible(e.bounds(), clip_of(e, shot)))
        .collect();
    let shown = |e: &ElementSnapshot| e.bounds().intersect(&clip_of(e, shot));
    let name = |e: &ElementSnapshot| -> String {
        e.label()
            .filter(|l| !l.trim().is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| format!("{:?}", e.path().last()))
    };
    for control in &controls {
        let b = control.bounds();
        let named = [control.label(), control.placeholder(), control.value()]
            .into_iter()
            .flatten()
            .any(|l| !l.trim().is_empty());
        if !named {
            findings.push(Finding::new(
                Rule::UnnamedControl,
                &name(control),
                b,
                format!("{:?} without an accessible name", control.role()),
            ));
        }
        if b.size.width.min(b.size.height) < px(MIN_TARGET) {
            findings.push(Finding::new(
                Rule::SmallTarget,
                &name(control),
                b,
                format!("smaller than {MIN_TARGET} pt"),
            ));
        }
        if b.right() > px(shot.width + SLACK) || b.left() < px(-SLACK) {
            findings.push(Finding::new(
                Rule::CutControl,
                &name(control),
                b,
                "runs past the window's edge".into(),
            ));
        }
    }
    for (i, a) in controls.iter().enumerate() {
        for b in &controls[i + 1..] {
            let nested = a.path().starts_with(b.path()) || b.path().starts_with(a.path());
            let contains = |p: &ElementSnapshot, q: &ElementSnapshot| {
                let shared = p.bounds().intersect(&q.bounds()).size;
                (shared.width - q.bounds().size.width).abs() <= px(SLACK)
                    && (shared.height - q.bounds().size.height).abs() <= px(SLACK)
            };
            // A button inside a clickable row is a composition, not a clash.
            if !nested && overlaps(shown(a), shown(b)) && !contains(a, b) && !contains(b, a) {
                findings.push(Finding::new(
                    Rule::OverlappingControls,
                    &name(a),
                    a.bounds(),
                    format!("overlaps “{}”", name(b)),
                ));
            }
        }
    }
}
