# 0021 — Liquid Glass controls are shaped by size and answer a press as glass

**Status:** Proposed · 2026-12-23

## Context
Every Liquid Glass control was a capsule, whatever its size. macOS 26 and 27
do not do that. Measured on System Settings (macOS 27, 2×, detail pane only):

| Control | Height | Shape |
|---|---|---|
| Push button ("Keyboard Shortcuts…") | 24 pt | rounded rectangle, radius about 6 pt |
| Toolbar group (back / forward) | about 36 pt | capsule |
| Pop-up button indicator | 20 pt | circle |
| Checkbox | 16 pt | rounded square |
| Switch | 36 × 15 pt | capsule, knob about 21 × 13 pt |
| Slider knob | 20 × 16 pt | capsule |

PRISM's controls also did not respond to a press the way glass does: the
switch knob and the segmented indicator slid, painted, and toolbar groups
did nothing.

Three spikes (commit `2b27884`) settled what the platform allows:

- **A. `effectIsInteractive`.** It reacts only when AppKit delivers the click
  to the glass view. Under a GPUI hitbox it does nothing, and giving it the
  click takes hover, tooltip and focus away from GPUI.
- **B. `NSGlassEffectContainerView`.** Glass views inside one container merge.
- **C. A moving glass view.** It stays inside the frame GPUI paints.

## Decision
**Shape by size.** `ControlShape::BySize` is the Liquid Glass shape: a
rounded rectangle (`control_radius`, 7 pt) up to the medium height and a
capsule from the large one. A toolbar item is as tall as a large control
(36 pt), so toolbar groups and the actions beside them are capsules. An icon
alone sits in a circle at any size. A segmented control inside a toolbar
group drops its track and takes the group's capsule. Material Expressive
keeps `Pill`; Professional and Minimal keep `Rounded`.

**Toolbar groups answer a press with springs.** Spike A rules
`effectIsInteractive` out. A held glass group grows by `press_grow` on every
side and catches more light (`highlight`), on the `Micro` transition, and
springs back. The growth is outwards, so its neighbours do not move.

**A held knob becomes a lens.** At rest the switch knob, the segmented
indicator and the slider knob are painted. Held, the knob grows by `knob_grow`, turns
into native clear glass over its own track and stretches with its speed
(`knob_stretch`, `knob_stretch_speed`); released, it travels, springs back
and is painted again. A held segmented indicator travels to the segment
under the press. The glass exists only from the press until the knob rests.

**One lens per window.** A window lends its lens to one control at a time;
a second control pressed meanwhile stays painted. A whole window's controls
therefore spend at most one of the eight native materials the Balanced
policy allows. The knob stays painted, and only changes size, when the
control lies over a native material (glass on glass), when it sits inside a
surface that draws its shape (`appearance(false)`), without window
composition (gpui-pre, other platforms) and under Reduce Transparency.
Reduce Motion removes growth, stretch and overshoot.

**The lens carries its own release target.** On gpui-fast a native surface
hides the click targets behind it. A release over the lens would never reach
the control, so the lens holds a target above the glass that ends the press
and reports the change. Labels the glass covers are drawn again above it.

## Consequences
- The component goldens change for Liquid Glass only: corners of buttons and
  the segmented control. The other three languages render as before.
- `Surface::pointer_passthrough` exists for glass that is only looked
  through. `prism_platform::material_at` reports whether a rectangle lies
  over a composited material.
- The lens is created on press and released at rest, not kept and moved.
  `native_knob_lens` checks on a real window that one material exists while
  a knob is held and none, with nothing pending release, afterwards.
- Neighbouring toolbar groups are not merged. Each PRISM material is its own
  composition surface with its own `NSGlassEffectView` (ADR 0014); a
  container needs several glass views in one surface. That is a change to
  the composition model and is left for a decision of its own.
- The switch keeps its proportions; the system's is wider with a capsule
  knob.
- The slider is drawn by PRISM over `gpui-base`'s behaviour (ADR 0008,
  amended): a 20 × 16 pt capsule knob in Liquid Glass, a 16 pt circle in the
  other languages, and the knob stays inside the track's ends. The other
  languages lose GPUI Kit's animated hover ring around the knob.

## Alternatives considered
- **`effectIsInteractive` on toolbar buttons.** Rejected by spike A.
- **A lens view kept for the window's lifetime and moved between controls.**
  It needs a host above every control and a one-frame-late position, or a
  root element every app must add. A lens owned by the control that is
  pressed is placed by layout, in the same frame.
- **Glass knobs at rest.** One material per switch would exhaust the budget
  on a settings page.
