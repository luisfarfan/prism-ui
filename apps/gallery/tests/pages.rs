//! Every Gallery page, audited in every visual language and appearance.
//! `PRISM_PAGE=<slug>` checks one page while working on it.
//!
//! macOS only, like the other visual suites: the audit needs the offscreen
//! Metal renderer. Elsewhere the binary does not link the Gallery at all.

fn main() {
    #[cfg(target_os = "macos")]
    audit::run();
    #[cfg(not(target_os = "macos"))]
    println!("gallery: skipped, no offscreen renderer");
}

#[cfg(target_os = "macos")]
mod audit {
    use gpui_kit::AppContext as _;
    use prism_gallery::app::{Gallery, Page};
    use prism_visual::{Scene, Suite};

    pub fn run() {
        let only = std::env::var("PRISM_PAGE").ok();
        let mut suite = Suite::new("gallery");
        for page in Page::all().filter(|p| only.as_ref().is_none_or(|o| *o == p.slug())) {
            for scene in Scene::matrix(1320.0, 860.0) {
                suite.check(&page.slug(), scene, move |window, cx| {
                    cx.new(|cx| Gallery::new(page, false, window, cx))
                });
            }
        }
        suite.finish();
    }
}
