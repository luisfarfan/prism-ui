# Known limitations

Status of the 13 limitations recorded for 0.1, after 0.2. Each one is
**RESOLVED** (fixed and verified, evidence linked), **MITIGATED** (the
problem remains in some configuration; PRISM reduces it and says so) or
**UPSTREAM BLOCKED** (needs a change in GPUI, GPUI Kit or the OS that PRISM
may not fork). Nothing is marked resolved on a theoretical fix.

Evidence paths are under `docs/evidence/0.2/` unless noted.

| # | Limitation (0.1) | 0.2 status |
|---|---|---|
| 1 | Overlays are not native glass | **RESOLVED** for PRISM overlays (`NativeOverlay`); Kit's own in-window popups stay emulated |
| 2 | Glass refracts only what is behind the window | **RESOLVED on gpui-fast**; **UPSTREAM BLOCKED** on gpui-pre and for shader-rendered glass |
| 3 | Rounded native hole needs a solid backing | **RESOLVED** on gpui-fast and in overlay windows; **MITIGATED** on gpui-pre |
| 4 | macOS < 26 not run | **MITIGATED** |
| 5 | Windows and Linux not run | **MITIGATED** (CI builds and runs the headless tests on both backends; not visually certified) |
| 6 | VoiceOver not verified end to end | **MITIGATED** (macOS accessibility tree verified live; spoken VoiceOver pass not run) |
| 7 | Kit widgets less language-specific | **MITIGATED** |
| 8 | Material Expressive uses OKLCH, not HCT | **RESOLVED** |
| 9 | Frame-time outliers | **MITIGATED** (steady state ≤ 13.1 ms p99; warm-up spikes are GPUI first-use work) |
| 10 | GPUI Kit pinned exactly | **MITIGATED** (policy) |
| 11 | Lucide icons, not SF Symbols | **RESOLVED** (optional `Symbol`) |
| 12 | Native surfaces block scroll | **RESOLVED** (wheel over native glass scrolls the page, verified on both backends) + upstream proposal |
| 13 | Accessibility changes apply on activation | **RESOLVED** (live Reduce Transparency toggle verified with the app in the background) |

## Details

### 1. Overlays — RESOLVED (PRISM overlays)
`NativeOverlay` opens popovers, menus, palettes, HUDs and tooltips as
child `PopUp` windows whose `NSGlassEffectView` samples the app content
beneath them (ADR 0010). Evidence: screenshots of all five roles on
gpui-pre (`overlay-{popover,menu,palette,tooltip,hud}-pre.png`), the popover
on gpui-fast (`gallery-native-popover-fast.png`) and window-server placement
(`overlay-windows-pre.txt`). Driven live on gpui-pre through the macOS
accessibility API and real input: text typed into the popover field,
Escape and a click outside both close it, a menu choice reaches the Gallery,
and the Gallery window is key again after each dismissal. IME composition
was not exercised.
*Remains:* popups drawn by GPUI Kit widgets themselves (Select dropdowns,
Kit context menus, Kit `Dialog`/`Sheet`) are in-window and still use the
labelled emulation (ADR 0003). Multi-display: with the Gallery on the
secondary (built-in) display, the menu opened on that display under its
button (`overlay-menu-secondary-display-pre.png`); also unit-tested
(`stays_on_a_secondary_display`).

### 2. In-window refraction — RESOLVED on gpui-fast / UPSTREAM BLOCKED elsewhere
On gpui-fast, PRISM composites native glass into the window through GPUI
Fast's public window-composition API, so a glass toolbar refracts content
scrolling under it (ADR 0011). Evidence:
`gallery-refraction-fast-scroll-a.png` / `-b.png`,
`spike-composition-glass-fast-scroll1.png` / `-scroll2.png`. (The Gallery
captures predate the version badge change and show "0.1".)
On gpui-pre the window is one Metal layer: `Placement::Floating` resolves
to the labelled emulation with reason `NeedsWindowComposition`.
Shader-rendered glass (what Bezel/Sailry do with a patched renderer) needs
a backdrop-sampling hook in official GPUI: proposal in
`docs/upstream/rendered-glass.md`; GPUI Kit declined it (gpui-kit#3598).

### 3. Rounded masks over non-solid backgrounds — RESOLVED on gpui-fast and overlays / MITIGATED on gpui-pre
Composited surfaces (gpui-fast) and overlay windows need no corner masks:
the glass view's own corner radius shapes it, over any background. On
gpui-pre an inline `NativeView` is still a rectangle in the window's layer
and PRISM paints corner masks in the backing color; over gradients use
`Material::Translucent` there.

### 4. macOS < 26 — MITIGATED
The vibrancy path (`NSVisualEffectView`) is selected by capability
detection and unit-tested; CI is configured to run `native_lifecycle` on a
macos-15 runner for both backends but has not been observed passing yet. No
visual certification on a pre-26 machine.

### 5. Windows and Linux — MITIGATED
CI builds, lints and runs the headless tests of both backends on
windows-latest and ubuntu-24.04. Nothing is visually certified there: the
code paths (Mica, KDE blur, emulated overlays, Lucide icons) have not been
seen running. Accessibility
preferences and accent color are not detected there (apps can set them via
`PrismSettings`).

### 6. VoiceOver end to end — MITIGATED
Roles, accessible names, focus order and keyboard operation are checked in
headless tests (AccessKit metadata). In a live session the macOS
accessibility API (what VoiceOver reads) exposes the Gallery's navigation
as tab buttons, the popover's field and buttons, and the menu's items as
`AXMenuItem`s; `AXPress` on a menu item and setting a field's `AXValue`
work. That check found and fixed unlabelled menu and palette rows. A spoken
VoiceOver pass has not been run.

### 7. Kit widgets — MITIGATED
Kit widgets follow PRISM colors, radius, fonts, density and contrast (ADR
0008) but keep Kit's composition. Unchanged in 0.2 by design: PRISM does not
rebuild widgets Kit provides.

### 8. HCT — RESOLVED
Material Expressive takes its roles from Material 3 HCT (2025 spec) via
`gpui-kit-material-color` (ADR 0013). Test:
`material_expressive_uses_material_hct_roles`. Evidence:
`hct-material-{light,dark}-{before-oklch,after-hct}.png`.

### 9. Frame-time outliers — MITIGATED
With warm-up separated, the median-of-runs frame interval p99 is 8.4–13.1 ms for
every Kit and PRISM scenario on both backends, and no run drops more than 2
of 600 frames at 60 Hz (17 of 600 at 120 Hz in the worst run). The 27–44 ms
p99 of 0.1 came from first-use shader and glyph-atlas work in the first
frames, inside GPUI. Single runs reach 17.9 ms p99. Evidence:
`docs/benchmarks-0.2.md`.

### 10. GPUI Kit pinned exactly — MITIGATED (policy)
GPUI is pre-1.0. `=0.13.0` stays deliberate; upgrades are a PR that runs
the lab and goldens on both backends.

### 11. SF Symbols — RESOLVED (optional)
`Symbol::new("magnifyingglass", IconName::Search)` draws the SF Symbol
through public AppKit API at runtime (macOS 11+, never bundled, per the SF
Symbols license) and falls back to the Lucide icon elsewhere or when the
symbol does not exist. Lucide remains the default `Icon`. Evidence: Token
Playground capture (`gallery-playground-pre.png`).

### 12. Scroll over native surfaces — RESOLVED
gpui-pre's `NativeView` inserts a `BlockMouse` hitbox. PRISM 0.2 forwards
wheel events automatically for every native surface inside
`scroll_scope(&handle, ..)` (the Gallery wraps every page), so no per-surface
`ScrollHandle` is needed. On gpui-fast PRISM's materials are composited
surfaces without a `NativeView` hitbox. Upstream proposal:
`docs/upstream/nativeview-scroll-passthrough.md`. Verified with real wheel
input over the native glass card on the Materials page, on both backends:
`scroll-over-native-{pre,fast}-{before,after}.jpg`.

### 13. Live accessibility preferences — RESOLVED
PRISM re-reads Reduce Transparency, Reduce Motion, Increase Contrast and
the accent color every 500 ms while running, including in the background,
and re-themes only on change (`Prism::observe_system_preferences`).
Verified: turning Reduce Transparency on in System Settings while the
Gallery (gpui-fast) was in the background switched the glass card to
"Solid (GPUI fill)" with the reason shown
(`live-reduce-transparency-on-fast.jpg`); turning it off restored native
glass. The detection code is shared by both backends; the live toggle was
recorded on gpui-fast only.

## New after 0.4
- **Full-bleed content needs window composition.** Content passes beneath a
  glass sidebar and toolbar only on macOS 26+ with `gpui-fast`. On `gpui-pre`,
  Windows, Linux, older macOS, under Reduce Transparency and with the
  Performance policy the shell docks.
- **Neighbouring toolbar groups do not merge.** Each PRISM material is its
  own composition surface; `NSGlassEffectContainerView` needs several glass
  views in one (ADR 0021).
- **A press on glass is PRISM's, not the system's.** `effectIsInteractive`
  reacts only when AppKit delivers the click to the glass view, which takes
  hover and focus from GPUI. Toolbar groups and knobs respond with PRISM's
  springs instead, and the knob lens is created on press and released at
  rest, not kept and moved.
- **Glass is verified by eye.** The visual suites render offscreen with
  fills. `bleed` audits the full-bleed layout, not glass;
  `scripts/capture-gallery.sh` captures the real app for the comparison with
  the system's.
- **The PRISM slider is horizontal and single-valued.** Ranges and vertical
  sliders are GPUI Kit's `kit::Slider`, without the lens.

## New in 0.3
- **A surface that cannot be removed stays counted.** If removing a
  composition surface fails, it remains in
  `CompositionStats::pending_release` and is retried on a bounded backoff
  (6 attempts, 50 ms doubling). Past the bound no timer retries; the next
  flush (any drop or layer change) tries again. Nothing in the lab, the
  lifecycle tests or the Gallery has ever produced such a failure, so the
  retry path is covered by unit tests of the ledger, not by a real window.
- **Hosted macOS runners are noisy for GPU memory.** `native_stress` bounds
  IOSurface + IOAccelerator memory after teardown; on a shared GitHub runner
  the driver moves memory between those categories (IOSurface 10 → 5.8 MB
  while IOAccelerator 21 → 44 MB), so that one check can fail with the
  composition books clean (`pending_release: 0`). It passed on the same code
  on the other runs and locally.
- **Stacked composited glass has a layer per overlap depth.** Overlapping
  floating glass gets one shared GPUI surface (three full-window
  drawables) per stacking depth, not per material. Deep stacks still cost
  memory per depth; Balanced caps native in-window glass at 8 per window
  (ADR 0015).
- **Composited glass is not supported inside deferred draws.** Popovers,
  menus and tooltips drawn by GPUI's deferred pass paint on the overlay
  surface, above every glass layer. Glass inside them resolves to its
  fallback; use `NativeOverlay` for glass popovers.
- **Stacking follows creation order.** Overlapping glass is ordered by
  when each surface first mounted, not by its paint order in the tree.
  Mount the glass that must be on top later, or keep them apart.
- **Freed GPU memory returns lazily.** After glass is released, its
  IOSurfaces go within a few frames, but the GPU driver keeps freed
  memory as "owned, unmapped" footprint and returns it when the system
  asks. `native_stress` checks IOSurfaces and mapped GPU memory, and
  reports the driver's share separately.

## New in 0.2
- **Composited glass costs memory on gpui-fast.** Each composited surface
  owns a native layer and a GPUI surface; see `docs/benchmarks-0.2.md`
  (scenario `glass`).
- **Composited surfaces are released with their window.** *Resolved in
  0.3:* shared surfaces are removed on the executor as soon as no material
  uses them (ADR 0014); `native_stress` measures it (≈ 5–9 ms).
