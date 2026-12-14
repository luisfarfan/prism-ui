//! Native pages: the overlay host (real glass over app content in child
//! windows) and the refraction lab (glass over scrolling in-window content).

use prism_ui::gpui::{
    AnyElement, AnyView, App, AppContext as _, Bounds, ClickEvent, Context, Entity, IntoElement,
    ParentElement, Render, SharedString, StatefulInteractiveElement as _, Styled, WeakEntity,
    Window, div, point, px, size,
};
use prism_ui::kit::{Input, InputState};
use prism_ui::materials::{Placement, Strategy};
use prism_ui::overlay_host;
use prism_ui::prelude::*;

use crate::app::{Gallery, Page};
use crate::story::{heading, kv, page, row, stack, story};

/// The anchor for an overlay opened from a click: the pointer, or the window
/// center for keyboard activation (which reports no position).
fn anchor_of(event: &ClickEvent) -> (Bounds<prism_ui::gpui::Pixels>, Side) {
    let p = event.position();
    if p == point(px(0.), px(0.)) {
        (Bounds::default(), Side::Center)
    } else {
        (Bounds::new(p, size(px(1.), px(1.))), Side::Below)
    }
}

fn open(
    g: &mut Gallery,
    options: OverlayOptions,
    window: &mut Window,
    cx: &mut Context<Gallery>,
    content: impl FnOnce(&mut Window, &mut App) -> AnyView + 'static,
) {
    if let Some(previous) = g.overlay.take() {
        previous.close(cx);
    }
    match NativeOverlay::open(options, window, cx, content) {
        Ok(overlay) => g.overlay = Some(overlay),
        Err(error) => toast(
            window,
            cx,
            Status::Warning,
            "Native overlays unavailable",
            Some(format!("{error:#}").into()),
        ),
    }
}

type Anchor = Bounds<prism_ui::gpui::Pixels>;

fn open_popover(
    g: &mut Gallery,
    anchor: Anchor,
    side: Side,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) {
    let options = OverlayOptions::new(SurfaceRole::Popover, anchor, size(px(340.), px(190.)))
        .side(side)
        .title("Rename environment");
    open(g, options, window, cx, |window, cx| {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("production-eu"));
        cx.new(|_| PopoverContent { input }).into()
    });
}

fn open_menu(
    g: &mut Gallery,
    anchor: Anchor,
    side: Side,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) {
    let options = OverlayOptions::new(SurfaceRole::Menu, anchor, size(px(220.), px(172.)))
        .side(side)
        .title("Actions");
    let gallery = cx.entity().downgrade();
    open(g, options, window, cx, move |_, cx| {
        cx.new(|_| MenuContent { gallery }).into()
    });
}

fn open_palette(g: &mut Gallery, window: &mut Window, cx: &mut Context<Gallery>) {
    let options = OverlayOptions::new(
        SurfaceRole::Popover,
        Bounds::default(),
        size(px(520.), px(380.)),
    )
    .side(Side::Center)
    .title("Command palette");
    let gallery = cx.entity().downgrade();
    open(g, options, window, cx, move |window, cx| {
        let query = cx.new(|cx| InputState::new(window, cx).placeholder("Go to page…"));
        cx.new(|cx| {
            cx.observe(&query, |_, _, cx| cx.notify()).detach();
            PaletteContent { gallery, query }
        })
        .into()
    });
}

/// Opens the HUD; with `auto_close` it dismisses itself after that delay.
fn open_hud(
    g: &mut Gallery,
    auto_close: Option<std::time::Duration>,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) {
    let options = OverlayOptions::new(
        SurfaceRole::Hud,
        Bounds::default(),
        size(px(220.), px(140.)),
    )
    .side(Side::Center);
    open(g, options, window, cx, |_, cx| {
        cx.new(|_| HudContent).into()
    });
    if let Some(delay) = auto_close {
        cx.spawn(async move |g, cx| {
            cx.background_executor().timer(delay).await;
            let _ = g.update(cx, |g, cx| {
                if let Some(o) = g.overlay.take() {
                    o.close(cx);
                }
            });
        })
        .detach();
    }
}

fn open_tooltip(
    g: &mut Gallery,
    anchor: Anchor,
    side: Side,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) {
    let options =
        OverlayOptions::new(SurfaceRole::Tooltip, anchor, size(px(300.), px(34.))).side(side);
    open(g, options, window, cx, |_, cx| {
        cx.new(|_| TooltipContent).into()
    });
}

/// Opens one overlay by name (`popover`, `menu`, `palette`, `hud`,
/// `tooltip`) anchored at a fixed point of the window. Used by the
/// `--demo-overlay` flag so evidence can be captured without input
/// automation.
pub fn open_demo_overlay(
    kind: &str,
    g: &mut Gallery,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) {
    let anchor = Bounds::new(point(px(560.), px(330.)), size(px(1.), px(1.)));
    match kind {
        "popover" => open_popover(g, anchor, Side::Below, window, cx),
        "menu" => open_menu(g, anchor, Side::Below, window, cx),
        "palette" => open_palette(g, window, cx),
        "hud" => open_hud(g, None, window, cx),
        "tooltip" => open_tooltip(g, anchor, Side::Below, window, cx),
        other => eprintln!("unknown --demo-overlay {other}; use popover|menu|palette|hud|tooltip"),
    }
}

// ---------------------------------------------------------------- contents

struct PopoverContent {
    input: Entity<InputState>,
}

impl Render for PopoverContent {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        stack(10.)
            .p(px(16.))
            .size_full()
            .child(Text::new("Rename environment").role(TextRole::Headline))
            .child(Text::secondary(
                "A native material in a child window (Liquid Glass on macOS 26+, vibrancy before): it samples the Gallery beneath it.",
            ))
            .child(Input::new(&self.input))
            .child(
                row()
                    .justify_end()
                    .child(
                        Button::new("pop-cancel", "Cancel")
                            .ghost()
                            .on_click(|_, window, cx| overlay_host::dismiss(window, cx)),
                    )
                    .child(
                        Button::new("pop-save", "Save")
                            .primary()
                            .on_click(|_, window, cx| overlay_host::dismiss(window, cx)),
                    ),
            )
    }
}

struct MenuContent {
    gallery: WeakEntity<Gallery>,
}

impl Render for MenuContent {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let items = [
            (IconName::Copy, "Duplicate", "⌘D"),
            (IconName::Pencil, "Rename…", "↩"),
            (IconName::Share2, "Share…", "⇧⌘S"),
            (IconName::Archive, "Archive", ""),
            (IconName::Trash, "Delete", "⌫"),
        ];
        stack(2.)
            .p(px(6.))
            .size_full()
            .children(items.into_iter().map(|(icon, label, key)| {
                let gallery = self.gallery.clone();
                div()
                    .id(SharedString::from(format!("menu-{label}")))
                    .role(gpui_kit::Role::MenuItem)
                    .aria_label(label)
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .px(px(10.))
                    .py(px(6.))
                    .rounded(px(6.))
                    .cursor_pointer()
                    .hover(|s| s.bg(gpui_kit::hsla(0., 0., 0.5, 0.18)))
                    .child(Icon::new(icon).size(14.))
                    .child(div().flex_1().child(Text::new(label)))
                    .child(Text::secondary(key))
                    .on_click(move |_, window, cx| {
                        let _ = gallery.update(cx, |g, cx| {
                            g.last_menu_choice = Some(label.into());
                            cx.notify();
                        });
                        overlay_host::dismiss(window, cx);
                    })
            }))
    }
}

struct PaletteContent {
    gallery: WeakEntity<Gallery>,
    query: Entity<InputState>,
}

impl Render for PaletteContent {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let q = self.query.read(cx).value().to_lowercase();
        let matches: Vec<Page> = Page::all()
            .filter(|p| q.is_empty() || p.title().to_lowercase().contains(&q))
            .take(8)
            .collect();
        stack(8.)
            .p(px(12.))
            .size_full()
            .child(Input::new(&self.query))
            .children(matches.into_iter().map(|p| {
                let gallery = self.gallery.clone();
                div()
                    .id(SharedString::from(format!("palette-{}", p.slug())))
                    .role(gpui_kit::Role::Button)
                    .aria_label(p.title())
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .px(px(10.))
                    .py(px(7.))
                    .rounded(px(8.))
                    .cursor_pointer()
                    .hover(|s| s.bg(gpui_kit::hsla(0., 0., 0.5, 0.18)))
                    .child(Icon::new(p.icon()).size(14.))
                    .child(Text::new(p.title()))
                    .on_click(move |_, window, cx| {
                        let _ = gallery.update(cx, |g, cx| {
                            g.page = p;
                            cx.notify();
                        });
                        overlay_host::dismiss(window, cx);
                    })
            }))
    }
}

struct HudContent;

impl Render for HudContent {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        stack(8.)
            .size_full()
            .items_center()
            .justify_center()
            .child(Icon::new(IconName::CircleCheck).size(32.))
            .child(Text::new("Copied to clipboard").role(TextRole::Headline))
    }
}

struct TooltipContent;

impl Render for TooltipContent {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .px(px(10.))
            .child(Text::new("Native tooltip — glass over app content").role(TextRole::Footnote))
    }
}

// ---------------------------------------------------------------- pages

pub fn native_overlays(g: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let supported = NativeOverlay::supported(cx);
    let status = if supported {
        "Available: each overlay is a borderless child window (WindowKind::PopUp) hosting NSGlassEffectView, so the glass samples the Gallery's own pixels."
    } else {
        "Unavailable on this platform: use GPUI Kit's in-window popovers and dialogs (emulated material)."
    };
    let choice = g
        .last_menu_choice
        .clone()
        .unwrap_or_else(|| "nothing yet".into());
    page(
        "Native Overlays",
        "Popovers, menus, palettes, HUDs and tooltips hosted in their own native child window. Unlike in-window overlays, their native material (Liquid Glass on macOS 26+, vibrancy before) samples the app content beneath them. Escape or a click outside closes them; keyboard focus returns to where it was.",
        vec![
            Banner::new(
                if supported {
                    Status::Success
                } else {
                    Status::Warning
                },
                status,
            )
            .into_any_element(),
            story(
                "native-popover",
                "Popover with text input",
                "Takes keyboard focus (IME works in the field); Escape or Cancel restores focus to the Gallery.",
                row().child(
                    Button::new("open-native-popover", "Open popover")
                        .primary()
                        .on_click(cx.listener(|g, e: &ClickEvent, window, cx| {
                            let (anchor, side) = anchor_of(e);
                            open_popover(g, anchor, side, window, cx);
                        })),
                ),
                r#"NativeOverlay::open(
    OverlayOptions::new(SurfaceRole::Popover, anchor, size(px(340.), px(190.))),
    window, cx,
    |window, cx| cx.new(|cx| MyPopover::new(window, cx)).into(),
)?;"#,
                cx,
            ),
            story(
                "native-menu",
                "Context menu",
                "Click an item: the overlay closes and the choice reaches the Gallery.",
                row()
                    .child(
                        Button::new("open-native-menu", "Open menu").on_click(cx.listener(
                            |g, e: &ClickEvent, window, cx| {
                                let (anchor, side) = anchor_of(e);
                                open_menu(g, anchor, side, window, cx);
                            },
                        )),
                    )
                    .child(Text::secondary(format!("Last choice: {choice}"))),
                r#"OverlayOptions::new(SurfaceRole::Menu, anchor, size(px(220.), px(172.)))"#,
                cx,
            ),
            story(
                "native-palette",
                "Command palette",
                "Centered over the window; type to filter pages, click to navigate.",
                row().child(Button::new("open-native-palette", "Open palette").on_click(
                    cx.listener(|g, _: &ClickEvent, window, cx| open_palette(g, window, cx)),
                )),
                r#"OverlayOptions::new(role, Bounds::default(), size).side(Side::Center)"#,
                cx,
            ),
            story(
                "native-hud",
                "HUD and tooltip",
                "Passive overlays: they never take focus. The HUD closes itself after 1.5 s.",
                row()
                    .child(
                        Button::new("open-native-hud", "Show HUD").on_click(cx.listener(
                            |g, _: &ClickEvent, window, cx| {
                                open_hud(
                                    g,
                                    Some(std::time::Duration::from_millis(1500)),
                                    window,
                                    cx,
                                )
                            },
                        )),
                    )
                    .child(
                        Button::new("open-native-tooltip", "Show tooltip")
                            .ghost()
                            .on_click(cx.listener(|g, e: &ClickEvent, window, cx| {
                                let (anchor, side) = anchor_of(e);
                                open_tooltip(g, anchor, side, window, cx);
                            })),
                    ),
                r#"OverlayOptions::new(SurfaceRole::Hud, Bounds::default(), size).side(Side::Center)"#,
                cx,
            ),
        ],
    )
}

fn stripe(i: usize) -> AnyElement {
    let hues = [0.0, 0.07, 0.14, 0.3, 0.48, 0.58, 0.7, 0.82, 0.92];
    div()
        .h(px(72.))
        .w_full()
        .flex()
        .items_center()
        .px(px(28.))
        .bg(gpui_kit::hsla(hues[i % hues.len()], 0.72, 0.56, 1.0))
        .text_color(gpui_kit::white())
        .text_size(px(22.))
        .font_weight(gpui_kit::FontWeight::BOLD)
        .child(format!("Row {i} · in-window GPUI content"))
        .into_any_element()
}

/// A labelled column of the strategy comparison.
fn strategy_panel(strategy: Strategy, cx: &Context<Gallery>) -> AnyElement {
    let caps = cx.prism().capabilities().clone();
    let (available, detail) = match strategy.availability(&caps) {
        Ok(()) => (
            true,
            match strategy {
                Strategy::NativeGlass => {
                    "NSGlassEffectView (Liquid Glass, macOS 26+) or NSVisualEffectView vibrancy (native, not Liquid Glass), through public AppKit API.".to_string()
                }
                _ => "GPUI-painted translucent or solid fill; runs everywhere.".to_string(),
            },
        ),
        Err(why) => (false, why.to_string()),
    };
    Card::new(SharedString::from(format!("strategy-{}", strategy.name())))
        .flex_1()
        .min_w_0()
        .child(
            row()
                .child(Text::new(strategy.name()).role(TextRole::Headline))
                .child(
                    Badge::new(if available {
                        "available"
                    } else {
                        "unavailable"
                    })
                    .status(if available {
                        Status::Success
                    } else {
                        Status::Warning
                    }),
                ),
        )
        .child(Text::secondary(detail))
        .into_any_element()
}

pub fn refraction(g: &mut Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    if g.refraction_auto {
        let max = g.refraction_scroll.max_offset().y;
        let mut y = g.refraction_scroll.offset().y - px(1.5);
        if y < -max {
            y = px(0.);
        }
        g.refraction_scroll.set_offset(point(px(0.), y));
        window.request_animation_frame();
    }
    let toolbar = Surface::new("refraction-toolbar", SurfaceRole::Toolbar)
        .placement(Placement::Floating)
        .material(Material::Glass)
        .radius(cx.prism().tokens().geometry.popover_radius);
    let resolution = toolbar.resolution(cx);
    let label = format!(
        "{} · {} · samples {}",
        resolution.realization.label(),
        resolution.reason.explain(),
        resolution
            .realization
            .samples()
            .map(|s| s.name())
            .unwrap_or("nothing (GPUI fill)")
    );
    let auto = g.refraction_auto;
    div()
        .size_full()
        .relative()
        .child(
            div()
                .id("refraction-content")
                .size_full()
                .overflow_y_scroll()
                .track_scroll(&g.refraction_scroll)
                .children((0..80).map(stripe)),
        )
        .child(
            div()
                .absolute()
                .top(px(16.))
                .left(px(24.))
                .right(px(24.))
                .child(
                    toolbar
                        .h(px(64.))
                        .px(px(16.))
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .child(Icon::new(IconName::Layers))
                        .child(
                            stack(2.)
                                .flex_1()
                                .min_w_0()
                                .child(Text::new("Floating glass toolbar").role(TextRole::Headline))
                                .child(Text::new(label).role(TextRole::Footnote).truncate()),
                        )
                        .child(
                            Button::new(
                                "refraction-auto",
                                if auto { "Pause scroll" } else { "Auto-scroll" },
                            )
                            .small()
                            .on_click(cx.listener(|g, _, _, cx| {
                                g.refraction_auto = !g.refraction_auto;
                                cx.notify();
                            })),
                        ),
                ),
        )
        .child(
            div()
                .absolute()
                .bottom(px(20.))
                .left(px(24.))
                .right(px(24.))
                .child(
                    grid_three()
                        .child(strategy_panel(Strategy::NativeGlass, cx))
                        .child(strategy_panel(Strategy::RenderedGlass, cx))
                        .child(strategy_panel(Strategy::Portable, cx)),
                ),
        )
        .into_any_element()
}

fn grid_three() -> prism_ui::gpui::Div {
    div()
        .w_full()
        .flex()
        .gap(px(12.))
        .children(Vec::<AnyElement>::new())
}

/// Rows for the Diagnostics page: requested vs resolved vs rendered.
pub fn surface_records() -> Vec<AnyElement> {
    let mut out = vec![heading(
        "Surfaces this session",
        Some(
            "For each surface: the material requested, what the engine resolved (and why), and what actually rendered.",
        ),
    )];
    let records = prism_ui::diagnostics::surfaces();
    if records.is_empty() {
        out.push(Text::secondary("No surfaces rendered yet.").into_any_element());
    }
    for r in records.iter().rev().take(24) {
        out.push(kv(
            format!("{} · {} · {}", r.id, r.role.name(), r.placement.name()),
            stack(2.)
                .child(Text::mono(format!("requested {}", r.requested.name())))
                .child(Text::mono(format!(
                    "resolved  {} ({:?})",
                    r.resolved.label(),
                    r.reason
                )))
                .child(Text::mono(format!("rendered  {}", r.rendered.label()))),
        ));
    }
    let errors = prism_ui::diagnostics::native_errors();
    out.push(heading(
        "Native errors",
        Some("Failed native calls are logged and kept here, never discarded."),
    ));
    if errors.is_empty() {
        out.push(Text::secondary("None.").into_any_element());
    }
    for e in errors {
        out.push(kv(e.context, Text::mono(e.error)));
    }
    out
}
