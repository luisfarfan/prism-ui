# Visual review

Judge captures, not intentions. For every finding give the capture, where it
is, what is wrong, why it matters to the person using it, and who owns it
(PRISM, GPUI Kit, GPUI or the app). "Looks good" is not a finding; neither is
"could be more modern".

## First glance (five seconds per capture)
- Where does the eye land? Is it the object of the screen?
- Can you name the primary action?
- Squint: do groups still read as groups?

## Then, in order
1. **Alignment**: one left edge for title, sections and content. Baselines of
   text and controls on a row agree. Trailing items share an edge.
2. **Rhythm**: gaps inside a group are smaller than between groups, and equal
   gaps are exactly equal.
3. **Density**: no large void next to cramped content. No tile stretched to
   fill a row.
4. **Hierarchy**: at most one title size per level; secondary text recedes but
   stays readable.
5. **Colour**: accent only on action, focus and on. Count the saturated areas:
   more than two or three compete.
6. **Depth**: each step of surface means "above" or "inside". Nested corners
   are concentric.
7. **Text**: nothing clipped, no orphan words in titles, no raw ids, dates or
   enum names, no paragraph where a label would do.
8. **Controls**: natural width, consistent height on a row, the right kind for
   the choice.
9. **States**: selection, focus, disabled, empty, loading and error are each
   distinguishable without colour alone.
10. **Both modes**: light is designed, not inverted.
11. **Glass** (the real app, never an offscreen capture): content really
    deforms beneath the sidebar and toolbar, or is it only grey? No glass on
    glass, none inside content. Text and icons over glass stay legible above
    a very light and a very dark picture. Try a light, a dark and a colourful
    wallpaper.
12. **Measure, do not judge by eye**: crop the capture and compare the left
    and right edges of the toolbar, the page and every bar in pixels. An edge
    that is two points off reads as carelessness before it reads as a number.

## Severity
- **Blocks**: a person cannot read, reach or understand something, or the
  screen misleads.
- **Fix**: visibly unfinished next to a first-rate native app.
- **Polish**: noticed only when compared side by side.

Ship with zero *Blocks* and zero *Fix*. List the remaining *Polish*.
