# Changelog

All notable changes follow [Keep a Changelog](https://keepachangelog.com) and
[Semantic Versioning](https://semver.org). Until 1.0, minor versions may
break the API.

## [Unreleased] - 0.2.0 (not released)
### Added
- Backend features: every GPUI-facing crate exposes `gpui-pre` (default)
  and `gpui-fast`, mutually exclusive (ADR 0012); `Backend::current()`.
- `NativeOverlay`: popovers, menus, palettes, HUDs and tooltips as child
  `PopUp` windows with real native glass over app content; placement with
  edge flipping and display clamping, Escape/blur dismissal, focus
  restoration (ADR 0010).
- Window-composited native glass on gpui-fast (`CompositedBackdrop`):
  in-window glass refracts the app content scrolling beneath it
  (`Placement::Floating`, `Samples::AppContent`) (ADR 0011).
- `prism_materials::Strategy` (Native Glass, Rendered Glass, Portable) with
  availability reasons; `Placement::{OverlayWindow, Floating}`;
  `Samples`; reasons `NeedsWindowComposition`, `NoOverlayWindows`.
- Diagnostics registry: requested vs resolved vs rendered material per
  surface, and native errors (no longer discarded silently).
- `scroll_scope`: native surfaces inside a scroll container forward wheel
  events without passing a `ScrollHandle` to each surface.
- Live system preferences: Reduce Transparency, Reduce Motion, Increase
  Contrast and accent are re-read every 500 ms, also in the background.
- `CustomLanguage` + `Prism::set_custom_language`: application-defined
  visual languages on top of a built-in one.
- `ProcessSample` (RSS, footprint, CPU time, billed energy).
- `prism-lab` and `scripts/lab.py`: reproducible Kit vs PRISM × gpui-pre
  vs gpui-fast (and isolated Bezel reference) benchmarks.
- Gallery: Native Overlays and Refraction Lab pages, material diagnostics.
- Docs: adoption guide for existing Kit apps, ADRs 0010–0013, upstream
  proposals, benchmark report, publishing guide.
### Changed
- Material Expressive derives its roles from Material 3 HCT
  (`gpui-kit-material-color`, 2025 spec) instead of OKLCH (ADR 0013).
- CI (configured, not yet observed passing): actions pinned to commit SHAs
  with an explicit toolchain; both backends on macOS, Windows and Ubuntu;
  cargo-deny, package dry-run, semver checks, lab smoke run.
- `Surface::scroll_passthrough` is no longer needed inside `scroll_scope`.

### Fixed
- `Banner` titles wrap instead of widening the banner past its container.
- `Symbol` paints on the first frame (synchronous decode, cached).
- Native overlays: close with their parent, restore focus on `close()`, and
  a blur no longer brings the parent in front of the window the user chose.
- gpui-fast: composited surfaces are removed from the composition tree when
  dropped.

## [0.1.0] - 2026-12-08
### Added
- `prism-tokens`: OKLCH tonal palettes, semantic colors with a WCAG contrast
  gate, type scale, spacing, geometry, elevation; four visual languages
  (Liquid Glass, Material Expressive, Professional, Minimal); light/dark/system;
  density; brand seeds.
- `prism-motion`: springs, cubic Béziers, motion roles, reduced motion.
- `prism-materials`: Adaptive Material Engine with honest realizations and
  reasons.
- `prism-platform`: capability detection; native `NSGlassEffectView` /
  `NSVisualEffectView` backdrops via `gpui::NativeView`.
- `prism-components`: theme runtime and GPUI Kit theming; Surface, Text, Icon;
  Button, IconButton, Switch, Checkbox, Radio, SegmentedControl, Spinner;
  Badge, Chip, Avatar, Card, Stat, Banner, ProgressBar, Skeleton, Kbd,
  EmptyState, Separator; Sidebar, Toolbar, ToolbarGroup, Tabs, Breadcrumbs,
  Pagination; AppShell, StatusBar; Field, confirm, toast, command palette;
  LogView, TerminalFrame, CodeEditor, DiffView; Kit widget re-exports.
- `prism-ui`: facade, prelude, `run`, `open_window`, `hello` example.
- PRISM Gallery with 19 pages including four example apps.
- Tests: headless behavior/accessibility, pixel goldens, native lifecycle;
  criterion benchmarks; CI workflow; docs, ADRs, skills.

### Fixed (independent review, before release)
- Native glass/vibrancy surfaces swallowed hover, clicks and page scroll; a
  shield now keeps hover and clicks with GPUI, and the new
  `Surface::scroll_passthrough` forwards scroll.
- Native views paint the backing color while lagging their element.
- Accessibility preferences are re-read when the window becomes active.
- Focus ring is a two-tone ring that stays visible on accent fills, and its
  width is no longer clamped.
- Chip remove is a focusable, labelled button ("Remove …").
- Sidebar items report position in set; segmented controls are radio groups.
- Durations, radii and the knob white come from tokens (`MotionScheme::loop_period`,
  `Geometry::chip_radius` / `checkbox_radius`, `SemanticColors::knob`).
- `NativeBackdrop::kind` no longer reports a kind that was refused.
- Solid warning/info badges meet 4.5:1 in light mode (were 4.31 and 4.44).
- `LogView` caches filtered rows instead of re-filtering every frame.
- Docs no longer claim native glass where it may be emulated.
