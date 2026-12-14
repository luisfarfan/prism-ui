//! Choices and settings: menus on buttons, pickers and settings groups.

use std::rc::Rc;

use gpui_kit::base;
use gpui_kit::component::menu::{DropdownMenu, PopupMenu, PopupMenuItem};
use gpui_kit::{
    AnyElement, App, Context, Div, ElementId, InteractiveElement, Interactivity, IntoElement,
    ParentElement, RenderOnce, SharedString, Stateful, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use prism_materials::{Material, SurfaceRole};

use crate::controls::{Button, ControlSize, IconButton, OnValue, focus_ring};
use crate::icon::{Icon, IconName};
use crate::surface::Surface;
use crate::text::{Text, TextRole, Tone, label};
use crate::theme::{ActivePrism, ToHsla};

type BuildMenu = Rc<dyn Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu>;
type Trigger = Box<dyn FnOnce(bool, &mut Window, &mut App) -> AnyElement>;

/// What Kit's dropdown opens from: any PRISM control that can look pressed
/// while its menu is open.
#[derive(IntoElement)]
struct MenuTrigger {
    base: Stateful<Div>,
    open: bool,
    render: Trigger,
}

impl MenuTrigger {
    fn new(
        id: ElementId,
        render: impl FnOnce(bool, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            base: div().id(id),
            open: false,
            render: Box::new(render),
        }
    }
}

impl Styled for MenuTrigger {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl InteractiveElement for MenuTrigger {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

impl base::Selectable for MenuTrigger {
    fn selected(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
    fn is_selected(&self) -> bool {
        self.open
    }
}

impl DropdownMenu for MenuTrigger {}

impl RenderOnce for MenuTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let content = (self.render)(self.open, window, cx);
        self.base.child(content)
    }
}

/// A button that opens a menu.
///
/// ```ignore
/// MenuButton::new("more", IconButton::new("more-button", IconName::Ellipsis, "More"), |menu, _, _| {
///     menu.item(PopupMenuItem::new("Duplicate").on_click(...))
/// })
/// ```
#[derive(IntoElement)]
pub struct MenuButton {
    id: ElementId,
    button: Button,
    build: BuildMenu,
}

impl MenuButton {
    pub fn new(
        id: impl Into<ElementId>,
        button: impl Into<Button>,
        build: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            button: button.into(),
            build: Rc::new(build),
        }
    }
}

impl RenderOnce for MenuButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let button = self.button;
        let build = self.build;
        MenuTrigger::new(self.id, move |open, _, _| {
            button.selected(open).into_any_element()
        })
        .dropdown_menu(move |menu, window, cx| build(menu, window, cx))
    }
}

/// Gives a GPUI Kit field (a text input, a select) the height and the text
/// size of PRISM's controls, so a field, a picker and a button on one row
/// agree in every language and density.
///
/// ```ignore
/// control_sized(Input::new(&self.name), ControlSize::Medium, cx)
/// ```
pub fn control_sized<E: Styled>(control: E, size: ControlSize, cx: &App) -> E {
    control
        .h(px(size.height(cx)))
        .text_size(px(size.text_size(cx)))
}

/// A GPUI Kit select that looks like PRISM's [`Picker`]: its size, and the
/// up-and-down chevrons macOS gives a pop-up button. Use it where the options
/// need Kit's search or a typed delegate; otherwise use `Picker`.
///
/// ```ignore
/// Field::new("Provider", select(&self.provider, ControlSize::Medium, cx))
/// ```
pub fn select<D: gpui_kit::component::select::SelectDelegate + 'static>(
    state: &gpui_kit::Entity<gpui_kit::component::select::SelectState<D>>,
    size: ControlSize,
    cx: &App,
) -> gpui_kit::component::select::Select<D> {
    control_sized(
        gpui_kit::component::select::Select::new(state).icon(IconName::ChevronsUpDown),
        size,
        cx,
    )
}

/// One choice among several, shown as its current value: the control for a
/// global context (organization, machine, environment) or a setting with
/// more options than a segmented control holds. Do not use chips for this;
/// chips are filters that combine.
///
/// ```ignore
/// Picker::new("machine", "Machine").options(names).selected(0).on_select(...)
/// ```
#[derive(IntoElement)]
pub struct Picker {
    id: ElementId,
    name: SharedString,
    options: Vec<SharedString>,
    selected: Option<usize>,
    size: ControlSize,
    show_name: bool,
    on_select: Option<OnValue<usize>>,
}

impl Picker {
    /// `name` says what is being chosen: it is the accessible name, shown
    /// before the value unless [`Picker::value_only`].
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            options: vec![],
            selected: None,
            size: ControlSize::Medium,
            show_name: true,
            on_select: None,
        }
    }
    pub fn options<S: Into<SharedString>>(mut self, options: impl IntoIterator<Item = S>) -> Self {
        self.options.extend(options.into_iter().map(Into::into));
        self
    }
    pub fn selected(mut self, index: impl Into<Option<usize>>) -> Self {
        self.selected = index.into();
        self
    }
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }
    /// Shows only the value, where a label next to the picker names it.
    pub fn value_only(mut self) -> Self {
        self.show_name = false;
        self
    }
    pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Picker {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.prism().tokens();
        let (c, g) = (tokens.colors, tokens.geometry);
        let text = match self.size {
            ControlSize::Small => tokens.typography.callout.size,
            _ => tokens.typography.body.size,
        };
        let height = self.size.height(cx);
        let value = self
            .selected
            .and_then(|i| self.options.get(i).cloned())
            .unwrap_or_else(|| "Choose…".into());
        let (name, show_name) = (self.name, self.show_name);
        let trigger_id: ElementId = (self.id.clone(), "trigger").into();
        let (options, selected, on_select) = (self.options, self.selected, self.on_select);
        MenuTrigger::new(self.id, move |open, _, cx| {
            let trigger = base::Button::new(trigger_id)
                .accessibility_label(SharedString::from(format!("{name}: {value}")))
                .h(px(height))
                .pl(px(10.0))
                .pr(px(6.0))
                .gap(px(6.0))
                .rounded(px(g.control_corner(height)))
                .bg(if open { c.control_pressed } else { c.control }.hsla())
                .hover(|s| s.bg(c.control_hover.hsla()))
                .cursor_pointer()
                .text_size(px(text))
                .font_weight(gpui_kit::FontWeight::MEDIUM)
                .when(show_name, |b| {
                    b.child(label(name, text).text_color(c.text_secondary.hsla()))
                })
                .child(label(value, text).text_color(c.text.hsla()))
                .child(
                    Icon::new(IconName::ChevronsUpDown)
                        .size(text)
                        .color(c.text_tertiary),
                );
            focus_ring(trigger, cx).into_any_element()
        })
        .dropdown_menu(move |menu, _, _| {
            options.iter().enumerate().fold(menu, |menu, (i, option)| {
                let on_select = on_select.clone();
                menu.item(
                    PopupMenuItem::new(option.clone())
                        .checked(selected == Some(i))
                        .on_click(move |_, window, cx| {
                            if let Some(f) = &on_select {
                                f(i, window, cx);
                            }
                        }),
                )
            })
        })
    }
}

/// A group of settings: a title, then rows in one surface with inset
/// hairlines, as in System Settings.
#[derive(IntoElement)]
pub struct SettingsGroup {
    id: ElementId,
    title: Option<SharedString>,
    footer: Option<SharedString>,
    rows: Vec<SettingsRow>,
}

impl SettingsGroup {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: Some(title.into()),
            footer: None,
            rows: vec![],
        }
    }
    /// Explains the whole group, below it.
    pub fn footer(mut self, text: impl Into<SharedString>) -> Self {
        self.footer = Some(text.into());
        self
    }
    pub fn row(mut self, row: SettingsRow) -> Self {
        self.rows.push(row);
        self
    }
}

/// One setting: what it does, and its control at the trailing edge.
pub struct SettingsRow {
    label: SharedString,
    description: Option<SharedString>,
    control: AnyElement,
}

impl SettingsRow {
    pub fn new(label: impl Into<SharedString>, control: impl IntoElement) -> Self {
        Self {
            label: label.into(),
            description: None,
            control: control.into_any_element(),
        }
    }
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }
}

impl RenderOnce for SettingsGroup {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.prism().tokens();
        let (c, space) = (tokens.colors, tokens.spacing);
        let inset = space.lg;
        let rows = self.rows.into_iter().enumerate().map(move |(i, row)| {
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(space.xl))
                .mx(px(inset))
                .min_h(px(space.lg * 2.0 + 12.0))
                .py(px(space.sm))
                .when(i > 0, |d| d.border_t_1().border_color(c.separator.hsla()))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .gap(px(1.0))
                        .child(Text::new(row.label))
                        .when_some(row.description, |d, text| {
                            d.child(
                                Text::new(text)
                                    .role(TextRole::Subheadline)
                                    .tone(Tone::Secondary),
                            )
                        }),
                )
                .child(div().flex_shrink_0().child(row.control))
        });
        div()
            .flex()
            .flex_col()
            .w_full()
            .gap(px(space.sm))
            // On the page's edge, like a `Section` title of the same level.
            .when_some(self.title, |d, title| {
                d.child(Text::new(title).role(TextRole::Headline))
            })
            .child(
                Surface::new(self.id, SurfaceRole::Card)
                    .material(Material::Solid)
                    .w_full()
                    .children(rows),
            )
            .when_some(self.footer, |d, text| {
                d.child(
                    div().px(px(inset)).child(
                        Text::new(text)
                            .role(TextRole::Footnote)
                            .tone(Tone::Secondary),
                    ),
                )
            })
    }
}

/// An overflow button ("…") with a menu.
pub fn more_menu(
    id: impl Into<ElementId>,
    build: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
) -> MenuButton {
    MenuButton::new(
        id,
        IconButton::new("prism-more", IconName::Ellipsis, "More actions"),
        build,
    )
}
