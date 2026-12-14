//! A vault: what each secret is, whether it is healthy and who uses it.
//! Values stay hidden until asked for.

use prism_ui::gpui::{
    AnyElement, ClipboardItem, Context, ParentElement, SharedString, Styled, Window, div, px,
};
use prism_ui::prelude::*;

use super::master_detail;
use crate::app::Gallery;
use crate::data::Secret;

/// Rotation is due in the last 15 % of its period.
fn due(secret: &Secret) -> bool {
    secret.rotated_days as f32 >= secret.rotation_days as f32 * 0.85
}

pub fn secrets(g: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let ix = g.secret.min(g.secrets.len().saturating_sub(1));
    let s = g.secrets[ix].clone();
    let is_due = due(&s);
    let left = s.rotation_days.saturating_sub(s.rotated_days);
    let reveal = g.reveal;
    let list = div().size_full().p(px(12.)).child(
        List::new("secrets", "Secrets")
            .scroll()
            .rows(g.secrets.iter().map(|item| {
                let row = ListRow::new(item.name.clone())
                    .subtitle(format!("{}, {}", item.kind, item.env))
                    .icon(IconName::KeyRound);
                if due(item) {
                    row.trailing(Badge::new("Due").status(Status::Warning))
                } else {
                    row
                }
            }))
            .selected(ix)
            .on_select(Gallery::on(cx, |g, i, _, _| {
                g.secret = i;
                g.reveal = false;
            })),
    );
    let value: SharedString = if reveal {
        s.value.clone()
    } else {
        "•".repeat(24).into()
    };
    let copied = s.value.clone();
    let value_row = div()
        .flex()
        .items_center()
        .gap(px(4.))
        .child(div().flex_1().min_w_0().child(Text::mono(value).truncate()))
        .child(
            IconButton::new(
                "reveal",
                if reveal {
                    IconName::EyeOff
                } else {
                    IconName::Eye
                },
                if reveal { "Hide value" } else { "Reveal value" },
            )
            .small()
            .on_click(Gallery::click(cx, |g, _, _| g.reveal = !g.reveal)),
        )
        .child(
            IconButton::new("copy", IconName::Copy, "Copy value")
                .small()
                .on_click(move |_, window, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(copied.to_string()));
                    toast(window, cx, Status::Success, "Value copied", None)
                }),
        );
    let rotate = |_: &_, window: &mut Window, cx: &mut prism_ui::gpui::App| {
        toast(
            window,
            cx,
            Status::Success,
            "Rotation scheduled",
            Some("Demo only: nothing changes.".into()),
        )
    };
    let mut page = Page::new(SharedString::from(format!("secret-{ix}")), s.name.clone())
        .description(format!("{} for {}, owned by {}.", s.kind, s.env, s.owner))
        .max_width(640.)
        .action(Button::new("rotate", "Rotate").primary().on_click(rotate));
    if is_due {
        page = page.child(
            Banner::new(Status::Warning, format!("Rotation is due in {left} days")).message(
                format!(
                    "The policy for this secret is every {} days.",
                    s.rotation_days
                ),
            ),
        );
    }
    let detail = page
        .child(Section::new("Value").child(Card::new("value").padding(10.).child(value_row)))
        .child(
            Section::new("Details").child(
                PropertyList::new()
                    .row("Environment", s.env.clone())
                    .row("Owner", s.owner.clone())
                    .row("Last rotated", format!("{} days ago", s.rotated_days))
                    .row_with(
                        "Used by",
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(6.))
                            .children(s.used_by.iter().map(|u| Badge::new(u.clone()))),
                    ),
            ),
        )
        .child(
            Section::new("Rotation").child(
                ProgressBar::new(
                    "rotation",
                    (s.rotated_days as f32 / s.rotation_days as f32).min(1.),
                )
                .status(if is_due {
                    Status::Warning
                } else {
                    Status::Success
                })
                .label(format!("Day {} of {}", s.rotated_days, s.rotation_days)),
            ),
        );
    let actions = ActionBar::new()
        .child(Text::caption("Demo data. None of these values is real."))
        .action(
            Button::new("delete", "Delete…")
                .ghost()
                .small()
                .icon(IconName::Trash)
                .on_click(move |_, window, cx| {
                    confirm(
                        window,
                        cx,
                        "Delete this secret?",
                        "Services that use it stop working. This cannot be undone.",
                        "Delete",
                        true,
                        |window, cx| {
                            toast(
                                window,
                                cx,
                                Status::Info,
                                "Demo only",
                                Some("Nothing was deleted.".into()),
                            )
                        },
                    )
                }),
        );
    master_detail(300., list, detail, actions, cx)
}
