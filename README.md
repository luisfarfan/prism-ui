<div align="center">

<h1>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="brand/logo/prism-ui-horizontal-dark.svg">
  <img src="brand/logo/prism-ui-horizontal.svg" alt="PRISM UI" height="72">
</picture>
</h1>

### A native, adaptive design system for Rust desktop apps

Built on [GPUI](https://www.gpui.rs) and [GPUI Kit](https://github.com/longbridge/gpui-kit). **Real Liquid Glass on macOS 26+.** No WebView, no HTML/CSS, no private APIs, no forks.

[![CI](https://github.com/luisfarfan/prism-ui/actions/workflows/ci.yml/badge.svg)](https://github.com/luisfarfan/prism-ui/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/rust-1.100%2B-orange?logo=rust)
![Status](https://img.shields.io/badge/release-0.3.1-blueviolet)
![License](https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-blue)
![macOS](https://img.shields.io/badge/macOS-verified-success?logo=apple)
![Windows/Linux](https://img.shields.io/badge/Windows%20%7C%20Linux-CI%20only-lightgrey)

<img src="docs/evidence/gallery-materials-liquid-glass-dark.png" alt="PRISM Gallery: native Liquid Glass sidebar and card refracting the desktop" width="100%">

<sub>Real screenshot: the sidebar and the card are <code>NSGlassEffectView</code>, refracting what is behind the window.</sub>

</div>

---

## Why PRISM

- ⚡ **Performance first (0.3).** Composited glass shares GPUI surfaces (−83 % memory overhead on gpui-fast for six glass panels), resources are released as soon as a material drops, system preferences are observed instead of polled, stateless components render as plain elements (PRISM CPU overhead ≤ 10 % vs Kit in 9 of 11 scenarios), and a `PerformancePolicy` keeps native glass on chrome rather than on repeated content. See [Benchmarks 0.3](docs/benchmarks-0.3.md).
- 🔮 **Liquid Glass over your own content (0.2).** Popovers, palettes and HUDs open as native child windows whose glass sees the app beneath them; on GPUI Fast, toolbars and cards refract content scrolling under them through window composition. Both backends (`gpui-pre`, `gpui-fast`) are supported by feature.
- 🪟 **Honest materials.** You ask for *Glass*; the Adaptive Material Engine picks native Liquid Glass, native vibrancy, emulated translucency or solid, and tells you which one you got and why. Nothing emulated is ever labelled native.
- 🎨 **Four visual languages, one API.** Liquid Glass, Material Expressive, Professional and Minimal are token sets. Switch at runtime; component state survives.
- 🌗 **Light, dark, system, brand colours.** OKLCH tonal palettes (Material 3 HCT for Material Expressive) with a WCAG contrast gate in the tests (4.5:1, 7:1 in high contrast).
- ♿ **Accessible by default.** Roles, names and states on every control, keyboard focus rings, Reduce Motion / Transparency / Increase Contrast.
- 🌀 **Motion that feels native.** Springs and curves per language, reduced-motion aware.
- 🧪 **Tested like a product.** Behaviour and accessibility tests, pixel goldens for every language × mode, a native lifecycle soak, benchmarks.

## Four languages

| Liquid Glass | Material Expressive |
|:---:|:---:|
| ![Liquid Glass dashboard](docs/evidence/gallery-dashboard-liquid-glass-light.png) | ![Material Expressive dashboard](docs/evidence/gallery-dashboard-material-light.png) |
| **Professional** | **Minimal** |
| ![Professional dashboard, dark](docs/evidence/gallery-dashboard-professional-dark.png) | ![Minimal dashboard](docs/evidence/gallery-dashboard-minimal-light.png) |

## PRISM Gallery

A native Storybook built only from PRISM's public API: catalog, playgrounds, diagnostics, token viewer and four example apps.

| Workspace | Settings |
|:---:|:---:|
| ![Workspace example](docs/evidence/gallery-workspace-liquid-glass-dark.png) | ![Settings example](docs/evidence/gallery-settings-material-dark.png) |
| **Secrets** | **Developer tools** |
| ![Secrets example](docs/evidence/gallery-secrets-professional-light.png) | ![Developer tools](docs/evidence/gallery-developer-minimal-dark.png) |
| **Buttons** | **Overlays** |
| ![Buttons](docs/evidence/gallery-buttons-liquid-glass-light.png) | ![Overlays](docs/evidence/gallery-overlays-liquid-glass-light.png) |

> **Status: 0.3.1** (0.3.0 was the first published release). Visually certified on macOS 27.2.1 / Apple Silicon. Windows and Linux are built and tested headless in CI only, never visually certified. See the [platform matrix](docs/platform-matrix.md), [limitations](docs/limitations.md) and [quality report](docs/quality-report.md).

## Quick start

```toml
[dependencies]
prism-ui = "0.3"   # or: { version = "0.3", default-features = false, features = ["gpui-fast"] }
gpui-kit = { version = "=0.13.0", default-features = false, features = ["gpui-pre"] } # same backend as prism-ui; GPUI macros resolve this crate by name
```

```rust
use prism_ui::prelude::*;

struct Home;

impl Render for Home {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        AppShell::new()
            .sidebar(Sidebar::new("nav").section(
                SidebarSection::untitled().item(SidebarItem::new("home", "Home", IconName::House).selected(true)),
            ))
            .toolbar(Toolbar::new("bar").title(Text::headline("Home")))
            .content(div().p_6().child(Button::new("go", "Get started").primary()))
    }
}

fn main() {
    prism_ui::run(PrismSettings::default(), |cx| {
        prism_ui::open_window("Home", size(900., 600.), cx, |_, cx| cx.new(|_| Home));
    });
}
```

More: [docs/quickstart.md](docs/quickstart.md) ·
`cargo run -p prism-ui --example hello`.

## Run the Gallery

```bash
cargo run --release -p prism-gallery
```

Flags: `--page <slug>` `--language liquid-glass|material|professional|minimal`
`--mode system|light|dark` `--backdrop` (colorful window behind, to see the
glass) `--bench` (prints frame timings as JSON and quits). Shortcuts:
<kbd>⌘K</kbd> command palette, <kbd>⌘L</kbd> next language, <kbd>⌘I</kbd>
theme inspector.

## Workspace

| Crate | What it is |
|---|---|
| [`prism-ui`](crates/prism-ui) | The facade apps depend on: `run`, `open_window`, `prelude`. |
| [`prism-tokens`](crates/prism-tokens) | Color (OKLCH palettes, WCAG gate), type, spacing, geometry, elevation, visual languages. Pure Rust. |
| [`prism-motion`](crates/prism-motion) | Springs, cubic Béziers, motion roles, reduced motion. Pure Rust. |
| [`prism-materials`](crates/prism-materials) | The Adaptive Material Engine: intent in, realization out. |
| [`prism-platform`](crates/prism-platform) | Capability detection and native backdrops (`NSGlassEffectView`, `NSVisualEffectView`). |
| [`prism-components`](crates/prism-components) | The components, theme runtime and GPUI Kit integration. |
| [`apps/gallery`](apps/gallery) | PRISM Gallery. |
| [`apps/lab`](apps/lab) | `prism-lab`: reproducible Kit vs PRISM × gpui-pre vs gpui-fast benchmarks (`scripts/lab.py`). |

## Docs

- [Quick start](docs/quickstart.md) · [Integration guide](docs/guides/integration.md) ·
  [Adopting PRISM in a GPUI Kit app](docs/guides/adopting-in-kit-apps.md) ·
  [Customization](docs/guides/customization.md) · [Creating components](docs/guides/creating-components.md) ·
  [Materials](docs/guides/materials.md) · [Accessibility](docs/guides/accessibility.md)
- [Platform matrix](docs/platform-matrix.md) · [Limitations](docs/limitations.md) ·
  [Liquid Glass spike](docs/spike-liquid-glass.md) · [Quality report](docs/quality-report.md) ·
  [Benchmarks 0.3 (0.2 vs 0.3, Kit vs PRISM vs Bezel)](docs/benchmarks-0.3.md) · [Benchmarks 0.2](docs/benchmarks-0.2.md) · [Upstream proposals](docs/upstream) ·
  [Publishing](docs/publishing.md)
- [ADRs](docs/adr/README.md) · [AGENTS.md](AGENTS.md) (rules for AI agents and contributors) ·
  [skills/](skills) (Claude Code / Codex skills)

## License

MIT OR Apache-2.0. See [NOTICE](NOTICE) for third-party attribution.
