//! Overlays: toasts, confirmation dialogs, sheets, command palette and form
//! fields. Overlays live inside the window and cannot sample app content, so
//! the material engine resolves them to emulated translucency (see ADR 0003).

use gpui_kit::component::WindowExt as _;
use gpui_kit::component::command::{Command, CommandGroup, CommandState};
use gpui_kit::component::notification::{Notification, NotificationType};
use gpui_kit::{
    AnyElement, App, AppContext as _, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, prelude::FluentBuilder as _, px,
};

use crate::display::Status;
use crate::text::{Text, TextRole, Tone};
use crate::theme::{ActivePrism, ToHsla};

/// Shows a transient toast notification.
pub fn toast(
    window: &mut Window,
    cx: &mut App,
    status: Status,
    title: impl Into<SharedString>,
    message: Option<SharedString>,
) {
    let kind = match status {
        Status::Success => NotificationType::Success,
        Status::Warning => NotificationType::Warning,
        Status::Danger => NotificationType::Error,
        _ => NotificationType::Info,
    };
    let mut note = Notification::new().title(title).with_type(kind);
    if let Some(message) = message {
        note = note.message(message);
    }
    window.push_notification(note, cx);
}

/// Opens a modal confirmation dialog.
pub fn confirm(
    window: &mut Window,
    cx: &mut App,
    title: impl Into<SharedString>,
    message: impl Into<SharedString>,
    confirm_label: impl Into<SharedString>,
    destructive: bool,
    on_confirm: impl Fn(&mut Window, &mut App) + 'static,
) {
    use gpui_kit::component::button::ButtonVariant as KitVariant;
    use gpui_kit::component::dialog::DialogButtonProps;
    let title: SharedString = title.into();
    let message: SharedString = message.into();
    let confirm_label: SharedString = confirm_label.into();
    let on_confirm = std::rc::Rc::new(on_confirm);
    window.open_dialog(cx, move |dialog, _, _| {
        let on_confirm = on_confirm.clone();
        dialog
            .title(title.clone())
            .w(px(420.0))
            .child(Text::new(message.clone()).tone(Tone::Secondary))
            .button_props(
                DialogButtonProps::default()
                    .ok_text(confirm_label.clone())
                    .ok_variant(if destructive {
                        KitVariant::Danger
                    } else {
                        KitVariant::Primary
                    })
                    .show_cancel(true),
            )
            .on_ok(move |_, window, cx| {
                on_confirm(window, cx);
                true
            })
    });
}

/// Opens a command palette dialog with the given groups. `on_confirm`
/// receives `(group, item)` indices.
pub fn open_command_palette(
    window: &mut Window,
    cx: &mut App,
    groups: Vec<CommandGroup>,
    on_confirm: impl Fn(usize, usize, &mut Window, &mut App) + 'static,
) {
    let state = cx.new(|cx| CommandState::new(window, cx));
    let on_confirm = std::rc::Rc::new(on_confirm);
    let groups = std::rc::Rc::new(groups);
    window.open_dialog(cx, move |dialog, _, _| {
        let state = state.clone();
        let on_confirm = on_confirm.clone();
        let groups = groups.clone();
        let mut command = Command::new(&state)
            .placeholder("Type a command or search…")
            .max_h(px(380.0));
        for g in groups.iter() {
            command = command.group(g.clone());
        }
        dialog
            .w(px(560.0))
            .close_button(false)
            .margin_top(px(90.0))
            .child(
                command
                    .on_confirm(move |ix, window, cx| {
                        window.close_dialog(cx);
                        on_confirm(ix.section, ix.row, window, cx);
                    })
                    .on_cancel(|window, cx| window.close_dialog(cx)),
            )
    });
}

/// A labeled form field wrapping any control, with description and error.
#[derive(IntoElement)]
pub struct Field {
    label: SharedString,
    description: Option<SharedString>,
    error: Option<SharedString>,
    required: bool,
    control: AnyElement,
}

impl Field {
    pub fn new(label: impl Into<SharedString>, control: impl IntoElement) -> Self {
        Self {
            label: label.into(),
            description: None,
            error: None,
            required: false,
            control: control.into_any_element(),
        }
    }
    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
        self.description = Some(d.into());
        self
    }
    pub fn error(mut self, e: Option<impl Into<SharedString>>) -> Self {
        self.error = e.map(Into::into);
        self
    }
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }
}

impl RenderOnce for Field {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = *cx.prism().colors();
        div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(
                div()
                    .flex()
                    .gap(px(3.0))
                    .child(
                        Text::new(self.label)
                            .role(TextRole::Subheadline)
                            .weight(prism_tokens::Weight::MEDIUM),
                    )
                    .when(self.required, |d| {
                        d.child(div().text_color(c.danger.text.hsla()).child("*"))
                    }),
            )
            .child(self.control)
            .when_some(self.error.clone(), |d, e| {
                d.child(Text::new(e).role(TextRole::Footnote).tone(Tone::Danger))
            })
            .when(self.error.is_none(), |d| {
                d.when_some(self.description, |d, desc| {
                    d.child(
                        Text::new(desc)
                            .role(TextRole::Footnote)
                            .tone(Tone::Secondary),
                    )
                })
            })
    }
}
