# Changelog

All notable changes follow [Keep a Changelog](https://keepachangelog.com) and
[Semantic Versioning](https://semver.org). Until 1.0, minor versions may
break the API.

## [Unreleased]

## [0.5.0] - 2026-12-25 — Liquid Glass like a native app
### Breaking
- `Geometry`, `SemanticColors` and `ControlShape` in `prism-tokens` gained
  public members, listed below. Code that builds the structs field by field
  or matches `ControlShape` exhaustively must add them; code that starts from
  a visual language's tokens is unaffected.

### Added
- Full-bleed shell: `AppShell::full_bleed_content` runs the content beneath
  a floating glass sidebar and toolbar, which refract it where glass can be
  composited over the app's own content (macOS 26+, `gpui-fast`). `safe_area()`
  and `SafeAreaView` say how far the chrome reaches; `Page` pads by it.
  Everywhere else the same shell docks (ADR 0020).
- `ToolbarGroup`: related toolbar items in one glass capsule.
  `Button::toolbar_item`, `IconButton::toolbar_item` and
  `SegmentedControl::appearance(false)` for the items inside it.
- Media: `Picture`, `Mosaic`, `Expand` and `Page::hero`.
- `Slider`: a horizontal slider for one value, drawn by PRISM over GPUI Kit's
  `SliderState`. The knob stays inside the track's ends. `kit::Slider` remains
  for ranges and vertical sliders (ADR 0008, amended).
- `ControlShape::BySize` and the geometry tokens `press_grow`, `knob_grow`,
  `knob_stretch`, `knob_stretch_speed`, `slider_track`, `slider_knob_width`,
  `slider_knob_height`, `scroll_edge_fade`, `scroll_edge_soft`,
  `scroll_edge_hard` and `scroll_edge_reveal`.
- The colours `media_scrim` and `on_media`, for text over a picture.
- `AppShell::force_floating_chrome` and the `bleed` suite of `prism-visual`:
  the full-bleed layout rendered headlessly with fills, to audit margins and
  text. It does not test glass.
- `scripts/capture-gallery.sh` captures the real Gallery by window, in light
  and dark, with a review set when no page is named.
- `native_full_bleed` and `native_knob_lens`: real-window tests of the
  floating chrome and of the knob lens.

### Changed
- The Gallery defaults to `gpui-fast`; the library crates stay on `gpui-pre`.
  Workspace gates now name one backend for every crate (AGENTS.md, CI).
- Liquid Glass controls are shaped by size: a rounded rectangle up to the
  medium height, a capsule from the large one, and a circle for an icon
  alone. Toolbar items are 36 pt tall (ADR 0021). The other languages keep
  their shapes.
- Liquid Glass: a held switch knob, segmented indicator or slider knob grows,
  becomes one native glass lens per window and stretches with its speed;
  toolbar groups grow and catch light while pressed. Painted where glass
  cannot be composited, inside glass, and under Reduce Transparency; no
  growth or stretch under Reduce Motion.
- Liquid Glass: the selected sidebar item is semibold.
- `ActionBar` starts its context at the page margin, and `StatusBar` pads by
  it, so both bars end where the toolbar does.
- Gallery: every page that scrolls as one column is full bleed; stories no
  longer frame their preview; Atlas, a library of places, is the first page
  under Applications.

## [0.4.0] - 2026-12-14 — Visual excellence
### Added
- `prism-visual`: renders real views headlessly in any language, mode and size
  and audits them (clipped and overlapping text, cut or overlapping controls,
  unnamed controls, contrast measured on pixels), with goldens and a JSON
  report. Apps use it as a dev-dependency (`docs/guides/visual-quality.md`,
  ADR 0019).
- Layout: `Page`, `Section`, `Grid` (balances its last row), `PropertyList`,
  `ActionBar`. Collections: `List`, `ListRow`, `Table`, `TableColumn`. Forms:
  `Picker`, `MenuButton`, `more_menu`, `SettingsGroup`, `SettingsRow`.
- `LogView::from_fn` for logs that are not a `Vec`, and `LogView::follow`.
- `Text::heading(id, level)`, `IconButton::small`, `Sidebar::footer_section`
  (stays reachable when collapsed).
- `slug()` / `from_slug()` for `ColorMode`, `Density`, `ContrastLevel` and
  `PerformancePolicy`, to persist settings.
- `Badge::plain`: a dot and a word without a fill, for states repeated down a
  list or kept in a status bar.
- The segments of a `SegmentedControl` have the id `(control id, "index")`.
- `audited_text(div, text)`: text an app styles itself, checked by the
  layout audit like `Text`.
- `code_spans(text, cx)` and `Text::code_spans`: `` `code` `` in a message is
  set in the monospace font without its backticks. `Banner` and `EmptyState`
  messages do it by themselves.
- `TableColumn::optional`: the column leaves a table too narrow for all of
  them, the last optional one first.
- `IconTile`: an icon on a coloured tile, to tell objects apart in a list.
- `control_sized(control, size, cx)`: a GPUI Kit input or select with the
  height and text size of PRISM's controls.
- `select(state, size, cx)`: a GPUI Kit select sized like PRISM's controls,
  with the up-and-down chevrons of `Picker` and macOS pop-up buttons.
- `open_command_palette_with(window, cx, query, …)`: a palette opened from
  text typed elsewhere shows that text in its field, so its results never
  appear without the query that found them.
- `ColorScheme::on_accent_subtle`: text on `accent_subtle`. Material uses its
  on-secondary-container role, so tonal buttons no longer look disabled.
- Skill `prism-design`: design, review and certify an app's interface.
- Debug builds log an icon that is missing from the bundled assets.

### Changed
- Selection of rows, navigation and segments is neutral; the accent means
  primary action, focus and on (ADR 0018). Apps that match on selection
  colours should read `colors().selected`.
- Text on the accent is white whenever the accent can be tuned to 4.5:1.
- Dark surfaces step up in lightness from canvas to overlay; secondary and
  tertiary text reach 4.5:1 on every ground they are used on.
- An interrupted spring keeps its velocity.
- Disabled buttons sit on a faint fill with dimmed text instead of fading
  whole; light-mode control fills are stronger.
- `Field` marks an invalid control with a danger outline, and its required
  asterisk sits on the label's baseline.
- The `Sidebar` keeps the selected item in view; a `Toolbar` without leading
  content starts its title at the page's edge.
- `LogView` aligns its sources in one column.
- The large Professional switch is 40 × 23.
- A collapsed `Sidebar` keeps each item's badge as a dot on its icon, with
  the count in the tooltip, and spaces its sections closer.
- `SettingsGroup` titles sit on the page's edge, like `Section` titles.
- Table cells line up on their first line when one of them wraps.
- A `LogView` line scrolled half out of view fades at the top edge.
- Command palette, confirm dialog and toasts redrawn.
- The Gallery is built from complete applications (Launcher, Dashboard, Runs,
  Workspace, Secrets, Settings) as well as component stories. Its sidebar no
  longer carries diagnostics; they are on the Materials and Diagnostics pages.

### Fixed
- Keyboard focus filled transparent controls (lists, ghost buttons, links,
  tabs) with solid accent and hid their content. It is now a ring.
- Reduce Motion never reached GPUI Kit, so Kit dialogs and menus kept
  animating.
- Descenders were clipped in labels and buttons.
- Segmented controls and badges stretched to fill their parent.
- A `Table` too wide for its window crushed its flexible column to an
  ellipsis and painted headings over each other.

## [0.3.1] - 2026-12-09
### Fixed
- `overlays::confirm` now shows its Cancel and confirm buttons. It opened a
  plain Kit `Dialog`, which renders no buttons from `button_props` in
  gpui-component 0.13, so the dialog could not be confirmed. The footer is
  now built from PRISM `Button`s (ghost Cancel; primary, or destructive when
  `destructive`). Clicking the confirm button or pressing Enter runs
  `on_confirm` once and closes the dialog; Cancel and Escape close it without
  running it. The signature is unchanged.

## [0.3.0] - 2026-12-09 — Performance First
First published release; it includes everything developed as 0.2 (below).
### Added
- `PerformancePolicy` (`Balanced` default, `Performance`, `VisualFidelity`)
  in `PrismSettings::performance_policy`, with a per-window native glass
  budget (8 in Balanced) and reasons `RepetitiveContent`,
  `PerformancePolicy`, `OverBudget` (ADR 0015).
- `CompositionStats` / `diagnostics::composition()`: windows, materials,
  shared layers and pending releases of the composition engine.
- `diagnostics::set_detailed` (or `PRISM_DIAGNOSTICS`) for per-paint
  rendered-state records; `diagnostics::forget_window`,
  `native_materials_held`.
- `NativeOverlay::error()`: why an overlay failed to open, and
  `is_open()` no longer reports an overlay that never opened.
- `prism_ui::open_window_with_options`.
- `prism_platform::observe_system_changes` / `SystemObserver`,
  `SystemConditions` (Low Power Mode, thermal state), `display_refresh_hz`;
  `ProcessSample` gains wakeups and peak footprint.
- `native_stress`: two windows, ~190 mounts and unmounts, Reduce
  Transparency toggles, stacked glass and a window closed mid-run, checking
  that every native surface is created and released.
- Lab: benchmark categories (engine, design system, material, real app),
  PRISM 0.2 baseline built from git, Kit-equivalent cards, glass-stack,
  glass-churn (time to release), a real-application scenario, memory
  breakdown from `footprint`, exact CPU ms/frame, missed vsyncs at 60 and
  120 Hz, launch to first paint, footprint at release, +1 s and +3 s, run
  conditions (window active, Low Power Mode, thermal state) recorded per
  run, seeded random run order with cooldowns, unthrottled windows,
  bootstrap confidence intervals on PRISM/Kit ratios, and provenance.
- `scripts/perf_gate.py`: ratio-based performance gate against a frozen
  reference (`docs/evidence/0.3/perf-reference.jsonl`), run in CI as a
  non-blocking job.
### Changed
- `Text`, `Surface`, `Card`, `Stat` and the other stateless display
  components render as plain elements instead of GPUI view elements:
  PRISM's per-frame overhead over Kit on the 400-card scroll drops from
  1.28× to 1.09× on gpui-fast and from 1.17× to 1.08× on gpui-pre
  (ADR 0017). `Prism::ui_font`/`mono_font` no longer allocate.
- The glass budget and diagnostics key surfaces by their global element
  id, so equal local ids under different parents no longer collide; a
  freed budget slot refreshes the window that was waiting for it.
- gpui-fast composition: materials share GPUI surfaces by layer, all
  below the window's overlay surface so popovers, menus and tooltips stay
  on top; layer 0 paints into the overlay surface while nothing overlaps. The 6-glass scene's
  footprint goes from 562 MB to 239 MB (overhead over Kit −83 %), the real app from 373 to 266 MB; stacked glass still needs one layer per depth (ADR 0014, docs/benchmarks-0.3.md).
- Release of composited surfaces is scheduled on the executor when a
  material drops, not on the next paint of another material.
- System preferences are observed through notifications instead of a
  500 ms poll (ADR 0016).
- The diagnostics registry is a bounded map keyed per window. It writes
  only on change, and does no per-paint work unless detailed mode is on.
- The SF Symbols cache is an LRU of 512 entries that evicts one at a time
  and frees the evicted image.
### Fixed
- Composited surfaces leaked until another `ComposedGlass` painted.
- A failed `NativeOverlay` open, or a parent closing first, left the
  handle reporting an open overlay.
- `scripts/__pycache__` is no longer tracked.
- Stacked composited glass covered popovers, menus and tooltips.
- A release scheduled while the window was busy was lost; it now retries.
- A composition surface whose removal failed was forgotten: it left the
  books while still in the window. It now stays in
  `CompositionStats::pending_release` until it is effectively released
  (removed, or gone from the window's tree), including unused layers and a
  window whose composition is momentarily unavailable. Retries use a bounded
  backoff (6 attempts); past the bound no timer retries, the surface stays
  counted and the next flush tries again.
- `scripts/perf_gate.py --strict` passed when the run lacked scenarios,
  backends (idle, glass-churn release) or metrics the reference had. A
  missing case, an empty reference metric or a run that evaluated nothing
  now fails under `--strict`; without it the gaps are listed as
  `not measured`. Covered by `scripts/test_perf_gate.py`, run in CI.
- A failed layer move left a surface painting on the wrong layer for a
  frame; the frame is abandoned and redrawn.
- The lab sampled `caffeinate`'s footprint instead of the lab's.
- `native_lifecycle` and `native_stress` fail after 180 s instead of
  hanging when the window gets no frames (display asleep).

## [0.2.0] - never published separately (shipped in 0.3.0)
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
- CI: actions pinned to commit SHAs with an explicit toolchain; both
  backends on macOS (Windows and Linux deferred); cargo-deny, package
  dry-run, semver checks, lab smoke run.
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
