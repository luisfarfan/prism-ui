# Changelog

All notable changes follow [Keep a Changelog](https://keepachangelog.com) and
[Semantic Versioning](https://semver.org). Until 1.0, minor versions may
break the API.

## [Unreleased]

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
