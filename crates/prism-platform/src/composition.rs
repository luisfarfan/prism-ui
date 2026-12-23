//! In-window native glass through gpui-fast's public window composition.
//!
//! The window's root scene draws on GPUI's base surface. Each material gets
//! a native surface holding an `NSGlassEffectView` (or vibrancy) stacked
//! above it, and its own content is painted on a GPUI surface above that.
//! The glass therefore samples — and refracts — the app's pixels beneath it,
//! while its content stays crisp above it. Official GPUI only; no renderer
//! changes.
//!
//! # Layers (ADR 0014)
//!
//! On macOS every GPUI composition surface is a full-window `CAMetalLayer`
//! with its own renderer and up to three drawables, whatever the size of
//! what it draws. PRISM 0.2 created one per material, so six small glass
//! cards held eight full-window layers (≈ 390 MB of IOSurfaces at 2×).
//!
//! PRISM 0.3 groups the materials of a window into **layers**. A material
//! whose glass overlaps no earlier material's (in creation order, as 0.2
//! stacked them) is on layer 0. While every material is on layer 0, their
//! content paints on the window's own overlay surface, which gpui-fast
//! already keeps while any native surface exists: any number of
//! non-overlapping materials adds **no** GPUI surface.
//!
//! A material overlapping one on layer `k` goes on layer `k + 1`. While any
//! material is stacked, every layer (0 included) has one shared GPUI content
//! surface, all of them **below** the overlay surface, so popovers, menus
//! and tooltips (deferred draws, on the overlay) stay above every glass:
//!
//! ```text
//! front  overlay surface   deferred draws (popovers, menus, tooltips)
//!        layer 1 content   (shared GPUI surface)
//!        layer 1 glass…
//!        layer 0 content   (shared GPUI surface; the overlay when unstacked)
//!        layer 0 glass…
//! back   base surface      the root view
//! ```
//!
//! # Lifecycle
//!
//! Removing a surface needs the `Window`, which `Drop` cannot reach. A
//! dropped material hides its view at once and schedules a release task on
//! the app's foreground executor that removes its surfaces, and layers no
//! longer in use, from the window. Nothing depends on another material
//! rendering again. A window that closes first frees its whole tree.
//!
//! Removal can fail. A surface stays in the stack's release ledger (and in
//! [`CompositionStats::pending_release`]) until it is **effectively released**:
//! removed, or no longer part of the window's tree. A failed removal goes back
//! into the ledger and is retried on a bounded backoff
//! (`release_ledger::MAX_RELEASE_ATTEMPTS`); past the bound no timer retries,
//! but the surface stays counted and the next flush attempts it again.
//!
//! Only compiled for macOS with the `gpui-fast` backend: gpui-pre has no
//! composition API.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use anyhow::Context as _;
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, AsyncApp, Bounds, CompositionSurfaceId, DevicePixels,
    Pixels, Window, WindowCompositionSurface, WindowId, point, size,
};
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::NSView;
use objc2_foundation::{NSPoint, NSRect, NSSize};

use crate::backdrop::BackdropKind;
use crate::macos::BackdropView;
use crate::release_ledger::{Owed, ReleaseLedger, release_all, retry_delay};

/// Extra space around the glass inside its clipping host so the glass's own
/// edge highlight and shadow are not cut into a square.
const MARGIN: f32 = 24.0;

/// Layers above 0 a window may hold. A material that would need a higher
/// one stays on the top layer (its content may then draw over an
/// overlapping glass of the same layer). Glass stacked this deep is outside
/// Apple's guidance anyway.
pub const MAX_STACKED_LAYERS: usize = 3;

/// `Member::layer` of a material not placed in the tree yet.
const UNPLACED: usize = usize::MAX;

/// One material's place in its window's stack.
struct Member {
    seq: u64,
    layer: Cell<usize>,
    /// Where its glass was last placed (its own bounds, clipped, in window
    /// coordinates). Overlap uses these, not the shadow margin: a margin
    /// under a neighbour's content draws nothing that content would hide.
    host: Cell<Option<Bounds<Pixels>>>,
    /// The stack generation its layer was last computed at.
    checked: Cell<Option<u64>>,
}

/// The composition state PRISM keeps for one window.
#[derive(Default)]
struct Stack {
    next_seq: u64,
    members: Vec<Rc<Member>>,
    /// Shared content surfaces, index = layer; empty while no material is
    /// stacked (layer 0 then paints on the overlay surface).
    layers: Vec<WindowCompositionSurface>,
    /// Surfaces PRISM no longer uses but the window's tree may still hold:
    /// dropped materials' native surfaces, and layers nothing needs. Counted
    /// until their removal is confirmed.
    released: ReleaseLedger<CompositionSurfaceId>,
    flush_scheduled: bool,
    /// Consecutive flushes that could not reach the window's composition.
    flush_failures: u32,
    /// A layer changed: the next flush redraws the window so materials
    /// prepainted earlier in the frame re-check against the new layout.
    needs_refresh: bool,
    /// Bumped whenever any member's placement, layer or presence changes,
    /// so a material re-checks overlaps only when something moved.
    generation: Cell<u64>,
}

/// Records that `window`'s stack changed (see [`Stack::generation`]).
fn touch(window: WindowId) {
    let _ = STACKS.try_with(|stacks| {
        if let Some(stack) = stacks.borrow().get(&window) {
            stack.generation.set(stack.generation.get().wrapping_add(1));
        }
    });
}

thread_local! {
    static STACKS: RefCell<HashMap<WindowId, Stack>> = RefCell::new(HashMap::new());
}

/// What PRISM holds in the composition of every window, for diagnostics,
/// the lab and lifecycle tests.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompositionStats {
    /// Windows with at least one PRISM composition resource.
    pub windows: usize,
    /// Live composited materials (one native surface each).
    pub materials: usize,
    /// Shared GPUI content surfaces PRISM created (layers above 0).
    pub content_layers: usize,
    /// Surfaces of dropped materials not removed from their window yet.
    pub pending_release: usize,
}

impl CompositionStats {
    /// Current totals on this (the UI) thread.
    pub fn current() -> Self {
        STACKS.with(|stacks| {
            let stacks = stacks.borrow();
            let mut stats = CompositionStats::default();
            for stack in stacks.values() {
                stats.windows += 1;
                stats.materials += stack.members.len();
                stats.content_layers += stack.layers.len();
                stats.pending_release += stack.released.len();
            }
            stats
        })
    }
}

/// Whether `bounds`, in window coordinates, lies over a composited material
/// of `window` as last placed.
pub fn material_at(window: WindowId, bounds: Bounds<Pixels>) -> bool {
    STACKS.with(|stacks| {
        stacks.borrow().get(&window).is_some_and(|stack| {
            stack
                .members
                .iter()
                .filter_map(|member| member.host.get())
                .any(|host| host.intersects(&bounds))
        })
    })
}

/// A native material (glass or vibrancy) composited between GPUI layers of
/// one window.
///
/// On gpui-fast, a window that composes presents native surfaces on their
/// own layers above the base GPUI surface, so content painted after one
/// would end up *under* it. PRISM therefore hosts every native material
/// through this type on gpui-fast and paints the material's content on its
/// layer's GPUI surface ([`Self::set_frame`] returns it).
pub struct CompositedBackdrop {
    native: WindowCompositionSurface,
    host: Retained<NSView>,
    view: BackdropView,
    kind: Cell<BackdropKind>,
    window: AnyWindowHandle,
    member: Rc<Member>,
    /// The window's overlay surface (layer 0's content). Fixed for the
    /// window's lifetime, so it is read once: asking the window for it
    /// re-synchronizes the whole native order (AppKit work per surface).
    overlay: CompositionSurfaceId,
    app: AsyncApp,
}

impl CompositedBackdrop {
    /// Enables composition on `window` and creates the material's native
    /// surface (on layer 0, which needs no GPUI surface of its own).
    ///
    /// # Errors
    ///
    /// Fails when composition or `NSGlassEffectView` is unavailable. A
    /// failure leaves nothing behind in the window.
    pub fn new(kind: BackdropKind, window: &mut Window, cx: &App) -> anyhow::Result<Self> {
        MainThreadMarker::new().context("native materials need the main thread")?;
        let view = BackdropView::new(kind)?;
        let composition = window.enable_window_composition()?;
        let overlay = composition.overlay_surface();
        let native = composition.create_native_surface()?;
        let host = match native_host(&native) {
            Ok(host) => host,
            Err(error) => {
                // Roll back: the surface is already in the window's tree.
                let _ = composition.remove_surface(native.id());
                return Err(error);
            }
        };
        host.addSubview(view.view());
        let handle = window.window_handle();
        let member = STACKS.with(|stacks| {
            let mut stacks = stacks.borrow_mut();
            let stack = stacks.entry(handle.window_id()).or_default();
            let member = Rc::new(Member {
                seq: stack.next_seq,
                // Placed by its first `set_frame`: while materials are
                // stacked, a new native surface (registered just below the
                // overlay) must still go below its layer's content.
                layer: Cell::new(UNPLACED),
                host: Cell::new(None),
                checked: Cell::new(None),
            });
            stack.generation.set(stack.generation.get().wrapping_add(1));
            stack.next_seq += 1;
            stack.members.push(member.clone());
            member
        });
        Ok(Self {
            native,
            host,
            view,
            kind: Cell::new(kind),
            window: handle,
            member,
            overlay,
            app: cx.to_async(),
        })
    }

    /// Updates material properties (cheap when unchanged). A kind of a
    /// different AppKit class is ignored, as with `NativeBackdrop`.
    pub fn configure(&self, kind: BackdropKind, radius: f32) {
        if self.view.configure(kind, radius) {
            self.kind.set(kind);
        }
    }

    /// The kind last applied.
    pub fn kind(&self) -> BackdropKind {
        self.kind.get()
    }

    /// The layer the material is on (0 also before it is first placed).
    pub fn layer(&self) -> usize {
        match self.member.layer.get() {
            UNPLACED => 0,
            layer => layer,
        }
    }

    /// Forces light/dark (`None` follows the window).
    pub fn set_appearance(&self, dark: Option<bool>) {
        self.view.set_appearance(dark);
    }

    /// Places the glass at `bounds`, clipped to `clip`, both in window
    /// coordinates, and returns the GPUI surface its content must be painted
    /// on (`Window::with_composition_surface`). Call from the element's
    /// prepaint, every frame. Unchanged geometry and layer cost no AppKit
    /// work (gpui-fast skips unchanged bounds and visibility, and the
    /// composition order is touched only when the layer changes).
    pub fn set_frame(
        &self,
        bounds: Bounds<Pixels>,
        clip: Bounds<Pixels>,
        window: &Window,
    ) -> anyhow::Result<CompositionSurfaceId> {
        let margin = gpui_kit::px(MARGIN);
        let grown = Bounds::new(
            bounds.origin - point(margin, margin),
            bounds.size + size(margin * 2.0, margin * 2.0),
        );
        let host = grown.intersect(&clip);
        let platform = self.native.platform_surface()?;
        if host.is_empty() {
            self.set_host(None);
            platform.set_visible(false)?;
            return self.content_surface();
        }
        let glass = bounds.intersect(&clip);
        self.set_host((!glass.is_empty()).then_some(glass));
        self.restack(window)?;
        platform.set_visible(true)?;
        let scale = window.scale_factor();
        let device = |v: Pixels| DevicePixels((v.as_f32() * scale).round() as i32);
        platform.set_bounds(Bounds::new(
            point(device(host.origin.x), device(host.origin.y)),
            size(device(host.size.width), device(host.size.height)),
        ))?;
        // The glass keeps its true geometry inside the clipping host.
        let x = f64::from((bounds.origin.x - host.origin.x).as_f32());
        let top = f64::from((bounds.origin.y - host.origin.y).as_f32());
        let w = f64::from(bounds.size.width.as_f32());
        let h = f64::from(bounds.size.height.as_f32());
        let y = if self.host.isFlipped() {
            top
        } else {
            f64::from(host.size.height.as_f32()) - top - h
        };
        let frame = NSRect::new(NSPoint::new(x, y), NSSize::new(w, h));
        let view = self.view.view();
        if view.frame() != frame {
            view.setFrame(frame);
        }
        self.content_surface()
    }

    fn set_host(&self, host: Option<Bounds<Pixels>>) {
        if self.member.host.replace(host) != host {
            touch(self.window.window_id());
        }
    }

    /// Moves the material to the layer its current geometry needs.
    fn restack(&self, window: &Window) -> anyhow::Result<()> {
        let id = self.window.window_id();
        let wanted = STACKS.with(|stacks| {
            let stacks = stacks.borrow();
            let Some(stack) = stacks.get(&id) else {
                return Some(0);
            };
            // Nothing in the window moved since the last check: same layer.
            let generation = stack.generation.get();
            if self.member.checked.replace(Some(generation)) == Some(generation) {
                return None;
            }
            let mine = self.member.host.get();
            let mut layer = 0;
            for other in &stack.members {
                if other.seq >= self.member.seq || other.layer.get() == UNPLACED {
                    continue;
                }
                if let (Some(a), Some(b)) = (mine, other.host.get())
                    && a.intersects(&b)
                {
                    layer = layer.max(other.layer.get() + 1);
                }
            }
            Some(layer.min(MAX_STACKED_LAYERS))
        });
        let Some(wanted) = wanted else {
            return Ok(());
        };
        let moved = self.move_to_layer(wanted, window);
        if moved.is_err() {
            // Try again next frame.
            self.member.checked.set(None);
        }
        moved
    }

    fn move_to_layer(&self, wanted: usize, window: &Window) -> anyhow::Result<()> {
        let id = self.window.window_id();
        let current = self.member.layer.get();
        if wanted == current {
            return Ok(());
        }
        let composition = window.enable_window_composition()?;
        let overlay = self.overlay;
        let target = STACKS.with(|stacks| -> anyhow::Result<CompositionSurfaceId> {
            let mut stacks = stacks.borrow_mut();
            let stack = stacks.entry(id).or_default();
            if wanted > 0 {
                // Layers 0..=wanted, each directly below the overlay, so
                // each new one is above the previous ones.
                while stack.layers.len() <= wanted {
                    let surface = composition.create_gpui_surface(None)?;
                    if let Err(error) = composition.place_below(surface.id(), overlay) {
                        let _ = composition.remove_surface(surface.id());
                        return Err(error);
                    }
                    stack.layers.push(surface);
                }
            }
            stack.needs_refresh = true;
            Ok(stack.layers.get(wanted).map_or(overlay, |s| s.id()))
        })?;
        composition.place_below(self.native.id(), target)?;
        self.member.layer.set(wanted);
        touch(id);
        // Flush (unused layers) and redraw, so materials that prepainted
        // earlier this frame re-check against the new layer.
        schedule_flush(&self.app, self.window);
        Ok(())
    }

    /// The GPUI surface this material's content is painted on.
    pub fn content_surface(&self) -> anyhow::Result<CompositionSurfaceId> {
        let layer = self.layer();
        STACKS.with(|stacks| {
            let stacks = stacks.borrow();
            let layers = stacks
                .get(&self.window.window_id())
                .map_or(&[][..], |stack| &stack.layers[..]);
            if layers.is_empty() && layer == 0 {
                return Ok(self.overlay);
            }
            layers
                .get(layer)
                .map(|surface| surface.id())
                .context("composition layer is gone")
        })
    }

    /// Hides the glass and releases what an interrupted placement left
    /// behind (used when `set_frame` fails).
    pub fn abandon_frame(&self) {
        self.hide();
        schedule_flush(&self.app, self.window);
    }

    /// Hides the glass (used when the element is not painted this frame).
    pub fn hide(&self) {
        self.set_host(None);
        if let Ok(platform) = self.native.platform_surface() {
            let _ = platform.set_visible(false);
        }
    }
}

impl Drop for CompositedBackdrop {
    fn drop(&mut self) {
        self.view.view().removeFromSuperview();
        self.hide();
        let id = self.window.window_id();
        let native = self.native.id();
        let seq = self.member.seq;
        let _ = STACKS.try_with(|stacks| {
            if let Some(stack) = stacks.borrow_mut().get_mut(&id) {
                stack.members.retain(|m| m.seq != seq);
                stack.released.owe(native);
                stack.generation.set(stack.generation.get().wrapping_add(1));
            }
        });
        schedule_flush(&self.app, self.window);
    }
}

/// The native surface's container `NSView`, retained.
fn native_host(native: &WindowCompositionSurface) -> anyhow::Result<Retained<NSView>> {
    let handle = native.platform_surface()?.platform_handle()?;
    let ptr = *handle
        .downcast::<usize>()
        .map_err(|_| anyhow::anyhow!("composition handle is not an NSView pointer"))?;
    anyhow::ensure!(ptr != 0, "composition handle is null");
    // SAFETY: on macOS `platform_handle` returns the native surface's live
    // container `NSView` (documented in gpui-fast). We retain it and only add
    // one subview to it, on the main thread.
    unsafe { Retained::retain(ptr as *mut NSView).context("composition host view is gone") }
}

/// Runs [`flush`] for `window` once, after the current frame or event.
fn schedule_flush(app: &AsyncApp, window: AnyWindowHandle) {
    let id = window.window_id();
    let first = STACKS
        .try_with(|stacks| {
            let mut stacks = stacks.borrow_mut();
            match stacks.get_mut(&id) {
                Some(stack) if !stack.flush_scheduled => {
                    stack.flush_scheduled = true;
                    true
                }
                _ => false,
            }
        })
        .unwrap_or(false);
    if !first {
        return;
    }
    app.spawn(async move |cx| {
        let outcome = cx.update_window(window, |_, window, _| flush(window));
        let retry = match outcome {
            Ok(retry) => retry,
            Err(_) => {
                let open = cx.update(|cx| cx.windows().iter().any(|w| w.window_id() == id));
                if !open {
                    // The window is gone, and its composition tree with it.
                    STACKS.with(|stacks| stacks.borrow_mut().remove(&id));
                    return;
                }
                // The window is busy (a nested run loop, or mid-draw): try
                // again shortly. Its surfaces stay accounted for meanwhile.
                STACKS.with(|stacks| {
                    if let Some(stack) = stacks.borrow_mut().get_mut(&id) {
                        stack.flush_scheduled = false;
                    }
                });
                Some(std::time::Duration::from_millis(50))
            }
        };
        // A flush that could not release everything asks to be retried after
        // a backoff; the chain is bounded (`release_ledger`).
        if let Some(delay) = retry {
            cx.background_executor().timer(delay).await;
            cx.update(|cx| schedule_flush(&cx.to_async(), window));
        }
    })
    .detach();
}

/// Removes the surfaces of dropped materials and every layer no material
/// uses from `window` (all of them once nothing is stacked); forgets the
/// window once PRISM holds nothing in it.
///
/// A surface that could not be removed stays in the stack's ledger, counted,
/// and its failure is recorded. Returns when to retry: `None` when everything
/// is released, or the retry bound was reached (the surface stays counted and
/// the next flush tries again).
fn flush(window: &mut Window) -> Option<std::time::Duration> {
    let id = window.window_handle().window_id();
    let Ok(composition) = window.enable_window_composition() else {
        // Nothing was taken out of the stack, so nothing is forgotten.
        return STACKS.with(|stacks| {
            let mut stacks = stacks.borrow_mut();
            let stack = stacks.get_mut(&id)?;
            stack.flush_scheduled = false;
            stack.flush_failures = stack.flush_failures.saturating_add(1);
            retry_delay(stack.flush_failures)
        });
    };
    let (owed, refresh) = STACKS.with(|stacks| {
        let mut stacks = stacks.borrow_mut();
        let Some(stack) = stacks.get_mut(&id) else {
            return (Vec::new(), false);
        };
        stack.flush_scheduled = false;
        stack.flush_failures = 0;
        let top = stack
            .members
            .iter()
            .map(|m| m.layer.get())
            .filter(|l| *l != UNPLACED)
            .max()
            .unwrap_or(0);
        // Unstacked (top 0): layer 0 goes back to the overlay surface.
        let keep = if top == 0 { 0 } else { top + 1 };
        let unused = stack.layers.split_off(keep.min(stack.layers.len()));
        // Unused layers are owed like dropped surfaces: if their removal
        // fails they must not vanish from the books.
        let mut owed = stack.released.take();
        owed.extend(unused.iter().map(|layer| Owed::new(layer.id())));
        (owed, std::mem::take(&mut stack.needs_refresh))
    });
    let attempted = !owed.is_empty();
    // Removal runs without the stack borrowed: it re-enters the window.
    let failed = release_all(owed, |surface| {
        match composition.remove_surface(*surface) {
            Ok(()) => true,
            Err(error) => {
                // `remove_surface` rolls back on failure: the surface is
                // still in the tree unless the tree no longer knows it.
                let gone = composition.surface_kind(*surface).is_err();
                if !gone {
                    log::warn!("PRISM: releasing a composition surface failed: {error:#}");
                }
                gone
            }
        }
    });
    let removed = attempted;
    let retry = STACKS.with(|stacks| {
        let mut stacks = stacks.borrow_mut();
        if !failed.is_empty() {
            // Still in the window: keep it counted, and keep the window's
            // entry alive even when PRISM holds nothing else in it.
            let stack = stacks.entry(id).or_default();
            stack.released.restore(failed);
            stack.needs_refresh |= refresh;
        }
        let retry = stacks
            .get(&id)
            .and_then(|stack| stack.released.next_retry());
        if let Some(stack) = stacks.get(&id)
            && stack.members.is_empty()
            && stack.layers.is_empty()
            && stack.released.is_empty()
        {
            stacks.remove(&id);
        }
        retry
    });
    if removed {
        // Layer 0 materials may have switched back to the overlay surface.
        touch(id);
    }
    if removed || refresh {
        window.refresh();
    }
    retry
}
