# AGENTS.md — rules for AI agents and contributors

PRISM UI is a standalone design system for GPUI. It must stay independent of
every application that uses it.

## Hard rules
1. **No forks.** Never vendor, patch or fork GPUI, GPUI Kit or gpui-macos.
   `gpui-kit` stays pinned exactly in the root `Cargo.toml`.
2. **No WebView, HTML or CSS. No private Apple API.** Native material access
   goes only through `prism-platform` using public AppKit API via `objc2`.
3. **Honesty about glass.** Only `Realization::NativeGlass` may be called
   Liquid Glass in code, UI or docs. Emulations must be labelled.
4. **No app coupling.** Nothing in this repo references FORJEN, AEGIS, MOTIVE
   or any other consumer; do not modify those repositories from here.
5. **No duplicated components in apps.** Apps consume PRISM components. If an
   app needs a new control or variant, add it to `prism-components` with a
   Gallery story and tests, then use it. Do not copy a component into an app
   and restyle it.
6. **Tokens only.** No literal colors, radii, font sizes or durations in
   components; read `cx.prism()`. Branch on `language()` for composition.
7. **Certify only what ran.** Platform claims in docs must match
   `docs/platform-matrix.md` columns.

## Where things go
| Change | Crate |
|---|---|
| Color, type, spacing, geometry, language definitions | `prism-tokens` |
| Springs, curves, motion roles | `prism-motion` |
| Which material a surface gets and why | `prism-materials` |
| OS detection, AppKit/Win32 calls | `prism-platform` (only place with `unsafe` FFI) |
| Components, theme runtime, Kit theming | `prism-components` |
| Public facade, `run`, prelude | `prism-ui` |
| Headless captures, layout/contrast audit, goldens | `prism-visual` |
| Stories, example apps, evidence | `apps/gallery` |

## Gates (run before proposing a change)
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test -p prism-components --test native_lifecycle   # macOS desktop session
cargo run --release -p prism-gallery -- --bench          # frame timings
```
Visual changes: open the captures in `target/prism-visual/` (components,
patterns, overlays, focus and every Gallery page, with a `report.json` per
suite; `docs/guides/visual-quality.md`). Review `*-diff.png`, then
`PRISM_UPDATE_GOLDENS=1 cargo test -p prism-visual --test components` and
commit the new goldens. Also look at the running Gallery: captures cannot show
native glass, focus traversal or scrolling. Record architectural decisions as a new ADR in
`docs/adr/`.

## Skills
`skills/prism-design/` (designing, reviewing and certifying an app's
interface), `skills/prism-ui/` (using PRISM's API in an app) and
`skills/prism-component/` (adding a component) are written for Claude Code and Codex.
