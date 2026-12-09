//! The smallest complete PRISM app: a native shell with a glass sidebar,
//! a toolbar and a settings card. Run with `cargo run -p prism-ui --example hello`.
use prism_ui::prelude::*;

struct Hello {
    page: usize,
    notifications: bool,
}

impl Render for Hello {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity().downgrade();
        let pages = ["Home", "Settings"];
        let sidebar = Sidebar::new("sidebar").section(SidebarSection::untitled().items(
            pages.iter().enumerate().map(|(i, label)| {
                let this = this.clone();
                SidebarItem::new(
                    ("page", i),
                    *label,
                    if i == 0 {
                        IconName::House
                    } else {
                        IconName::Settings
                    },
                )
                .selected(self.page == i)
                .on_click(move |_, _, cx| {
                    this.update(cx, |h, cx| {
                        h.page = i;
                        cx.notify();
                    })
                    .ok();
                })
            }),
        ));
        let toggle = {
            let this = this.clone();
            Switch::new("notifications")
                .accessibility_label("Notifications")
                .checked(self.notifications)
                .on_change(move |on, _, cx| {
                    this.update(cx, |h, cx| {
                        h.notifications = on;
                        cx.notify();
                    })
                    .ok();
                })
        };
        AppShell::new()
            .sidebar(sidebar)
            .toolbar(Toolbar::new("toolbar").title(Text::headline(pages[self.page])))
            .content(
                div()
                    .p_6()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(Text::large_title(pages[self.page]))
                    .child(
                        Card::new("prefs")
                            .title("Preferences")
                            .w(px(420.))
                            .child(labeled(
                                "Notifications",
                                Some("Alerts for deploys and incidents".into()),
                                toggle,
                                cx,
                            )),
                    ),
            )
    }
}

fn main() {
    prism_ui::run(PrismSettings::default(), |cx| {
        prism_ui::open_window("Hello PRISM", size(900., 600.), cx, |_, cx| {
            cx.new(|_| Hello {
                page: 0,
                notifications: true,
            })
        });
    });
}
