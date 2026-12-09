# Quick start

1. **Toolchain.** Rust 1.100+ (`rust-toolchain.toml` pins 1.100.1). On macOS,
   Xcode command-line tools (GPUI compiles Metal shaders).
2. **Dependencies.**
   ```toml
   [dependencies]
   prism-ui = "0.3"
   # GPUI's derive macros look up `gpui-kit` by name in *your* manifest:
   gpui-kit = { version = "=0.13.0", default-features = false, features = ["gpui-pre"] }
   ```
3. **Run an app.** `prism_ui::run(settings, |cx| …)` creates the GPUI app with
   the full icon catalog, initializes GPUI Kit and PRISM, then calls you.
   `prism_ui::open_window(title, size, cx, build)` opens a window configured
   by the material engine (transparent titlebar, traffic lights, native
   background) and keeps PRISM in sync with system appearance.
4. **Build views** from `prism_ui::prelude::*`: `AppShell`, `Sidebar`,
   `Toolbar`, `Button`, `Switch`, `Card`, `Text`… Components are controlled:
   you own the state and pass it in; callbacks tell you what changed.
5. **Change the theme at runtime:**
   ```rust
   Prism::update(cx, |s| {
       s.language = VisualLanguage::MaterialExpressive;
       s.color_mode = ColorMode::Dark;
       s.brand = Some(Rgba::hex(0x7C3AED));
   });
   ```
6. **Explore** everything in the Gallery: `cargo run --release -p prism-gallery`.
   Each story shows the component, its variants and the code.

See `crates/prism-ui/examples/hello.rs` for a complete 60-line app.
