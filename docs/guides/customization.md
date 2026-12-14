# Customization

Everything flows from `PrismSettings`:

| Setting | Effect |
|---|---|
| `language` | Liquid Glass, Material Expressive, Professional, Minimal: colors, geometry, materials, motion and component composition. |
| `color_mode` | `System`, `Light`, `Dark`. `System` follows macOS appearance live. |
| `brand` | Seed color; the tonal palette, accents and focus ring derive from it with WCAG-checked contrast. `None` = language default. |
| `follow_system_accent` | When `brand` is `None`, use the macOS accent color (off by default). |
| `density` | Compact / Regular / Comfortable: control heights and spacing. |
| `text_size` | Base point size (13 default); the type scale follows. |
| `reduce_transparency`, `reduce_motion`, `increase_contrast` | `None` follows the system; `Some(_)` overrides (useful for previews and tests). |

Change at runtime with `Prism::update(cx, |s| …)`; every window repaints and
GPUI Kit widgets are re-themed.

## Reading tokens in your own views
```rust
let prism = cx.prism();
let c = prism.colors();          // semantic colors: background, surface, text, accent, success…
let t = prism.tokens();          // typography, spacing, geometry, elevation
let r = prism.radius(t.geometry.radius_md);
let anim = prism.transition(MotionRole::Enter); // respects reduced motion
```
Use `Text::new(..).role(TextRole::Headline).tone(Tone::Secondary)` rather than
raw font sizes.

## Your own visual language (no PRISM changes)
`CustomLanguage::new(name, base, tweak)` starts from a built-in language
(which keeps deciding component composition, materials and motion) and lets
`tweak(&ThemeConfig, &mut Tokens)` edit every resolved token for each
appearance, contrast level and density. Install it with
`Prism::set_custom_language(cx, Some(lang))`; `None` removes it. PRISM still
syncs GPUI Kit's theme from the tweaked tokens. Keep text/background pairs
at WCAG AA or better; `Rgba::contrast(other)` gives the ratio of a pair.

## Adding a built-in visual language
Built-in languages are an enum on purpose (ADR 0006): adding one touches token
generation (`prism-tokens`), default materials (`prism-materials`), the motion
scheme (`prism-motion`) and per-language branches in components. Add a golden
to `crates/prism-visual/tests/components.rs` and the Gallery selector.
