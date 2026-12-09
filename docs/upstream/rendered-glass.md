# Upstream proposal: a backdrop-sampling hook for in-window glass

**Target:** Zed GPUI renderer (Metal first; Blade/DirectX later), as GPUI Kit
asked in gpui-kit#3598 (closed: "propose it upstream to Zed GPUI").
Prepared by PRISM UI; not yet filed.

## Problem
A UI layer above app content in the same window cannot look at the pixels
beneath it: GPUI renders the scene in one pass into the drawable. Liquid
Glass-style surfaces (blur + refraction of what scrolls under a toolbar)
therefore need either a native compositor layer per surface (possible on
gpui-fast through window composition, see ADR 0011) or a renderer change.
Bezel and Sailry ship that renderer change in their GPUI forks: they snapshot
the scene below a marked primitive, blur it with `MPSImageGaussianBlur`, and
draw the primitive with a refraction shader sampling that texture.

## Proposal (minimal surface)
1. A new primitive, `BackdropFilter { bounds, corner_radii, blur_radius,
   refraction: f32, tint: Hsla }`, emitted by a `Window::paint_backdrop`
   call like `paint_quad`.
2. Renderer: when a batch contains a backdrop primitive, end the current
   render pass, copy the drawable region under its bounds (expanded by the
   blur radius) to an intermediate texture, run a separable Gaussian (or
   MPS), then draw the primitive's shape sampling that texture with UV
   displacement at the edges. Subsequent batches continue on the drawable.
3. Cost is opt-in: scenes without backdrop primitives render exactly as
   today.

## What PRISM does until then
`Strategy::RenderedGlass` exists and is always reported unavailable with
this reason. On gpui-fast, `Placement::Floating` uses real native glass
through window composition; on gpui-pre it is emulated and labelled.
PRISM will not depend on a GPUI fork to get rendered glass.
