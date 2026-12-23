//! `Surface`: the element every PRISM container is built on. It declares a
//! semantic material and lets the Adaptive Material Engine pick the honest
//! implementation (native Liquid Glass, native vibrancy, emulated
//! translucency or solid), hosting native views when needed.

use gpui_kit::{
    AnyElement, App, Bounds, BoxShadow, Div, ElementId, InteractiveElement, Interactivity,
    IntoElement, ParentElement, PathBuilder, Pixels, RenderOnce, ScrollHandle, Stateful,
    StatefulInteractiveElement, StyleRefinement, Styled, Window, canvas, div, point,
    prelude::FluentBuilder as _, px,
};
use prism_materials::{Material, Placement, Realization, Resolution, SurfaceRole};

use crate::budget;
use crate::diagnostics::{self, Rendered};

/// The composited glass handle on gpui-fast; uninhabited on gpui-pre.
#[cfg(all(target_os = "macos", feature = "gpui-fast"))]
type ComposedBackdrop = std::rc::Rc<prism_platform::CompositedBackdrop>;
#[cfg(not(all(target_os = "macos", feature = "gpui-fast")))]
type ComposedBackdrop = std::convert::Infallible;
use prism_platform::NativeBackdrop;
use prism_tokens::{Rgba, Shadow};

use crate::theme::{ActivePrism, ToHsla};

/// Converts token shadows to GPUI shadows.
pub fn box_shadows(shadows: &[Shadow]) -> Vec<BoxShadow> {
    shadows
        .iter()
        .map(|s| BoxShadow {
            color: s.color.hsla(),
            offset: point(px(s.x), px(s.y)),
            blur_radius: px(s.blur),
            spread_radius: px(s.spread),
            inset: false,
        })
        .collect()
}

/// A container with a semantic material.
///
/// ```ignore
/// Surface::new("sidebar", SurfaceRole::Sidebar)
///     .material(Material::Glass)
///     .w(px(260.))
///     .child(nav)
/// ```
pub struct Surface {
    id: ElementId,
    base: Stateful<Div>,
    role: SurfaceRole,
    material: Option<Material>,
    placement: Option<Placement>,
    radius: Option<f32>,
    elevation: Option<usize>,
    tint: Option<Rgba>,
    backing: Option<Rgba>,
    outline: Option<bool>,
    scroll_passthrough: Option<ScrollHandle>,
    pointer_passthrough: bool,
    children: Vec<AnyElement>,
}

impl Surface {
    pub fn new(id: impl Into<ElementId>, role: SurfaceRole) -> Self {
        let id = id.into();
        Self {
            base: div().id(id.clone()),
            id,
            role,
            material: None,
            placement: None,
            radius: None,
            elevation: None,
            tint: None,
            backing: None,
            outline: None,
            scroll_passthrough: None,
            pointer_passthrough: false,
            children: Vec::new(),
        }
    }

    /// The requested material. Defaults to the language's choice for the role.
    pub fn material(mut self, material: Material) -> Self {
        self.material = Some(material);
        self
    }

    /// Overrides where the surface is composited (defaults from the role).
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = Some(placement);
        self
    }

    /// Uniform corner radius in points. Defaults from the role and language.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// Elevation level 0–4. Defaults from the role.
    pub fn elevation(mut self, level: usize) -> Self {
        self.elevation = Some(level);
        self
    }

    /// Tints native glass / emulated fills.
    pub fn tint(mut self, tint: Rgba) -> Self {
        self.tint = Some(tint);
        self
    }

    /// The color painted behind this surface. Native materials are hosted in
    /// a rectangular hole of the GPUI frame; PRISM repaints the area outside
    /// the rounded corners with this color. Defaults to the window background.
    pub fn backing(mut self, color: Rgba) -> Self {
        self.backing = Some(color);
        self
    }

    /// Forces the outline on or off (defaults from the language).
    pub fn outline(mut self, outline: bool) -> Self {
        self.outline = Some(outline);
        self
    }

    /// Forwards scroll-wheel input over this surface to `handle`.
    ///
    /// GPUI gives a native view (glass, vibrancy) a hitbox that blocks all
    /// mouse input to what is behind it, scroll included, so a scrollable
    /// page would stop scrolling while the pointer is over a native surface
    /// inside it. Surfaces inside a [`scroll_scope`](crate::scroll_scope)
    /// pick the scope's handle up automatically; use this only to override
    /// it or for a scroll container you cannot wrap.
    /// Leaves pointer events to whatever is behind the surface, for glass
    /// that is only looked through, such as a control's lens.
    pub fn pointer_passthrough(mut self) -> Self {
        self.pointer_passthrough = true;
        self
    }
    pub fn scroll_passthrough(mut self, handle: &ScrollHandle) -> Self {
        self.scroll_passthrough = Some(handle.clone());
        self
    }

    fn default_radius(&self, cx: &App) -> f32 {
        let g = &cx.prism().tokens().geometry;
        match self.role {
            SurfaceRole::Window | SurfaceRole::Content | SurfaceRole::Toolbar => 0.0,
            SurfaceRole::Sidebar | SurfaceRole::Inspector => g.sidebar_radius,
            SurfaceRole::Card => g.card_radius,
            SurfaceRole::Popover | SurfaceRole::Menu | SurfaceRole::Hud => g.popover_radius,
            SurfaceRole::Tooltip => g.radius_sm,
            SurfaceRole::Dialog | SurfaceRole::Sheet => g.dialog_radius,
        }
    }

    fn default_elevation(&self) -> usize {
        match self.role {
            SurfaceRole::Window
            | SurfaceRole::Content
            | SurfaceRole::Sidebar
            | SurfaceRole::Toolbar
            | SurfaceRole::Inspector => 0,
            SurfaceRole::Card => 1,
            SurfaceRole::Tooltip | SurfaceRole::Hud => 2,
            SurfaceRole::Popover | SurfaceRole::Menu => 3,
            SurfaceRole::Dialog | SurfaceRole::Sheet => 4,
        }
    }

    /// The resolution this surface will use, for diagnostics.
    pub fn resolution(&self, cx: &App) -> Resolution {
        let prism = cx.prism();
        // Glass shows the desktop, which knows nothing of the window's
        // ambient tint: beside a tinted canvas it reads as a gray slab from
        // another app. A tinted window therefore gets tinted, opaque chrome
        // unless the surface asks for a material by name.
        let chrome = matches!(
            self.role,
            SurfaceRole::Sidebar | SurfaceRole::Inspector | SurfaceRole::Toolbar
        );
        let placement = self.placement.unwrap_or(self.role.default_placement());
        // Glass composited over the app's own content shows that content,
        // tint included, so it stays glass.
        let samples_content =
            placement == Placement::Floating && prism.capabilities().window_composition;
        let tinted = chrome && !samples_content && prism.colors().ambient_glow.is_some();
        let material = self.material.unwrap_or_else(|| {
            if tinted {
                Material::Solid
            } else {
                prism.default_material(self.role)
            }
        });
        prism.resolve_material(material, self.role, placement, self.tint)
    }
}

impl Styled for Surface {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl ParentElement for Surface {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl InteractiveElement for Surface {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

impl StatefulInteractiveElement for Surface {}

/// Paints the four regions between a rectangle's corners and its rounded
/// corners, covering the parts of a native view's rectangular hole that lie
/// outside the rounded shape.
fn corner_mask(bounds: Bounds<Pixels>, radius: Pixels, color: Rgba, window: &mut Window) {
    let r = radius
        .min(bounds.size.width / 2.)
        .min(bounds.size.height / 2.);
    if r <= px(0.5) {
        return;
    }
    // Cubic approximation of a quarter circle.
    let k = r * 0.447_715;
    let (l, t) = (bounds.origin.x, bounds.origin.y);
    let (rr, b) = (l + bounds.size.width, t + bounds.size.height);
    let mut path = PathBuilder::fill();
    // top-left
    path.move_to(point(l, t));
    path.line_to(point(l + r, t));
    path.cubic_bezier_to(point(l, t + r), point(l + k, t), point(l, t + k));
    path.close();
    // top-right
    path.move_to(point(rr, t));
    path.line_to(point(rr, t + r));
    path.cubic_bezier_to(point(rr - r, t), point(rr, t + k), point(rr - k, t));
    path.close();
    // bottom-right
    path.move_to(point(rr, b));
    path.line_to(point(rr - r, b));
    path.cubic_bezier_to(point(rr, b - r), point(rr - k, b), point(rr, b - k));
    path.close();
    // bottom-left
    path.move_to(point(l, b));
    path.line_to(point(l, b - r));
    path.cubic_bezier_to(point(l + r, b), point(l, b - k), point(l + k, b));
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color.hsla());
    }
}

crate::lite::lite_element!(Surface);

impl RenderOnce for Surface {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        #[allow(unused_mut)]
        let mut composed_glass: Option<AnyElement> = None;
        let window_handle = window.window_handle();
        let window_id = window_handle.window_id();
        let mut resolution = self.resolution(cx);
        // The policy's per-window budget of in-window native materials,
        // keyed by the surface's global id (only surfaces asking for one pay
        // for it).
        let budget_key = resolution
            .in_window_native()
            .then(|| window.with_global_id(self.id.clone(), |id, _| budget::key(id)));
        let budget = cx.prism().settings().performance_policy.window_budget();
        if let Some(key) = budget_key
            && !budget::admit(window_id, key, budget)
        {
            resolution = resolution.over_budget(cx.prism().colors());
        }
        let counted = resolution.in_window_native().then_some(()).and(budget_key);
        let hold = move |cx: &App| {
            counted.map(|key| std::rc::Rc::new(budget::hold(window_handle, key, cx)))
        };
        let radius = self.radius.unwrap_or_else(|| self.default_radius(cx));
        let elevation = self.elevation.unwrap_or_else(|| self.default_elevation());
        let prism = cx.prism();
        let colors = *prism.colors();
        let geometry = prism.tokens().geometry;
        let shadows = box_shadows(prism.tokens().elevation.level(elevation));
        let backing = self.backing.unwrap_or(colors.background);
        let outlined = self.outline.unwrap_or(
            geometry.outlined && !matches!(self.role, SurfaceRole::Window | SurfaceRole::Content),
        );

        // An overlay window is transparent: no backing behind rounded corners.
        let in_overlay_window = resolution.placement == Placement::OverlayWindow;
        let scroll_passthrough = self
            .scroll_passthrough
            .clone()
            .or_else(crate::scroll::current);
        // A toolbar group floating over full-bleed content scrolls that
        // content. Its handle is registered after the chrome is laid out, so
        // it is looked up when the wheel turns.
        let shell = match (&scroll_passthrough, self.role) {
            (None, SurfaceRole::Toolbar) => crate::shell::chrome(),
            _ => None,
        };
        let scrolls = scroll_passthrough.is_some() || shell.is_some();
        let mut native = None;
        let mut rendered = Rendered::Painted;
        // gpui-fast: glass composited between GPUI layers samples the app's
        // own content (Placement::Floating).
        #[allow(unused_mut)]
        let mut composed: Option<ComposedBackdrop> = None;
        // gpui-fast: every native material is composited between GPUI layers
        // (its content on a GPUI surface above it). This is what lets
        // Placement::Floating glass sample in-window content, and it keeps
        // content above native views once a window composes (ADR 0010).
        #[cfg(all(target_os = "macos", feature = "gpui-fast"))]
        if let Some(kind) = resolution.realization.backdrop() {
            let glass = matches!(resolution.realization, Realization::NativeGlass { .. });
            let state = window.use_keyed_state(
                (
                    self.id.clone(),
                    if glass {
                        "prism-composited-glass"
                    } else {
                        "prism-composited-vibrancy"
                    },
                ),
                cx,
                move |window, cx| {
                    prism_platform::CompositedBackdrop::new(kind, window, cx)
                        .map(|backdrop| (std::rc::Rc::new(backdrop), hold(cx)))
                        .map_err(|error| {
                            diagnostics::report_native_error("composited material", &error);
                            format!("{error:#}")
                        })
                },
            );
            match state.read(cx).clone() {
                Ok((backdrop, _hold)) => {
                    backdrop.configure(kind, radius);
                    backdrop.set_appearance(Some(cx.prism().is_dark()));
                    composed = Some(backdrop);
                    rendered = Rendered::Native {
                        view: if glass {
                            "NSGlassEffectView (composited)"
                        } else {
                            "NSVisualEffectView (composited)"
                        },
                    };
                }
                Err(error) => rendered = Rendered::FellBack { error },
            }
        }
        let backdrop_kind = if composed.is_some() || matches!(rendered, Rendered::FellBack { .. }) {
            None
        } else {
            resolution.realization.backdrop()
        };
        if let Some(kind) = backdrop_kind {
            let glass = matches!(resolution.realization, Realization::NativeGlass { .. });
            let state = window.use_keyed_state(
                (
                    self.id.clone(),
                    if glass {
                        "prism-native-glass"
                    } else {
                        "prism-native-vibrancy"
                    },
                ),
                cx,
                move |window, cx| {
                    NativeBackdrop::new(kind, window, cx)
                        .map(|backdrop| (backdrop, hold(cx)))
                        .map_err(|error| {
                            diagnostics::report_native_error("surface backdrop", &error);
                            format!("{error:#}")
                        })
                },
            );
            match state.read(cx).clone() {
                Ok((backdrop, _hold)) => {
                    backdrop.configure(kind, radius);
                    backdrop.set_appearance(Some(cx.prism().is_dark()));
                    let view = backdrop.view();
                    // Shown for a frame or two where the native view lags its
                    // element during scroll/resize, instead of the desktop.
                    let background = if in_overlay_window {
                        gpui_kit::transparent_black()
                    } else {
                        backing.hsla()
                    };
                    view.set_background(background, cx);
                    native = Some(view);
                    rendered = Rendered::Native {
                        view: if glass {
                            "NSGlassEffectView"
                        } else {
                            "NSVisualEffectView"
                        },
                    };
                }
                Err(error) => rendered = Rendered::FellBack { error },
            }
        }
        if diagnostics::needs_record(&rendered) {
            let key = budget_key
                .unwrap_or_else(|| window.with_global_id(self.id.clone(), |id, _| budget::key(id)));
            diagnostics::record_surface(diagnostics::Observation {
                window: window_id,
                key,
                id: &self.id,
                role: resolution.role,
                placement: resolution.placement,
                requested: resolution.requested,
                resolved: resolution.realization,
                reason: resolution.reason,
                rendered: &rendered,
            });
        }
        let has_native_view = native.is_some();
        let is_native = has_native_view || composed.is_some();
        // If the native view could not be created (headless window, test
        // platform), fall back to an emulated fill rather than nothing.
        let fill = resolution
            .realization
            .fill()
            .or_else(|| (!is_native).then_some(colors.translucent_fill));

        let edge = match (&resolution.realization, resolution.edge) {
            (Realization::Translucent { .. }, Some(edge)) => Some(edge.with_alpha(edge.a * 0.6)),
            _ => None,
        };

        let element = self
            .base
            .relative()
            .rounded(px(radius))
            .when_some(fill, |this, fill| this.bg(fill.hsla()))
            .when(!shadows.is_empty() && !is_native, |this| {
                this.shadow(shadows)
            })
            .when(outlined && !is_native, |this| {
                this.border_1().border_color(colors.border.hsla())
            })
            .when_some(edge, |this, edge| this.border_1().border_color(edge.hsla()))
            .when_some(native, |this, view| {
                this.child(div().absolute().inset_0().child(view))
            })
            .when(is_native && !self.pointer_passthrough, |this| {
                // GPUI routes mouse events to a hovered native view (and on
                // gpui-fast a composited native surface blocks what is
                // behind it). This shield sits above it so hover, clicks and
                // the cursor stay with GPUI content, and forwards scroll to
                // the enclosing scroll scope.
                this.child(
                    div()
                        .id((self.id.clone(), "prism-native-shield"))
                        .absolute()
                        .inset_0()
                        .block_mouse_except_scroll()
                        .when(scrolls, |shield| {
                            shield.on_scroll(move |event, window, _| {
                                let handle = scroll_passthrough
                                    .clone()
                                    .or_else(|| shell.as_ref()?.content_scroll());
                                let Some(handle) = handle else {
                                    return;
                                };
                                let delta = event.delta.pixel_delta(window.line_height());
                                let max = handle.max_offset();
                                let offset = handle.offset() + delta;
                                handle.set_offset(point(
                                    offset.x.clamp(-max.x, px(0.)),
                                    offset.y.clamp(-max.y, px(0.)),
                                ));
                                window.refresh();
                            })
                        }),
                )
            })
            .children(self.children)
            .when(
                has_native_view && radius > 0.0 && !in_overlay_window,
                |this| {
                    this.child(
                        canvas(
                            |_, _, _| {},
                            move |bounds, _, window, _| {
                                corner_mask(bounds, px(radius), backing, window)
                            },
                        )
                        .absolute()
                        .inset_0(),
                    )
                },
            )
            .into_any_element();
        #[cfg(all(target_os = "macos", feature = "gpui-fast"))]
        if let Some(backdrop) = composed {
            composed_glass = Some(
                crate::composed::ComposedGlass {
                    backdrop,
                    child: Some(element),
                }
                .into_any_element(),
            );
            return composed_glass.unwrap_or_else(|| gpui_kit::Empty.into_any_element());
        }
        let _ = composed;
        composed_glass.unwrap_or(element)
    }
}
