# prism-visual

Visual quality checks for applications built with PRISM UI. Add it as a
dev-dependency: it renders real views offscreen with GPUI's own renderer, in
any visual language, mode and size, and reports layout and contrast defects.

```rust,ignore
// tests/visual.rs, with `harness = false` in Cargo.toml
use prism_visual::{Scene, Suite};

fn main() {
    let mut suite = Suite::new("my-app");
    for scene in Scene::matrix(1280., 820.) {
        suite.check("overview", scene, |window, cx| cx.new(|cx| Overview::new(window, cx)));
    }
    suite.finish(); // writes captures and report.json, exits 1 on defects
}
```

It finds text cut by its own box, text and controls cut by their container,
overlapping text or controls, controls without an accessible name, and text
below WCAG AA contrast measured on the rendered pixels. It cannot judge taste:
look at the captures.
