//! Spike: native-glass overlays over app content with a separate GPUI
//! window, on both GPUI backends.
//!
//! The overlay is a GPUI `WindowKind::PopUp` window (a non-activating
//! `NSPanel` at pop-up level) with a transparent background and an
//! `NSGlassEffectView` hosted through `NativeView`. The window server
//! composites the panel over the parent window, so the glass refracts the
//! parent's GPUI pixels. The panel is attached as a child window so it moves
//! with its parent.
//!
//! Run: `cargo run -p prism-platform --example overlay_window`
//! (`--open` opens the overlay immediately, for capture).

use gpui_kit::*;
use prism_platform::{BackdropKind, GlassStyle, NativeBackdrop};

actions!(overlay_spike, [Dismiss]);

struct Main {
    open_at_start: bool,
}

struct Overlay {
    backdrop: Option<NativeBackdrop>,
    error: Option<String>,
    focus: FocusHandle,
    text: String,
}

impl Overlay {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let kind = BackdropKind::Glass {
            style: GlassStyle::Regular,
            tint: None,
        };
        let (backdrop, error) = match NativeBackdrop::new(kind, window, cx) {
            Ok(b) => {
                b.configure(kind, 18.0);
                (Some(b), None)
            }
            Err(e) => (None, Some(format!("{e:#}"))),
        };
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Self {
            backdrop,
            error,
            focus,
            text: String::new(),
        }
    }
}

impl Render for Overlay {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let status = match &self.error {
            None => "NSGlassEffectView in a PopUp NSPanel".to_string(),
            Some(e) => format!("glass unavailable: {e}"),
        };
        div()
            .id("overlay")
            .track_focus(&self.focus)
            .key_context("Overlay")
            .on_action(cx.listener(|_, _: &Dismiss, window, _| window.remove_window()))
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                if let Some(ch) = &e.keystroke.key_char {
                    this.text.push_str(ch);
                    cx.notify();
                }
            }))
            .size_full()
            .relative()
            .rounded(px(18.))
            .children(
                self.backdrop
                    .as_ref()
                    .map(|b| div().absolute().inset_0().child(b.view())),
            )
            .child(
                div()
                    .relative()
                    .size_full()
                    .p_4()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .text_color(white())
                    .font_family(".SystemUIFont")
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Native popover"),
                    )
                    .child(div().text_sm().child(status))
                    .child(div().text_sm().child(format!("Typed: {}", self.text)))
                    .child(div().text_xs().child("Esc closes")),
            )
    }
}

fn open_overlay(anchor: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    let origin =
        window.bounds().origin + anchor.origin + point(px(0.), anchor.size.height + px(8.));
    let bounds = Bounds::new(origin, size(px(320.), px(180.)));
    let parent = window.window_handle();
    let task = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: None,
            kind: WindowKind::PopUp,
            focus: true,
            show: true,
            is_movable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            ..Default::default()
        },
        |window, cx| cx.new(|cx| Overlay::new(window, cx)),
    );
    cx.spawn(async move |cx| {
        let handle = task.await?;
        cx.update(|cx| {
            let _ = handle.update(cx, |_, overlay_window, cx| {
                let _ = parent.update(cx, |_, parent_window, _| {
                    if let Err(e) =
                        prism_platform::attach_child_window(parent_window, overlay_window)
                    {
                        eprintln!("attach_child_window: {e:#}");
                    } else {
                        eprintln!("overlay attached as child window");
                    }
                });
            });
        });
        anyhow::Ok(())
    })
    .detach_and_log_err(cx);
}

impl Render for Main {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.open_at_start {
            self.open_at_start = false;
            let anchor = Bounds::new(point(px(40.), px(60.)), size(px(160.), px(36.)));
            cx.defer_in(window, move |_, window, cx| {
                open_overlay(anchor, window, cx)
            });
        }
        div()
            .size_full()
            .bg(rgb(0x0b0b12))
            .font_family(".SystemUIFont")
            .text_color(white())
            .child(
                div()
                    .id("open")
                    .absolute()
                    .top(px(60.))
                    .left(px(40.))
                    .px_4()
                    .py_2()
                    .rounded(px(10.))
                    .bg(rgb(0x3355ff))
                    .cursor_pointer()
                    .child("Open native popover")
                    .on_click(cx.listener(|_, _, window, cx| {
                        let anchor = Bounds::new(point(px(40.), px(60.)), size(px(160.), px(36.)));
                        open_overlay(anchor, window, cx);
                    })),
            )
            .child(
                div()
                    .absolute()
                    .top(px(110.))
                    .left(px(0.))
                    .right(px(0.))
                    .flex()
                    .flex_col()
                    .children((0..10).map(|i| {
                        div()
                            .h(px(48.))
                            .bg(hsla(i as f32 / 10.0, 0.8, 0.55, 1.0))
                            .px_6()
                            .flex()
                            .items_center()
                            .text_xl()
                            .font_weight(FontWeight::BOLD)
                            .child(format!("App content row {i}"))
                    })),
            )
    }
}

fn main() {
    let open = std::env::args().any(|a| a == "--open");
    gpui_kit::application().run(move |cx| {
        cx.bind_keys([KeyBinding::new("escape", Dismiss, Some("Overlay"))]);
        let bounds = Bounds::centered(None, size(px(800.), px(620.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("PRISM overlay window spike".into()),
                    appears_transparent: true,
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |_, cx| {
                cx.new(|_| Main {
                    open_at_start: open,
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
