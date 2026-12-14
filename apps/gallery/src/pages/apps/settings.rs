//! Preferences. The Appearance pane edits the Gallery's real theme.

use prism_ui::gpui::{
    AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, Window, div, px,
};
use prism_ui::kit::{Input, Select};
use prism_ui::prelude::*;

use crate::app::Gallery;

const PANES: [(&str, IconName); 4] = [
    ("Appearance", IconName::Palette),
    ("Account", IconName::User),
    ("Notifications", IconName::Bell),
    ("Privacy", IconName::Shield),
];

fn position<T: PartialEq>(all: &[T], value: &T) -> usize {
    all.iter().position(|v| v == value).unwrap_or(0)
}

/// A settings row with a switch bound to one of the demo's flags.
fn toggle(
    g: &Gallery,
    cx: &Context<Gallery>,
    flag: usize,
    label: &'static str,
    description: &'static str,
) -> SettingsRow {
    SettingsRow::new(
        label,
        Switch::new(("flag", flag))
            .accessibility_label(label)
            .checked(g.switches[flag])
            .on_change(Gallery::on(cx, move |g, on, _, _| g.switches[flag] = on)),
    )
    .description(description)
}

pub fn settings(g: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let s = *cx.prism().settings();
    let groups: Vec<SettingsGroup> = match g.settings_tab {
        0 => {
            let modes = [ColorMode::System, ColorMode::Light, ColorMode::Dark];
            vec![
                SettingsGroup::new("theme", "Theme")
                    .row(
                        SettingsRow::new(
                            "Visual language",
                            Picker::new("language", "Visual language")
                                .value_only()
                                .options(VisualLanguage::ALL.map(|l| l.name()))
                                .selected(position(&VisualLanguage::ALL, &s.language))
                                .on_select(|i, _, cx| {
                                    Prism::update(cx, |s| s.language = VisualLanguage::ALL[i])
                                }),
                        )
                        .description("Shape, type, motion and materials, not only color."),
                    )
                    .row(SettingsRow::new(
                        "Appearance",
                        SegmentedControl::new("mode")
                            .options(["System", "Light", "Dark"])
                            .selected(position(&modes, &s.color_mode))
                            .on_select(move |i, _, cx| {
                                Prism::update(cx, |s| s.color_mode = modes[i])
                            }),
                    ))
                    .row(SettingsRow::new(
                        "Density",
                        SegmentedControl::new("density")
                            .options(Density::ALL.map(|d| d.name()))
                            .selected(position(&Density::ALL, &s.density))
                            .on_select(|i, _, cx| {
                                Prism::update(cx, |s| s.density = Density::ALL[i])
                            }),
                    )),
                SettingsGroup::new("access", "Accessibility")
                    .row(
                        SettingsRow::new(
                            "Reduce motion",
                            Switch::new("reduce-motion")
                                .accessibility_label("Reduce motion")
                                .checked(cx.prism().motion().reduce_motion)
                                .on_change(|on, _, cx| {
                                    Prism::update(cx, |s| s.reduce_motion = Some(on))
                                }),
                        )
                        .description("Replaces movement with short fades."),
                    )
                    .row(
                        SettingsRow::new(
                            "Increase contrast",
                            Switch::new("contrast")
                                .accessibility_label("Increase contrast")
                                .checked(s.increase_contrast == Some(true))
                                .on_change(|on, _, cx| {
                                    Prism::update(cx, |s| s.increase_contrast = Some(on))
                                }),
                        )
                        .description("Stronger text, borders and focus rings."),
                    )
                    .footer("Until changed here, both follow System Settings."),
            ]
        }
        1 => vec![
            SettingsGroup::new("profile", "Profile")
                .row(SettingsRow::new(
                    "Display name",
                    div().w(px(220.)).child(control_sized(
                        Input::new(&g.name),
                        ControlSize::Medium,
                        cx,
                    )),
                ))
                .row(SettingsRow::new(
                    "Email",
                    div().w(px(220.)).child(control_sized(
                        Input::new(&g.email),
                        ControlSize::Medium,
                        cx,
                    )),
                ))
                .row(
                    SettingsRow::new("Region", div().w(px(220.)).child(Select::new(&g.region)))
                        .description("Where new projects are created."),
                ),
            SettingsGroup::new("session", "Session").row(
                SettingsRow::new("This Mac", Button::new("sign-out", "Sign Out").small())
                    .description("Signed in since 2 September."),
            ),
        ],
        2 => vec![
            SettingsGroup::new("notify", "Deployments")
                .row(toggle(
                    g,
                    cx,
                    0,
                    "Finished",
                    "When a deployment you started completes.",
                ))
                .row(toggle(
                    g,
                    cx,
                    1,
                    "Failed",
                    "When any deployment of your services fails.",
                )),
            SettingsGroup::new("digest", "Summary")
                .row(toggle(g, cx, 2, "Weekly digest", "Every Monday at 09:00."))
                .footer("Focus modes still silence these notifications."),
        ],
        _ => vec![
            SettingsGroup::new("data", "Data")
                .row(toggle(
                    g,
                    cx,
                    3,
                    "Share crash reports",
                    "Without names, paths or content.",
                ))
                .footer("Nothing is collected unless you enable it."),
            SettingsGroup::new("reset", "Reset").row(
                SettingsRow::new(
                    "Local data",
                    Button::new("reset", "Reset…")
                        .small()
                        .on_click(|_, window, cx| {
                            confirm(
                                window,
                                cx,
                                "Reset local data?",
                                "Caches and preferences on this Mac are removed.",
                                "Reset",
                                true,
                                |window, cx| {
                                    toast(
                                        window,
                                        cx,
                                        Status::Info,
                                        "Demo only",
                                        Some("Nothing was removed.".into()),
                                    )
                                },
                            )
                        }),
                )
                .description("Removes caches and preferences. Your account stays."),
            ),
        ],
    };
    let nav = SidebarSection::untitled();
    let nav = PANES
        .iter()
        .enumerate()
        .fold(nav, |nav, (i, (title, icon))| {
            nav.item(
                SidebarItem::new(SharedString::from(format!("pane-{i}")), *title, *icon)
                    .selected(g.settings_tab == i)
                    .on_click(Gallery::click(cx, move |g, _, _| g.settings_tab = i)),
            )
        });
    div()
        .size_full()
        .flex()
        .child(
            div()
                .w(px(190.))
                .flex_shrink_0()
                .pl(px(16.))
                .pt(px(12.))
                .child(nav),
        )
        .child(
            // Beside its list of panes, not centred in what the window leaves.
            div().w(px(668.)).min_w_0().h_full().child(
                Page::new(("settings", g.settings_tab), PANES[g.settings_tab].0)
                    .max_width(620.)
                    .children(groups),
            ),
        )
        .into_any_element()
}
