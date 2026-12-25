//! An editor window: files, source, changes and a running process.

use prism_ui::gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, div, px};
use prism_ui::kit::{ListItem, h_resizable, resizable_panel, tree, v_resizable};
use prism_ui::prelude::*;

use crate::app::Gallery;

pub fn workspace(g: &mut Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let c = *cx.prism().colors();
    // Text and controls keep the page margin the toolbar uses.
    let edge = cx.prism().tokens().spacing.xl;
    let at = g.editor.read(cx).cursor_position();
    let main: AnyElement = match g.workspace_tab {
        0 => div()
            .size_full()
            .p(px(8.))
            .pr(px(edge))
            .child(CodeEditor::new(&g.editor))
            .into_any_element(),
        _ => div()
            .size_full()
            .p(px(8.))
            .pr(px(edge))
            .child(match &g.diff {
                Some(d) => DiffView::new(d).into_any_element(),
                None => EmptyState::new(IconName::GitCompare, "No changes").into_any_element(),
            })
            .into_any_element(),
    };
    let files = tree(&g.tree, move |ix, entry, selected, _, _| {
        let icon = if entry.is_folder() {
            if entry.is_expanded() {
                IconName::FolderOpen
            } else {
                IconName::Folder
            }
        } else {
            IconName::FileCode
        };
        ListItem::new(ix)
            .selected(selected)
            .pl(px(8. + entry.depth() as f32 * 14.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(Icon::new(icon).size(14.).color(c.text_secondary))
                    .child(entry.item().label.clone()),
            )
    });
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .px(px(edge))
                .py(px(6.))
                .child(
                    Breadcrumbs::new("ws-crumbs")
                        .crumb("prism-demo")
                        .crumb("src")
                        .crumb("ui")
                        .crumb("sidebar.rs"),
                )
                .child(div().flex_1())
                .child(
                    Tabs::new("ws-tabs")
                        .tab_with("Editor", Some(IconName::Code), None)
                        .tab_with("Changes", Some(IconName::GitCompare), Some("1".into()))
                        .selected(g.workspace_tab)
                        .on_select(Gallery::on(cx, |g, v, _, _| g.workspace_tab = v)),
                )
                .child(
                    Button::new("ws-run", "Run")
                        .primary()
                        .small()
                        .icon(IconName::Play),
                ),
        )
        .child(
            div().flex_1().min_h_0().child(
                h_resizable("ws-split")
                    .child(
                        resizable_panel().size(px(240.)).child(
                            div()
                                .size_full()
                                .py(px(6.))
                                .pr(px(6.))
                                // A row pads its icon by 8.
                                .pl(px(edge - 8.))
                                .child(files),
                        ),
                    )
                    .child(
                        resizable_panel().child(
                            v_resizable("ws-vsplit")
                                .child(resizable_panel().child(main))
                                .child(
                                    resizable_panel().size(px(220.)).child(
                                        div().size_full().p(px(8.)).pr(px(edge)).child(
                                            TerminalFrame::new("ws-term", "Output — cargo run")
                                                .running(true)
                                                .child(
                                                    div().h(px(150.)).child(
                                                        LogView::new("ws-logs", g.logs.clone())
                                                            .min_level(LogLevel::Info),
                                                    ),
                                                ),
                                        ),
                                    ),
                                ),
                        ),
                    ),
            ),
        )
        .child(
            StatusBar::new()
                .child(Badge::new("main"))
                .child(Text::caption("Rust · UTF-8 · LF"))
                .child(div().flex_1())
                .child(Text::caption(format!(
                    "Ln {}, Col {}",
                    at.line + 1,
                    at.character + 1
                ))),
        )
        .into_any_element()
}
