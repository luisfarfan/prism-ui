# 0020 — Content runs beneath floating chrome; the shell publishes a safe area

**Status:** Accepted · 2026-12-23

## Context
`AppShell` docked its chrome: sidebar, toolbar and content each took their
own rectangle. Glass chrome therefore had nothing of the app behind it. It
sampled the desktop or, in a tinted window, turned opaque. In the system's
own apps the content fills the window and scrolls beneath a glass sidebar
and glass toolbar groups, and that is what makes the glass read as glass.

Window composition (ADR 0011, 0014) can already show app content through
glass. What was missing is a layout in which content is behind the chrome,
and a way for content to know how far the chrome reaches.

## Decision
- `AppShell::full_bleed_content(..)` is opt-in. `.content(..)` is unchanged.
- Full-bleed applies only where glass can sample the app: the sidebar and
  toolbar default to `Material::Glass` and `Glass` at `Placement::Floating`
  resolves to `NativeGlass { samples: AppContent }`. Everywhere else
  (gpui-pre, other platforms, macOS before 26, reduced transparency, the
  other visual languages) the same call renders the docked layout.
- The shell paints in this order: base surface, content, scroll edge,
  inspector, then the chrome. The sidebar and each `ToolbarGroup` are glass
  at `Placement::Floating`. There is no glass plate behind the whole toolbar.
- The chrome reports its insets while it is laid out, and the shell lays the
  chrome out before the content, so content reads a correct `safe_area()` in
  the same frame. `Page` adds the safe area to its padding inside the scroll
  container, so its content starts clear of the chrome and scrolls beneath
  it. `SafeAreaView` keeps content that must not run beneath chrome inside
  the safe area. In the docked layout the safe area is zero.
- The scroll edge is a gradient to the background colour above the content
  and below the toolbar. `Soft` is the default; `Hard` is used when loose
  text (a toolbar title) sits directly on the content. It appears only when
  content is scrolled beneath the toolbar. It is a gradient, and is not
  called a blur. Its sizes and strengths are `Geometry` tokens.
- On macOS 27 and later a floating sidebar is edge to edge, without margin
  or radius, as the system draws it. On macOS 26 it keeps its inset and
  radius. The docked sidebar is unchanged on every release.
- The ambient-tint rule (tinted window, opaque chrome) stays for anchored
  chrome. Chrome that floats over composited app content keeps its material:
  it shows the tinted content, not the desktop.
- Scrolling with the pointer over a toolbar group or the toolbar's drag
  region scrolls the content beneath it.

## Consequences
- An app gets the system's layout by changing one call and using `Page` or
  `SafeAreaView`. Content that ignores the safe area is covered by chrome.
- A full-bleed shell holds one native glass for the sidebar and one per
  toolbar group against the per-window budget (ADR 0015).
- One shell context per window lives in a thread-local stack during layout
  and paint. Content built outside the shell's element tree reads a zero
  safe area.
- `tests/native_full_bleed.rs` checks the reported safe area on a real
  window and that no glass outlives the window.
