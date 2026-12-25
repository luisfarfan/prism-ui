//! Window chrome and application shell.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui_kit::base::InteractiveElementExt as _;
use gpui_kit::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId,
    InteractiveElement as _, IntoElement, LayoutId, MouseButton, ParentElement, Pixels, RenderOnce,
    ScrollHandle, Size, Stateful, Style, Styled, TitlebarOptions, Window, WindowBounds,
    WindowControlArea, WindowOptions, canvas, div, fill, point, prelude::FluentBuilder as _, px,
    relative, size,
};
use prism_materials::{Material, Placement, Realization, Samples, SurfaceRole};
use prism_tokens::{Rgba, VisualLanguage};

use crate::theme::{ActivePrism, Prism, ToHsla};

/// The parts of a full-bleed content area that floating chrome covers, in
/// points from each edge. All zero outside [`AppShell::full_bleed_content`],
/// and where the shell falls back to the docked layout.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SafeArea {
    pub top: f32,
    pub left: f32,
    pub bottom: f32,
    pub right: f32,
}

/// How full-bleed content dissolves where it meets the toolbar. One style
/// per view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollEdge {
    /// [`Hard`](Self::Hard) under a toolbar with a title, otherwise
    /// [`Soft`](Self::Soft); shown only while content is scrolled beneath.
    #[default]
    Automatic,
    /// A light fade, for a toolbar that only holds glass controls.
    Soft,
    /// A nearly opaque fade, for loose text such as the window's title.
    Hard,
    /// No scroll edge.
    None,
}

/// Which part of a floating shell is being laid out.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Chrome,
    Content,
}

/// What a floating shell shares with its chrome and its content while they
/// lay out. The chrome is laid out first and reports the room it takes, so
/// the content reads this frame's safe area, not the last one's.
pub(crate) struct ShellContext {
    insets: Cell<SafeArea>,
    phase: Cell<Phase>,
    claimed: Cell<bool>,
    loose_text: Cell<bool>,
    scroll: RefCell<Option<ScrollHandle>>,
}

impl ShellContext {
    fn new() -> Self {
        Self {
            insets: Cell::new(SafeArea::default()),
            phase: Cell::new(Phase::Chrome),
            claimed: Cell::new(false),
            loose_text: Cell::new(false),
            scroll: RefCell::new(None),
        }
    }

    fn edit(&self, edit: impl FnOnce(&mut SafeArea)) {
        let mut insets = self.insets.get();
        edit(&mut insets);
        self.insets.set(insets);
    }

    /// The scroll handle of the shell's content, once it has registered one.
    pub(crate) fn content_scroll(&self) -> Option<ScrollHandle> {
        self.scroll.borrow().clone()
    }
}

thread_local! {
    static SHELLS: RefCell<Vec<Rc<ShellContext>>> = const { RefCell::new(Vec::new()) };
}

fn current() -> Option<Rc<ShellContext>> {
    SHELLS.with(|s| s.borrow().last().cloned())
}

/// The floating shell whose chrome is being laid out, if any: a sidebar,
/// toolbar or status bar rendered now floats over the content.
pub(crate) fn chrome() -> Option<Rc<ShellContext>> {
    current().filter(|shell| shell.phase.get() == Phase::Chrome)
}

/// Chrome reports the room it takes along an edge of the content.
pub(crate) fn report(edit: impl FnOnce(&mut SafeArea)) {
    if let Some(shell) = chrome() {
        shell.edit(edit);
    }
}

/// A toolbar reports whether it shows text outside a glass control.
pub(crate) fn report_loose_text(loose: bool) {
    if let Some(shell) = chrome() {
        shell.loose_text.set(loose);
    }
}

/// The area floating chrome covers of the full-bleed content being laid out
/// (see [`AppShell::full_bleed_content`]). Pad text by it inside the scroll
/// area, so it starts in view and scrolls beneath the glass; an image that
/// bleeds to the window's edge ignores it. [`Page`](crate::Page) does this
/// by itself.
pub fn safe_area() -> SafeArea {
    current()
        .filter(|shell| shell.phase.get() == Phase::Content)
        .map(|shell| shell.insets.get())
        .unwrap_or_default()
}

/// [`safe_area`] for the outermost container that pads by it: a second
/// container inside the first gets none.
pub(crate) fn claim_safe_area() -> SafeArea {
    match current().filter(|shell| shell.phase.get() == Phase::Content) {
        Some(shell) if !shell.claimed.replace(true) => shell.insets.get(),
        _ => SafeArea::default(),
    }
}

/// Keeps content that is not designed to bleed clear of floating chrome: it
/// pads its child by the [`safe_area`]. Outside a full-bleed shell it only
/// fills its parent.
///
/// ```ignore
/// AppShell::new().full_bleed_content(SafeAreaView::new(editor))
/// ```
#[derive(IntoElement)]
pub struct SafeAreaView {
    child: AnyElement,
}

impl SafeAreaView {
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            child: child.into_any_element(),
        }
    }
}

impl RenderOnce for SafeAreaView {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let area = claim_safe_area();
        div()
            .flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .pt(px(area.top))
            .pl(px(area.left))
            .pb(px(area.bottom))
            .pr(px(area.right))
            .child(self.child)
    }
}

/// Tells the shell which handle scrolls its full-bleed content, so the
/// scroll edge appears only while content is beneath the toolbar and the
/// wheel keeps working over glass. [`Page`](crate::Page) does this by itself.
pub fn track_content_scroll(handle: &ScrollHandle) {
    if let Some(shell) = current().filter(|shell| shell.phase.get() == Phase::Content) {
        let mut scroll = shell.scroll.borrow_mut();
        if scroll.is_none() {
            *scroll = Some(handle.clone());
        }
    }
}

/// Window options for a PRISM window: transparent title bar with the window
/// controls placed for PRISM's sidebar, the material engine's window
/// background, and app-owned title bar dragging (see [`drag_region`]).
pub fn window_options(title: &str, window_size: Size<f32>, cx: &App) -> WindowOptions {
    let bounds = Bounds::centered(
        None,
        size(px(window_size.width), px(window_size.height)),
        cx,
    );
    WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some(title.to_string().into()),
            appears_transparent: true,
            traffic_light_position: Some(point(px(19.0), px(17.0))),
        }),
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_background: cx.prism().window_background(),
        window_min_size: Some(size(px(640.0), px(420.0))),
        app_owns_titlebar_drag: true,
        ..Default::default()
    }
}

/// Makes the empty area of `el` move the window and zoom on double click,
/// like a native title bar. Controls inside keep their clicks.
pub fn drag_region<E>(
    id: impl Into<ElementId>,
    el: E,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<gpui_kit::Div>
where
    E: IntoElement,
{
    let id = id.into();
    let should_move = window.use_keyed_state((id.clone(), "prism-drag"), cx, |_, _| false);
    let (a, b, c) = (
        should_move.clone(),
        should_move.clone(),
        should_move.clone(),
    );
    div()
        .id(id)
        .w_full()
        .flex_shrink_0()
        .window_control_area(WindowControlArea::Drag)
        .on_double_click(|_, window, _| {
            if cfg!(target_os = "macos") {
                window.titlebar_double_click()
            } else {
                window.zoom_window()
            }
        })
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            let prevented = window.default_prevented();
            a.update(cx, |m, _| *m = !prevented);
        })
        .on_mouse_up(MouseButton::Left, move |_, _, cx| {
            b.update(cx, |m, _| *m = false)
        })
        .on_mouse_move(move |e, window, cx| {
            if e.pressed_button != Some(MouseButton::Left) {
                c.update(cx, |m, _| *m = false);
                return;
            }
            if *c.read(cx) {
                c.update(cx, |m, _| *m = false);
                window.start_window_move();
            }
        })
        .child(el)
}

/// The standard application frame: optional sidebar, a toolbar above the
/// content, optional inspector. Paints the window background so native
/// materials hosted inside (sidebar glass) composite correctly over a
/// transparent window.
///
/// With [`full_bleed_content`](Self::full_bleed_content) the content fills
/// the window and the sidebar and toolbar float over it as glass that
/// refracts it, where the Material Engine can composite glass over the app's
/// own content. Everywhere else the same shell is laid out docked.
#[derive(IntoElement)]
pub struct AppShell {
    sidebar: Option<AnyElement>,
    toolbar: Option<AnyElement>,
    content: Option<AnyElement>,
    inspector: Option<AnyElement>,
    status_bar: Option<AnyElement>,
    full_bleed: bool,
    force_floating: bool,
    scroll_edge: ScrollEdge,
}

impl AppShell {
    pub fn new() -> Self {
        Self {
            sidebar: None,
            toolbar: None,
            content: None,
            inspector: None,
            status_bar: None,
            full_bleed: false,
            force_floating: false,
            scroll_edge: ScrollEdge::Automatic,
        }
    }
    pub fn sidebar(mut self, el: impl IntoElement) -> Self {
        self.sidebar = Some(el.into_any_element());
        self
    }
    pub fn toolbar(mut self, el: impl IntoElement) -> Self {
        self.toolbar = Some(el.into_any_element());
        self
    }
    pub fn content(mut self, el: impl IntoElement) -> Self {
        self.content = Some(el.into_any_element());
        self
    }
    /// Content that fills the window and passes beneath the sidebar and the
    /// toolbar. It is painted first, on the window's base surface; the scroll
    /// edge and the chrome go above it.
    ///
    /// The content must keep its text out from under the chrome: read
    /// [`safe_area`], or use a [`Page`](crate::Page), which pads its scroll
    /// area by it. Without glass composited over app content (gpui-pre,
    /// Windows, Linux, macOS before 26, Reduce Transparency, the Performance
    /// policy, a language whose chrome is not glass) this is
    /// [`content`](Self::content): nothing shows through an emulated fill.
    pub fn full_bleed_content(mut self, el: impl IntoElement) -> Self {
        self.content = Some(el.into_any_element());
        self.full_bleed = true;
        self
    }
    /// Lays full-bleed content out beneath floating chrome even where glass
    /// cannot be composited over it, with the chrome drawn as fills.
    ///
    /// For layout audits: a headless renderer has no window composition, so
    /// the full-bleed layout would otherwise never be exercised there. It
    /// shows margins, the safe area and text; it does not show glass.
    pub fn force_floating_chrome(mut self) -> Self {
        self.force_floating = true;
        self
    }
    /// The scroll edge of full-bleed content (default
    /// [`ScrollEdge::Automatic`]).
    pub fn scroll_edge(mut self, edge: ScrollEdge) -> Self {
        self.scroll_edge = edge;
        self
    }
    pub fn inspector(mut self, el: impl IntoElement) -> Self {
        self.inspector = Some(el.into_any_element());
        self
    }
    pub fn status_bar(mut self, el: impl IntoElement) -> Self {
        self.status_bar = Some(el.into_any_element());
        self
    }
}

impl Default for AppShell {
    fn default() -> Self {
        Self::new()
    }
}

/// Whether glass chrome can float over this window's content and refract it.
fn chrome_floats(prism: &Prism) -> bool {
    let glass = |role| prism.default_material(role) == Material::Glass;
    glass(SurfaceRole::Sidebar)
        && glass(SurfaceRole::Toolbar)
        && matches!(
            prism
                .resolve_material(
                    Material::Glass,
                    SurfaceRole::Toolbar,
                    Placement::Floating,
                    None
                )
                .realization,
            Realization::NativeGlass {
                samples: Samples::AppContent,
                ..
            }
        )
}

impl RenderOnce for AppShell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        sync_window(window, cx);
        let prism = cx.global::<Prism>();
        let c = *prism.colors();
        let ty = prism.tokens().typography.body;
        let content_bg = match prism.language() {
            VisualLanguage::MaterialExpressive => c.surface,
            _ => c.background,
        };
        let floats = self.full_bleed && (self.force_floating || chrome_floats(prism));
        let root = div()
            .size_full()
            .flex()
            .bg(c.background.hsla())
            .text_color(c.text.hsla())
            .font_family(prism.ui_font())
            .text_size(px(ty.size))
            .line_height(px(ty.line_height));
        // An ambient tint lights the top of the content plane and fades into
        // it. Still an opaque plane: glass stays on chrome.
        let glow = c.ambient_glow.map(|glow| {
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .h(relative(0.62))
                .bg(gpui_kit::linear_gradient(
                    180.0,
                    gpui_kit::linear_color_stop(glow.hsla(), 0.0),
                    gpui_kit::linear_color_stop(content_bg.hsla(), 1.0),
                ))
        });
        if !floats {
            return root.children(self.sidebar).child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .flex_col()
                    .bg(content_bg.hsla())
                    .when_some(glow, |d, glow| d.relative().child(glow))
                    .children(self.toolbar)
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .flex()
                            .children(self.content)
                            .children(self.inspector),
                    )
                    .when_some(self.status_bar, |d, s| d.child(s)),
            );
        }
        let shell = window
            .use_keyed_state("prism-shell-context", cx, |_, _| {
                Rc::new(ShellContext::new())
            })
            .read(cx)
            .clone();
        // Chrome that is not there this frame takes no room.
        shell.edit(|area| {
            if self.sidebar.is_none() {
                area.left = 0.0;
            }
            if self.toolbar.is_none() {
                area.top = 0.0;
            }
            if self.status_bar.is_none() {
                area.bottom = 0.0;
            }
        });
        if self.toolbar.is_none() {
            shell.loose_text.set(false);
        }
        let edge_color = c.ambient_glow.unwrap_or(content_bg);
        let plane = div()
            .absolute()
            .inset_0()
            .flex()
            .bg(content_bg.hsla())
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .children(glow)
                    .child(div().absolute().inset_0().flex().children(self.content))
                    .child(ScrollEdgeLayer {
                        style: self.scroll_edge,
                        color: edge_color,
                    }),
            )
            .children(self.inspector.map(|inspector| InspectorSlot {
                inspector,
                background: content_bg,
            }));
        let chrome = div()
            .absolute()
            .inset_0()
            .flex()
            .children(self.sidebar)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .flex_col()
                    .children(self.toolbar)
                    .child(div().flex_1().min_h_0())
                    .children(self.status_bar),
            );
        root.child(ShellLayers {
            shell,
            chrome: Some(chrome.into_any_element()),
            plane: Some(plane.into_any_element()),
        })
    }
}

/// The two layers of a floating shell. The chrome is laid out first, so it
/// has reported the room it takes before the content reads the safe area;
/// the content is painted first, so the chrome is above it.
struct ShellLayers {
    shell: Rc<ShellContext>,
    chrome: Option<AnyElement>,
    plane: Option<AnyElement>,
}

impl Element for ShellLayers {
    /// The plane, then the chrome.
    type RequestLayoutState = (AnyElement, AnyElement);
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut chrome = self.chrome.take().expect("ShellLayers laid out twice");
        let mut plane = self.plane.take().expect("ShellLayers laid out twice");
        self.shell.claimed.set(false);
        *self.shell.scroll.borrow_mut() = None;
        self.shell.phase.set(Phase::Chrome);
        SHELLS.with(|s| s.borrow_mut().push(self.shell.clone()));
        let chrome_layout = chrome.request_layout(window, cx);
        self.shell.phase.set(Phase::Content);
        let plane_layout = plane.request_layout(window, cx);
        SHELLS.with(|s| s.borrow_mut().pop());
        let mut style = Style::default();
        style.size.width = relative(1.0).into();
        style.size.height = relative(1.0).into();
        let layout = window.request_layout(style, [plane_layout, chrome_layout], cx);
        (layout, (plane, chrome))
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (plane, chrome): &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        plane.prepaint(window, cx);
        chrome.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (plane, chrome): &mut Self::RequestLayoutState,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        plane.paint(window, cx);
        chrome.paint(window, cx);
    }
}

/// An inspector beside full-bleed content. It stays docked and opaque, and
/// starts below the toolbar that floats over it.
#[derive(IntoElement)]
struct InspectorSlot {
    inspector: AnyElement,
    background: Rgba,
}

impl RenderOnce for InspectorSlot {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .h_full()
            .flex()
            .flex_shrink_0()
            .pt(px(safe_area().top))
            .bg(self.background.hsla())
            .child(self.inspector)
    }
}

/// Dissolves full-bleed content into the window's background where it
/// passes beneath the toolbar. A gradient of the background color: GPUI has
/// no backdrop blur, and this does not imitate one.
#[derive(IntoElement)]
struct ScrollEdgeLayer {
    style: ScrollEdge,
    color: Rgba,
}

impl RenderOnce for ScrollEdgeLayer {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let g = cx.prism().tokens().geometry;
        let Some(shell) = current() else {
            return div();
        };
        let top = shell.insets.get().top;
        let style = match self.style {
            ScrollEdge::Automatic if shell.loose_text.get() => ScrollEdge::Hard,
            ScrollEdge::Automatic => ScrollEdge::Soft,
            style => style,
        };
        if top <= 0.0 || style == ScrollEdge::None {
            return div();
        }
        let always = self.style != ScrollEdge::Automatic;
        let color = self.color;
        let (opacity, solid) = match style {
            ScrollEdge::Hard => (g.scroll_edge_hard, top - g.scroll_edge_fade / 2.0),
            _ => (g.scroll_edge_soft, 0.0),
        };
        let reveal = g.scroll_edge_reveal;
        div().absolute().top_0().left_0().right_0().child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    // Only while content is scrolled beneath the toolbar,
                    // unless the app asked for this style by name.
                    let scrolled = shell
                        .content_scroll()
                        .map(|handle| -handle.offset().y.as_f32());
                    let shown = match scrolled {
                        Some(offset) => (offset / reveal).clamp(0.0, 1.0),
                        None if always => 1.0,
                        None => 0.0,
                    };
                    if shown <= 0.0 {
                        return;
                    }
                    let ink = color.with_alpha(opacity * shown).hsla();
                    let solid = px(solid.max(0.0)).min(bounds.size.height);
                    if solid > px(0.0) {
                        window.paint_quad(fill(
                            Bounds::new(bounds.origin, size(bounds.size.width, solid)),
                            ink,
                        ));
                    }
                    window.paint_quad(fill(
                        Bounds::new(
                            point(bounds.origin.x, bounds.origin.y + solid),
                            size(bounds.size.width, bounds.size.height - solid),
                        ),
                        gpui_kit::linear_gradient(
                            180.0,
                            gpui_kit::linear_color_stop(ink, 0.0),
                            gpui_kit::linear_color_stop(color.with_alpha(0.0).hsla(), 1.0),
                        ),
                    ));
                },
            )
            .w_full()
            .h(px(top + g.scroll_edge_fade)),
        )
    }
}

/// Height of a [`StatusBar`].
const STATUS_BAR_HEIGHT: f32 = 24.0;

/// A slim status bar for the bottom of a window.
#[derive(IntoElement)]
pub struct StatusBar {
    children: Vec<AnyElement>,
}

impl StatusBar {
    pub fn new() -> Self {
        Self { children: vec![] }
    }
}

impl Default for StatusBar {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for StatusBar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for StatusBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = *cx.prism().colors();
        let ty = cx.prism().tokens().typography.caption;
        let height = STATUS_BAR_HEIGHT;
        // Over full-bleed content the bar is an opaque strip of its own.
        let floating = chrome().is_some();
        report(|area| area.bottom = height);
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(14.0))
            .h(px(height))
            .when(floating, |d| d.bg(c.background.hsla()).occlude())
            // The page margin, so the bar's ends meet the toolbar's.
            .px(px(cx.prism().tokens().spacing.xl))
            .border_t_1()
            .border_color(c.separator.hsla())
            .text_size(px(ty.size))
            .text_color(c.text_secondary.hsla())
            .children(self.children)
    }
}

/// Keeps a window in step with PRISM: applies the material engine's window
/// background when the language or accessibility settings change. Called by
/// [`AppShell`]; call it from your root view if you don't use `AppShell`.
pub fn sync_window(window: &mut Window, cx: &mut App) {
    let wanted = cx.prism().window_background();
    let applied = window.use_keyed_state("prism-window-background", cx, move |window, _| {
        window.set_background_appearance(wanted);
        wanted
    });
    if *applied.read(cx) != wanted {
        window.set_background_appearance(wanted);
        applied.update(cx, |a, _| *a = wanted);
    }
}
