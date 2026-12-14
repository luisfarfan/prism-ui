# 0019 — Visual checks are a crate that apps run as a test

**Status:** Accepted · 2026-12-14

## Context
PRISM compared one sheet of components with goldens. That caught changes, not
defects: clipped descenders were in the golden. Applications had nothing.

## Decision
- `prism-visual` renders any view headlessly and audits the laid-out frame and
  its pixels. PRISM uses it on its components, patterns, overlays, focus and
  every Gallery page; apps use the same crate as a dev-dependency.
- Components report what they drew through `prism_components::probe`, compiled
  only with the `test-support` feature: nothing is recorded in a release build.
- The audit proves itself: a test plants each defect and expects it to be
  found, and a sound layout to have none.
- Goldens stay few. The audit carries the breadth.
- It is a command with an exit code and a JSON report, with no knowledge of any
  CI or harness.

## Consequences
- Captures show the emulated materials, so native glass still needs a look at
  the running app.
- macOS only, like the renderer it uses.
