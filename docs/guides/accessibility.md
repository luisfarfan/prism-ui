# Accessibility

- **Behavior from gpui-base.** Buttons, switches, checkboxes, radios and
  progress are `gpui_kit::base` behaviors with roles, keyboard activation
  (Space/Enter), focus handling and AccessKit metadata (ADR 0004).
- **PRISM adds** accessible names (`label`/`accessibility_label`), selection
  and toggled state for segments, tabs, sidebar items and chips, position in
  set for segments, and a visible focus ring (`:focus-visible`) on every
  interactive control.
- **Contrast.** A unit-test gate checks WCAG 2.x ratios for text, secondary
  text, accent-on-surface and on-accent text for every language, appearance,
  contrast level and brand preset. Increase Contrast raises the targets.
- **Reduce Motion** swaps springs and slides for short fades; spinners slow.
- **Reduce Transparency** turns every material solid and the window opaque.
- **Tests:** `tests/ui.rs` asserts roles, names, disabled state, focus and
  keyboard activation in all languages.
- **Not yet verified:** VoiceOver end to end.
