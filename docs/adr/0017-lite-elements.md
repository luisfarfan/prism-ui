# 0017 — Stateless building blocks render as plain elements

**Status:** Accepted · 2026-12-09

## Context
GPUI turns every `RenderOnce` component into a view element. On gpui-fast
that element pushes an element id made of the component's full type name
(hashed in every phase) and goes through the retained-view bookkeeping
written for entity views (`fast::retained::request_view_layout`). PRISM's
dashboard card is `Stat → Card → Surface → Text × 3`: six view elements
per card, around 2,400 in the 400-card scroll benchmark.

Measured on the same machine, same run, scroll scenario (frame p50,
PRISM / Kit with the same visual complexity):

| Change | gpui-fast | gpui-pre |
|---|---|---|
| 0.3 before this ADR | 1.28× | 1.17× |
| `Text` as a plain element | 1.15× | — |
| + `Surface` and the display leaves | 1.11× | — |
| + font family cached in `Prism` | **1.09×** (CPU ms/frame 1.07×) | **1.08×** (1.07×) |

Pixel goldens were unchanged on both backends.

## Decision
- `prism_components::lite::Lite<C>` wraps a `RenderOnce` component as a
  plain `Element`: it renders the component in `request_layout` and then
  delegates prepaint and paint to the element it rendered. No id is
  pushed, no view bookkeeping runs.
- `Text`, `Surface`, `Badge`, `Chip`, `Avatar`, `Card`, `Separator`,
  `Kbd`, `ProgressBar`, `Skeleton`, `EmptyState` and `Stat` implement
  `IntoElement` through it (`lite_element!`). Their public API is
  unchanged.
- `Prism` keeps the token font families as `SharedString`s, so `Text`
  clones a reference instead of allocating its family each frame.

## Consequences
- Element ids inside these components are scoped by their parent, as a
  `div`'s are. A component that keeps element state must give its stateful
  children ids that include its own id. `Surface` already does
  (`(id, "prism-native-shield")`), and its keyed state uses the global id.
  New components that hold state, or render stateful children with fixed
  ids, keep `#[derive(IntoElement)]`.
- The remaining overhead is the cost of PRISM's richer visuals (borders,
  shadows, token lookups), not engine wrappers.
