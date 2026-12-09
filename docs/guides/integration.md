# Integrating PRISM into an application

PRISM is a library. Applications (FORJEN, AEGIS, MOTIVE or any other) depend on
it; PRISM never depends on, or knows about, an application.

## 1. Dependencies
```toml
[dependencies]
prism-ui = "0.2"   # gpui-pre; for gpui-fast: default-features = false, features = ["gpui-fast"]
gpui-kit = { version = "=0.13.0", default-features = false, features = ["gpui-pre"] }
```
Existing GPUI Kit app? See [adopting-in-kit-apps.md](adopting-in-kit-apps.md).
`gpui-kit` must be a direct dependency of every crate that uses GPUI derive
macros (`IntoElement`, `Render`, `actions!`): the macros find it by name.
Use the GPUI types re-exported by `prism_ui::gpui` / `prism_ui::prelude` so the
app and PRISM always share one GPUI version.

## 2. Startup
```rust
fn main() {
    let settings = PrismSettings::default()
        .language(VisualLanguage::Professional)
        .brand(Rgba::hex(0x0EA5E9));
    prism_ui::run(settings, |cx| {
        prism_ui::open_window("My App", size(1200., 800.), cx, |window, cx| cx.new(|cx| MyApp::new(window, cx)));
    });
}
```
Already own the `Application`? Call `prism_ui::init(settings, cx)` inside your
`run` closure, use `prism_ui::components::shell::window_options` for your
`WindowOptions`, and render an `AppShell` (it keeps the window background in
sync with the material engine). Ship a smaller icon set with
`prism_ui::run_with_assets`.

## 3. Structure
- One `AppShell` per window: `sidebar`, `toolbar`, `content`, optional
  `inspector` and `status_bar`. It handles the transparent titlebar, traffic
  light inset, window dragging and double-click-to-zoom.
- Components are controlled: keep state in your entity, pass it in, update it
  from callbacks, `cx.notify()`.
- Complex widgets (inputs, editor, table, tree, select, diff, dialogs,
  notifications, command palette) come from `prism_ui::components::kit` and
  are already themed.

## 4. Persisting user preferences
`PrismSettings` is `Copy` and made of plain enums/numbers: store it in your
config file. `VisualLanguage::slug()/from_slug()` give stable identifiers.

## 5. Rules for apps
- **Do not re-implement a PRISM component in an app.** If something is
  missing or needs a variant, add it to PRISM (with a Gallery story and tests)
  and consume it. See `AGENTS.md`.
- Do not hard-code colors, radii, font sizes or durations: read them from
  `cx.prism().tokens()` / `colors()` / `transition(role)`.
- Do not call AppKit for materials; request a `Material` and let the engine
  decide.

## 6. Testing your app
Enable `gpui-kit/test-support` in dev-dependencies and follow
`crates/prism-components/tests/ui.rs`: open a test window, `Prism::init`, click
by element id, assert state, role and label.
