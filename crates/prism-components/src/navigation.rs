//! Navigation: sidebars, toolbars, tabs, breadcrumbs and pagination.

use std::rc::Rc;

use gpui_kit::base;
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled, Window,
    div, prelude::FluentBuilder as _, px,
};
use prism_materials::{Material, SurfaceRole};
use prism_tokens::{Rgba, VisualLanguage};

use crate::controls::{ButtonVariant, ControlSize, IconButton, focus_ring};
use crate::icon::{Icon, IconName};
use crate::surface::Surface;
use crate::theme::{ActivePrism, ToHsla};

type Handler = crate::controls::ClickHandler;

/// Height reserved at the top of a sidebar for the macOS window controls
/// when the title bar is transparent.
pub const TRAFFIC_LIGHT_INSET: f32 = 40.0;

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
    sections: Vec<SidebarSection>,
    reserve_titlebar: bool,
}

impl Sidebar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            width: 240.0,
            material: None,
            header: None,
            footer: None,
            sections: vec![],
            reserve_titlebar: cfg!(target_os = "macos"),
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
    pub fn section(mut self, section: SidebarSection) -> Self {
        self.sections.push(section);
        self
    }
    /// Reserve room for the macOS window controls (default on macOS).
    pub fn reserve_titlebar(mut self, reserve: bool) -> Self {
        self.reserve_titlebar = reserve;
        self
    }
}

impl RenderOnce for Sidebar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let prism = cx.prism();
        let g = prism.tokens().geometry;
        let inset = g.sidebar_inset;
        let mut surface = Surface::new(self.id.clone(), SurfaceRole::Sidebar);
        if let Some(m) = self.material {
            surface = surface.material(m);
        }
        let border =
            inset == 0.0 && !matches!(prism.language(), VisualLanguage::MaterialExpressive);
        let c = *prism.colors();
        div()
            .h_full()
            .flex_shrink_0()
            .w(px(self.width + inset * 2.0))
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
                    .when_some(self.header, |s, h| {
                        s.child(div().px(px(14.0)).pb(px(8.0)).child(h))
                    })
                    .child(
                        div()
                            .id((self.id.clone(), "scroll"))
                            .flex_1()
                            .overflow_y_scroll()
                            .px(px(8.0))
                            .pb(px(8.0))
                            .flex()
                            .flex_col()
                            .gap(px(14.0))
                            .children(self.sections),
                    )
                    .when_some(self.footer, |s, f| s.child(div().p(px(10.0)).child(f))),
            )
    }
}

/// A titled group of sidebar items.
#[derive(IntoElement)]
pub struct SidebarSection {
    title: Option<SharedString>,
    items: Vec<SidebarItem>,
}

impl SidebarSection {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: Some(title.into()),
            items: vec![],
        }
    }
    pub fn untitled() -> Self {
        Self {
            title: None,
            items: vec![],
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
}

impl RenderOnce for SidebarSection {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = *cx.prism().colors();
        let ty = cx.prism().tokens().typography.caption;
        let count = self.items.len();
        div()
            .flex()
            .flex_col()
            .gap(px(1.0))
            .when_some(self.title, |d, t| {
                d.child(
                    div()
                        .px(px(8.0))
                        .pb(px(4.0))
                        .text_size(px(ty.size))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(c.text_tertiary.hsla())
                        .child(t),
                )
            })
            .children(
                self.items
                    .into_iter()
                    .enumerate()
                    .map(move |(i, item)| item.position(i + 1, count)),
            )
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
}

impl RenderOnce for SidebarItem {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let prism = cx.prism();
        let c = *prism.colors();
        let g = prism.tokens().geometry;
        let language = prism.language();
        let h = g.row_height;
        let (sel_bg, sel_fg, icon_fg) = match language {
            VisualLanguage::MaterialExpressive => (c.accent_subtle, c.accent_text, c.accent_text),
            VisualLanguage::LiquidGlass => (c.text.with_alpha(0.1), c.text, c.accent),
            _ => (c.selection, c.text, c.accent_text),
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
            .justify_start()
            .w_full()
            .h(px(h))
            .px(px(8.0))
            .gap(px(8.0))
            .rounded(px(radius))
            .text_color(if self.selected { sel_fg } else { c.text }.hsla())
            .when(self.selected, |b| {
                b.bg(sel_bg.hsla()).font_weight(FontWeight::MEDIUM)
            })
            .when(!self.selected, |b| b.hover(|s| s.bg(c.hover_layer.hsla())))
            .cursor_pointer()
            .when_some(on_click, |b, f| b.on_click(move |e, w, cx| f(e, w, cx)))
            .when_some(self.icon, |b, i| {
                b.child(Icon::new(i).size(16.0).color(if self.selected {
                    icon_fg
                } else {
                    c.text_secondary
                }))
            })
            .child(div().flex_1().truncate().child(self.label))
            .when_some(self.badge, |b, badge| {
                b.child(
                    div()
                        .text_size(px(prism.tokens().typography.caption.size))
                        .text_color(c.text_tertiary.hsla())
                        .child(badge),
                )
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
}

impl Toolbar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            leading: vec![],
            title: None,
            trailing: vec![],
            draggable: true,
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
}

impl RenderOnce for Toolbar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let g = cx.prism().tokens().geometry;
        let h = (g.control_md + 16.0).max(44.0);
        let bar = div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(8.0))
            .h(px(h))
            .px(px(12.0))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .children(self.leading),
            )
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
                    .items_center()
                    .gap(px(6.0))
                    .children(self.trailing),
            );
        if self.draggable {
            crate::shell::drag_region(self.id, bar, window, cx).into_any_element()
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
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let g = cx.prism().tokens().geometry;
        let h = g.control_md + 4.0;
        let glass = cx.prism().language() == VisualLanguage::LiquidGlass;
        let surface = Surface::new(self.id, SurfaceRole::Toolbar).radius(h / 2.0);
        let surface = if glass {
            surface.material(Material::Glass)
        } else {
            surface
                .material(Material::Solid)
                .backing(cx.prism().colors().background)
        };
        surface
            .flex()
            .items_center()
            .h(px(h))
            .px(px(2.0))
            .gap(px(2.0))
            .when(!glass, |s| s.bg(cx.prism().colors().control.hsla()))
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
        let count = self.tabs.len();
        let selected = self.selected;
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
                            .font_weight(if is_sel {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::MEDIUM
                            })
                            .cursor_pointer()
                            .when(!underline, |b| {
                                b.rounded(px(h / 2.0))
                                    .when(is_sel, |b| b.bg(c.control.hsla()))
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
                            .child(label)
                            .when_some(badge, |b, n| {
                                b.child(
                                    div()
                                        .px(px(6.0))
                                        .rounded_full()
                                        .bg(c.control.hsla())
                                        .text_size(px(caption))
                                        .text_color(c.text_secondary.hsla())
                                        .child(n),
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
                        let _ = count;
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
                    div()
                        .text_color(c.text.hsla())
                        .font_weight(FontWeight::MEDIUM)
                        .child(crumb)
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
                    .child(crumb);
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
                                .text_color(if sel { c.on_accent } else { c.text }.hsla())
                                .when(sel, |b| b.bg(c.accent.hsla()))
                                .when(!sel, |b| b.hover(|s| s.bg(c.hover_layer.hsla())))
                                .on_click(go(p))
                                .child(p.to_string());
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

#[allow(dead_code)]
fn _assert_variants(_: ButtonVariant, _: Rgba) {}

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
