<div align="center">

<h1>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="brand/logo/prism-ui-horizontal-dark.svg">
  <img src="brand/logo/prism-ui-horizontal.svg" alt="PRISM UI" height="76">
</picture>
</h1>

### Native beauty. Engineered performance.

An adaptive design system for Rust desktop apps, built on [GPUI](https://www.gpui.rs) and [GPUI Kit](https://github.com/longbridge/gpui-kit).<br>
Real Liquid Glass on macOS through public APIs. No WebView, no HTML or CSS, no forks.

[![crates.io](https://img.shields.io/crates/v/prism-ui?color=4C6FD6)](https://crates.io/crates/prism-ui)
[![docs.rs](https://img.shields.io/docsrs/prism-ui?color=4C6FD6)](https://docs.rs/prism-ui)
[![CI](https://github.com/luisfarfan/prism-ui/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/luisfarfan/prism-ui/actions/workflows/ci.yml)
[![License](https://img.shields.io/crates/l/prism-ui?color=4C6FD6)](#license)

[**Quick start**](#quick-start) · [**Materials**](#glass-that-is-really-glass) · [**Components**](#components) · [**Performance**](#performance) · [**Docs**](#documentation) · [**Releases**](https://github.com/luisfarfan/prism-ui/releases)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/hero-dark.webp">
  <img src="docs/assets/readme/hero-light.webp" alt="PRISM Gallery in the Liquid Glass language: Atlas, a library of places whose pictures pass beneath a glass sidebar and glass toolbar groups" width="100%">
</picture>

<sub>PRISM Gallery on macOS 27 with <code>gpui-fast</code>. The sidebar and the toolbar groups are native <code>NSGlassEffectView</code>s over the app's own content. Every still on this page is the real app, captured with <code>scripts/capture-gallery.sh</code>; the two animations and the overlay stills are from 0.3.1.</sub>

</div>

## Why PRISM

- **You ask for a material, and you are told which one you got.** Native glass, native vibrancy, translucent or solid: PRISM
  picks, gives its reason, and never calls an emulation native.
- **One API, four visual languages.** Switch between them while the app runs. Component state survives.
- **Accessible from the start.** Roles, names and states, keyboard focus, high contrast, and Reduce Motion and Reduce
  Transparency followed live.
- **Measured, including where it costs.** Every chart below is drawn from raw runs in this repository.

## Glass that is really glass

<img src="docs/assets/readme/refraction.gif" alt="A floating glass toolbar refracts the coloured rows that scroll beneath it" width="100%">

<sub>The toolbar refracts the app's own content as it scrolls. This needs the <code>gpui-fast</code> backend.</sub>

You declare the intent. The Adaptive Material Engine decides how to realize it, and can tell you why:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/materials-dark.svg">
  <img src="docs/assets/readme/materials-light.svg" alt="The Adaptive Material Engine takes the requested material, reads the system, accessibility settings, placement and performance policy, and resolves to Liquid Glass, vibrancy, translucent or solid, with a reason" width="100%">
</picture>

Popovers, menus, palettes and HUDs open as native child windows, so their glass samples the app beneath them on both backends:

<table>
<tr>
<td width="50%"><img src="docs/assets/readme/overlay-popover.webp" alt="A native glass popover with a text field above the Gallery"><br><sub><b>Popover</b> with a text field.</sub></td>
<td width="50%"><img src="docs/assets/readme/overlay-palette.webp" alt="A native glass command palette above the Gallery"><br><sub><b>Command palette.</b></sub></td>
</tr>
</table>

| | `gpui-pre` (default) | `gpui-fast` |
| --- | --- | --- |
| Glass over the desktop: sidebars, windows, overlays | Native | Native |
| Glass over content in the same window | Emulated, and labelled so | Native, by window composition |
| What it costs | Nothing is composited, so memory stays near GPUI Kit's | [More memory and CPU](#performance) for each composited layer |

## Four languages, light and dark

<img src="docs/assets/readme/languages.gif" alt="The same dashboard switches live between Liquid Glass, Material Expressive, Professional and Minimal, and between light and dark" width="100%">

<sub>One running app. A language changes color, type, geometry, materials and motion together.</sub>

<table>
<tr>
<td width="50%"><img src="docs/assets/readme/language-liquid-glass.webp" alt="Dashboard in Liquid Glass, dark"><br><sub><b>Liquid Glass</b></sub></td>
<td width="50%"><img src="docs/assets/readme/language-material.webp" alt="Dashboard in Material Expressive, light"><br><sub><b>Material Expressive</b></sub></td>
</tr>
<tr>
<td><img src="docs/assets/readme/language-professional.webp" alt="Dashboard in Professional, dark"><br><sub><b>Professional</b></sub></td>
<td><img src="docs/assets/readme/language-minimal.webp" alt="Dashboard in Minimal, dark"><br><sub><b>Minimal</b></sub></td>
</tr>
</table>

Palettes grow from your brand color and pass a WCAG contrast check in the tests: 4.5:1, and 7:1 in high contrast. Three
densities and the system's own light or dark setting are built in.

## Components

App shells, sidebars, toolbars, tabs, buttons, fields, switches, tables, trees, logs, terminals, code, diffs and more.
Behavior, editing and accessibility come from GPUI Kit. PRISM brings the look, the materials and the motion.

<table>
<tr>
<td width="50%"><img src="docs/assets/readme/workspace.webp" alt="Workspace example: file tree, code editor and output"><br><sub><b>Workspace.</b> Tree, editor and output.</sub></td>
<td width="50%"><img src="docs/assets/readme/data.webp" alt="Virtualized data grid and tree"><br><sub><b>Data.</b> Virtualized grid and tree.</sub></td>
</tr>
<tr>
<td><img src="docs/assets/readme/navigation.webp" alt="Tabs, breadcrumbs, pagination and toolbar"><br><sub><b>Navigation.</b> Tabs, breadcrumbs, toolbars.</sub></td>
<td><img src="docs/assets/readme/inputs.webp" alt="Form fields with labels, help and validation"><br><sub><b>Inputs.</b> Fields, help and validation.</sub></td>
</tr>
</table>

**PRISM Gallery** shows them all, with playgrounds, tokens and diagnostics. Clone the repository and run:

```bash
cargo run --release -p prism-gallery
```

The Gallery runs on `gpui-fast`, so content passes beneath its glass. For the published GPUI, add `--no-default-features --features gpui-pre`.

<kbd>⌘K</kbd> opens the palette, <kbd>⌘L</kbd> changes the language and <kbd>⌘I</kbd> opens the theme inspector.

## Quick start

Rust 1.100 or later. On macOS you also need Xcode with the Metal toolchain.

```toml
[dependencies]
prism-ui = "0.5"
gpui-kit = { version = "=0.13.0", default-features = false, features = ["gpui-pre"] }  # GPUI's macros need it by name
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

For `gpui-fast`, set `default-features = false, features = ["gpui-fast"]` on `prism-ui` and the same feature on `gpui-kit`.
Next: the [quick start](docs/quickstart.md), or [adopting PRISM in a GPUI Kit app](docs/guides/adopting-in-kit-apps.md).

## Performance

Two comparisons: GPUI Kit, which PRISM is built on, and [`bezel-gpui`](https://crates.io/crates/bezel-gpui) 0.3.34, the GPUI
variant behind the BEZEL component library. The scenes are rebuilt on it with plain elements, and **BEZEL's own components are
not measured**. In dashboard, scroll and resize its cards are simpler than the ones PRISM and Kit draw here, which favours
BEZEL. The first two charts show **main-thread time**, which is not total CPU, latency or memory.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/charts/frame-time-dark.svg">
  <img src="docs/assets/charts/frame-time-light.svg" alt="Median main-thread time per frame. Dashboard: BEZEL GPUI 6.1 ms, GPUI Kit 1.7, PRISM 1.8 on gpui-pre and 1.4 on gpui-fast. Scroll: BEZEL GPUI 41.6, GPUI Kit 5.5, PRISM 6.5 and 5.0" width="100%">
</picture>

Those are two of the three scenarios with a wide gap. Across all seven, the picture is more even:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/charts/scenarios-dark.svg">
  <img src="docs/assets/charts/scenarios-light.svg" alt="Seven shared scenarios on a logarithmic axis. PRISM and GPUI Kit are well below BEZEL GPUI in scroll, dashboard and resize. In animation, logs, list and glass every stack stays under 1 ms" width="100%">
</picture>

In scroll, about 90 % of `bezel-gpui`'s main-thread time goes to laying out text that changes every frame, because 0.3.34
creates its fonts again for each run. The [reference notes](bench/bezel-reference/README.md) show the profile; a later version
could remove that cost. Cadence is measured apart: outside resize, which is driven by events, every PRISM
scenario held a median of 8.31 to 8.43 ms, about 120 fps.

### Where PRISM costs more

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/charts/overhead-dark.svg">
  <img src="docs/assets/charts/overhead-light.svg" alt="CPU per frame relative to GPUI Kit. Most scenarios are within 10 percent. Tree reaches 1.12 on gpui-pre and the editor 1.16 on gpui-fast. Native glass costs 1.24 to 1.74 times Kit's emulated glass" width="100%">
</picture>

Outside glass, most scenarios stay within 10 % of Kit's CPU. The starred rows compare cards of the same structure. Against
Kit's simpler card, PRISM's takes 1.8 times the CPU in scroll and 1.3 times in the dashboard.

Native glass on `gpui-fast` does not: it takes 1.24 to 1.74 times
the CPU of Kit's emulation. It also takes memory:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/charts/memory-dark.svg">
  <img src="docs/assets/charts/memory-light.svg" alt="Footprint on gpui-fast in MB for GPUI Kit, PRISM 0.2 and PRISM 0.3. Six glass panels: 175, 562, 239. Real app: 200, 373, 266. One panel: 175, 293, 241. Four overlapping panels: 175, 402, 404" width="100%">
</picture>

<details>
<summary><b>How this was measured, and what it cannot tell you</b></summary>

- **Setup.** Apple silicon, macOS 27.2.1, built-in 120 Hz panel, rustc 1.100.1. gpui-pre 0.3.16, gpui-fast 0.1.22,
  `bezel-gpui` 0.3.34 in an isolated reference app. 5 runs for each variant, 120 warm-up frames and 600 measured.
- **Degraded runs.** 139 of the 450 runs that recorded window focus lost it at some point. They are kept and marked. The BEZEL,
  idle and startup runs did not record it.
- **BEZEL kept its own window throttling.** The PRISM and Kit windows had it turned off. In some BEZEL runs the cadence fell to
  about 30 fps, so its cadence is not compared here.
- **Noise.** Intervals are wide: BEZEL's dashboard went from 5.28 to 9.26 ms between runs. Small gaps mean nothing.
- **Provenance.** The 0.3 code was not yet committed when it ran, and each record says so.
- **Scope.** One machine, one display, these workloads. It is not a ranking of the libraries, and it does not cover GPU time or
  the window server.

[Full report](docs/benchmarks-0.3.md) · [raw runs](docs/evidence/0.3/lab/raw.jsonl) · [chart source](docs/assets/charts/charts.py) ·
reproduce with `scripts/lab.py`.

</details>

## Built with PRISM

| | |
| --- | --- |
| [**FORJEN Desktop**](https://github.com/luisfarfan/forjen) | The control plane of an engineering verification engine. |
| [**AEGIS Studio**](https://github.com/luisfarfan/aegis) | The desktop app of a secrets manager for coding agents. |

Both are by the same author as PRISM, and both ship with version 0.3.1.

## Platforms

| Platform | State |
| --- | --- |
| **macOS 26 and later** | Liquid Glass. Certified visually on macOS 27.2.1, Apple silicon |
| **macOS before 26** | Native vibrancy in place of glass. Implemented, not run on those systems |
| **Windows, Linux** | Built and tested without a display in CI. Translucent or solid materials, never certified visually |

PRISM is before 1.0 and pins its GPUI Kit version. See the [platform matrix](docs/platform-matrix.md) and the
[known limitations](docs/limitations.md).

## Documentation

| | |
| --- | --- |
| **Start** | [Quick start](docs/quickstart.md) · [Integration](docs/guides/integration.md) · [Adopting it in a Kit app](docs/guides/adopting-in-kit-apps.md) |
| **Design** | [Materials](docs/guides/materials.md) · [Customization](docs/guides/customization.md) · [Creating components](docs/guides/creating-components.md) · [Accessibility](docs/guides/accessibility.md) |
| **Evidence** | [Benchmarks](docs/benchmarks-0.3.md) · [Quality report](docs/quality-report.md) · [Decisions](docs/adr/README.md) · [Changelog](CHANGELOG.md) |

The workspace splits into tokens, motion, materials, platform and components. Apps depend only on [`prism-ui`](crates/prism-ui).

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md), which holds the rules for people and AI agents alike. The
first one: never call an emulated material native. The [skills](skills) teach Claude Code and Codex to build with PRISM.

## Related projects

[FORJEN](https://github.com/luisfarfan/forjen) holds the code that people and agents write to a standard, and
[AEGIS](https://github.com/luisfarfan/aegis) gives agents access to APIs without the keys.
[MOTIVE](https://github.com/luisfarfan/motive) is a native production studio for macOS; it uses GPUI Kit, not PRISM.

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), as you prefer. See [NOTICE](NOTICE) for attributions.
