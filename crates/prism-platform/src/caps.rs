//! Capability and preference detection.

use std::fmt;

/// The operating system family PRISM is running on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Os {
    MacOs,
    Windows,
    Linux,
    Other,
}

impl Os {
    /// The OS this binary was compiled for.
    pub const fn current() -> Self {
        if cfg!(target_os = "macos") {
            Os::MacOs
        } else if cfg!(target_os = "windows") {
            Os::Windows
        } else if cfg!(any(target_os = "linux", target_os = "freebsd")) {
            Os::Linux
        } else {
            Os::Other
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Os::MacOs => "macOS",
            Os::Windows => "Windows",
            Os::Linux => "Linux",
            Os::Other => "Other",
        }
    }
}

/// A semantic operating-system version.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OsVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl OsVersion {
    pub const fn new(major: u32, minor: u32, patch: u32) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    /// Whether this version is at least `major.minor`.
    pub const fn at_least(self, major: u32, minor: u32) -> bool {
        self.major > major || (self.major == major && self.minor >= minor)
    }
}

impl fmt::Display for OsVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// The Linux display server session type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinuxSession {
    /// `wayland`, `x11` or `unknown` (from `XDG_SESSION_TYPE`).
    pub session_type: String,
    /// The desktop environment (from `XDG_CURRENT_DESKTOP`).
    pub desktop: String,
}

/// Accessibility preferences that change how PRISM renders.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AccessibilityPreferences {
    /// Replace translucent materials with opaque surfaces.
    pub reduce_transparency: bool,
    /// Replace spatial motion with cross-fades or instant changes.
    pub reduce_motion: bool,
    /// Strengthen borders, separators and text contrast.
    pub increase_contrast: bool,
}

/// Window-level backdrops that GPUI itself can apply through
/// `WindowBackgroundAppearance`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WindowBackdropSupport {
    /// `WindowBackgroundAppearance::Blurred` produces a real blur
    /// (macOS vibrancy, Windows acrylic, KDE compositor blur).
    pub blurred: bool,
    /// `WindowBackgroundAppearance::MicaBackdrop` (Windows 11).
    pub mica: bool,
    /// `WindowBackgroundAppearance::MicaAltBackdrop` (Windows 11).
    pub mica_alt: bool,
    /// `WindowBackgroundAppearance::Transparent` is honoured by the compositor.
    pub transparent: bool,
}

/// The GPUI backend PRISM is compiled against (Cargo features `gpui-pre`
/// and `gpui-fast`, mutually exclusive).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Backend {
    /// Upstream Zed GPUI as published by GPUI Kit (`gpui-pre`).
    GpuiPre,
    /// Longbridge's performance fork (`gpui-fast`).
    GpuiFast,
}

impl Backend {
    /// The backend selected at compile time.
    pub const fn current() -> Self {
        if cfg!(feature = "gpui-fast") {
            Backend::GpuiFast
        } else {
            Backend::GpuiPre
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Backend::GpuiPre => "gpui-pre",
            Backend::GpuiFast => "gpui-fast",
        }
    }
}

/// Everything PRISM needs to know about the host to pick material
/// implementations. Cheap to clone; detect once at startup and refresh when
/// the system notifies an accessibility or appearance change.
#[derive(Clone, Debug, PartialEq)]
pub struct Capabilities {
    pub os: Os,
    pub os_version: Option<OsVersion>,
    /// CPU architecture (`aarch64`, `x86_64`, ...).
    pub arch: &'static str,
    /// `NSGlassEffectView` is available (macOS 26+). This is the only path
    /// PRISM reports as *native Liquid Glass*.
    pub liquid_glass: bool,
    /// `NSVisualEffectView` behind-window vibrancy is available.
    pub vibrancy: bool,
    /// GPUI can composite a platform view beneath its content
    /// (`gpui::NativeView`), which in-window native materials require.
    pub native_view_hosting: bool,
    /// Floating surfaces can be hosted in their own borderless child window
    /// (`WindowKind::PopUp` + `NativeView`), so a native material there
    /// samples the *app's* pixels beneath it. macOS only.
    pub overlay_windows: bool,
    /// The GPUI backend exposes window composition (gpui-fast), so a native
    /// material can sit *between* GPUI layers of the same window and refract
    /// in-window content. macOS + `gpui-fast` only.
    pub window_composition: bool,
    /// The GPUI backend PRISM was compiled against.
    pub backend: Backend,
    /// SF Symbols can be rendered by the system.
    pub sf_symbols: bool,
    pub window_backdrop: WindowBackdropSupport,
    pub linux_session: Option<LinuxSession>,
    pub accessibility: AccessibilityPreferences,
    /// The user's system accent colour as sRGB `[r, g, b, a]` in `0.0..=1.0`.
    pub accent_color: Option<[f32; 4]>,
}

impl Capabilities {
    /// Detects the capabilities of the current host.
    ///
    /// On macOS, native views can only be created on the main thread, so off
    /// it `liquid_glass`, `vibrancy` and `native_view_hosting` are reported
    /// as `false`. The OS version, accessibility preferences and accent
    /// colour are read on any thread.
    pub fn detect() -> Self {
        #[cfg(target_os = "macos")]
        {
            crate::macos::detect()
        }
        #[cfg(target_os = "windows")]
        {
            detect_windows()
        }
        #[cfg(any(target_os = "linux", target_os = "freebsd"))]
        {
            detect_linux()
        }
        #[cfg(not(any(
            target_os = "macos",
            target_os = "windows",
            target_os = "linux",
            target_os = "freebsd"
        )))]
        {
            Self::fallback()
        }
    }

    /// A conservative capability set with every native material disabled.
    /// Used in tests, headless rendering and unknown platforms.
    pub fn fallback() -> Self {
        Self {
            os: Os::current(),
            os_version: None,
            arch: std::env::consts::ARCH,
            liquid_glass: false,
            vibrancy: false,
            native_view_hosting: false,
            overlay_windows: false,
            window_composition: false,
            backend: Backend::current(),
            sf_symbols: false,
            window_backdrop: WindowBackdropSupport::default(),
            linux_session: None,
            accessibility: AccessibilityPreferences::default(),
            accent_color: None,
        }
    }

    /// Returns a copy with different accessibility preferences, for
    /// previewing reduced transparency / motion without changing the system.
    pub fn with_accessibility(mut self, accessibility: AccessibilityPreferences) -> Self {
        self.accessibility = accessibility;
        self
    }

    /// Human-readable rows for diagnostics screens: `(capability, value)`.
    pub fn report(&self) -> Vec<(&'static str, String)> {
        let yes = |b: bool| if b { "yes" } else { "no" }.to_string();
        let mut rows = vec![
            ("Operating system", self.os.name().to_string()),
            (
                "OS version",
                self.os_version
                    .map(|v| v.to_string())
                    .unwrap_or_else(|| "unknown".into()),
            ),
            ("Architecture", self.arch.to_string()),
            ("Liquid Glass (NSGlassEffectView)", yes(self.liquid_glass)),
            ("Vibrancy (NSVisualEffectView)", yes(self.vibrancy)),
            (
                "Native view hosting (gpui::NativeView)",
                yes(self.native_view_hosting),
            ),
            ("GPUI backend", self.backend.name().to_string()),
            (
                "Overlay windows (glass over app content)",
                yes(self.overlay_windows),
            ),
            (
                "Window composition (in-window glass)",
                yes(self.window_composition),
            ),
            ("SF Symbols", yes(self.sf_symbols)),
            ("Window blur", yes(self.window_backdrop.blurred)),
            ("Mica", yes(self.window_backdrop.mica)),
            ("Mica Alt", yes(self.window_backdrop.mica_alt)),
            ("Transparent windows", yes(self.window_backdrop.transparent)),
            (
                "Reduce transparency",
                yes(self.accessibility.reduce_transparency),
            ),
            ("Reduce motion", yes(self.accessibility.reduce_motion)),
            (
                "Increase contrast",
                yes(self.accessibility.increase_contrast),
            ),
        ];
        if let Some(session) = &self.linux_session {
            rows.push(("Linux session", session.session_type.clone()));
            rows.push(("Linux desktop", session.desktop.clone()));
        }
        if let Some([r, g, b, _]) = self.accent_color {
            rows.push((
                "System accent",
                format!(
                    "#{:02X}{:02X}{:02X}",
                    (r * 255.0).round() as u8,
                    (g * 255.0).round() as u8,
                    (b * 255.0).round() as u8
                ),
            ));
        }
        rows
    }
}

#[cfg(target_os = "windows")]
fn detect_windows() -> Capabilities {
    // GPUI applies Mica through DwmSetWindowAttribute(DWMWA_SYSTEMBACKDROP_TYPE)
    // and silently ignores it before Windows 11 22H2; acrylic blur works on
    // Windows 10+. PRISM reports Mica as available and lets GPUI degrade,
    // because reading the build number reliably needs an extra system crate.
    // This path is compiled in CI but has not been certified on hardware.
    let mut caps = Capabilities::fallback();
    caps.window_backdrop = WindowBackdropSupport {
        blurred: true,
        mica: true,
        mica_alt: true,
        transparent: true,
    };
    caps
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn detect_linux() -> Capabilities {
    let session_type = std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unknown".into());
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "unknown".into());
    // GPUI's Wayland backend implements `Blurred` with the KDE blur protocol;
    // other compositors ignore it. X11 transparency needs a compositor.
    let kde = desktop.to_ascii_lowercase().contains("kde");
    let wayland = session_type.eq_ignore_ascii_case("wayland");
    let mut caps = Capabilities::fallback();
    caps.window_backdrop = WindowBackdropSupport {
        blurred: wayland && kde,
        mica: false,
        mica_alt: false,
        transparent: wayland || std::env::var_os("DISPLAY").is_some(),
    };
    caps.linux_session = Some(LinuxSession {
        session_type,
        desktop,
    });
    caps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_ordering() {
        assert!(OsVersion::new(26, 0, 0).at_least(26, 0));
        assert!(OsVersion::new(27, 2, 1).at_least(26, 4));
        assert!(!OsVersion::new(15, 7, 0).at_least(26, 0));
        assert!(!OsVersion::new(26, 1, 0).at_least(26, 2));
        assert_eq!(OsVersion::new(27, 2, 1).to_string(), "27.2.1");
    }

    #[test]
    fn fallback_disables_native_materials() {
        let caps = Capabilities::fallback();
        assert!(!caps.liquid_glass);
        assert!(!caps.vibrancy);
        assert!(!caps.native_view_hosting);
        assert!(
            caps.report()
                .iter()
                .any(|(k, _)| *k == "Liquid Glass (NSGlassEffectView)")
        );
    }

    #[test]
    fn accessibility_override() {
        let caps = Capabilities::fallback().with_accessibility(AccessibilityPreferences {
            reduce_transparency: true,
            ..Default::default()
        });
        assert!(caps.accessibility.reduce_transparency);
    }
}
