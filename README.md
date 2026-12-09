# PRISM UI

**A native, adaptive design system for Rust desktop apps built with
[GPUI](https://www.gpui.rs) and [GPUI Kit](https://github.com/longbridge/gpui-kit).**
No WebView, no HTML/CSS, no private Apple APIs, no forks.

PRISM gives a GPUI app semantic tokens, four visual languages, an adaptive
material engine that uses **real Liquid Glass on macOS 26+** where it is
physically possible (and says so honestly where it isn't), springs and
reduced-motion-aware transitions, and a catalog of accessible components, all
browsable in **PRISM Gallery**, a native Storybook built only from PRISM's
public API.

![Gallery: Liquid Glass sidebar over the desktop](docs/evidence/gallery-materials-liquid-glass-dark.png)

| Liquid Glass · light | Material Expressive · light | Professional · dark |
|---|---|---|
| ![](docs/evidence/gallery-dashboard-liquid-glass-light.png) | ![](docs/evidence/gallery-dashboard-material-light.png) | ![](docs/evidence/gallery-dashboard-professional-dark.png) |

> Status: **0.1.0, pre-release.** Certified only on macOS 27.2.1 / Apple
> Silicon. Windows and Linux are implemented and have CI jobs but have not
> been executed. See [platform matrix](docs/platform-matrix.md) and
> [limitations](docs/limitations.md).

## Quick start

```toml
[dependencies]
prism-ui = "0.1"
gpui-kit = { version = "=0.13.0", default-features = false, features = ["gpui-pre"] } # GPUI macros resolve this crate by name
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

## Docs

- [Quick start](docs/quickstart.md) · [Integration guide](docs/guides/integration.md) ·
  [Customization](docs/guides/customization.md) · [Creating components](docs/guides/creating-components.md) ·
  [Materials](docs/guides/materials.md) · [Accessibility](docs/guides/accessibility.md)
- [Platform matrix](docs/platform-matrix.md) · [Limitations](docs/limitations.md) ·
  [Liquid Glass spike](docs/spike-liquid-glass.md) · [Quality report](docs/quality-report.md)
- [ADRs](docs/adr/README.md) · [AGENTS.md](AGENTS.md) (rules for AI agents and contributors) ·
  [skills/](skills) (Claude Code / Codex skills)

## License

MIT OR Apache-2.0. See [NOTICE](NOTICE) for third-party attribution.
