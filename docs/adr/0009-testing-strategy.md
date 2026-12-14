# 0009 — Testing strategy

**Status:** Accepted · 2026-12-08

1. **Pure logic** (tokens, contrast gate, motion, material engine, pagination):
   plain unit tests, every platform.
2. **Behavior + accessibility**: `tests/ui.rs` mounts real PRISM components
   in GPUI test windows, clicks and presses keys, and asserts state, roles,
   accessible names, disabled handling and focus in every language.
3. **Visual regression**: `prism-visual/tests/components.rs` renders a component sheet with
   GPUI's real offscreen renderer for 4 languages × 2 appearances, checks
   determinism, compares against PNG goldens (tolerance 3/255, ≤0.1% pixels)
   and asserts all eight renders differ.
4. **Native lifecycle**: `tests/native_lifecycle.rs` opens a real window and
   churns native glass/vibrancy surfaces for 600 frames across languages and
   appearances, asserting bounded memory. Requires a desktop session.
5. **Gallery bench**: `prism-gallery --bench` measures first frame and frame
   times on a real window.
