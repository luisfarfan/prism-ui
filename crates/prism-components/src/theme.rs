//! The PRISM theme runtime: one global that owns settings, resolved tokens,
//! capabilities and motion, and keeps GPUI Component's theme in sync so the
//! wrapped GPUI Kit widgets (inputs, tables, menus…) match PRISM.

use std::rc::Rc;

use gpui_kit::component::theme::{Theme as KitTheme, ThemeMode};
use gpui_kit::{App, Global, Hsla, Pixels, SharedString, Window, WindowAppearance, px};
use prism_materials::{
    Material, MaterialContext, PerformancePolicy, Placement, Resolution, SurfaceRole,
    WindowBackground,
};
use prism_motion::{MotionRole, MotionScheme, Transition};
use prism_platform::{AccessibilityPreferences, Capabilities};
use prism_tokens::{
    Appearance, ColorMode, ContrastLevel, Density, Rgba, SemanticColors, ThemeConfig, Tokens,
    VisualLanguage,
};

/// Converts a PRISM color to a GPUI color.
pub trait ToHsla {
    fn hsla(self) -> Hsla;
}

impl ToHsla for Rgba {
    fn hsla(self) -> Hsla {
        gpui_kit::Rgba {
            r: self.r,
            g: self.g,
            b: self.b,
            a: self.a,
        }
        .into()
    }
}

/// User-facing theme settings. Everything visual derives from these.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrismSettings {
    pub language: VisualLanguage,
    pub color_mode: ColorMode,
    /// Brand seed; `None` uses the language default.
    pub brand: Option<Rgba>,
    pub density: Density,
    /// Base text size in points (13 = default).
    pub text_size: f32,
    /// Overrides of the system accessibility preferences (`None` follows the
    /// system). Used by the Gallery to preview fallbacks.
    pub reduce_transparency: Option<bool>,
    pub reduce_motion: Option<bool>,
    pub increase_contrast: Option<bool>,
    /// Use the system accent color as brand when `brand` is `None`.
    pub follow_system_accent: bool,
    /// Where native materials are worth their cost (default Balanced).
    pub performance_policy: PerformancePolicy,
    /// Ambient tint: the canvas and surfaces take on this color's hue, and
    /// the top of the window glows with it. `None` keeps the neutral canvas.
    pub ambient: Option<Rgba>,
}

impl Default for PrismSettings {
    fn default() -> Self {
        Self {
            language: VisualLanguage::LiquidGlass,
            color_mode: ColorMode::System,
            brand: None,
            density: Density::Regular,
            text_size: 13.0,
            reduce_transparency: None,
            reduce_motion: None,
            increase_contrast: None,
            follow_system_accent: false,
            performance_policy: PerformancePolicy::Balanced,
            ambient: None,
        }
    }
}

impl PrismSettings {
    pub fn language(mut self, language: VisualLanguage) -> Self {
        self.language = language;
        self
    }

    pub fn color_mode(mut self, mode: ColorMode) -> Self {
        self.color_mode = mode;
        self
    }

    pub fn brand(mut self, brand: Rgba) -> Self {
        self.brand = Some(brand);
        self
    }

    /// Tints the canvas and surfaces toward `ambient`'s hue.
    pub fn ambient(mut self, ambient: Rgba) -> Self {
        self.ambient = Some(ambient);
        self
    }

    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    pub fn performance_policy(mut self, policy: PerformancePolicy) -> Self {
        self.performance_policy = policy;
        self
    }
}

/// The token adjustment a [`CustomLanguage`] applies after resolution.
type TokenTweak = Rc<dyn Fn(&ThemeConfig, &mut Tokens)>;

/// A visual language defined by an application on top of a built-in one.
///
/// The base language decides component composition, materials and motion;
/// `tweak` then edits the resolved tokens (colors, type scale, spacing,
/// geometry, elevation) for every appearance, contrast level and density.
/// Install it with [`Prism::set_custom_language`].
///
/// ```ignore
/// let brand = CustomLanguage::new("Acme", VisualLanguage::Professional, |config, t| {
///     t.geometry.radius_md = 4.0;
///     if config.appearance.is_dark() {
///         t.colors.background = Rgba::hex(0x0B1020);
///     }
/// });
/// Prism::set_custom_language(cx, Some(brand));
/// ```
#[derive(Clone)]
pub struct CustomLanguage {
    name: SharedString,
    base: VisualLanguage,
    tweak: TokenTweak,
}

impl CustomLanguage {
    pub fn new(
        name: impl Into<SharedString>,
        base: VisualLanguage,
        tweak: impl Fn(&ThemeConfig, &mut Tokens) + 'static,
    ) -> Self {
        Self {
            name: name.into(),
            base,
            tweak: Rc::new(tweak),
        }
    }

    pub fn name(&self) -> &SharedString {
        &self.name
    }

    pub fn base(&self) -> VisualLanguage {
        self.base
    }
}

impl std::fmt::Debug for CustomLanguage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CustomLanguage")
            .field("name", &self.name)
            .field("base", &self.base)
            .finish_non_exhaustive()
    }
}

/// Holds the system preference observation, and the hook that forgets a
/// closed window's diagnostics, for the app's lifetime.
#[allow(dead_code)]
struct SystemPreferences(
    Option<prism_platform::SystemObserver>,
    gpui_kit::Subscription,
);

impl gpui_kit::Global for SystemPreferences {}

/// The global PRISM state. Read it with [`ActivePrism::prism`].
#[derive(Clone, Debug)]
pub struct Prism {
    settings: PrismSettings,
    custom: Option<CustomLanguage>,
    system_appearance: Appearance,
    detected: Capabilities,
    caps: Capabilities,
    tokens: Tokens,
    motion: MotionScheme,
    /// The token font families as shared strings, so every `Text` clones a
    /// reference instead of allocating its family name each frame.
    ui_font: SharedString,
    mono_font: SharedString,
}

impl Global for Prism {}

/// Access to the PRISM theme from any GPUI context.
pub trait ActivePrism {
    fn prism(&self) -> &Prism;
}

impl ActivePrism for App {
    #[inline]
    fn prism(&self) -> &Prism {
        self.global::<Prism>()
    }
}

fn appearance_of(appearance: WindowAppearance) -> Appearance {
    match appearance {
        WindowAppearance::Dark | WindowAppearance::VibrantDark => Appearance::Dark,
        _ => Appearance::Light,
    }
}

impl Prism {
    fn compute(
        mut settings: PrismSettings,
        custom: Option<CustomLanguage>,
        system_appearance: Appearance,
        detected: Capabilities,
    ) -> Self {
        if let Some(custom) = &custom {
            settings.language = custom.base;
        }
        let sys = detected.accessibility;
        let a11y = AccessibilityPreferences {
            reduce_transparency: settings
                .reduce_transparency
                .unwrap_or(sys.reduce_transparency),
            reduce_motion: settings.reduce_motion.unwrap_or(sys.reduce_motion),
            increase_contrast: settings.increase_contrast.unwrap_or(sys.increase_contrast),
        };
        let caps = detected.clone().with_accessibility(a11y);
        let appearance = settings.color_mode.resolve(system_appearance);
        let system_accent = detected
            .accent_color
            .filter(|_| settings.follow_system_accent)
            .map(|[r, g, b, a]| Rgba::new(r, g, b, a));
        let config = ThemeConfig {
            language: settings.language,
            appearance,
            brand: settings.brand.or(system_accent),
            density: settings.density,
            contrast: if a11y.increase_contrast {
                ContrastLevel::High
            } else {
                ContrastLevel::Standard
            },
            text_size: settings.text_size.clamp(9.0, 26.0),
            ambient: settings.ambient,
        };
        let mut tokens = Tokens::resolve(&config);
        if let Some(custom) = &custom {
            (custom.tweak)(&config, &mut tokens);
        }
        Self {
            settings,
            custom,
            system_appearance,
            detected,
            caps,
            ui_font: tokens.typography.families.ui.clone().into(),
            mono_font: tokens.typography.families.mono.clone().into(),
            tokens,
            motion: MotionScheme::new(settings.language, a11y.reduce_motion),
        }
    }

    /// Installs PRISM. Call once after `gpui_kit::init(cx)`.
    pub fn init(settings: PrismSettings, cx: &mut App) {
        let prism = Self::compute(
            settings,
            None,
            appearance_of(cx.window_appearance()),
            Capabilities::detect(),
        );
        cx.set_global(prism);
        Self::sync_kit_theme(cx);
    }

    /// Changes settings and re-resolves every token, then repaints.
    pub fn update(cx: &mut App, edit: impl FnOnce(&mut PrismSettings)) {
        let mut settings = cx.prism().settings;
        edit(&mut settings);
        Self::apply(settings, cx);
    }

    fn apply(settings: PrismSettings, cx: &mut App) {
        let current = cx.prism();
        let next = Self::compute(
            settings,
            current.custom.clone(),
            current.system_appearance,
            current.detected.clone(),
        );
        cx.set_global(next);
        Self::sync_kit_theme(cx);
        cx.refresh_windows();
    }

    /// Installs (or, with `None`, removes) an application-defined visual
    /// language. Its base language replaces `settings.language`; selecting
    /// a built-in language afterwards requires removing it first.
    pub fn set_custom_language(cx: &mut App, custom: Option<CustomLanguage>) {
        let current = cx.prism();
        let mut settings = current.settings;
        if let Some(c) = &custom {
            settings.language = c.base;
        }
        let next = Self::compute(
            settings,
            custom,
            current.system_appearance,
            current.detected.clone(),
        );
        cx.set_global(next);
        Self::sync_kit_theme(cx);
        cx.refresh_windows();
    }

    /// The installed application-defined language, if any.
    pub fn custom_language(&self) -> Option<&CustomLanguage> {
        self.custom.as_ref()
    }

    /// Re-reads system appearance and accessibility preferences. Call from
    /// window appearance and activation observers (`prism_ui::open_window`
    /// installs both).
    pub fn sync_system(window: &Window, cx: &mut App) {
        let appearance = appearance_of(window.appearance());
        let detected = Capabilities::detect();
        let current = cx.prism();
        if current.system_appearance == appearance && current.detected == detected {
            return;
        }
        let next = Self::compute(
            current.settings,
            current.custom.clone(),
            appearance,
            detected,
        );
        cx.set_global(next);
        Self::sync_kit_theme(cx);
        cx.refresh_windows();
    }

    /// Follows system accessibility preferences (Reduce Transparency,
    /// Reduce Motion, Increase Contrast) and the accent color while the app
    /// is running, including while it is in the background (System Settings
    /// is frontmost when the user changes them).
    ///
    /// Event-driven: on macOS PRISM observes AppKit's
    /// `NSWorkspaceAccessibilityDisplayOptionsDidChange` and
    /// `NSSystemColorsDidChange` notifications and re-resolves tokens only
    /// when a value changed, so an idle app does no periodic work (0.2
    /// polled every 500 ms). Window activation and appearance observers
    /// installed by `prism_ui::open_window` remain as a safety net. Other
    /// platforms detect no live preference, so nothing is observed there.
    /// `prism_ui::init` installs it; calling it again is a no-op.
    pub fn observe_system_preferences(cx: &mut App) {
        if cx.has_global::<SystemPreferences>() {
            return;
        }
        let app = cx.to_async();
        let observer = prism_platform::observe_system_changes(move || {
            let task_app = app.clone();
            app.foreground_executor()
                .spawn(async move { task_app.update(Self::resync_preferences) })
                .detach();
        });
        let closed = cx.on_window_closed(|_, id| crate::diagnostics::forget_window(id));
        cx.set_global(SystemPreferences(observer, closed));
    }

    /// Re-reads accessibility and accent preferences; re-resolves tokens and
    /// redraws only if one changed.
    pub fn resync_preferences(cx: &mut App) {
        let detected = Capabilities::detect();
        let current = cx.prism();
        if current.detected.accessibility == detected.accessibility
            && current.detected.accent_color == detected.accent_color
        {
            return;
        }
        let appearance = appearance_of(cx.window_appearance());
        let next = Self::compute(
            current.settings,
            current.custom.clone(),
            appearance,
            detected,
        );
        cx.set_global(next);
        Self::sync_kit_theme(cx);
        cx.refresh_windows();
    }

    pub fn settings(&self) -> &PrismSettings {
        &self.settings
    }

    pub fn tokens(&self) -> &Tokens {
        &self.tokens
    }

    pub fn colors(&self) -> &SemanticColors {
        &self.tokens.colors
    }

    pub fn language(&self) -> VisualLanguage {
        self.tokens.config.language
    }

    pub fn is_dark(&self) -> bool {
        self.tokens.is_dark()
    }

    /// Effective capabilities (system detection plus preview overrides).
    pub fn capabilities(&self) -> &Capabilities {
        &self.caps
    }

    /// Capabilities exactly as detected from the OS.
    pub fn detected_capabilities(&self) -> &Capabilities {
        &self.detected
    }

    pub fn motion(&self) -> MotionScheme {
        self.motion
    }

    pub fn transition(&self, role: MotionRole) -> Transition {
        self.motion.transition(role)
    }

    /// Resolves a material for a surface with the current theme.
    pub fn resolve_material(
        &self,
        material: Material,
        role: SurfaceRole,
        placement: Placement,
        tint: Option<Rgba>,
    ) -> Resolution {
        prism_materials::resolve(
            material,
            role,
            placement,
            MaterialContext {
                policy: self.settings.performance_policy,
                language: self.language(),
                colors: &self.tokens.colors,
                caps: &self.caps,
                tint,
            },
        )
    }

    /// The default material for `role` in the current language.
    pub fn default_material(&self, role: SurfaceRole) -> Material {
        prism_materials::default_material(self.language(), role)
    }

    /// The window background GPUI should use for this theme.
    pub fn window_background(&self) -> gpui_kit::WindowBackgroundAppearance {
        use gpui_kit::WindowBackgroundAppearance as W;
        match prism_materials::window_background(self.language(), &self.caps) {
            WindowBackground::Opaque => W::Opaque,
            WindowBackground::Transparent => W::Transparent,
            WindowBackground::Blurred => W::Blurred,
            WindowBackground::Mica => W::MicaBackdrop,
            WindowBackground::MicaAlt => W::MicaAltBackdrop,
        }
    }

    pub fn ui_font(&self) -> SharedString {
        self.ui_font.clone()
    }

    pub fn mono_font(&self) -> SharedString {
        self.mono_font.clone()
    }

    pub fn radius(&self, r: f32) -> Pixels {
        px(r)
    }

    /// Pushes PRISM tokens into GPUI Component's global theme, so every
    /// GPUI Kit widget used by PRISM renders in the active language.
    fn sync_kit_theme(cx: &mut App) {
        let prism = cx.prism().clone();
        // Kit's own transitions (dialogs, menus, spinners) and GPUI's
        // animations read this one flag.
        cx.set_reduce_motion(prism.motion.reduce_motion);
        let c = *prism.colors();
        let mode = if prism.is_dark() {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        if KitTheme::global(cx).mode != mode {
            KitTheme::change(mode, None, cx);
        }
        let g = prism.tokens.geometry;
        let ty = prism.tokens.typography.clone();
        KitTheme::update(cx, |t| {
            let k = &mut t.colors;
            let h = |c: Rgba| c.hsla();
            k.background = h(c.background);
            k.foreground = h(c.text);
            k.border = h(c.border);
            k.input = h(c.border_strong);
            k.ring = h(c.focus_ring);
            k.caret = h(c.accent);
            k.selection = h(c.selection);
            k.primary = h(c.accent);
            k.primary_hover = h(c.accent_hover);
            k.primary_active = h(c.accent_pressed);
            k.primary_foreground = h(c.on_accent);
            k.secondary = h(c.control);
            k.secondary_hover = h(c.control_hover);
            k.secondary_active = h(c.control_pressed);
            k.secondary_foreground = h(c.text);
            k.muted = h(c.surface_sunken);
            k.muted_foreground = h(c.text_secondary);
            k.accent = h(c.selected);
            k.accent_foreground = h(c.text);
            k.popover = h(c.overlay);
            k.popover_foreground = h(c.text);
            k.overlay = h(c.scrim);
            k.link = h(c.accent_text);
            k.link_hover = h(c.accent_hover);
            k.link_active = h(c.accent_pressed);
            k.list = h(c.surface);
            k.list_even = h(c.surface);
            k.list_hover = h(c.hover_layer);
            k.list_active = h(c.selected);
            k.list_active_border = h(c.border_strong);
            k.list_head = h(c.surface_sunken);
            k.table = h(c.background);
            k.table_even = h(c.background);
            k.table_hover = h(c.hover_layer);
            k.table_active = h(c.selected);
            k.table_active_border = h(c.border_strong);
            k.table_head = h(c.background);
            k.table_head_foreground = h(c.text_secondary);
            k.table_row_border = h(c.separator);
            k.sidebar = h(c.sidebar);
            k.sidebar_foreground = h(c.text);
            k.sidebar_border = h(c.separator);
            k.sidebar_accent = h(c.control_hover);
            k.sidebar_accent_foreground = h(c.text);
            k.sidebar_primary = h(c.accent);
            k.sidebar_primary_foreground = h(c.on_accent);
            k.title_bar = h(c.background);
            k.title_bar_border = h(c.separator);
            k.status_bar = h(c.background);
            k.status_bar_border = h(c.separator);
            k.tab_bar = h(c.surface_sunken);
            k.tab = h(c.surface_sunken);
            k.tab_active = h(c.surface);
            k.tab_active_foreground = h(c.text);
            k.tab_foreground = h(c.text_secondary);
            k.scrollbar = Hsla::transparent_black();
            k.scrollbar_thumb = h(c.text.with_alpha(0.28));
            k.scrollbar_thumb_hover = h(c.text.with_alpha(0.45));
            k.slider_bar = h(c.accent);
            k.slider_thumb = h(c.knob);
            k.switch = h(c.control_pressed);
            k.progress_bar = h(c.accent);
            k.skeleton = h(c.control);
            k.success = h(c.success.base);
            k.success_foreground = h(c.success.on_base);
            k.warning = h(c.warning.base);
            k.warning_foreground = h(c.warning.on_base);
            k.danger = h(c.danger.base);
            k.danger_foreground = h(c.danger.on_base);
            k.info = h(c.info.base);
            k.info_foreground = h(c.info.on_base);
            k.window_border = h(c.border);
            k.group_box = h(c.surface_sunken);
            k.group_box_foreground = h(c.text);
            // One surface for the whole editor; line numbers are quiet text.
            let code = Some(h(c.code_background));
            if t.highlight_theme.style.editor_gutter_background != code {
                let mut theme = (*t.highlight_theme).clone();
                theme.style.editor_background = code;
                theme.style.editor_gutter_background = code;
                t.highlight_theme = std::sync::Arc::new(theme);
            }
            t.radius = px(g.control_radius);
            t.radius_lg = px(g.card_radius);
            t.font_family = ty.families.ui.clone().into();
            t.mono_font_family = ty.families.mono.clone().into();
            t.font_size = px(ty.body.size);
            t.mono_font_size = px(ty.mono.size);
            t.shadow = prism.language() != VisualLanguage::Minimal;
        });
    }
}
