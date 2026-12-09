//! Window-level native helpers: child windows for overlays.

use gpui_kit::Window;

/// Makes `child` a child window of `parent`, so the platform keeps it above
/// its parent and moves it with the parent (`-[NSWindow addChildWindow:ordered:]`
/// on macOS).
///
/// Used by PRISM's native overlay host: a popover, menu or HUD opened as its
/// own `WindowKind::PopUp` window stays glued to the window it belongs to.
///
/// # Errors
///
/// Fails on platforms without child windows, or when either window has no
/// native handle (headless/test windows).
pub fn attach_child_window(parent: &Window, child: &Window) -> anyhow::Result<()> {
    #[cfg(target_os = "macos")]
    {
        crate::macos::attach_child_window(parent, child)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (parent, child);
        anyhow::bail!("child windows are only implemented on macOS")
    }
}

/// Removes `child` from its parent window's children, if it is attached.
pub fn detach_child_window(parent: &Window, child: &Window) {
    #[cfg(target_os = "macos")]
    crate::macos::detach_child_window(parent, child);
    #[cfg(not(target_os = "macos"))]
    let _ = (parent, child);
}
