//! # prism-visual
//!
//! Objective visual checks for PRISM applications, run as ordinary tests:
//!
//! - [`Scene`] describes how to look at a view (language, mode, size);
//! - [`Stage`] hosts it in a headless window, offscreen, with GPUI's own
//!   renderer, and lets a test interact with it before capturing;
//! - [`audit`] reports defects a reviewer should never have to point out;
//! - [`golden`] compares captures with checked-in images;
//! - [`Suite`] ties them together and writes captures plus `report.json`.
//!
//! Captures need a GPU-backed offscreen renderer, available on macOS. On
//! other platforms [`supported`] is `false` and suites report a skip.

pub mod audit;
pub mod golden;
mod suite;

use std::sync::Arc;
use std::task::Poll;

use anyhow::{Context as _, Result};
use gpui_kit::test::{ElementSnapshot, TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{
    AnyWindowHandle, App, Bounds, Entity, HeadlessAppContext, Render, Window, WindowBounds,
    WindowOptions, assets::AllAssets, px, size,
};
pub use image::RgbaImage;
pub use prism_components::probe::ControlFact;
pub use prism_components::probe::TextFact;
use prism_components::{Prism, PrismSettings};
use prism_materials::PerformancePolicy;
use prism_tokens::{ColorMode, VisualLanguage};

pub use audit::{Finding, Rule, Severity};
pub use suite::Suite;

/// Whether this machine can render captures.
pub const fn supported() -> bool {
    cfg!(target_os = "macos")
}

/// How a view is looked at.
#[derive(Clone, Copy, Debug)]
pub struct Scene {
    pub settings: PrismSettings,
    pub width: f32,
    pub height: f32,
    pub scale: f32,
}

impl Scene {
    /// Accessibility preferences are pinned, so the machine's own settings
    /// cannot change pixels, and motion is reduced, so captures are stable.
    /// Every surface is a GPUI fill: the system composites native glass and
    /// vibrancy outside GPUI, where an offscreen capture only sees a hole.
    /// Check native materials in the running application.
    pub fn new(language: VisualLanguage, mode: ColorMode) -> Self {
        Self {
            settings: PrismSettings {
                reduce_transparency: Some(false),
                reduce_motion: Some(true),
                increase_contrast: Some(false),
                performance_policy: PerformancePolicy::Performance,
                ..PrismSettings::default().language(language).color_mode(mode)
            },
            width: 1280.0,
            height: 820.0,
            scale: 2.0,
        }
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        (self.width, self.height) = (width, height);
        self
    }

    /// Backing scale of the capture; 2 by default.
    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    /// Changes any other PRISM setting (density, contrast, brand...).
    pub fn with(mut self, edit: impl FnOnce(&mut PrismSettings)) -> Self {
        edit(&mut self.settings);
        self
    }

    /// Every visual language in light and dark.
    pub fn matrix(width: f32, height: f32) -> Vec<Self> {
        VisualLanguage::ALL
            .into_iter()
            .flat_map(|language| {
                [ColorMode::Light, ColorMode::Dark]
                    .map(|mode| Self::new(language, mode).size(width, height))
            })
            .collect()
    }

    /// File-name friendly description, e.g. `liquid-glass-dark-1280x820`.
    pub fn name(&self) -> String {
        let mode = match self.settings.color_mode {
            ColorMode::Light => "light",
            ColorMode::Dark => "dark",
            ColorMode::System => "system",
        };
        let contrast = if self.settings.increase_contrast != Some(true) {
            ""
        } else {
            "-contrast"
        };
        format!(
            "{}-{mode}{contrast}-{}x{}",
            self.settings.language.slug(),
            self.width,
            self.height
        )
    }
}

/// One rendered frame: its pixels and what was laid out in it.
pub struct Shot {
    pub image: RgbaImage,
    pub texts: Vec<TextFact>,
    /// Where each PRISM control was clipped, to tell a control scrolled
    /// out of view from one that overlaps another.
    pub controls: Vec<ControlFact>,
    pub elements: Vec<ElementSnapshot>,
    pub width: f32,
    pub height: f32,
}

/// A view hosted in a headless window.
pub struct Stage {
    cx: HeadlessAppContext,
    window: AnyWindowHandle,
    scene: Scene,
}

impl Stage {
    /// Initializes GPUI Kit and PRISM and opens `build`'s view.
    pub fn open<V: Render + 'static>(
        scene: Scene,
        build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
    ) -> Result<Self> {
        let mut cx = HeadlessAppContext::with_platform(
            gpui_kit::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            gpui_kit::platform::current_headless_renderer,
        );
        cx.update(|cx| {
            gpui_kit::init(cx);
            Prism::init(scene.settings, cx);
        });
        let opening = cx.update(|cx| {
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: Default::default(),
                    size: size(px(scene.width), px(scene.height)),
                })),
                focus: false,
                show: false,
                ..Default::default()
            };
            gpui_kit::open_window(options, cx, build)
        });
        cx.run_until_parked();
        let window: AnyWindowHandle = ready(opening)?.0;
        cx.simulate_window_scale_factor_change(window, scene.scale);
        let mut stage = Self { cx, window, scene };
        stage.settle()?;
        Ok(stage)
    }

    pub fn scene(&self) -> &Scene {
        &self.scene
    }

    /// Runs `f` in the window (dispatch input, change state), then settles.
    pub fn update<R>(&mut self, f: impl FnOnce(&mut Window, &mut App) -> R) -> Result<R> {
        let result = self
            .cx
            .update_window(self.window, |_, window, cx| f(window, cx))?;
        self.settle()?;
        Ok(result)
    }

    /// Runs pending work and draws until keyed state (animations, measured
    /// sizes) has reached its resting value.
    pub fn settle(&mut self) -> Result<()> {
        for _ in 0..3 {
            self.cx.run_until_parked();
            prism_components::probe::take_text_facts();
            prism_components::probe::take_control_facts();
            self.cx
                .update_window(self.window, |_, window, cx| window.render_frame(cx))?;
        }
        Ok(())
    }

    pub fn shot(&mut self) -> Result<Shot> {
        self.settle()?;
        let texts = prism_components::probe::take_text_facts();
        let controls = prism_components::probe::take_control_facts();
        let elements = self
            .cx
            .update_window(self.window, |_, window, _| window.elements())?;
        let image = self
            .cx
            .capture_screenshot(self.window)
            .context("offscreen rendering is unavailable")?;
        Ok(Shot {
            image,
            texts,
            controls,
            elements,
            width: self.scene.width,
            height: self.scene.height,
        })
    }
}

/// Opening a headless window completes synchronously once the app is parked.
fn ready<T: 'static>(task: gpui_kit::Task<Result<T>>) -> Result<T> {
    use std::future::Future as _;
    let mut task = std::pin::pin!(task);
    match task
        .as_mut()
        .poll(&mut std::task::Context::from_waker(std::task::Waker::noop()))
    {
        Poll::Ready(output) => output,
        Poll::Pending => anyhow::bail!("the window did not open"),
    }
}
