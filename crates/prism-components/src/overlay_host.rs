//! Native overlay host: floating surfaces (popovers, menus, HUDs, command
//! palettes, floating toolbars) hosted in their own borderless child window.
//!
//! GPUI draws a window into one Metal layer, so a native material *inside*
//! that window can only sample what is behind the window. A separate
//! `WindowKind::PopUp` window (a non-activating `NSPanel` on macOS) is
//! composited by the window server over its parent, so the native glass in it
//! refracts the app's own pixels — real Liquid Glass over app content,
//! through official GPUI and public AppKit API only (ADR 0010).
//!
//! The overlay window is attached as a child of its parent (it moves with
//! it, stays above it, follows it across Spaces and full screen), closes on
//! Escape and when it loses key status (a click outside, in this app or
//! another), and gives keyboard focus back to the parent window on close.
//!
//! Where the platform cannot host overlay windows (`overlay_windows` is
//! false: Windows, Linux, tests), [`NativeOverlay::open`] returns an error;
//! use GPUI Kit's in-window popover/dialog there (emulated material).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui_kit::{
    AnyView, AnyWindowHandle, App, AppContext as _, Bounds, Context, FocusHandle, Focusable,
    InteractiveElement, IntoElement, KeyBinding, ParentElement, Pixels, Point, Render, Size,
    Styled, Window, WindowBackgroundAppearance, WindowBounds, WindowKind, WindowOptions, actions,
    div, point, px,
};
use prism_materials::{Material, Placement, SurfaceRole};

use crate::surface::Surface;
use crate::theme::ActivePrism;

actions!(prism_overlay, [DismissOverlay]);

const CONTEXT: &str = "PrismOverlay";

/// Installs the overlay key bindings (Escape dismisses). Called by
/// `prism_ui::init`; call it yourself if you initialize PRISM manually.
pub fn init(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("escape", DismissOverlay, Some(CONTEXT))]);
}

/// Dismisses the native overlay that contains `window` (call it from
/// content inside an overlay, e.g. a menu item's click handler). Focus goes
/// back to the parent window, as with Escape.
pub fn dismiss(window: &mut Window, cx: &mut App) {
    window.dispatch_action(Box::new(DismissOverlay), cx);
}

/// Which side of the anchor the overlay opens on. It flips to the opposite
/// side when the preferred one has no room on the anchor's display.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Side {
    #[default]
    Below,
    Above,
    Right,
    Left,
    /// Centered over the parent window (command palette, HUD, dialog-like).
    Center,
}

/// How a native overlay is placed and behaves.
#[derive(Clone, Debug)]
pub struct OverlayOptions {
    /// Semantic role; decides radius, elevation and default material.
    pub role: SurfaceRole,
    /// Requested material (default: the language's choice for `role`).
    pub material: Option<Material>,
    /// The rectangle it is anchored to, in the parent window's coordinates
    /// (element bounds). Ignored for [`Side::Center`].
    pub anchor: Bounds<Pixels>,
    pub side: Side,
    /// Gap between anchor and overlay.
    pub gap: Pixels,
    pub size: Size<Pixels>,
    /// Takes keyboard focus (menus, palettes) — `false` for tooltips/HUDs.
    pub focus: bool,
    /// Closes when the overlay window stops being key (click outside).
    pub dismiss_on_blur: bool,
    /// Accessible name of the overlay window (VoiceOver reads it).
    pub title: Option<gpui_kit::SharedString>,
}

impl OverlayOptions {
    pub fn new(role: SurfaceRole, anchor: Bounds<Pixels>, size: Size<Pixels>) -> Self {
        let passive = matches!(role, SurfaceRole::Tooltip | SurfaceRole::Hud);
        Self {
            role,
            material: None,
            anchor,
            side: Side::Below,
            gap: px(6.0),
            size,
            focus: !passive,
            dismiss_on_blur: !passive,
            title: None,
        }
    }

    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    pub fn material(mut self, material: Material) -> Self {
        self.material = Some(material);
        self
    }

    pub fn title(mut self, title: impl Into<gpui_kit::SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn focus(mut self, focus: bool) -> Self {
        self.focus = focus;
        self
    }

    pub fn dismiss_on_blur(mut self, dismiss: bool) -> Self {
        self.dismiss_on_blur = dismiss;
        self
    }
}

/// Computes the overlay's frame in global (screen) coordinates.
///
/// `window_origin` is the parent window's origin and `display` the bounds of
/// the display it is on, both in global coordinates.
pub fn place(
    options: &OverlayOptions,
    window_origin: Point<Pixels>,
    window_size: Size<Pixels>,
    display: Bounds<Pixels>,
) -> Bounds<Pixels> {
    let size = options.size;
    let a = Bounds::new(window_origin + options.anchor.origin, options.anchor.size);
    let gap = options.gap;
    let below = point(a.origin.x, a.bottom() + gap);
    let above = point(a.origin.x, a.top() - gap - size.height);
    let right = point(a.right() + gap, a.origin.y);
    let left = point(a.left() - gap - size.width, a.origin.y);
    let fits = |p: Point<Pixels>| {
        p.y >= display.top()
            && p.y + size.height <= display.bottom()
            && p.x >= display.left()
            && p.x + size.width <= display.right()
    };
    let origin = match options.side {
        Side::Below if !fits(below) && fits(above) => above,
        Side::Below => below,
        Side::Above if !fits(above) && fits(below) => below,
        Side::Above => above,
        Side::Right if !fits(right) && fits(left) => left,
        Side::Right => right,
        Side::Left if !fits(left) && fits(right) => right,
        Side::Left => left,
        Side::Center => point(
            window_origin.x + (window_size.width - size.width) / 2.0,
            window_origin.y + (window_size.height - size.height) / 3.0,
        ),
    };
    // Keep it on the display even when neither side fits.
    let x = origin
        .x
        .max(display.left())
        .min(display.right() - size.width);
    let y = origin
        .y
        .max(display.top())
        .min(display.bottom() - size.height);
    Bounds::new(point(x, y), size)
}

/// A handle to an open native overlay. Dropping it does not close it.
///
/// The overlay window is created asynchronously. If that fails, or the
/// parent window closes first, the handle reports closed and
/// [`NativeOverlay::error`] says why; it never claims an overlay is open
/// that is not.
#[derive(Clone)]
pub struct NativeOverlay {
    window: Rc<Cell<Option<AnyWindowHandle>>>,
    closed: Rc<Cell<bool>>,
    error: Rc<RefCell<Option<String>>>,
}

impl std::fmt::Debug for NativeOverlay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeOverlay")
            .field("open", &self.is_open())
            .finish()
    }
}

impl NativeOverlay {
    /// Whether overlays can be hosted natively on this machine.
    pub fn supported(cx: &App) -> bool {
        cx.prism().capabilities().overlay_windows
    }

    /// Opens `content` in a native overlay window anchored in `window`.
    ///
    /// # Errors
    ///
    /// Fails when the platform cannot host overlay windows; fall back to an
    /// in-window GPUI Kit popover or dialog.
    pub fn open(
        options: OverlayOptions,
        window: &mut Window,
        cx: &mut App,
        content: impl FnOnce(&mut Window, &mut App) -> AnyView + 'static,
    ) -> anyhow::Result<Self> {
        if !Self::supported(cx) {
            anyhow::bail!("native overlay windows are not available on this platform");
        }
        let display = window.display(cx);
        let display_bounds = display
            .as_ref()
            .map(|d| d.bounds())
            .unwrap_or_else(|| window.bounds());
        let parent_bounds = window.bounds();
        let bounds = place(
            &options,
            parent_bounds.origin,
            parent_bounds.size,
            display_bounds,
        );
        let parent = window.window_handle();
        let parent_focus = window.focused(cx);
        let handle = Self {
            window: Rc::new(Cell::new(None)),
            closed: Rc::new(Cell::new(false)),
            error: Rc::new(RefCell::new(None)),
        };
        let task = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: None,
                kind: WindowKind::PopUp,
                focus: options.focus,
                show: true,
                is_movable: false,
                is_resizable: false,
                is_minimizable: false,
                display_id: display.map(|d| d.id()),
                window_background: WindowBackgroundAppearance::Transparent,
                ..Default::default()
            },
            {
                let options = options.clone();
                let closed = handle.closed.clone();
                move |window, cx| {
                    let content = content(window, cx);
                    cx.new(|cx| OverlayRoot::new(options, content, parent, closed, window, cx))
                }
            },
        );
        let slot = handle.window.clone();
        let closed = handle.closed.clone();
        let failure = handle.error.clone();
        cx.spawn(async move |cx| {
            let overlay = match task.await {
                Ok(overlay) => overlay,
                Err(error) => {
                    // Never report an overlay as open that does not exist.
                    closed.set(true);
                    crate::diagnostics::report_native_error("overlay window", &error);
                    *failure.borrow_mut() = Some(format!("{error:#}"));
                    return;
                }
            };
            let any: AnyWindowHandle = overlay.into();
            slot.set(Some(any));
            if closed.get() {
                // Closed before the window existed.
                cx.update(|cx| any.update(cx, |_, window, _| window.remove_window()))
                    .ok();
                return;
            }
            cx.update(|cx| {
                let attached = any.update(cx, |_, overlay_window, cx| {
                    parent.update(cx, |_, parent_window, _| {
                        if let Err(error) =
                            prism_platform::attach_child_window(parent_window, overlay_window)
                        {
                            crate::diagnostics::report_native_error("overlay child window", &error);
                        }
                    })
                });
                if !matches!(attached, Ok(Ok(()))) {
                    // The parent (or the overlay) went away while it opened.
                    // An overlay already closed (dismissed) is no failure.
                    if !closed.replace(true) {
                        *failure.borrow_mut() =
                            Some("parent window closed while the overlay opened".into());
                    }
                    let _ = any.update(cx, |_, window, _| window.remove_window());
                    return;
                }
                if let Some(focus) = parent_focus {
                    // Restored by `OverlayRoot` on close.
                    let _ = overlay.update(cx, |root, _, _| root.parent_focus = Some(focus));
                }
            });
        })
        .detach();
        Ok(handle)
    }

    /// Whether the overlay is open or still opening.
    pub fn is_open(&self) -> bool {
        !self.closed.get()
    }

    /// Why the overlay could not open or stay open, if it failed.
    pub fn error(&self) -> Option<String> {
        self.error.borrow().clone()
    }

    /// Closes the overlay (no-op when already closed). Focus returns to
    /// the parent, as with Escape.
    pub fn close(&self, cx: &mut App) {
        if self.closed.get() {
            return;
        }
        let Some(window) = self.window.get() else {
            // Not created yet: `open`'s task removes it on arrival.
            self.closed.set(true);
            return;
        };
        let dismissed = window.downcast::<OverlayRoot>().is_some_and(|root| {
            root.update(cx, |root, window, cx| {
                root.dismiss(Dismissal::Explicit, window, cx)
            })
            .is_ok()
        });
        if !dismissed {
            self.closed.set(true);
            let _ = window.update(cx, |_, window, _| window.remove_window());
        }
    }
}

/// Why an overlay closes.
#[derive(Clone, Copy)]
enum Dismissal {
    /// Escape, `dismiss` or `NativeOverlay::close`: return to the parent.
    Explicit,
    /// The overlay lost key status to another window.
    Blur,
}

/// The root view of an overlay window: a PRISM surface filling the window,
/// placed as [`Placement::OverlayWindow`] so the engine resolves native glass
/// that samples app content, plus dismissal and focus restoration.
struct OverlayRoot {
    options: OverlayOptions,
    content: AnyView,
    parent: AnyWindowHandle,
    parent_focus: Option<FocusHandle>,
    closed: Rc<Cell<bool>>,
    focus: FocusHandle,
    _subscriptions: Vec<gpui_kit::Subscription>,
}

impl OverlayRoot {
    fn new(
        options: OverlayOptions,
        content: AnyView,
        parent: AnyWindowHandle,
        closed: Rc<Cell<bool>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        let mut subscriptions = Vec::new();
        if options.dismiss_on_blur {
            subscriptions.push(cx.observe_window_activation(window, |this, window, cx| {
                if !window.is_window_active() {
                    this.dismiss(Dismissal::Blur, window, cx);
                }
            }));
        }
        // Close with the parent (a passive HUD or tooltip would otherwise be
        // orphaned), and mark closed if the overlay window goes away itself.
        {
            let own = window.window_handle();
            let parent_id = parent.window_id();
            let closed = closed.clone();
            subscriptions.push(cx.on_window_closed(move |cx, id| {
                if id == own.window_id() {
                    closed.set(true);
                } else if id == parent_id && !closed.replace(true) {
                    let _ = own.update(cx, |_, window, _| window.remove_window());
                }
            }));
        }
        if options.focus {
            window.focus(&focus, cx);
        }
        if let Some(title) = &options.title {
            window.set_window_title(title);
        }
        Self {
            options,
            content,
            parent,
            parent_focus: None,
            closed,
            focus,
            _subscriptions: subscriptions,
        }
    }

    fn dismiss(&mut self, how: Dismissal, window: &mut Window, cx: &mut Context<Self>) {
        if self.closed.replace(true) {
            return;
        }
        window.remove_window();
        let parent_focus = self.parent_focus.take();
        // Give the keyboard back to where it was before the overlay opened.
        // After a blur the user chose another window: never pull the parent
        // to the front over it, only restore focus if the parent is active.
        let _ = self.parent.update(cx, |_, parent_window, cx| {
            let restore = match how {
                Dismissal::Explicit => {
                    parent_window.activate_window();
                    true
                }
                Dismissal::Blur => parent_window.is_window_active(),
            };
            if restore && let Some(focus) = parent_focus {
                parent_window.focus(&focus, cx);
            }
        });
    }
}

impl Focusable for OverlayRoot {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for OverlayRoot {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut surface = Surface::new("prism-overlay-surface", self.options.role)
            .placement(Placement::OverlayWindow)
            .size_full();
        if let Some(material) = self.options.material {
            surface = surface.material(material);
        }
        div()
            .id("prism-overlay-root")
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &DismissOverlay, window, cx| {
                this.dismiss(Dismissal::Explicit, window, cx)
            }))
            .size_full()
            .font_family(cx.prism().ui_font())
            .text_color(crate::theme::ToHsla::hsla(cx.prism().colors().text))
            .child(surface.child(self.content.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::size;

    fn opts(side: Side) -> OverlayOptions {
        OverlayOptions::new(
            SurfaceRole::Popover,
            Bounds::new(point(px(100.), px(100.)), size(px(80.), px(30.))),
            size(px(200.), px(150.)),
        )
        .side(side)
    }

    #[test]
    fn opens_below_the_anchor() {
        let display = Bounds::new(point(px(0.), px(0.)), size(px(1920.), px(1080.)));
        let b = place(
            &opts(Side::Below),
            point(px(10.), px(20.)),
            size(px(800.), px(600.)),
            display,
        );
        assert_eq!(b.origin, point(px(110.), px(156.)));
        assert_eq!(b.size, size(px(200.), px(150.)));
    }

    #[test]
    fn flips_above_at_the_bottom_edge() {
        let display = Bounds::new(point(px(0.), px(0.)), size(px(1920.), px(300.)));
        let mut o = opts(Side::Below);
        o.anchor.origin.y = px(200.);
        let b = place(&o, point(px(0.), px(0.)), size(px(800.), px(600.)), display);
        assert_eq!(b.origin.y, px(200. - 6. - 150.));
    }

    #[test]
    fn stays_on_a_secondary_display() {
        // A display to the left of the primary one has negative x.
        let display = Bounds::new(point(px(-1440.), px(0.)), size(px(1440.), px(900.)));
        let b = place(
            &opts(Side::Right),
            point(px(-300.), px(50.)),
            size(px(280.), px(400.)),
            display,
        );
        assert!(b.right() <= display.right());
        assert!(b.left() >= display.left());
    }

    #[test]
    fn passive_roles_do_not_take_focus() {
        let tooltip = OverlayOptions::new(
            SurfaceRole::Tooltip,
            Bounds::default(),
            size(px(10.), px(10.)),
        );
        assert!(!tooltip.focus && !tooltip.dismiss_on_blur);
        assert!(opts(Side::Below).focus);
    }
}
