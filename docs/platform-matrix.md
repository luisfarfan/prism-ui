# Platform capability matrix

Legend: **Certified** = executed and verified on that platform in this repo.
**Implemented** = code path exists and is unit-tested with simulated
capabilities, but has not run on that platform. **Deferred** = out of
scope for now: Windows and Linux are not built or tested, locally or in CI,
until they are prioritised. Nothing below is claimed beyond its column.

Certification machine: macOS 27.2.1, Apple Silicon (aarch64), Rust 1.100.1,
GPUI Kit 0.13.0 with gpui-pre 0.3.16 **and** gpui-fast 0.1.22, one 2×
(Retina) built-in display at 120 Hz. "pre"/"fast" below name the backend a
row was certified on.

| Capability | macOS 26+ (Apple Silicon) | macOS 11–15 | Windows 11 | Linux (Wayland/X11) |
|---|---|---|---|---|
| Gallery runs, all pages | **Certified** (27.2.1) | Implemented | Deferred | Deferred |
| Native Liquid Glass (`NSGlassEffectView`) for anchored chrome | **Certified** | n/a (API absent) → vibrancy | n/a | n/a |
| Native vibrancy (`NSVisualEffectView`) | **Certified** | Implemented | n/a | n/a |
| Rounded native glass (corner radius + masks) | **Certified** | Implemented | n/a | n/a |
| Native view lifecycle (mount/reconfigure/unmount, 600 frames) | **Certified** (pre, fast; +0.4 / +0.5 MB RSS after warm-up) | Implemented | n/a | n/a |
| Glass appearance follows app light/dark override | **Certified** | Implemented | n/a | n/a |
| Window background: transparent (macOS) / Mica, Mica Alt (Win 11 22H2+) / blur (KDE Wayland) | **Certified** (transparent) | Implemented | Implemented; Mica assumed available, GPUI ignores it before 22H2 | Implemented (KDE Wayland blur only) |
| Native overlay windows (`NativeOverlay`: popover, menu, palette, HUD, tooltip) with glass over app content | **Certified** on pre (all five roles); popover also on fast | Implemented (vibrancy) | Emulated, labelled (`NoOverlayWindows`) | Emulated, labelled |
| Overlay focus restore, Escape, outside-click/blur dismissal, text input in overlay | **Certified** on pre (driven live); IME not exercised | Implemented | n/a | n/a |
| Overlay placement on a secondary display | **Certified** on pre (menu on the built-in display beside an external one) | same code | n/a | n/a |
| GPUI Kit's own in-window popups (Select, menus, Dialog) | Emulated translucency, labelled | Emulated | Emulated | Emulated |
| In-window glass refracting app content (`Placement::Floating`) | **Certified** on fast (window composition); emulated + labelled on pre | fast: Implemented (vibrancy) | Emulated | Emulated |
| Rendered Glass (shader refraction) | Upstream blocked (no renderer hook in official GPUI) | — | — | — |
| Scroll over native surfaces (`scroll_scope`) | **Certified** (pre, fast; real wheel input) | Implemented | n/a | n/a |
| Material diagnostics: requested / resolved / rendered, native errors | **Certified** | same code | same code | same code |
| Reduce Transparency / Reduce Motion / Increase Contrast detection, live while in background | **Certified** (live Reduce Transparency toggle with the app in the background, fast; same code on pre) | Implemented | Not detected (defaults off; app overrides via `PrismSettings`) | Not detected (defaults off; app overrides via `PrismSettings`) |
| System accent color | **Certified** | Implemented | Not detected → brand default | Not detected → brand default |
| Four visual languages × light/dark (Material Expressive via Material 3 HCT) | **Certified** (goldens + screenshots) | same code | not recorded | not recorded |
| SF Symbols (`Symbol`, optional, Lucide fallback) | **Certified** | Implemented (macOS 11+) | Lucide fallback | Lucide fallback |
| Both GPUI backends build, lint and test | **Certified** locally; CI on macos-15 | CI (macos-15) | Deferred | Deferred |
| Keyboard, focus, roles, accessible names (AccessKit metadata) | **Certified** in headless tests | same code | same code | same code |
| VoiceOver end-to-end | AX tree, AXPress and AXValue verified live; spoken pass not run | — | — | — |
| Pixel goldens | **Certified** (Metal offscreen) | — | not recorded | not recorded |

Cross-compilation from macOS: `prism-tokens` and `prism-motion` check for
`x86_64-pc-windows-msvc` and `x86_64-unknown-linux-gnu`. Crates depending on
GPUI cannot be cross-checked locally (GPUI's build scripts need `llvm-rc` /
Wayland system libraries). Windows and Linux CI jobs were removed from
`.github/workflows/ci.yml` while those platforms are deferred; re-add them to
the `test` matrix when they are prioritised.
"Certified" rows that need SF Symbols, VoiceOver or overlay certification
are only claimed where the evidence in `docs/evidence/0.2/` shows them.
