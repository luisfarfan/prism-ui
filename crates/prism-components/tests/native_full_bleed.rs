//! The full-bleed shell on a real macOS window: content beneath floating
//! glass chrome, the safe area the chrome reports, and the release of every
//! native material when the window closes.
//!
//! Needs a desktop session (it opens real windows), so it is not part of the
//! default test run: `cargo test -p prism-components --test native_full_bleed`.
fn main() {
    #[cfg(target_os = "macos")]
    full_bleed::run();
    #[cfg(not(target_os = "macos"))]
    println!("native_full_bleed: skipped; native materials are macOS-only");
}

#[cfg(target_os = "macos")]
mod full_bleed {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui_kit::{
        AnyWindowHandle, App, AppContext, Context, IntoElement, ParentElement, Render, RenderOnce,
        Styled, Window, div, size,
    };
    use prism_components::{
        ActivePrism, AppShell, IconName, Prism, PrismSettings, SafeArea, SafeAreaView, Text,
        ToHsla, Toolbar, ToolbarGroup, diagnostics,
        navigation::{Sidebar, SidebarItem, SidebarSection},
        safe_area, shell,
    };
    use prism_materials::{Material, Placement, Realization, Samples, SurfaceRole};
    use prism_tokens::VisualLanguage;

    /// Frames the shell renders before it is inspected and closed.
    const SETTLE: usize = 60;
    /// Frames the materials get to be released after the window closes.
    const RELEASE: usize = 600;

    fn fail(msg: String) -> ! {
        eprintln!("native_full_bleed: FAILED: {msg}");
        std::process::exit(1);
    }

    #[derive(Default)]
    struct Shared {
        shell: Option<AnyWindowHandle>,
        area: SafeArea,
        floats: bool,
        frames: usize,
    }

    /// Records the safe area the content sees while it is laid out.
    #[derive(IntoElement)]
    struct Probe(Rc<RefCell<Shared>>);

    impl RenderOnce for Probe {
        fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
            self.0.borrow_mut().area = safe_area();
            div()
        }
    }

    struct Shell {
        shared: Rc<RefCell<Shared>>,
    }

    impl Render for Shell {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let glass = cx.prism().resolve_material(
                Material::Glass,
                SurfaceRole::Toolbar,
                Placement::Floating,
                None,
            );
            {
                let mut shared = self.shared.borrow_mut();
                shared.frames += 1;
                shared.floats = matches!(
                    glass.realization,
                    Realization::NativeGlass {
                        samples: Samples::AppContent,
                        ..
                    }
                );
            }
            window.request_animation_frame();
            AppShell::new()
                .sidebar(Sidebar::new("nav").section(
                    SidebarSection::new("Library").item(SidebarItem::new(
                        "home",
                        "Home",
                        IconName::House,
                    )),
                ))
                .toolbar(
                    Toolbar::new("bar")
                        .title(Text::headline("Home"))
                        .trailing(ToolbarGroup::new("group").child(Text::body("Group"))),
                )
                .full_bleed_content(
                    div()
                        .size_full()
                        .child(Probe(self.shared.clone()))
                        .child(SafeAreaView::new(Text::body("Content"))),
                )
        }
    }

    /// Outlives the shell's window to watch its materials go.
    struct Keeper {
        shared: Rc<RefCell<Shared>>,
        frame: usize,
        closed_at: Option<usize>,
    }

    impl Render for Keeper {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            self.frame += 1;
            window.request_animation_frame();
            let (handle, area, floats, frames) = {
                let s = self.shared.borrow();
                (s.shell, s.area, s.floats, s.frames)
            };
            match (self.closed_at, handle) {
                (None, Some(handle)) if frames >= SETTLE => {
                    let held = diagnostics::native_materials_held(handle.window_id());
                    let c = diagnostics::composition();
                    if floats {
                        if area.left <= 0.0 || area.top <= 0.0 {
                            fail(format!("floating chrome reported no safe area: {area:?}"));
                        }
                        // The sidebar and the toolbar group.
                        if held < 2 || c.materials < 2 {
                            fail(format!(
                                "expected glass for sidebar and toolbar group: held {held}, {c:?}"
                            ));
                        }
                    } else if area != SafeArea::default() {
                        // Docked chrome takes its own space in the layout.
                        fail(format!("docked chrome reported a safe area: {area:?}"));
                    }
                    println!(
                        "native_full_bleed: floating {floats}, safe area {area:?}, {held} native materials held"
                    );
                    cx.defer(move |cx| {
                        let _ = handle.update(cx, |_, window, _| window.remove_window());
                    });
                    self.closed_at = Some(self.frame);
                }
                (Some(closed), _) => {
                    let c = diagnostics::composition();
                    if c.materials == 0 && c.pending_release == 0 {
                        println!(
                            "native_full_bleed: ok, materials released {} frames after close",
                            self.frame - closed
                        );
                        cx.defer(|cx| cx.quit());
                    } else if self.frame - closed > RELEASE {
                        fail(format!("glass outlived its window: {c:?}"));
                    }
                }
                _ => {}
            }
            let c = *cx.prism().colors();
            div().size_full().bg(c.background.hsla())
        }
    }

    pub fn run() {
        // A window that never gets frames (display asleep, locked session)
        // would wait forever: fail instead of hanging CI or the lab.
        std::thread::spawn(|| {
            std::thread::sleep(std::time::Duration::from_secs(180));
            eprintln!("native_full_bleed: FAILED: no result after 180 s (is the display awake?)");
            std::process::exit(1);
        });
        gpui_kit::application().run(|cx: &mut App| {
            gpui_kit::init(cx);
            Prism::init(
                PrismSettings {
                    reduce_transparency: Some(false),
                    ..PrismSettings::default().language(VisualLanguage::LiquidGlass)
                },
                cx,
            );
            let shared = Rc::new(RefCell::new(Shared::default()));
            let options = shell::window_options("PRISM full bleed keeper", size(320.0, 120.0), cx);
            let s = shared.clone();
            cx.open_window(options, move |_, cx| {
                cx.new(|_| Keeper {
                    shared: s,
                    frame: 0,
                    closed_at: None,
                })
            })
            .detach();
            let options = shell::window_options("PRISM full bleed", size(900.0, 520.0), cx);
            let s = shared.clone();
            let shell = cx.open_window(options, move |_, cx| cx.new(|_| Shell { shared: s }));
            cx.spawn(async move |_| {
                if let Ok(handle) = shell.await {
                    shared.borrow_mut().shell = Some(handle.into());
                }
            })
            .detach();
            cx.activate(true);
        });
    }
}
