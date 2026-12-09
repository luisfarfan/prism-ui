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
#[derive(IntoElement)]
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
    /// page stops scrolling while the pointer is over a native surface inside
    /// it. Pass the page's [`ScrollHandle`] (the one given to
    /// `track_scroll`) to keep it scrolling. Not needed for anchored chrome
    /// or for scrollable content *inside* the surface.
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
        let material = self
            .material
            .unwrap_or_else(|| prism.default_material(self.role));
        let placement = self.placement.unwrap_or(self.role.default_placement());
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

impl RenderOnce for Surface {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let resolution = self.resolution(cx);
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

        let mut native = None;
        if let Some(kind) = resolution.realization.backdrop() {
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
                move |window, cx| NativeBackdrop::new(kind, window, cx).ok(),
            );
            if let Some(backdrop) = state.read(cx).clone() {
                backdrop.configure(kind, radius);
                backdrop.set_appearance(Some(cx.prism().is_dark()));
                let view = backdrop.view();
                // Shown for a frame or two where the native view lags its
                // element during scroll/resize, instead of the desktop.
                view.set_background(backing.hsla(), cx);
                native = Some(view);
            }
        }
        let is_native = native.is_some();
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

        self.base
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
                this.child(div().absolute().inset_0().child(view)).child(
                    // GPUI routes mouse events to a hovered native view. This
                    // shield sits above it so hover, clicks and the cursor stay
                    // with GPUI content, while scroll still reaches the
                    // scrollable ancestors behind it.
                    div()
                        .id((self.id.clone(), "prism-native-shield"))
                        .absolute()
                        .inset_0()
                        .block_mouse_except_scroll()
                        .when_some(self.scroll_passthrough.clone(), |shield, handle| {
                            shield.on_scroll(move |event, window, _| {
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
            .when(is_native && radius > 0.0, |this| {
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
            })
    }
}
