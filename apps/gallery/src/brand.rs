//! The PRISM UI symbol, drawn from the vector masters in the repository's `brand/` folder (their one owner).
//! Each variant is decoded once; GPUI caches the rendered image by the bytes' hash.

use std::sync::{Arc, LazyLock};

use prism_ui::gpui::{App, Image, ImageFormat, IntoElement, Styled as _, img, px};
use prism_ui::prelude::ActivePrism as _;

static LIGHT: LazyLock<Arc<Image>> = LazyLock::new(|| {
    Arc::new(Image::from_bytes(
        ImageFormat::Svg,
        include_bytes!("../../../brand/logo/prism-ui-symbol.svg").to_vec(),
    ))
});
static DARK: LazyLock<Arc<Image>> = LazyLock::new(|| {
    Arc::new(Image::from_bytes(
        ImageFormat::Svg,
        include_bytes!("../../../brand/logo/prism-ui-symbol-dark.svg").to_vec(),
    ))
});

/// The three-faced rhombus at `size` points, in its light or dark colours.
pub fn mark(size: f32, cx: &App) -> impl IntoElement {
    img(if cx.prism().is_dark() {
        DARK.clone()
    } else {
        LIGHT.clone()
    })
    .size(px(size))
    .flex_shrink_0()
}
