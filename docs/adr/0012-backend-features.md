# 0012 — GPUI backend selected by mutually exclusive features

**Status:** Accepted · 2026-12-09

## Context
GPUI Kit 0.13 builds on either `gpui-pre` (upstream Zed GPUI as published
by Kit) or `gpui-fast` (Longbridge's performance fork, published by Kit).
`gpui-base` rejects enabling both, or neither, at compile time. PRISM 0.1
hard-coded `gpui-pre` in the workspace dependency, so an app on gpui-fast
could not use PRISM at all.

## Decision
- Every GPUI-facing PRISM crate exposes `gpui-pre` (default) and
  `gpui-fast` features that forward to GPUI Kit and to the PRISM crates it
  depends on. Workspace dependencies set `default-features = false`; no
  backend is ever named in `[workspace.dependencies]`.
- `prism_platform::Backend::current()` reports the compiled backend and the
  Gallery Diagnostics page and lab output show it.
- Backend-specific code is gated with `cfg(feature = "gpui-fast")` and kept
  in `prism-platform` (composition) and `prism-components` (composed
  surface element).
- Which backend is the **default** is decided by evidence from the lab, not
  by preference; see `docs/benchmarks-0.2.md` § Decision.

## Consequences
- Apps choose with
  `prism-ui = { version = "0.2", default-features = false, features = ["gpui-fast"] }`.
- CI builds, lints and tests both backends on macOS. Windows and Linux are
  deferred and not in CI for now.
