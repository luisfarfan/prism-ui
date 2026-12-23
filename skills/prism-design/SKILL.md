---
name: prism-design
description: Design, implement, review or certify the interface of a desktop app built with PRISM UI, to the standard of the best native macOS apps. Use when creating or redesigning a window, screen or flow with PRISM, when asked to make a PRISM app look better or feel native, or to audit one visually. For API usage see prism-ui; for adding a component to PRISM see prism-component.
---

# Designing an app with PRISM

PRISM gives correct parts. This skill is about composing them into an
interface a person would choose. Work in four passes: **frame, build, look,
certify**. Compiling and passing tests is not the end of any of them.

## 1. Frame (before writing code)

Answer in one line each, from the product, not from the current screen:

1. **Job**: what does the person come to this window to do?
2. **Object**: what is the thing they look at (a run, a secret, a file)? It
   gets the most space. Everything else serves it.
3. **Primary action**: one per view. If there are three, there is none.
4. **What changes while they watch**, and what is only looked up.

Then pick the shape that fits. Do not default to a dashboard.

| The person… | Pattern | Gallery page |
|---|---|---|
| finds one thing and acts on it | Launcher: search, list, detail, action bar | Launcher |
| moves through many of the same thing | Master–detail | Runs |
| reads or edits one big document | Workspace: tree, canvas, inspector | Workspace |
| guards or curates a collection | Table plus inspector | Secrets |
| checks whether something needs them | Status page: what needs attention first | Dashboard |
| changes how the app behaves | `SettingsGroup` / `SettingsRow` | Settings |

Open the matching page first: `cargo run --release -p prism-gallery -- --page runs`.

## 2. Build

**Structure**
- `AppShell` owns the window: sidebar, toolbar, content, status bar, and an
  inspector only when there is a selection to inspect.
- `Page` (title, one line of description, actions) → `Section` → content.
  `Grid` for equal tiles (it balances the last row), `PropertyList` for
  facts, `List` for things to pick, `Table` for things to compare.
- Separate with space first, then a step of surface, then a divider. A card
  inside a card is always wrong. A card around a single list usually is.
- One page margin. Text and controls start where the toolbar's first item
  starts and end where its last one ends, in every pane and every bar. A row
  with a selection fill outdents by its own padding so its icon lands on the
  margin.
- In Liquid Glass, content that scrolls as one column passes beneath the
  chrome (`AppShell::full_bleed_content`); related toolbar items share one
  `ToolbarGroup`, search stands alone, and the one tinted action stands alone.

**Hierarchy**
- Three text levels carry it: primary, `Tone::Secondary`, `Tone::Tertiary`.
  Reach for size and weight only for titles.
- The accent means *primary action, focus, or on*. Selection is neutral.
  Status colours mean status, never decoration.
- A number gets a tile only if someone acts on it. Otherwise it is a line of
  a `PropertyList` or of the status bar.

**Choosing controls**
- One of 2–5, always visible: `SegmentedControl`, at its natural width.
- One of many, or a context (project, machine): `Picker`.
- Rare or secondary actions: `more_menu`, not a row of buttons.
- On/off that applies immediately: `Switch`. In a form that is submitted:
  `Checkbox`. `Chip` is for filters the person adds, not tabs.
- Buttons hug their label. Full width only in a narrow dialog.
- A GPUI Kit input or select beside PRISM controls: `control_sized`.
- Objects told apart at a glance (apps, commands, file types): `IconTile`.

**Words and data**
- Labels are what the person would say: no ids, enum names or raw timestamps.
  "2 min ago", with the exact time in a tooltip. Verbs on buttons.
- One sentence where the screen explains itself; none where it is obvious.
- Numbers and times align in columns (`TableColumn::trailing`).
- A table fits its window: mark what can go with `TableColumn::optional`;
  what identifies a row never goes.
- A message that names a command, file or setting puts it in backticks
  (`Text::code_spans`; banners and empty states do it by themselves).
- Text styled by hand goes through `audited_text`, so the audit sees it.

**Every state**: empty (`EmptyState` with the action that fills it), loading
(keep the layout; no spinner where the last value will do), partial or stale,
error (what happened, what to do), disabled (say why in a tooltip), and the
longest real text you can find.

**Native behaviour**
- Everything works from the keyboard: arrows move the selection and the detail
  follows in the same frame, Enter opens, Esc goes back, ⌘K finds any action.
  Show shortcuts in tooltips and menus.
- Glass on chrome only: sidebar, toolbar, popovers. Content is opaque.
- Motion explains a change the person caused. Nothing moves at rest, and
  keyboard navigation never animates.

## 3. Look

You have not seen the interface until you have looked at pixels.

1. Add a visual suite (`docs/guides/visual-quality.md`): every screen, light
   and dark, at the normal and the minimum window size, with realistic data.
2. Run it, fix what it reports, then **open every capture** and judge it with
   [reference/review.md](reference/review.md).
3. Run the real app. Captures cannot show native glass, focus traversal,
   hover, resize or scroll. In this repository
   `scripts/capture-gallery.sh <out-dir>` photographs the real Gallery in
   light and dark; put the pictures beside the system's own apps and write
   down the three most visible differences each round. Use the keyboard only for one full task. Put a
   vivid wallpaper behind it. Drag the window to its minimum.
4. Fix and repeat. Three rounds is normal; if the first looks finished, look
   at it next to the app you admire most.

A defect that other apps would hit belongs in PRISM, not in the app: fix it
there with a story and a test. Never copy a component into the app.

## 4. Certify

State what ran, on which machine, with which result. Claim nothing else.

- [ ] Visual suite: 0 defects, and every `Suite::allow` has a written reason.
- [ ] Captures reviewed by someone (or an agent) who did not build them, who
      was given the captures and `reference/review.md`, not your opinion.
- [ ] Keyboard-only task completed; every control named; Reduce Motion and
      Reduce Transparency checked.
- [ ] Performance compared with the previous build on the same machine, with
      runs interleaved: startup, idle CPU, scroll, resize. Idle must be ~0 %.
- [ ] Before and after captures kept, with no private data in them.
- [ ] Behaviour unchanged unless asked: what is sent, saved or deleted, and
      when, is the same as before the redesign.
