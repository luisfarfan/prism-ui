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
| 5 | Windows and Linux not run | **MITIGATED** |
| 6 | VoiceOver not verified end to end | **NOT VERIFIED** (no status change: the pass is pending) |
| 7 | Kit widgets less language-specific | **MITIGATED** |
| 8 | Material Expressive uses OKLCH, not HCT | **RESOLVED** |
| 9 | Frame-time outliers | **MITIGATED** (steady state ≤ 13.1 ms p99; warm-up spikes are GPUI first-use work) |
| 10 | GPUI Kit pinned exactly | **MITIGATED** (policy) |
| 11 | Lucide icons, not SF Symbols | **RESOLVED** (optional `Symbol`) |
| 12 | Native surfaces block scroll | **MITIGATED** (fix implemented on both backends, not yet visually verified) + upstream proposal |
| 13 | Accessibility changes apply on activation | **MITIGATED** (live re-read implemented; live toggle not yet verified) |

## Details

### 1. Overlays — RESOLVED (PRISM overlays)
`NativeOverlay` opens popovers, menus, palettes, HUDs and tooltips as
child `PopUp` windows whose `NSGlassEffectView` samples the app content
beneath them (ADR 0010). Evidence: popover screenshots on both backends
(`gallery-native-popover-pre.png`, `gallery-native-popover-fast.png`,
`gallery-native-popover-light-pre.png`, `spike-overlay-window-pre.png`) and
the window-server placement of all five roles on gpui-pre
(`overlay-windows-pre.txt`). Screenshots of the other roles and a recorded
check of Escape, blur dismissal, focus restoration and IME are still
pending.
*Remains:* popups drawn by GPUI Kit widgets themselves (Select dropdowns,
Kit context menus, Kit `Dialog`/`Sheet`) are in-window and still use the
labelled emulation (ADR 0003). Multi-display placement is unit-tested
(`stays_on_a_secondary_display`) but the certification machine has one
display.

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
CI is configured to build, lint and test both backends on Windows and
Ubuntu; it has not been observed passing yet. Nothing is visually certified
there; accessibility
preferences and accent color are not detected there (apps can set them via
`PrismSettings`).

### 6. VoiceOver end to end — NOT VERIFIED
Roles, accessible names, focus order and keyboard operation are checked in
headless tests (AccessKit metadata). A VoiceOver / Accessibility Inspector
pass on a real session is still pending; until it runs this limitation
stands as in 0.1.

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

### 12. Scroll over native surfaces — MITIGATED
gpui-pre's `NativeView` inserts a `BlockMouse` hitbox. PRISM 0.2 forwards
wheel events automatically for every native surface inside
`scroll_scope(&handle, ..)` (the Gallery wraps every page), so no per-surface
`ScrollHandle` is needed. On gpui-fast PRISM's materials are composited
surfaces without a `NativeView` hitbox. Upstream proposal:
`docs/upstream/nativeview-scroll-passthrough.md`. Not yet visually
verified (screenshots of scrolling over native cards pending), so not marked
resolved.

### 13. Live accessibility preferences — MITIGATED
PRISM re-reads Reduce Transparency, Reduce Motion, Increase Contrast and
the accent color every 500 ms while running, including in the background,
and re-themes only on change (`Prism::observe_system_preferences`).
Toggling Reduce Transparency in System Settings while the Gallery runs has
not been recorded yet, so this is not marked resolved.

## New in 0.2
- **Composited glass costs memory on gpui-fast.** Each composited surface
  owns a native layer and a GPUI surface; see `docs/benchmarks-0.2.md`
  (scenario `glass`).
- **Composited surfaces are released with their window.** Dropping a
  `CompositedBackdrop` removes and hides its native view, but GPUI Fast
  can only remove a composition surface through the `Window`, so the empty
  surface lives until the window closes.
