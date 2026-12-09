//! Event-driven system preference changes.
//!
//! On macOS, AppKit posts `NSWorkspaceAccessibilityDisplayOptionsDidChange`
//! (Reduce Transparency, Reduce Motion, Increase Contrast…) on the shared
//! workspace's notification center and `NSSystemColorsDidChange` (accent
//! and system colors) on the default center, including while the app is in
//! the background. PRISM listens to both instead of polling, so an idle app
//! does no periodic work. Appearance (light/dark) follows GPUI's window
//! appearance observer.
//!
//! Other platforms: PRISM detects no live preference there today, so there
//! is nothing to observe and [`observe_system_changes`] returns `None`.

/// A notification center and the token of one block observer on it.
#[cfg(target_os = "macos")]
type Registration = (
    objc2::rc::Retained<objc2_foundation::NSNotificationCenter>,
    objc2::rc::Retained<objc2::runtime::ProtocolObject<dyn objc2::runtime::NSObjectProtocol>>,
);

/// Keeps the observation alive; dropping it unregisters it.
pub struct SystemObserver {
    #[cfg(target_os = "macos")]
    tokens: Vec<Registration>,
}

impl std::fmt::Debug for SystemObserver {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SystemObserver")
    }
}

/// Calls `on_change` on the main thread whenever a system preference PRISM
/// reads in [`Capabilities::detect`](crate::Capabilities::detect) may have
/// changed. `None` where the platform offers no such notification.
#[cfg(target_os = "macos")]
pub fn observe_system_changes(on_change: impl Fn() + 'static) -> Option<SystemObserver> {
    use std::ptr::NonNull;

    use block2::RcBlock;
    use objc2::MainThreadMarker;
    use objc2_app_kit::{
        NSSystemColorsDidChangeNotification, NSWorkspace,
        NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification,
    };
    use objc2_foundation::{NSNotification, NSNotificationCenter, NSOperationQueue};

    MainThreadMarker::new()?;
    let on_change = std::rc::Rc::new(on_change);
    let block = RcBlock::new(move |_: NonNull<NSNotification>| on_change());
    let main = NSOperationQueue::mainQueue();
    let workspace = NSWorkspace::sharedWorkspace().notificationCenter();
    let default = NSNotificationCenter::defaultCenter();
    // SAFETY: both names are AppKit's own constants; the block is retained
    // by the centers until `removeObserver` (in `Drop`), runs on the main
    // queue only, and does not outlive `on_change`, which it owns.
    let tokens = unsafe {
        vec![
            (
                workspace.clone(),
                workspace.addObserverForName_object_queue_usingBlock(
                    Some(NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification),
                    None,
                    Some(&main),
                    &block,
                ),
            ),
            (
                default.clone(),
                default.addObserverForName_object_queue_usingBlock(
                    Some(NSSystemColorsDidChangeNotification),
                    None,
                    Some(&main),
                    &block,
                ),
            ),
        ]
    };
    Some(SystemObserver { tokens })
}

/// See the macOS version: no live preference to observe here.
#[cfg(not(target_os = "macos"))]
pub fn observe_system_changes(_on_change: impl Fn() + 'static) -> Option<SystemObserver> {
    None
}

#[cfg(target_os = "macos")]
impl Drop for SystemObserver {
    fn drop(&mut self) {
        for (center, token) in self.tokens.drain(..) {
            let token: &objc2::runtime::AnyObject = token.as_ref();
            // SAFETY: `token` was returned by `center`'s
            // `addObserverForName:object:queue:usingBlock:` and is removed
            // once, on the main thread that registered it.
            unsafe { center.removeObserver(token) };
        }
    }
}
