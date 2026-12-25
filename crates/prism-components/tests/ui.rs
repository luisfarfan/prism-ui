//! Behavior and accessibility tests: real PRISM components in headless GPUI
//! test windows, driven by simulated clicks and keys.
use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    App, AppContext, Context, ElementId, Entity, Pixels, Render, Role, Size, TestAppContext,
    Window, WindowHandle, base::Root, div, prelude::*, px, size,
};
use prism_components::{
    ActivePrism, AppShell, Button, Checkbox, Chip, Expand, IconName, List, ListRow, Meter, Mosaic,
    Picker, Picture, PillNav, Prism, PrismSettings, Radio, SafeAreaView, SegmentedControl, Slider,
    Stat, StatChart, Status, Surface, Switch, Table, TableColumn, Tabs, Text, Toolbar, confirm,
    navigation::{Sidebar, SidebarItem, SidebarSection, page_slots},
};
use prism_materials::{Material, Placement, SurfaceRole};
use prism_tokens::{ColorMode, Rgba, VisualLanguage};

fn open<V: Render>(
    cx: &mut TestAppContext,
    window_size: Size<Pixels>,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
) -> (WindowHandle<Root>, Entity<V>) {
    let mut content = None;
    let window = cx.open_window(window_size, |window, cx: &mut Context<Root>| {
        let view = build(window, cx);
        content = Some(view.clone());
        Root::new(view, window, cx)
    });
    (window, content.expect("builder ran"))
}

fn init(cx: &mut TestAppContext, language: VisualLanguage) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        Prism::init(
            PrismSettings::default()
                .language(language)
                .color_mode(ColorMode::Light),
            cx,
        );
    });
}

/// A segment of the "view" control.
fn segment(index: usize) -> ElementId {
    (ElementId::from("view"), index.to_string()).into()
}

#[derive(Default)]
struct Controls {
    wifi: bool,
    agree: bool,
    plan: usize,
    view: usize,
    tab: usize,
    clicks: usize,
}

impl Render for Controls {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let e1 = cx.entity().downgrade();
        let e2 = cx.entity().downgrade();
        let e3 = cx.entity().downgrade();
        let e4 = cx.entity().downgrade();
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_2()
            .p_2()
            .child(
                div().flex().child(
                    Switch::new("wifi")
                        .label("Wi-Fi")
                        .checked(self.wifi)
                        .on_change({
                            let e = e1.clone();
                            move |on, _, cx| {
                                e.update(cx, |this, cx| {
                                    this.wifi = on;
                                    cx.notify();
                                })
                                .ok();
                            }
                        }),
                ),
            )
            .child(
                Switch::new("locked")
                    .label("Locked")
                    .disabled(true)
                    .on_change({
                        let e = e1.clone();
                        move |on, _, cx| {
                            e.update(cx, |this, cx| {
                                this.wifi = on;
                                cx.notify();
                            })
                            .ok();
                        }
                    }),
            )
            .child(
                div()
                    .flex()
                    .child(Switch::new("quiet").accessibility_label("Quiet hours")),
            )
            .child(
                Checkbox::new("agree")
                    .label("I agree")
                    .checked(self.agree)
                    .on_change(move |on, _, cx| {
                        e2.update(cx, |this, cx| {
                            this.agree = on;
                            cx.notify();
                        })
                        .ok();
                    }),
            )
            .child(div().flex().gap_2().children((0..3).map(|i| {
                let e = e3.clone();
                Radio::new(("plan", i), ["Free", "Pro", "Team"][i])
                    .position(i, 3)
                    .checked(self.plan == i)
                    .on_select(move |_, cx| {
                        e.update(cx, |this, cx| {
                            this.plan = i;
                            cx.notify();
                        })
                        .ok();
                    })
            })))
            .child(
                SegmentedControl::new("view")
                    .options(["List", "Grid", "Board"])
                    .selected(self.view)
                    .on_select({
                        let e = e4.clone();
                        move |ix, _, cx| {
                            e.update(cx, |this, cx| {
                                this.view = ix;
                                cx.notify();
                            })
                            .ok();
                        }
                    }),
            )
            .child(
                Tabs::new("tabs")
                    .tab("General")
                    .tab("Advanced")
                    .selected(self.tab)
                    .on_select({
                        let e = e4.clone();
                        move |ix, _, cx| {
                            e.update(cx, |this, cx| {
                                this.tab = ix;
                                cx.notify();
                            })
                            .ok();
                        }
                    }),
            )
            .child(Button::new("save", "Save").primary().on_click({
                let e = e4.clone();
                move |_, _, cx| {
                    e.update(cx, |this, cx| {
                        this.clicks += 1;
                        cx.notify();
                    })
                    .ok();
                }
            }))
            .child(Button::new("nope", "Disabled").disabled(true).on_click({
                let e = e4.clone();
                move |_, _, cx| {
                    e.update(cx, |this, cx| {
                        this.clicks += 100;
                        cx.notify();
                    })
                    .ok();
                }
            }))
    }
}

fn controls_window(
    cx: &mut TestAppContext,
    language: VisualLanguage,
) -> (WindowHandle<Root>, Entity<Controls>) {
    init(cx, language);
    open(cx, size(px(640.), px(600.)), |_, cx| {
        cx.new(|_| Controls::default())
    })
}

#[gpui_kit::test]
fn controls_change_state_through_clicks_in_every_language(cx: &mut TestAppContext) {
    for language in VisualLanguage::ALL {
        let (handle, state) = controls_window(cx, language);
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(window.find("wifi").checked(), Some(false), "{language:?}");
            window.click("wifi", cx);
            assert_eq!(window.find("wifi").checked(), Some(true), "{language:?}");

            window.click("agree", cx);
            assert_eq!(window.find("agree").checked(), Some(true), "{language:?}");

            window.click(("plan", 2usize), cx);
            assert_eq!(
                window.find(("plan", 2usize)).checked(),
                Some(true),
                "{language:?}"
            );
            assert_eq!(
                window.find(("plan", 0usize)).checked(),
                Some(false),
                "{language:?}"
            );

            window.click(segment(1), cx);
            window.click("save", cx);
            window.click("nope", cx);
        })
        .unwrap();
        cx.update(|cx| {
            let s = state.read(cx);
            assert!(s.wifi && s.agree, "{language:?}");
            assert_eq!(s.plan, 2, "{language:?}");
            assert_eq!(s.view, 1, "{language:?}");
            assert_eq!(s.clicks, 1, "disabled button must not fire ({language:?})");
        });
    }
}

#[gpui_kit::test]
fn disabled_switch_ignores_clicks_and_reports_disabled(cx: &mut TestAppContext) {
    let (handle, state) = controls_window(cx, VisualLanguage::LiquidGlass);
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let locked = window.find("locked");
        assert_eq!(locked.disabled(), Some(true));
        assert_eq!(locked.label(), Some("Locked"));
        window.click("locked", cx);
        assert_eq!(window.find("locked").checked(), Some(false));
    })
    .unwrap();
    cx.update(|cx| assert!(!state.read(cx).wifi));
}

#[gpui_kit::test]
fn controls_expose_roles_and_accessible_names(cx: &mut TestAppContext) {
    let (handle, _) = controls_window(cx, VisualLanguage::Professional);
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("wifi").role(), Some(Role::Switch));
        assert_eq!(window.find("wifi").label(), Some("Wi-Fi"));
        assert_eq!(window.find("quiet").label(), Some("Quiet hours"));
        // An accessible-only name adds no visible text: the control is just the track.
        assert!(
            window.find("quiet").bounds().size.width
                < window.find("wifi").bounds().size.width - px(20.),
            "accessibility_label must not render visible text"
        );
        assert_eq!(window.find("agree").role(), Some(Role::CheckBox));
        assert_eq!(window.find("save").role(), Some(Role::Button));
        assert_eq!(window.find(segment(0)).role(), Some(Role::RadioButton));
        assert_eq!(window.find(segment(0)).selected(), Some(true));
        assert_eq!(window.find(segment(1)).selected(), Some(false));
        assert_eq!(window.find(segment(0)).checked(), Some(true));
        assert_eq!(window.find("nope").disabled(), Some(true));
    })
    .unwrap();
}

#[gpui_kit::test]
fn keyboard_activates_focused_switch(cx: &mut TestAppContext) {
    let (handle, state) = controls_window(cx, VisualLanguage::Minimal);
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("wifi", cx);
        assert_eq!(window.find("wifi").focused(), Some(true));
        window.press("space", cx);
        assert_eq!(window.find("wifi").checked(), Some(false));
    })
    .unwrap();
    cx.update(|cx| assert!(!state.read(cx).wifi));
}

#[gpui_kit::test]
fn changing_language_retokens_without_losing_state(cx: &mut TestAppContext) {
    let (handle, state) = controls_window(cx, VisualLanguage::LiquidGlass);
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("wifi", cx);
    })
    .unwrap();
    for language in VisualLanguage::ALL {
        cx.update(|cx| Prism::update(cx, |s| s.language = language));
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(window.find("wifi").checked(), Some(true), "{language:?}");
            assert!(window.find("save").bounds().size.height > px(0.));
        })
        .unwrap();
        cx.update(|cx| assert_eq!(cx.prism().language(), language));
    }
    cx.update(|cx| assert!(state.read(cx).wifi));
}

#[gpui_kit::test]
fn control_heights_follow_language_geometry(cx: &mut TestAppContext) {
    let mut heights = Vec::new();
    for language in VisualLanguage::ALL {
        let (handle, _) = controls_window(cx, language);
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            heights.push(window.find("save").bounds().size.height);
        })
        .unwrap();
    }
    // Material Expressive buttons are taller than Professional's dense ones.
    assert!(heights[1] > heights[2], "{heights:?}");
}

#[test]
fn pagination_slots_elide_long_ranges() {
    assert_eq!(page_slots(1, 3), vec![Some(1), Some(2), Some(3)]);
    let slots = page_slots(10, 40);
    assert_eq!(slots.first(), Some(&Some(1)));
    assert_eq!(slots.last(), Some(&Some(40)));
    assert!(slots.contains(&None));
    assert!(slots.contains(&Some(10)));
}

struct Chips {
    removed: bool,
}

impl Render for Chips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity().downgrade();
        div().flex().children((!self.removed).then(|| {
            Chip::new("tag-rust", "Rust").on_remove(move |_, _, cx| {
                this.update(cx, |s, cx| {
                    s.removed = true;
                    cx.notify();
                })
                .ok();
            })
        }))
    }
}

#[gpui_kit::test]
fn chip_remove_is_a_labelled_button(cx: &mut TestAppContext) {
    init(cx, VisualLanguage::LiquidGlass);
    let (handle, state) = open(cx, size(px(400.), px(120.)), |_, cx| {
        cx.new(|_| Chips { removed: false })
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let remove = window.within("tag-rust").find_by_label("Remove Rust");
        assert_eq!(remove.role(), Some(Role::Button));
        window.click(
            gpui_kit::ElementId::from((gpui_kit::ElementId::from("tag-rust"), "remove")),
            cx,
        );
        window.render_frame(cx);
    })
    .unwrap();
    cx.update(|cx| assert!(state.read(cx).removed));
}

struct Blank;

impl Render for Blank {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full()
    }
}

/// Opens a `confirm` dialog in a fresh window; returns how often `on_confirm`
/// ran so far.
fn confirm_window(
    cx: &mut TestAppContext,
    destructive: bool,
) -> (WindowHandle<Root>, Rc<Cell<usize>>) {
    init(cx, VisualLanguage::Professional);
    cx.update(|cx| cx.set_reduce_motion(true));
    let (handle, _) = open(cx, size(px(800.), px(600.)), |_, cx| cx.new(|_| Blank));
    let confirmed = Rc::new(Cell::new(0));
    let count = confirmed.clone();
    cx.update_window(handle.into(), |_, window, cx| {
        confirm(
            window,
            cx,
            "Delete project?",
            "This cannot be undone.",
            "Delete",
            destructive,
            move |_, _| count.set(count.get() + 1),
        );
    })
    .unwrap();
    settle(cx, handle);
    (handle, confirmed)
}

fn settle(cx: &mut TestAppContext, handle: WindowHandle<Root>) {
    cx.run_until_parked();
    for _ in 0..2 {
        cx.update_window(handle.into(), |_, window, cx| window.render_frame(cx))
            .unwrap();
        cx.run_until_parked();
    }
}

fn dialog_open(cx: &mut TestAppContext, handle: WindowHandle<Root>) -> bool {
    cx.update_window(handle.into(), |_, window, _| {
        window.try_find("prism-confirm-ok").is_some()
    })
    .unwrap()
}

#[gpui_kit::test]
fn confirm_dialog_renders_cancel_and_confirm_buttons(cx: &mut TestAppContext) {
    for destructive in [true, false] {
        let (handle, confirmed) = confirm_window(cx, destructive);
        cx.update_window(handle.into(), |_, window, _| {
            let ok = window.find("prism-confirm-ok");
            assert_eq!(ok.role(), Some(Role::Button));
            assert_eq!(ok.label(), Some("Delete"));
            assert!(ok.bounds().size.width > px(0.));
            let cancel = window.find("prism-confirm-cancel");
            assert_eq!(cancel.role(), Some(Role::Button));
            assert_eq!(cancel.label(), Some("Cancel"));
            assert!(cancel.bounds().size.width > px(0.));
        })
        .unwrap();
        assert_eq!(confirmed.get(), 0);
    }
}

#[gpui_kit::test]
fn confirm_button_runs_the_callback_once_and_closes(cx: &mut TestAppContext) {
    let (handle, confirmed) = confirm_window(cx, true);
    cx.update_window(handle.into(), |_, window, cx| {
        window.click("prism-confirm-ok", cx)
    })
    .unwrap();
    settle(cx, handle);
    assert_eq!(confirmed.get(), 1);
    assert!(!dialog_open(cx, handle), "confirming closes the dialog");
}

#[gpui_kit::test]
fn cancel_button_and_escape_close_without_confirming(cx: &mut TestAppContext) {
    let (handle, confirmed) = confirm_window(cx, false);
    cx.update_window(handle.into(), |_, window, cx| {
        window.click("prism-confirm-cancel", cx)
    })
    .unwrap();
    settle(cx, handle);
    assert!(!dialog_open(cx, handle), "Cancel closes the dialog");

    let (handle, escaped) = confirm_window(cx, false);
    assert!(dialog_open(cx, handle));
    cx.update_window(handle.into(), |_, window, cx| window.press("escape", cx))
        .unwrap();
    settle(cx, handle);
    assert!(!dialog_open(cx, handle), "Escape closes the dialog");
    assert_eq!(confirmed.get() + escaped.get(), 0);
}

#[gpui_kit::test]
fn enter_confirms_the_dialog(cx: &mut TestAppContext) {
    let (handle, confirmed) = confirm_window(cx, false);
    assert!(dialog_open(cx, handle));
    cx.update_window(handle.into(), |_, window, cx| window.press("enter", cx))
        .unwrap();
    settle(cx, handle);
    assert_eq!(confirmed.get(), 1);
    assert!(!dialog_open(cx, handle), "Enter closes the dialog");
}

/// Patterns: a list, a picker and a sidebar sharing one selection log.
#[derive(Default)]
struct Patterns {
    row: Option<usize>,
    opened: Option<usize>,
    machine: usize,
    collapsed: bool,
}

impl Render for Patterns {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (select, open, pick) = (
            cx.entity().downgrade(),
            cx.entity().downgrade(),
            cx.entity().downgrade(),
        );
        div()
            .size_full()
            .flex()
            .child(Sidebar::new("side").collapsed(self.collapsed).section(
                SidebarSection::new("Engineering").item(SidebarItem::new(
                    "repos",
                    "Repositories",
                    IconName::Folder,
                )),
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .w(px(320.))
                    .child(
                        Picker::new("machine", "Machine")
                            .options(["This Mac", "Build server"])
                            .selected(self.machine)
                            .on_select(move |i, _, cx| {
                                pick.update(cx, |this, cx| {
                                    this.machine = i;
                                    cx.notify();
                                })
                                .ok();
                            }),
                    )
                    .child(
                        List::new("runs", "Runs")
                            .rows(["one", "two", "three"].map(ListRow::new))
                            .selected(self.row)
                            .on_select(move |i, _, cx| {
                                select
                                    .update(cx, |this, cx| {
                                        this.row = Some(i);
                                        cx.notify();
                                    })
                                    .ok();
                            })
                            .on_open(move |i, _, cx| {
                                open.update(cx, |this, _| this.opened = Some(i)).ok();
                            }),
                    ),
            )
    }
}

#[gpui_kit::test]
fn list_moves_and_opens_with_the_keyboard(cx: &mut TestAppContext) {
    init(cx, VisualLanguage::LiquidGlass);
    let (handle, view) = open(cx, size(px(700.), px(400.)), |_, cx| {
        cx.new(|_| Patterns::default())
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click(("prism-list-row", 1usize), cx);
    })
    .unwrap();
    assert_eq!(view.read_with(cx, |v, _| v.row), Some(1));
    for (key, expected) in [("down", 2), ("down", 2), ("home", 0), ("end", 2), ("up", 1)] {
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            window.press(key, cx);
        })
        .unwrap();
        assert_eq!(view.read_with(cx, |v, _| v.row), Some(expected), "{key}");
    }
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.press("enter", cx);
    })
    .unwrap();
    assert_eq!(view.read_with(cx, |v, _| v.opened), Some(1));
}

#[gpui_kit::test]
fn picker_opens_a_menu_and_reports_the_choice(cx: &mut TestAppContext) {
    init(cx, VisualLanguage::Professional);
    let (handle, view) = open(cx, size(px(700.), px(400.)), |_, cx| {
        cx.new(|_| Patterns::default())
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click((gpui_kit::ElementId::from("machine"), "trigger"), cx);
    })
    .unwrap();
    settle(cx, handle);
    for key in ["down", "down", "enter"] {
        cx.update_window(handle.into(), |_, window, cx| window.press(key, cx))
            .unwrap();
        settle(cx, handle);
    }
    assert_eq!(view.read_with(cx, |v, _| v.machine), 1);
}

#[gpui_kit::test]
fn a_collapsed_sidebar_keeps_accessible_names(cx: &mut TestAppContext) {
    init(cx, VisualLanguage::Minimal);
    let (handle, view) = open(cx, size(px(700.), px(400.)), |_, cx| {
        cx.new(|_| Patterns::default())
    });
    let width = |cx: &mut TestAppContext| {
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            let item = window.find("repos");
            assert_eq!(item.label(), Some("Repositories"));
            item.bounds().size.width
        })
        .unwrap()
    };
    let wide = width(cx);
    view.update(cx, |v, cx| {
        v.collapsed = true;
        cx.notify();
    });
    assert!(width(cx) < wide / 2.);
}

#[derive(Default)]
struct Sections {
    section: usize,
}

impl Render for Sections {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity().downgrade();
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_2()
            .p_2()
            .child(
                div().flex().child(
                    PillNav::new("sections")
                        .items(["Clean", "Apps", "Status"])
                        .selected(self.section)
                        .on_select(move |ix, _, cx| {
                            this.update(cx, |this, cx| {
                                this.section = ix;
                                cx.notify();
                            })
                            .ok();
                        }),
                ),
            )
            .child(
                Stat::new("load", "Load", "42")
                    .unit("%")
                    .chart(StatChart::Area)
                    .chart_status(Status::Warning)
                    .spark([1., 3., 2., 5.]),
            )
            .child(
                Table::new("services", "Services")
                    .dividers(false)
                    .column(TableColumn::new("Service"))
                    .column(TableColumn::new("Load").width(80.))
                    .row([
                        Text::new("media").into_any_element(),
                        Meter::new(0.9).status(Status::Danger).into_any_element(),
                    ])
                    .row([
                        Text::new("ledger").into_any_element(),
                        Meter::new(0.0).into_any_element(),
                    ]),
            )
    }
}

fn pill(index: usize) -> ElementId {
    ("prism-pill", index).into()
}

#[gpui_kit::test]
fn pill_navigation_selects_a_section_in_every_language(cx: &mut TestAppContext) {
    for language in VisualLanguage::ALL {
        init(cx, language);
        let (handle, state) = open(cx, size(px(640.), px(480.)), |_, cx| {
            cx.new(|_| Sections::default())
        });
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(window.find(pill(0)).role(), Some(Role::Tab), "{language:?}");
            assert_eq!(window.find(pill(2)).label(), Some("Status"), "{language:?}");
            assert_eq!(window.find(pill(0)).selected(), Some(true), "{language:?}");
            assert_eq!(window.find(pill(2)).selected(), Some(false), "{language:?}");
            // Every section is as tall as the others, and none is clipped
            // by the window: the pill hugs its items.
            assert_eq!(
                window.find(pill(0)).bounds().size.height,
                window.find(pill(2)).bounds().size.height
            );
            window.click(pill(2), cx);
        })
        .unwrap();
        assert_eq!(state.read_with(cx, |s, _| s.section), 2, "{language:?}");
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(window.find(pill(2)).selected(), Some(true), "{language:?}");
            assert_eq!(window.find(pill(0)).selected(), Some(false), "{language:?}");
        })
        .unwrap();
    }
}

#[gpui_kit::test]
fn an_ambient_tint_turns_the_chrome_opaque(cx: &mut TestAppContext) {
    let chrome = [
        SurfaceRole::Sidebar,
        SurfaceRole::Toolbar,
        SurfaceRole::Inspector,
    ];
    for language in VisualLanguage::ALL {
        init(cx, language);
        cx.update(|cx| {
            Prism::update(cx, |s| s.color_mode = ColorMode::Dark);
            assert_eq!(cx.prism().colors().ambient_glow, None);
            for role in chrome {
                let plain = Surface::new("s", role).resolution(cx);
                assert_eq!(plain.requested, cx.prism().default_material(role));
            }
            Prism::update(cx, |s| s.ambient = Some(Rgba::hex(0xB8860B)));
            let tinted = cx.prism().colors().ambient_glow.is_some();
            // Material Expressive takes its neutrals from the brand.
            assert_eq!(tinted, language != VisualLanguage::MaterialExpressive);
            for role in chrome {
                let surface = Surface::new("s", role).resolution(cx);
                if tinted {
                    assert_eq!(surface.requested, Material::Solid, "{language:?} {role:?}");
                    assert_eq!(
                        surface.realization.fill(),
                        Some(cx.prism().colors().sidebar),
                        "{language:?} {role:?}"
                    );
                }
                // A material asked for by name is kept.
                let glass = Surface::new("s", role)
                    .material(Material::Glass)
                    .resolution(cx);
                assert_eq!(glass.requested, Material::Glass);
            }
            // Chrome floating over the app's own content samples that
            // content, tint included, so it keeps its material wherever the
            // window is composited. Without composition it would sample the
            // desktop, and it turns opaque like anchored chrome.
            let composited = cx.prism().capabilities().window_composition;
            for role in chrome {
                let anchored = Surface::new("s", role)
                    .placement(Placement::Anchored)
                    .resolution(cx);
                let floating = Surface::new("s", role)
                    .placement(Placement::Floating)
                    .resolution(cx);
                let default = cx.prism().default_material(role);
                if tinted {
                    assert_eq!(anchored.requested, Material::Solid, "{language:?} {role:?}");
                    let kept = if composited { default } else { Material::Solid };
                    assert_eq!(floating.requested, kept, "{language:?} {role:?}");
                } else {
                    assert_eq!(anchored.requested, default, "{language:?} {role:?}");
                    assert_eq!(floating.requested, default, "{language:?} {role:?}");
                }
            }
            // Content is not chrome.
            let card = Surface::new("c", SurfaceRole::Card).resolution(cx);
            assert_eq!(
                card.requested,
                cx.prism().default_material(SurfaceRole::Card)
            );
        });
    }
}

/// A shell whose content fills the window, with a marker at the content's
/// origin and another kept inside the safe area.
struct FullBleed;

impl Render for FullBleed {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        AppShell::new()
            .sidebar(Sidebar::new("nav").section(
                SidebarSection::new("Library").item(SidebarItem::new(
                    "home",
                    "Home",
                    IconName::House,
                )),
            ))
            .toolbar(Toolbar::new("bar").title(Text::headline("Home")))
            .full_bleed_content(
                // Buttons, because the test harness finds elements that
                // keep state.
                div()
                    .relative()
                    .size_full()
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .child(Button::new("plane", "Plane")),
                    )
                    .child(SafeAreaView::new(div().child(Button::new("safe", "Safe")))),
            )
    }
}

#[gpui_kit::test]
fn full_bleed_content_runs_beneath_floating_chrome(cx: &mut TestAppContext) {
    for language in VisualLanguage::ALL {
        init(cx, language);
        let (handle, _) = open(cx, size(px(900.), px(600.)), |_, cx| cx.new(|_| FullBleed));
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            // The insets are reported by the chrome during layout and read
            // by the content in the same frame; a second frame proves they
            // are stable.
            window.render_frame(cx);
            let prism = cx.prism();
            let floats = prism.capabilities().window_composition
                && prism.default_material(SurfaceRole::Toolbar) == Material::Glass
                && prism.default_material(SurfaceRole::Sidebar) == Material::Glass;
            let plane = window.find("plane").bounds();
            let safe = window.find("safe").bounds();
            let sidebar = window.find("home").bounds();
            if floats {
                // The content starts at the window's corner, beneath
                // sidebar and toolbar.
                assert_eq!(plane.origin.x, px(0.), "{language:?}");
                assert_eq!(plane.origin.y, px(0.), "{language:?}");
                assert!(safe.origin.y > plane.origin.y, "{language:?}");
            } else {
                // Without glass over content the chrome is docked, as with
                // `.content(..)`, and the content starts where it ends.
                assert_eq!(plane.origin, safe.origin, "{language:?}");
                assert!(plane.origin.y > px(0.), "{language:?}");
            }
            // Either way the safe area clears the sidebar.
            assert!(safe.origin.x >= sidebar.right(), "{language:?}");
        })
        .unwrap();
    }
}

/// A 2 × 2 picture, decoded the way an application's would be.
fn tiny_image(cx: &App) -> std::sync::Arc<gpui_kit::RenderImage> {
    let mut file = b"BM".to_vec();
    file.extend_from_slice(&70u32.to_le_bytes());
    file.extend_from_slice(&[0; 4]);
    file.extend_from_slice(&54u32.to_le_bytes());
    file.extend_from_slice(&40u32.to_le_bytes());
    file.extend_from_slice(&2i32.to_le_bytes());
    file.extend_from_slice(&2i32.to_le_bytes());
    file.extend_from_slice(&1u16.to_le_bytes());
    file.extend_from_slice(&24u16.to_le_bytes());
    file.extend_from_slice(&[0; 24]);
    file.extend_from_slice(&[128; 16]);
    gpui_kit::Image::from_bytes(gpui_kit::ImageFormat::Bmp, file)
        .to_image_data(cx.svg_renderer())
        .expect("a valid bitmap")
}

/// A mosaic whose first picture opens into a view over it.
#[derive(Default)]
struct Album {
    /// Where the open picture grew from, and whether it is still open.
    open: Option<(gpui_kit::Bounds<Pixels>, bool)>,
    closed: usize,
}

impl Render for Album {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let image = tiny_image(cx);
        let this = cx.entity().downgrade();
        let (opened, closed) = (this.clone(), this);
        let open = self.open.map(|(from, open)| {
            let image = image.clone();
            Expand::new("detail", from, open, move |_, _, _| {
                Picture::new("large", image, "The lake, large")
                    .on_open(|_, _, _| {})
                    .size_full()
                    .into_any_element()
            })
            .on_closed(move |_, cx| {
                let _ = closed.update(cx, |album, cx| {
                    album.open = None;
                    album.closed += 1;
                    cx.notify();
                });
            })
        });
        div()
            .relative()
            .size_full()
            .child(
                Mosaic::new("album", 100.0)
                    .gap(0.0)
                    .tile_spanning(
                        2,
                        2,
                        Picture::new("lake", image.clone(), "A lake at dawn")
                            .title("Bled")
                            .on_open(move |from, _, cx| {
                                let _ = opened.update(cx, |album, cx| {
                                    album.open = Some((from, true));
                                    cx.notify();
                                });
                            })
                            .size_full(),
                    )
                    .tile(Picture::new("dunes", image, "Dunes at noon").size_full()),
            )
            .children(open)
    }
}

fn frames(cx: &mut TestAppContext, handle: WindowHandle<Root>, count: usize) {
    for _ in 0..count {
        std::thread::sleep(std::time::Duration::from_millis(20));
        cx.update_window(handle.into(), |_, window, cx| window.render_frame(cx))
            .unwrap();
    }
}

#[gpui_kit::test]
fn a_picture_opens_into_a_view_that_fills_its_parent_and_goes_back(cx: &mut TestAppContext) {
    for reduce_motion in [false, true] {
        cx.update(|cx| {
            gpui_kit::init(cx);
            Prism::init(
                PrismSettings {
                    reduce_motion: Some(reduce_motion),
                    ..PrismSettings::default().language(VisualLanguage::LiquidGlass)
                },
                cx,
            );
        });
        let window_size = size(px(600.), px(400.));
        let (handle, view) = open(cx, window_size, |_, cx| cx.new(|_| Album::default()));
        frames(cx, handle, 2);
        let tile = cx
            .update_window(handle.into(), |_, window, cx| {
                let lake = window.find("lake");
                // A picture that opens is a named button.
                assert_eq!(lake.role(), Some(Role::Button));
                assert_eq!(lake.label(), Some("A lake at dawn"));
                let tile = lake.bounds();
                // Two of the six columns that fit, and two rows of 3:4 cells.
                assert_eq!(tile.size.width, px(200.));
                assert_eq!(tile.size.height, px(150.));
                window.click("lake", cx);
                tile
            })
            .unwrap();
        assert_eq!(
            view.read_with(cx, |album, _| album.open),
            Some((tile, true)),
            "the picture reports where it is"
        );
        // Long enough for any language's spring to settle.
        frames(cx, handle, 60);
        cx.update_window(handle.into(), |_, window, cx| {
            let large = window.find("large").bounds();
            assert_eq!(large.origin, gpui_kit::point(px(0.), px(0.)));
            assert_eq!(large.size, window_size, "reduce motion: {reduce_motion}");
            let _ = cx;
        })
        .unwrap();
        view.update(cx, |album, cx| {
            album.open = album.open.map(|(from, _)| (from, false));
            cx.notify();
        });
        frames(cx, handle, 60);
        assert_eq!(
            view.read_with(cx, |album, _| (album.open, album.closed)),
            (None, 1)
        );
    }
}

struct Level {
    level: Entity<prism_components::kit::SliderState>,
    disabled: bool,
}

impl Render for Level {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(220.)).child(
            Slider::new(&self.level)
                .accessibility_label("Level")
                .disabled(self.disabled),
        )
    }
}

fn level_window(
    cx: &mut TestAppContext,
    language: VisualLanguage,
    disabled: bool,
) -> (
    WindowHandle<Root>,
    Entity<prism_components::kit::SliderState>,
) {
    init(cx, language);
    let (handle, view) = open(cx, size(px(400.), px(200.)), |_, cx| {
        let level = cx.new(|_| prism_components::kit::SliderState::new().default_value(50.));
        cx.new(|_| Level { level, disabled })
    });
    let level = view.read_with(cx, |view, _| view.level.clone());
    (handle, level)
}

#[gpui_kit::test]
fn slider_keeps_its_knob_inside_the_track_and_steps_with_keys(cx: &mut TestAppContext) {
    for language in VisualLanguage::ALL {
        let (handle, level) = level_window(cx, language, false);
        let mut vcx = gpui_kit::VisualTestContext::from_window(handle.into(), cx);
        vcx.update(|window, cx| window.render_frame(cx));
        let knob = vcx.update(|_, cx| cx.prism().tokens().geometry.slider_knob_width);
        // The value is mapped over the track less one knob: its ends are
        // half a knob inside the slider's own.
        let at = |share: f32| gpui_kit::point(px(knob / 2.0 + (220.0 - knob) * share), px(12.));
        vcx.simulate_click(at(0.25), gpui_kit::Modifiers::default());
        vcx.update(|_, cx| assert_eq!(level.read(cx).value().end(), 25., "{language:?}"));
        vcx.simulate_click(at(1.0), gpui_kit::Modifiers::default());
        vcx.update(|_, cx| assert_eq!(level.read(cx).value().end(), 100., "{language:?}"));
        // The click focused it; keys step it.
        vcx.simulate_keystrokes("left left home right");
        vcx.update(|_, cx| assert_eq!(level.read(cx).value().end(), 1., "{language:?}"));
    }
}

#[gpui_kit::test]
fn disabled_slider_takes_no_value(cx: &mut TestAppContext) {
    let (handle, level) = level_window(cx, VisualLanguage::LiquidGlass, true);
    let mut vcx = gpui_kit::VisualTestContext::from_window(handle.into(), cx);
    vcx.update(|window, cx| window.render_frame(cx));
    vcx.simulate_click(
        gpui_kit::point(px(60.), px(12.)),
        gpui_kit::Modifiers::default(),
    );
    vcx.simulate_keystrokes("right end");
    vcx.update(|_, cx| assert_eq!(level.read(cx).value().end(), 50.));
}
