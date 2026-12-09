# Platform capability matrix

Legend: **Certified** = executed and verified on that platform in this repo.
**Implemented** = code path exists and is unit-tested with simulated
capabilities, but has not run on that platform. **Compile-only (CI)** = a CI
job exists; not yet observed passing. Nothing below is claimed beyond its
column.

Certification machine: macOS 27.2.1, Apple Silicon (aarch64), Rust 1.100.1,
GPUI Kit 0.13.0 / gpui-pre 0.3.16, 2× (Retina) display at 120 Hz.

| Capability | macOS 26+ (Apple Silicon) | macOS 11–15 | Windows 11 | Linux (Wayland/X11) |
|---|---|---|---|---|
| Gallery runs, all pages | **Certified** (27.2.1) | Implemented | Compile-only (CI) | Compile-only (CI) |
| Native Liquid Glass (`NSGlassEffectView`) for anchored chrome | **Certified** | n/a (API absent) → vibrancy | n/a | n/a |
| Native vibrancy (`NSVisualEffectView`) | **Certified** | Implemented | n/a | n/a |
| Rounded native glass (corner radius + masks) | **Certified** | Implemented | n/a | n/a |
| Native view lifecycle (mount/reconfigure/unmount, 600 frames) | **Certified** | Implemented | n/a | n/a |
| Glass appearance follows app light/dark override | **Certified** | Implemented | n/a | n/a |
| Window background: transparent (macOS) / Mica, Mica Alt (Win 11 22H2+) / blur (KDE Wayland) | **Certified** (transparent) | Implemented | Implemented; Mica assumed available, GPUI ignores it before 22H2 | Implemented (KDE Wayland blur only) |
| In-window overlays (popover, menu, dialog, sheet) | Emulated translucency, labelled | Emulated | Emulated | Emulated |
| Reduce Transparency / Reduce Motion / Increase Contrast detection | **Certified** (read from NSWorkspace) | Implemented | Not detected (defaults off; app overrides via `PrismSettings`) | Not detected (defaults off; app overrides via `PrismSettings`) |
| System accent color | **Certified** | Implemented | Not detected → brand default | Not detected → brand default |
| Four visual languages × light/dark | **Certified** (goldens + screenshots) | Implemented | Compile-only (CI) | Compile-only (CI) |
| Keyboard, focus, roles, accessible names (AccessKit metadata) | **Certified** in headless tests | same code | same code | same code |
| VoiceOver end-to-end | Not yet verified | — | — | — |
| Pixel goldens | **Certified** (Metal offscreen) | — | not recorded | not recorded |

Cross-compilation from macOS: `prism-tokens` and `prism-motion` check for
`x86_64-pc-windows-msvc` and `x86_64-unknown-linux-gnu`. Crates depending on
GPUI cannot be cross-checked locally (GPUI's build scripts need `llvm-rc` /
Wayland system libraries); they are covered by the native CI jobs in
`.github/workflows/ci.yml`, which have not been run yet.
