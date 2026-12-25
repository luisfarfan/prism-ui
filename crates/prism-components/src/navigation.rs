//! Navigation: sidebars, toolbars, tabs, breadcrumbs and pagination.

use std::rc::Rc;

use gpui_kit::base;
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement, RenderOnce, Role, ScrollHandle, SharedString, StatefulInteractiveElement as _,
    Styled, Window, div, prelude::FluentBuilder as _, px,
};
use prism_materials::{Material, Placement, SurfaceRole};
use prism_tokens::VisualLanguage;

use crate::controls::{ControlSize, IconButton, focus_ring, tooltip};
use crate::icon::{Icon, IconName};
use crate::surface::Surface;
use crate::text::label;
use crate::theme::{ActivePrism, ToHsla};

type Handler = crate::controls::ClickHandler;

/// Height reserved at the top of a sidebar for the macOS window controls
/// when the title bar is transparent.
pub const TRAFFIC_LIGHT_INSET: f32 = 46.0;

/// Width of a collapsed sidebar's content: an icon rail that still clears
/// the macOS window controls above it.
pub const SIDEBAR_RAIL_WIDTH: f32 = 60.0;

/// Room the macOS window controls need at the leading edge of a toolbar.
const WINDOW_CONTROLS_WIDTH: f32 = 78.0;

/// A navigation sidebar. Liquid Glass renders it as an inset floating panel
/// (native glass where the Material Engine can realize it, otherwise native
/// vibrancy or an emulated fill); other languages as a flush column.
///
/// ```ignore
/// Sidebar::new("nav")
///     .header(Text::headline("Workspace"))
///     .section(SidebarSection::new("Library").item(SidebarItem::new("home", "Home", IconName::House).selected(true)))
/// ```
#[derive(IntoElement)]
pub struct Sidebar {
    id: ElementId,
    width: f32,
    material: Option<Material>,
    header: Option<AnyElement>,
    footer: Option<AnyElement>,
    footer_section: Option<SidebarSection>,
    sections: Vec<SidebarSection>,
    reserve_titlebar: bool,
    collapsed: bool,
}

impl Sidebar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            width: 240.0,
            material: None,
            header: None,
            footer: None,
            footer_section: None,
            sections: vec![],
            reserve_titlebar: cfg!(target_os = "macos"),
            collapsed: false,
        }
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
    pub fn material(mut self, material: Material) -> Self {
        self.material = Some(material);
        self
    }
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }
    /// Items pinned to the bottom (Settings, an account). Unlike a free-form
    /// [`footer`](Self::footer) they stay reachable when collapsed.
    pub fn footer_section(mut self, section: SidebarSection) -> Self {
        self.footer_section = Some(section);
        self
    }
    pub fn section(mut self, section: SidebarSection) -> Self {
        self.sections.push(section);
        self
    }
    /// Reserve room for the macOS window controls (default on macOS).
    pub fn reserve_titlebar(mut self, reserve: bool) -> Self {
        self.reserve_titlebar = reserve;
        self
    }
    /// Shows an icon rail: items keep their position, name and help tag, and
    /// lose their label; the header and the footer are hidden.
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }
}

impl RenderOnce for Sidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let prism = cx.prism().clone();
        let g = prism.tokens().geometry;
        // Over full-bleed content the sidebar is glass that refracts it. The
        // tokens do not know the system: from macOS 27 that glass runs from
        // edge to edge of the window; on macOS 26 it is an inset panel.
        let floating = crate::shell::chrome().is_some();
        let edge_to_edge = floating && edge_to_edge_sidebar(prism.capabilities());
        let inset = if edge_to_edge { 0.0 } else { g.sidebar_inset };
        let mut surface = Surface::new(self.id.clone(), SurfaceRole::Sidebar);
        if let Some(m) = self.material {
            surface = surface.material(m);
        }
        if floating {
            surface = surface.placement(Placement::Floating);
        }
        if edge_to_edge {
            surface = surface.radius(0.0);
        }
        let border = inset == 0.0
            && !floating
            && !matches!(prism.language(), VisualLanguage::MaterialExpressive);
        let c = *prism.colors();
        let collapsed = self.collapsed;
        // One flat column, so the scroll handle can bring any item into view.
        let mut rows = vec![];
        let mut selected = None;
        for (i, section) in self.sections.into_iter().enumerate() {
            let before = rows.len();
            let (elements, current) = section.rail(collapsed, i > 0).rows(cx);
            selected = selected.or(current.map(|ix| before + ix));
            for (j, element) in elements.into_iter().enumerate() {
                let gap = match (i, j) {
                    (0, 0) => 0.0,
                    (_, 0) if collapsed => 6.0,
                    (_, 0) => 18.0,
                    _ => 1.0,
                };
                rows.push(div().flex_shrink_0().pt(px(gap)).child(element));
            }
        }
        let state = window.use_keyed_state((self.id.clone(), "shown"), cx, |_, _| {
            (ScrollHandle::new(), None::<usize>)
        });
        let (scroll, shown) = state.read(cx).clone();
        if selected != shown {
            if let Some(ix) = selected {
                scroll.scroll_to_item(ix);
            }
            state.update(cx, |state, _| state.1 = selected);
        }
        let footer = self.footer.filter(|_| !collapsed);
        let footer_section = self.footer_section.map(|s| s.rail(collapsed, false));
        let has_footer = footer.is_some() || footer_section.is_some();
        let width = if collapsed {
            SIDEBAR_RAIL_WIDTH
        } else {
            self.width
        };
        crate::shell::report(|area| area.left = width + inset * 2.0);
        div()
            .h_full()
            .flex_shrink_0()
            .w(px(width + inset * 2.0))
            .p(px(inset))
            .child(
                surface
                    .size_full()
                    .flex()
                    .flex_col()
                    .when(border, |s| s.border_r_1().border_color(c.separator.hsla()))
                    .when(self.reserve_titlebar, |s| {
                        s.pt(px(TRAFFIC_LIGHT_INSET - inset))
                    })
                    .when_some(self.header.filter(|_| !collapsed), |s, h| {
                        s.child(div().px(px(16.0)).pt(px(2.0)).pb(px(12.0)).child(h))
                    })
                    .child(
                        div()
                            .id((self.id.clone(), "scroll"))
                            .flex_1()
                            .overflow_y_scroll()
                            .track_scroll(&scroll)
                            .min_h_0()
                            .px(px(8.0))
                            .pb(px(12.0))
                            .flex()
                            .flex_col()
                            .children(rows),
                    )
                    .when(has_footer, |s| {
                        s.child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_shrink_0()
                                .gap(px(8.0))
                                .border_t_1()
                                .border_color(c.separator.hsla())
                                .p(px(8.0))
                                .children(footer)
                                .children(footer_section),
                        )
                    }),
            )
    }
}

/// Whether a sidebar floating over content reaches the window's edges, as
/// the system's own do from macOS 27.
fn edge_to_edge_sidebar(caps: &prism_platform::Capabilities) -> bool {
    caps.os == prism_platform::Os::MacOs && caps.os_version.is_some_and(|v| v.major >= 27)
}

/// A titled group of sidebar items.
#[derive(IntoElement)]
pub struct SidebarSection {
    title: Option<SharedString>,
    items: Vec<SidebarItem>,
    rail: bool,
    divided: bool,
}

impl SidebarSection {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: Some(title.into()),
            items: vec![],
            rail: false,
            divided: false,
        }
    }
    pub fn untitled() -> Self {
        Self {
            title: None,
            items: vec![],
            rail: false,
            divided: false,
        }
    }
    pub fn item(mut self, item: SidebarItem) -> Self {
        self.items.push(item);
        self
    }
    pub fn items(mut self, items: impl IntoIterator<Item = SidebarItem>) -> Self {
        self.items.extend(items);
        self
    }
    /// Set by a collapsed sidebar; `divided` separates it from the previous
    /// section, since a rail has no titles to do it.
    fn rail(mut self, rail: bool, divided: bool) -> Self {
        (self.rail, self.divided) = (rail, divided);
        self
    }
    /// The title and the items, and which of them is selected.
    fn rows(self, cx: &App) -> (Vec<AnyElement>, Option<usize>) {
        let c = *cx.prism().colors();
        let ty = cx.prism().tokens().typography.caption;
        let count = self.items.len();
        let rail = self.rail;
        let mut rows = vec![];
        if rail && self.divided {
            rows.push(
                div()
                    .h(px(1.0))
                    .mx(px(10.0))
                    .mb(px(5.0))
                    .bg(c.separator.hsla())
                    .into_any_element(),
            );
        }
        if let Some(title) = self.title.filter(|_| !rail) {
            rows.push(
                div()
                    .px(px(8.0))
                    .pb(px(5.0))
                    .child(
                        label(title, ty.size)
                            .text_size(px(ty.size))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(c.text_secondary.hsla()),
                    )
                    .into_any_element(),
            );
        }
        let before = rows.len();
        let selected = self.items.iter().position(|item| item.selected);
        rows.extend(
            self.items
                .into_iter()
                .enumerate()
                .map(|(i, item)| item.position(i + 1, count).rail(rail).into_any_element()),
        );
        (rows, selected.map(|ix| before + ix))
    }
}

impl RenderOnce for SidebarSection {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(px(1.0))
            .children(self.rows(cx).0)
    }
}

/// A selectable sidebar row.
#[derive(IntoElement)]
pub struct SidebarItem {
    id: ElementId,
    label: SharedString,
    icon: Option<IconName>,
    badge: Option<SharedString>,
    selected: bool,
    position: (usize, usize),
    rail: bool,
    on_click: Option<Handler>,
}

impl SidebarItem {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, icon: IconName) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: Some(icon),
            badge: None,
            selected: false,
            position: (1, 1),
            rail: false,
            on_click: None,
        }
    }
    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
    fn position(mut self, index: usize, count: usize) -> Self {
        self.position = (index, count);
        self
    }
    fn rail(mut self, rail: bool) -> Self {
        self.rail = rail;
        self
    }
}

impl RenderOnce for SidebarItem {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let prism = cx.prism();
        let c = *prism.colors();
        let g = prism.tokens().geometry;
        let language = prism.language();
        let h = g.row_height;
        let (sel_bg, sel_fg, icon_fg) = match language {
            VisualLanguage::MaterialExpressive => {
                (c.accent_subtle, c.on_accent_subtle, c.on_accent_subtle)
            }
            _ => (c.selected, c.text, c.accent_text),
        };
        let radius = match language {
            VisualLanguage::MaterialExpressive => h / 2.0,
            _ => g.radius_sm,
        };
        let on_click = self.on_click.clone();
        let item = base::Button::new(self.id.clone())
            .role(Role::Tab)
            .selected(self.selected)
            .aria_selected(self.selected)
            .aria_position_in_set(self.position.0)
            .aria_size_of_set(self.position.1)
            .accessibility_label(self.label.clone())
            .map(|b| {
                if self.rail {
                    // The rail keeps the count in the tooltip and a dot on the icon.
                    let tip = match &self.badge {
                        Some(n) => format!("{} · {n}", self.label).into(),
                        None => self.label.clone(),
                    };
                    b.justify_center().tooltip(tooltip(tip, None))
                } else {
                    b.justify_start()
                }
            })
            .w_full()
            .h(px(h))
            .px(px(8.0))
            .gap(px(8.0))
            .rounded(px(radius))
            .text_color(if self.selected { sel_fg } else { c.text }.hsla())
            // Liquid Glass marks the selection with weight too. The label
            // fills the row, so a wider word moves nothing beside it.
            .font_weight(
                if self.selected && language == VisualLanguage::LiquidGlass {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                },
            )
            .when(self.selected, |b| b.bg(sel_bg.hsla()))
            .when(!self.selected, |b| b.hover(|s| s.bg(c.hover_layer.hsla())))
            .cursor_pointer()
            .when_some(on_click, |b, f| b.on_click(move |e, w, cx| f(e, w, cx)))
            .when_some(self.icon, |b, i| {
                let icon = Icon::new(i).size(16.0).color(if self.selected {
                    icon_fg
                } else {
                    c.text_secondary
                });
                let dot = self.rail && self.badge.is_some();
                b.child(div().relative().flex().child(icon).when(dot, |d| {
                    d.child(
                        div()
                            .absolute()
                            .top(px(-2.0))
                            .right(px(-3.0))
                            .size(px(6.0))
                            .rounded_full()
                            .bg(c.accent.hsla()),
                    )
                }))
            })
            .when(!self.rail, |b| {
                let ty = &prism.tokens().typography;
                b.child(
                    label(self.label, ty.body.size)
                        .flex_1()
                        .min_w_0()
                        .truncate(),
                )
                .when_some(self.badge, |b, badge| {
                    b.child(
                        label(badge, ty.caption.size)
                            .text_size(px(ty.caption.size))
                            .text_color(c.text_secondary.hsla()),
                    )
                })
            });
        focus_ring(item, cx)
    }
}

/// A horizontal bar of actions. Items are added as children; use
/// [`ToolbarGroup`] to cluster related controls.
#[derive(IntoElement)]
pub struct Toolbar {
    id: ElementId,
    leading: Vec<AnyElement>,
    title: Option<AnyElement>,
    trailing: Vec<AnyElement>,
    draggable: bool,
    reserve_window_controls: bool,
}

impl Toolbar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            leading: vec![],
            title: None,
            trailing: vec![],
            draggable: true,
            reserve_window_controls: false,
        }
    }
    pub fn leading(mut self, el: impl IntoElement) -> Self {
        self.leading.push(el.into_any_element());
        self
    }
    pub fn title(mut self, el: impl IntoElement) -> Self {
        self.title = Some(el.into_any_element());
        self
    }
    pub fn trailing(mut self, el: impl IntoElement) -> Self {
        self.trailing.push(el.into_any_element());
        self
    }
    /// Whether empty areas move the window (default true).
    pub fn draggable(mut self, draggable: bool) -> Self {
        self.draggable = draggable;
        self
    }
    /// Leaves room for the macOS window controls at the leading edge, for a
    /// window whose sidebar is hidden or that has none.
    pub fn reserve_window_controls(mut self, reserve: bool) -> Self {
        self.reserve_window_controls = reserve && cfg!(target_os = "macos");
        self
    }
}

impl RenderOnce for Toolbar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let g = cx.prism().tokens().geometry;
        let edge = cx.prism().tokens().spacing.xl;
        let h = (g.control_md + 16.0).max(44.0);
        let has_leading = !self.leading.is_empty();
        // Over full-bleed content the bar itself has no material: its groups
        // are the glass. It still takes clicks, so nothing beneath it does.
        let floating = crate::shell::chrome().is_some();
        crate::shell::report(|area| area.top = h);
        crate::shell::report_loose_text(self.title.is_some());
        let bar = div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(8.0))
            .h(px(h))
            // The first and last items line up with the page's content.
            .px(px(edge))
            .when(self.reserve_window_controls, |d| {
                d.pl(px(WINDOW_CONTROLS_WIDTH))
            })
            .w_full()
            .when(has_leading, |d| {
                d.child(
                    div()
                        .flex()
                        .flex_shrink_0()
                        .items_center()
                        .gap(px(6.0))
                        .children(self.leading),
                )
            })
            .child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .min_w_0()
                    .children(self.title),
            )
            .child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap(px(6.0))
                    .children(self.trailing),
            );
        if self.draggable {
            crate::shell::drag_region(self.id, bar, window, cx)
                .when(floating, |d| d.block_mouse_except_scroll())
                .into_any_element()
        } else if floating {
            div()
                .id(self.id)
                .w_full()
                .flex_shrink_0()
                .block_mouse_except_scroll()
                .child(bar)
                .into_any_element()
        } else {
            bar.into_any_element()
        }
    }
}

/// A capsule grouping toolbar controls. In Liquid Glass it requests a glass
/// capsule (macOS 26 toolbar style), realized natively only where the
/// Material Engine reports native glass; elsewhere a subtle filled group.
#[derive(IntoElement)]
pub struct ToolbarGroup {
    id: ElementId,
    children: Vec<AnyElement>,
}

impl ToolbarGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            children: vec![],
        }
    }
}

impl ParentElement for ToolbarGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ToolbarGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let g = cx.prism().tokens().geometry;
        let h = g.toolbar_item();
        let glass = cx.prism().language() == VisualLanguage::LiquidGlass;
        // Glass answers a press: the group grows a little and catches more
        // light, then springs back. Reduce Motion keeps only the light.
        let held = window.use_keyed_state((self.id.clone(), "held"), cx, |_, _| false);
        let press = if glass {
            crate::motion::animated_value(
                window,
                cx,
                (self.id.clone(), "press"),
                if *held.read(cx) { 1.0 } else { 0.0 },
                prism_motion::MotionRole::Micro,
            )
            .clamp(0.0, 1.5)
        } else {
            0.0
        };
        let spatial = cx
            .prism()
            .transition(prism_motion::MotionRole::Micro)
            .spatial;
        let grow = if spatial { g.press_grow * press } else { 0.0 };
        let h = h + grow * 2.0;
        let light = cx.prism().colors().highlight;
        let surface = Surface::new(self.id, SurfaceRole::Toolbar).radius(h / 2.0);
        let surface = if glass && crate::shell::chrome().is_some() {
            // Over full-bleed content the group refracts what scrolls
            // beneath it.
            surface
                .material(Material::Glass)
                .placement(Placement::Floating)
        } else if glass {
            surface.material(Material::Glass)
        } else {
            surface
                .material(Material::Solid)
                .backing(cx.prism().colors().background)
        };
        let set = |down: bool| {
            let held = held.clone();
            move |cx: &mut App| {
                held.update(cx, |held, cx| {
                    if *held != down {
                        *held = down;
                        cx.notify();
                    }
                });
            }
        };
        let (press_down, release, release_out) = (set(true), set(false), set(false));
        surface
            .relative()
            .flex()
            .items_center()
            .h(px(h))
            // Growing outwards leaves its neighbours where they are.
            .m(px(-grow))
            // A medium control inside keeps the same distance to the group's
            // edge on every side.
            .px(px((g.toolbar_item() - g.control_md) / 2.0 + grow))
            .gap(px(2.0))
            .when(!glass, |s| s.bg(cx.prism().colors().control.hsla()))
            .when(glass, |s| {
                s.capture_any_mouse_down(move |_, _, cx| press_down(cx))
                    .capture_any_mouse_up(move |_, _, cx| release(cx))
                    .on_mouse_up_out(gpui_kit::MouseButton::Left, move |_, _, cx| release_out(cx))
            })
            .when(press > 0.0, |s| {
                s.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(px(h / 2.0))
                        .bg(light.with_alpha(light.a * press.min(1.0)).hsla()),
                )
            })
            .children(self.children)
    }
}

/// Tab strip. Liquid Glass and Minimal use capsule highlights; Material and
/// Professional use an underline indicator.
#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    tabs: Vec<(SharedString, Option<IconName>, Option<SharedString>)>,
    selected: usize,
    on_select: Option<crate::controls::OnValue<usize>>,
}

impl Tabs {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            tabs: vec![],
            selected: 0,
            on_select: None,
        }
    }
    pub fn tab(mut self, label: impl Into<SharedString>) -> Self {
        self.tabs.push((label.into(), None, None));
        self
    }
    pub fn tab_with(
        mut self,
        label: impl Into<SharedString>,
        icon: Option<IconName>,
        count: Option<SharedString>,
    ) -> Self {
        self.tabs.push((label.into(), icon, count));
        self
    }
    pub fn selected(mut self, index: usize) -> Self {
        self.selected = index;
        self
    }
    pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Tabs {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let prism = cx.prism();
        let c = *prism.colors();
        let g = prism.tokens().geometry;
        let language = prism.language();
        let underline = matches!(
            language,
            VisualLanguage::MaterialExpressive | VisualLanguage::Professional
        );
        let h = g.control_md;
        let selected = self.selected;
        let body = prism.tokens().typography.body.size;
        let on_select = self.on_select.clone();
        let caption = prism.tokens().typography.caption.size;
        div()
            .id(self.id.clone())
            .role(Role::TabList)
            .flex()
            .items_end()
            .gap(px(if underline { 0.0 } else { 4.0 }))
            .when(underline, |d| {
                d.border_b_1().border_color(c.separator.hsla())
            })
            .children(
                self.tabs
                    .into_iter()
                    .enumerate()
                    .map(move |(i, (label, icon, badge))| {
                        let is_sel = i == selected;
                        let on_select = on_select.clone();
                        let fg = if is_sel {
                            if underline { c.accent_text } else { c.text }
                        } else {
                            c.text_secondary
                        };
                        let tab = base::Button::new(("prism-tab", i))
                            .role(Role::Tab)
                            .selected(is_sel)
                            .aria_selected(is_sel)
                            .accessibility_label(label.clone())
                            .relative()
                            .h(px(if underline { h + 6.0 } else { h }))
                            .px(px(12.0))
                            .gap(px(6.0))
                            .text_color(fg.hsla())
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .when(!underline, |b| {
                                b.rounded(px(h / 2.0))
                                    .when(is_sel, |b| b.bg(c.selected.hsla()))
                                    .when(!is_sel, |b| b.hover(|s| s.bg(c.hover_layer.hsla())))
                            })
                            .when(underline && !is_sel, |b| {
                                b.hover(|s| s.text_color(c.text.hsla()))
                            })
                            .when_some(on_select, move |b, f| {
                                b.on_click(move |_, w, cx| f(i, w, cx))
                            })
                            .when_some(icon, |b, icon| {
                                b.child(Icon::new(icon).size(15.0).color(fg))
                            })
                            .child(crate::text::label(label, body))
                            .when_some(badge, |b, n| {
                                b.child(
                                    div()
                                        .px(px(6.0))
                                        .rounded_full()
                                        .bg(c.control.hsla())
                                        .text_size(px(caption))
                                        .text_color(c.text_secondary.hsla())
                                        .child(crate::text::label(n, caption)),
                                )
                            })
                            .when(underline && is_sel, |b| {
                                b.child(
                                    div()
                                        .absolute()
                                        .bottom(px(-1.0))
                                        .left(px(
                                            if language == VisualLanguage::MaterialExpressive {
                                                14.0
                                            } else {
                                                0.0
                                            },
                                        ))
                                        .right(px(
                                            if language == VisualLanguage::MaterialExpressive {
                                                14.0
                                            } else {
                                                0.0
                                            },
                                        ))
                                        .h(px(if language == VisualLanguage::MaterialExpressive {
                                            3.0
                                        } else {
                                            2.0
                                        }))
                                        .rounded_t(px(3.0))
                                        .bg(c.accent.hsla()),
                                )
                            });
                        focus_ring(tab, cx).into_any_element()
                    }),
            )
    }
}

/// The sections of an application as one floating pill, for the top of a
/// window that has up to about five of them and no sidebar. The current
/// section is the one filled shape on the track, in the text color: neutral
/// and at full contrast, so the accent stays free for actions.
///
/// ```ignore
/// PillNav::new("sections")
///     .items(["Clean", "Apps", "Status"])
///     .selected(section)
///     .on_select(|ix, _, cx| { /* … */ })
/// ```
#[derive(IntoElement)]
pub struct PillNav {
    id: ElementId,
    items: Vec<(SharedString, Option<IconName>)>,
    leading: Option<AnyElement>,
    selected: usize,
    on_select: Option<crate::controls::OnValue<usize>>,
}

impl PillNav {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: vec![],
            leading: None,
            selected: 0,
            on_select: None,
        }
    }
    pub fn item(mut self, label: impl Into<SharedString>) -> Self {
        self.items.push((label.into(), None));
        self
    }
    pub fn item_with_icon(mut self, label: impl Into<SharedString>, icon: IconName) -> Self {
        self.items.push((label.into(), Some(icon)));
        self
    }
    pub fn items<S: Into<SharedString>>(mut self, labels: impl IntoIterator<Item = S>) -> Self {
        self.items
            .extend(labels.into_iter().map(|l| (l.into(), None)));
        self
    }
    /// An element before the first item: the app's mark, or its menu.
    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }
    pub fn selected(mut self, index: usize) -> Self {
        self.selected = index;
        self
    }
    pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for PillNav {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let prism = cx.prism();
        let c = *prism.colors();
        let body = prism.tokens().typography.body.size;
        let item = prism.tokens().geometry.control_lg;
        let inset = 4.0;
        let selected = self.selected;
        let on_select = self.on_select.clone();
        div()
            .id(self.id.clone())
            .role(Role::TabList)
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(2.0))
            .p(px(inset))
            .rounded(px(item / 2.0 + inset))
            .bg(c.control.hsla())
            .border_1()
            .border_color(c.border.hsla())
            .when_some(self.leading, |d, leading| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .pl(px(4.0))
                        .pr(px(6.0))
                        .child(leading),
                )
            })
            .children(
                self.items
                    .into_iter()
                    .enumerate()
                    .map(move |(i, (label, icon))| {
                        let is_sel = i == selected;
                        let on_select = on_select.clone();
                        let fg = if is_sel {
                            c.background
                        } else {
                            c.text_secondary
                        };
                        let tab = base::Button::new(("prism-pill", i))
                            .role(Role::Tab)
                            .selected(is_sel)
                            .aria_selected(is_sel)
                            .accessibility_label(label.clone())
                            .h(px(item))
                            .px(px(16.0))
                            .gap(px(6.0))
                            .rounded(px(item / 2.0))
                            .text_color(fg.hsla())
                            .font_weight(if is_sel {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::MEDIUM
                            })
                            .cursor_pointer()
                            .when(is_sel, |b| b.bg(c.text.hsla()))
                            .when(!is_sel, |b| {
                                b.hover(|s| s.bg(c.hover_layer.hsla()).text_color(c.text.hsla()))
                            })
                            .when_some(on_select, move |b, f| {
                                b.on_click(move |_, w, cx| f(i, w, cx))
                            })
                            .when_some(icon, |b, icon| {
                                b.child(Icon::new(icon).size(15.0).color(fg))
                            })
                            .child(crate::text::label(label, body));
                        focus_ring(tab, cx).into_any_element()
                    }),
            )
    }
}

/// A breadcrumb trail. All but the last crumb are clickable.
#[derive(IntoElement)]
pub struct Breadcrumbs {
    id: ElementId,
    crumbs: Vec<SharedString>,
    on_select: Option<crate::controls::OnValue<usize>>,
}

impl Breadcrumbs {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            crumbs: vec![],
            on_select: None,
        }
    }
    pub fn crumb(mut self, label: impl Into<SharedString>) -> Self {
        self.crumbs.push(label.into());
        self
    }
    pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Breadcrumbs {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = *cx.prism().colors();
        let radius_xs = cx.prism().tokens().geometry.radius_xs;
        let body = cx.prism().tokens().typography.body.size;
        let last = self.crumbs.len().saturating_sub(1);
        let on_select = self.on_select.clone();
        let mut children: Vec<AnyElement> = vec![];
        for (i, crumb) in self.crumbs.into_iter().enumerate() {
            if i > 0 {
                children.push(
                    Icon::new(IconName::ChevronRight)
                        .size(13.0)
                        .color(c.text_tertiary)
                        .into_any_element(),
                );
            }
            if i == last {
                children.push(
                    label(crumb, body)
                        .text_color(c.text.hsla())
                        .font_weight(FontWeight::MEDIUM)
                        .into_any_element(),
                );
            } else {
                let on_select = on_select.clone();
                let link = base::Button::new(("prism-crumb", i))
                    .role(Role::Link)
                    .accessibility_label(crumb.clone())
                    .text_color(c.text_secondary.hsla())
                    .cursor_pointer()
                    .hover(|s| s.text_color(c.text.hsla()))
                    .rounded(px(radius_xs))
                    .when_some(on_select, move |b, f| {
                        b.on_click(move |_, w, cx| f(i, w, cx))
                    })
                    .child(label(crumb, body));
                children.push(focus_ring(link, cx).into_any_element());
            }
        }
        div()
            .id(self.id)
            .role(Role::Navigation)
            .flex()
            .items_center()
            .gap(px(6.0))
            .children(children)
    }
}

/// Page navigation with first/last, neighbors and ellipses.
#[derive(IntoElement)]
pub struct Pagination {
    id: ElementId,
    page: usize,
    pages: usize,
    on_change: Option<crate::controls::OnValue<usize>>,
}

impl Pagination {
    /// `page` is 1-based.
    pub fn new(id: impl Into<ElementId>, page: usize, pages: usize) -> Self {
        Self {
            id: id.into(),
            page: page.clamp(1, pages.max(1)),
            pages: pages.max(1),
            on_change: None,
        }
    }
    pub fn on_change(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

/// The visible page slots: `Some(page)` or `None` for an ellipsis.
pub fn page_slots(page: usize, pages: usize) -> Vec<Option<usize>> {
    if pages <= 7 {
        return (1..=pages).map(Some).collect();
    }
    let mut out = vec![Some(1)];
    let lo = page.saturating_sub(1).max(2);
    let hi = (page + 1).min(pages - 1);
    let (lo, hi) = if page <= 3 {
        (2, 4)
    } else if page >= pages - 2 {
        (pages - 3, pages - 1)
    } else {
        (lo, hi)
    };
    if lo > 2 {
        out.push(None);
    }
    out.extend((lo..=hi).map(Some));
    if hi < pages - 1 {
        out.push(None);
    }
    out.push(Some(pages));
    out
}

impl RenderOnce for Pagination {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = *cx.prism().colors();
        let g = cx.prism().tokens().geometry;
        let h = g.control_sm;
        let body = cx.prism().tokens().typography.body.size;
        let page = self.page;
        let pages = self.pages;
        let f = self.on_change.clone();
        let go = move |target: usize| {
            let f = f.clone();
            move |_: &ClickEvent, w: &mut Window, cx: &mut App| {
                if let Some(f) = &f {
                    f(target, w, cx)
                }
            }
        };
        div()
            .id(self.id)
            .role(Role::Navigation)
            .flex()
            .items_center()
            .gap(px(4.0))
            .child(
                IconButton::new("prism-page-prev", IconName::ChevronLeft, "Previous page")
                    .size(ControlSize::Small)
                    .disabled(page <= 1)
                    .on_click(go(page.saturating_sub(1).max(1))),
            )
            .children(
                page_slots(page, pages)
                    .into_iter()
                    .enumerate()
                    .map(|(i, slot)| match slot {
                        None => div()
                            .w(px(h))
                            .flex()
                            .justify_center()
                            .text_color(c.text_tertiary.hsla())
                            .child("…")
                            .into_any_element(),
                        Some(p) => {
                            let sel = p == page;
                            let b = base::Button::new(("prism-page", i))
                                .selected(sel)
                                .aria_selected(sel)
                                .accessibility_label(SharedString::from(format!("Page {p}")))
                                .h(px(h))
                                .min_w(px(h))
                                .px(px(6.0))
                                .rounded(px(g.control_corner(h)))
                                .cursor_pointer()
                                .text_color(if sel { c.text } else { c.text_secondary }.hsla())
                                .when(sel, |b| b.bg(c.selected.hsla()))
                                .when(!sel, |b| b.hover(|s| s.bg(c.hover_layer.hsla())))
                                .on_click(go(p))
                                .child(label(p.to_string(), body));
                            focus_ring(b, cx).into_any_element()
                        }
                    }),
            )
            .child(
                IconButton::new("prism-page-next", IconName::ChevronRight, "Next page")
                    .size(ControlSize::Small)
                    .disabled(page >= pages)
                    .on_click(go((page + 1).min(pages))),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::page_slots;

    #[test]
    fn pagination_slots() {
        assert_eq!(
            page_slots(1, 5),
            vec![Some(1), Some(2), Some(3), Some(4), Some(5)]
        );
        assert_eq!(
            page_slots(1, 20),
            vec![Some(1), Some(2), Some(3), Some(4), None, Some(20)]
        );
        assert_eq!(
            page_slots(10, 20),
            vec![Some(1), None, Some(9), Some(10), Some(11), None, Some(20)]
        );
        assert_eq!(
            page_slots(20, 20),
            vec![Some(1), None, Some(17), Some(18), Some(19), Some(20)]
        );
    }
}
