//! The Gallery window: navigation, toolbar, theme inspector and page routing.

use std::rc::Rc;
use std::time::Instant;

use gpui_kit::{KeyBinding, actions};
use prism_ui::gpui::{
    Action as _, AnyElement, App, AppContext as _, ClickEvent, Context, Entity, FocusHandle,
    Focusable, InteractiveElement, IntoElement, ParentElement, Render, ScrollHandle, SharedString,
    StatefulInteractiveElement, Styled, Subscription, Window, div, point, px,
};
use prism_ui::kit::{
    CommandGroup, CommandItem, DiffState, EditorState, InputState, SearchableVec, SelectState,
    SliderEvent, SliderState, SliderValue, TableState, TextareaState, TreeState,
};
use prism_ui::prelude::*;

use crate::data::{self, DeployTable, Secret};
use crate::pages::{self, LauncherState, RunsState};

actions!(
    prism_gallery,
    [
        OpenPalette,
        ToggleInspector,
        NextLanguage,
        ToggleAppearance,
        GoBack
    ]
);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("cmd-k", OpenPalette, None),
        KeyBinding::new("ctrl-k", OpenPalette, None),
        KeyBinding::new("cmd-i", ToggleInspector, None),
        KeyBinding::new("cmd-l", NextLanguage, None),
        KeyBinding::new("cmd-shift-l", ToggleAppearance, None),
        KeyBinding::new("escape", GoBack, Some("PrismGallery")),
    ]);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Page {
    Overview,
    Colors,
    Typography,
    Shape,
    Motion,
    Materials,
    NativeOverlays,
    Refraction,
    Playground,
    Diagnostics,
    Buttons,
    Selection,
    Inputs,
    Display,
    Navigation,
    Overlays,
    Data,
    Developer,
    Patterns,
    Atlas,
    Launcher,
    Dashboard,
    Runs,
    Workspace,
    Secrets,
    Settings,
}

impl Page {
    /// Navigation groups. Applications come first: they show what the
    /// foundations and components are for.
    pub const SECTIONS: [(&'static str, &'static [Page]); 4] = [
        ("Gallery", &[Page::Overview]),
        (
            "Applications",
            &[
                Page::Atlas,
                Page::Launcher,
                Page::Dashboard,
                Page::Runs,
                Page::Workspace,
                Page::Secrets,
                Page::Settings,
            ],
        ),
        (
            "Components",
            &[
                Page::Patterns,
                Page::Buttons,
                Page::Selection,
                Page::Inputs,
                Page::Display,
                Page::Navigation,
                Page::Overlays,
                Page::Data,
                Page::Developer,
            ],
        ),
        (
            "Foundations",
            &[
                Page::Colors,
                Page::Typography,
                Page::Shape,
                Page::Motion,
                Page::Materials,
                Page::NativeOverlays,
                Page::Refraction,
                Page::Playground,
                Page::Diagnostics,
            ],
        ),
    ];

    pub fn all() -> impl Iterator<Item = Page> {
        Self::SECTIONS.iter().flat_map(|(_, p)| p.iter().copied())
    }

    pub const fn title(self) -> &'static str {
        match self {
            Page::Overview => "Overview",
            Page::Colors => "Color",
            Page::Typography => "Typography",
            Page::Shape => "Shape & Space",
            Page::Motion => "Motion",
            Page::Materials => "Materials",
            Page::NativeOverlays => "Native Overlays",
            Page::Refraction => "Refraction Lab",
            Page::Playground => "Token Playground",
            Page::Diagnostics => "Diagnostics",
            Page::Buttons => "Buttons",
            Page::Selection => "Selection",
            Page::Inputs => "Inputs",
            Page::Display => "Display",
            Page::Navigation => "Navigation",
            Page::Overlays => "Overlays",
            Page::Data => "Data",
            Page::Developer => "Developer Tools",
            Page::Patterns => "Layout & Lists",
            Page::Atlas => "Atlas",
            Page::Launcher => "Launcher",
            Page::Runs => "Runs",
            Page::Dashboard => "Dashboard",
            Page::Settings => "Settings",
            Page::Workspace => "Workspace",
            Page::Secrets => "Secrets",
        }
    }

    /// Whether the page's content passes beneath the sidebar and toolbar.
    pub const fn full_bleed(self) -> bool {
        // A page that scrolls as one column passes beneath the chrome. Split
        // panes keep clear of it, and the Refraction Lab floats a toolbar of
        // its own.
        !matches!(
            self,
            Page::Launcher
                | Page::Runs
                | Page::Workspace
                | Page::Secrets
                | Page::Settings
                | Page::Refraction
        )
    }

    pub fn slug(self) -> String {
        self.title()
            .to_lowercase()
            .replace(" & ", "-")
            .replace(' ', "-")
    }

    pub fn from_slug(slug: &str) -> Option<Page> {
        Self::all().find(|p| p.slug() == slug)
    }

    pub const fn icon(self) -> IconName {
        match self {
            Page::Overview => IconName::LayoutDashboard,
            Page::Colors => IconName::Palette,
            Page::Typography => IconName::CaseSensitive,
            Page::Shape => IconName::Frame,
            Page::Motion => IconName::Zap,
            Page::Materials => IconName::Layers,
            Page::NativeOverlays => IconName::PanelTop,
            Page::Refraction => IconName::Sparkles,
            Page::Playground => IconName::SlidersHorizontal,
            Page::Diagnostics => IconName::Gauge,
            Page::Buttons => IconName::MousePointerClick,
            Page::Selection => IconName::SquareCheck,
            Page::Inputs => IconName::TextCursorInput,
            Page::Display => IconName::LayoutGrid,
            Page::Navigation => IconName::PanelLeft,
            Page::Overlays => IconName::AppWindow,
            Page::Data => IconName::Table,
            Page::Developer => IconName::SquareTerminal,
            Page::Patterns => IconName::LayoutList,
            Page::Atlas => IconName::Earth,
            Page::Launcher => IconName::Command,
            Page::Runs => IconName::Activity,
            Page::Dashboard => IconName::ChartColumn,
            Page::Settings => IconName::Settings,
            Page::Workspace => IconName::Code,
            Page::Secrets => IconName::KeyRound,
        }
    }
}

/// Benchmark mode: measures time-to-first-frame and frame pacing, prints a
/// JSON line and quits.
pub struct Bench {
    pub started: Instant,
    pub first_frame: Option<f64>,
    pub frames: Vec<f64>,
    pub last: Option<Instant>,
    pub target_frames: usize,
}

/// Overlay to open at startup (`--demo-overlay`), for evidence capture.
pub static DEMO_OVERLAY: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// `--scroll <points>`: how far down the first page starts, for captures.
pub static START_SCROLL: std::sync::OnceLock<f32> = std::sync::OnceLock::new();

/// `--open <n>`: Atlas starts with its n-th place open, for captures.
pub static START_OPEN: std::sync::OnceLock<usize> = std::sync::OnceLock::new();

/// `--inspector`: the theme inspector starts open, for captures.
pub static START_INSPECTOR: std::sync::OnceLock<()> = std::sync::OnceLock::new();

/// `--collapsed`: the sidebar starts as an icon rail, for captures.
pub static START_COLLAPSED: std::sync::OnceLock<()> = std::sync::OnceLock::new();

pub struct Gallery {
    pub page: Page,
    pub show_inspector: bool,
    focus: FocusHandle,
    pub bench: Option<Bench>,
    // Demo state.
    pub switches: [bool; 4],
    pub checks: [bool; 3],
    pub radio: usize,
    pub segment: usize,
    pub view_mode: usize,
    pub chips: [bool; 5],
    pub tab: usize,
    pub pill: usize,
    pub page_num: usize,
    pub loading: bool,
    pub replay: usize,
    pub expanded: bool,
    pub material: Material,
    pub material_role: usize,
    pub tinted: bool,
    pub log_level: LogLevel,
    pub volume: Entity<SliderState>,
    pub text_size: Entity<SliderState>,
    pub name: Entity<InputState>,
    pub email: Entity<InputState>,
    pub search: Entity<InputState>,
    pub notes: Entity<TextareaState>,
    pub region: Entity<SelectState<SearchableVec<SharedString>>>,
    pub editor: Entity<EditorState>,
    pub diff: Option<Entity<DiffState>>,
    pub table: Entity<TableState<DeployTable>>,
    pub tree: Entity<TreeState>,
    pub logs: Rc<Vec<LogLine>>,
    pub secrets: Vec<Secret>,
    pub secret: usize,
    pub reveal: bool,
    pub settings_tab: usize,
    pub range: usize,
    pub launcher: LauncherState,
    pub atlas: crate::pages::AtlasState,
    pub runs: RunsState,
    pub workspace_tab: usize,
    /// The window is too narrow for a toolbar with every label.
    pub compact: bool,
    /// The picture story: where the open picture grew from, and whether it
    /// is closing.
    pub picture_open: Option<(prism_ui::gpui::Bounds<prism_ui::gpui::Pixels>, bool)>,
    pub overlay: Option<NativeOverlay>,
    pub last_menu_choice: Option<SharedString>,
    pub refraction_scroll: ScrollHandle,
    /// The page rendered last, to start a new one at the top.
    shown_page: Option<Page>,
    pub refraction_auto: bool,
    _subscriptions: Vec<Subscription>,
}

impl Gallery {
    /// Opens `--demo-overlay` shortly after the first frame.
    fn schedule_demo_overlay(window: &mut Window, cx: &mut Context<Self>) {
        let Some(kind) = DEMO_OVERLAY.get() else {
            return;
        };
        cx.spawn_in(window, async move |g, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(700))
                .await;
            let _ = g.update_in(cx, |g, window, cx| {
                crate::pages::open_demo_overlay(kind, g, window, cx)
            });
        })
        .detach();
    }

    pub fn new(page: Page, bench: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::schedule_demo_overlay(window, cx);
        if let Some(offset) = START_SCROLL.get().copied() {
            // Once the page has been laid out, so the offset is in range.
            cx.spawn_in(window, async move |g, cx| {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(400))
                    .await;
                let _ = g.update(cx, |_, cx| {
                    crate::story::page_scroll().set_offset(point(px(0.), px(-offset)));
                    cx.notify();
                });
            })
            .detach();
        }
        let volume = cx.new(|_| SliderState::new().min(0.).max(100.).default_value(60.));
        let base_size = cx.prism().settings().text_size;
        let text_size = cx.new(|_| {
            SliderState::new()
                .min(11.)
                .max(17.)
                .step(1.)
                .default_value(base_size)
        });
        let name = cx.new(|cx| InputState::new(window, cx).placeholder("Ada Lovelace"));
        let email = cx.new(|cx| InputState::new(window, cx).placeholder("ada@example.com"));
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search components…"));
        let notes = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(4)
                .placeholder("Release notes…")
        });
        let regions: Vec<SharedString> = [
            "us-east-1",
            "us-west-2",
            "eu-central-1",
            "eu-west-1",
            "ap-northeast-1",
            "sa-east-1",
        ]
        .into_iter()
        .map(Into::into)
        .collect();
        let region = cx.new(|cx| SelectState::new(SearchableVec::new(regions), None, window, cx));
        let editor = code_editor_state("rust", data::SAMPLE_CODE, window, cx);
        let diff = diff_state(data::SAMPLE_PATCH, cx).ok();
        let table =
            cx.new(|cx| TableState::new(DeployTable::new(data::deploys(2_000)), window, cx));
        let tree = cx.new(|cx| {
            let mut tree = TreeState::new(cx).items(data::file_tree());
            let open = tree.index_of(&"src/ui/sidebar.rs".into());
            tree.set_selected_index(open, cx);
            tree
        });
        let subs = vec![cx.subscribe(&text_size, |_, _, ev: &SliderEvent, cx| {
            if let SliderEvent::Change(SliderValue::Single(v))
            | SliderEvent::Release(SliderValue::Single(v)) = ev
            {
                let v = v.round();
                if (cx.prism().settings().text_size - v).abs() > 0.1 {
                    Prism::update(cx, |s| s.text_size = v);
                }
            }
        })];
        Self {
            page,
            show_inspector: START_INSPECTOR.get().is_some(),
            focus: cx.focus_handle(),
            bench: bench.then(|| Bench {
                started: crate::started(),
                first_frame: None,
                frames: vec![],
                last: None,
                target_frames: 240,
            }),
            switches: [true, false, true, false],
            checks: [true, false, false],
            radio: 0,
            segment: 1,
            view_mode: 0,
            chips: [true, false, true, false, false],
            tab: 0,
            pill: 4,
            page_num: 4,
            loading: false,
            replay: 0,
            expanded: true,
            material: Material::Glass,
            material_role: 0,
            tinted: false,
            log_level: LogLevel::Trace,
            volume,
            text_size,
            name,
            email,
            search,
            notes,
            region,
            editor,
            diff,
            table,
            tree,
            logs: data::logs(50_000),
            secrets: data::secrets(),
            secret: 0,
            reveal: false,
            settings_tab: 0,
            range: 1,
            launcher: LauncherState::new(window, cx),
            atlas: {
                let mut atlas = crate::pages::AtlasState::new(window, cx);
                if let Some(place) = START_OPEN.get() {
                    atlas.open_place(*place, window);
                }
                atlas
            },
            runs: RunsState::default(),
            workspace_tab: 0,
            compact: false,
            picture_open: None,
            overlay: None,
            last_menu_choice: None,
            refraction_scroll: ScrollHandle::new(),
            shown_page: None,
            refraction_auto: false,
            _subscriptions: subs,
        }
    }

    /// Adapts a state mutation to a value-carrying PRISM callback.
    pub fn on<T: 'static>(
        cx: &Context<Self>,
        f: impl Fn(&mut Gallery, T, &mut Window, &mut Context<Gallery>) + 'static,
    ) -> impl Fn(T, &mut Window, &mut App) + 'static {
        let this = cx.entity().downgrade();
        move |v, window, cx| {
            let _ = this.update(cx, |g, cx| {
                f(g, v, window, cx);
                cx.notify();
            });
        }
    }

    /// Adapts a state mutation to a click callback.
    pub fn click(
        cx: &Context<Self>,
        f: impl Fn(&mut Gallery, &mut Window, &mut Context<Gallery>) + 'static,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let this = cx.entity().downgrade();
        move |_, window, cx| {
            let _ = this.update(cx, |g, cx| {
                f(g, window, cx);
                cx.notify();
            });
        }
    }

    /// Adapts a state mutation to a plain callback.
    pub fn act(
        cx: &Context<Self>,
        f: impl Fn(&mut Gallery, &mut Window, &mut Context<Gallery>) + 'static,
    ) -> impl Fn(&mut Window, &mut App) + 'static {
        let this = cx.entity().downgrade();
        move |window, cx| {
            let _ = this.update(cx, |g, cx| {
                f(g, window, cx);
                cx.notify();
            });
        }
    }

    fn open_palette(&mut self, _: &OpenPalette, window: &mut Window, cx: &mut Context<Self>) {
        let pages: Vec<Page> = Page::all().collect();
        let mut groups = vec![];
        for (title, section) in Page::SECTIONS {
            let mut g = CommandGroup::new().label(title);
            for p in section.iter() {
                g = g.item(
                    CommandItem::new()
                        .label(p.title())
                        .icon(p.icon())
                        .keywords([p.slug()]),
                );
            }
            groups.push(g);
        }
        let mut theme = CommandGroup::new().label("Visual language");
        for l in VisualLanguage::ALL {
            theme = theme.item(
                CommandItem::new()
                    .label(format!("Use {}", l.name()))
                    .icon(IconName::Palette),
            );
        }
        groups.push(theme);
        let this = cx.entity().downgrade();
        let section_sizes: Vec<usize> = Page::SECTIONS.iter().map(|(_, s)| s.len()).collect();
        open_command_palette(window, cx, groups, move |group, item, _, cx| {
            if group < section_sizes.len() {
                let offset: usize = section_sizes[..group].iter().sum();
                if let Some(page) = pages.get(offset + item).copied() {
                    let _ = this.update(cx, |g, cx| {
                        g.page = page;
                        cx.notify();
                    });
                }
            } else if let Some(l) = VisualLanguage::ALL.get(item).copied() {
                Prism::update(cx, |s| s.language = l);
            }
        });
    }

    /// Esc leaves the place that is open in Atlas.
    fn go_back(&mut self, _: &GoBack, _: &mut Window, cx: &mut Context<Self>) {
        if self.page == Page::Atlas && self.atlas.close() {
            cx.notify();
        } else {
            cx.propagate();
        }
    }

    fn toggle_inspector(&mut self, _: &ToggleInspector, _: &mut Window, cx: &mut Context<Self>) {
        self.show_inspector = !self.show_inspector;
        cx.notify();
    }

    fn next_language(&mut self, _: &NextLanguage, _: &mut Window, cx: &mut Context<Self>) {
        let current = cx.prism().language();
        let ix = VisualLanguage::ALL
            .iter()
            .position(|l| *l == current)
            .unwrap_or(0);
        let next = VisualLanguage::ALL[(ix + 1) % VisualLanguage::ALL.len()];
        Prism::update(cx, |s| s.language = next);
    }

    fn toggle_appearance(&mut self, _: &ToggleAppearance, _: &mut Window, cx: &mut Context<Self>) {
        let next = if cx.prism().is_dark() {
            ColorMode::Light
        } else {
            ColorMode::Dark
        };
        Prism::update(cx, |s| s.color_mode = next);
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> AnyElement {
        // Atlas is a whole application: it brings its own navigation.
        if self.page == Page::Atlas {
            return crate::pages::atlas_sidebar(self, cx)
                .collapsed(START_COLLAPSED.get().is_some())
                .into_any_element();
        }
        let mut sidebar = Sidebar::new("gallery-nav")
            .width(228.)
            .collapsed(START_COLLAPSED.get().is_some())
            .header(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(crate::brand::mark(20., cx))
                    .child(Text::headline("PRISM"))
                    .child(
                        Badge::new(concat!("v", env!("CARGO_PKG_VERSION"))).status(Status::Neutral),
                    ),
            );
        for (title, pages) in Page::SECTIONS {
            let mut section = if title == "Gallery" {
                SidebarSection::untitled()
            } else {
                SidebarSection::new(title)
            };
            for p in pages.iter().copied() {
                section = section.item(
                    SidebarItem::new(
                        SharedString::from(format!("nav-{}", p.slug())),
                        p.title(),
                        p.icon(),
                    )
                    .selected(self.page == p)
                    .on_click(Self::click(cx, move |g, _, _| g.page = p)),
                );
            }
            sidebar = sidebar.section(section);
        }
        sidebar.into_any_element()
    }

    fn toolbar(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.page == Page::Atlas {
            return crate::pages::atlas_toolbar(self, cx).into_any_element();
        }
        let (language, dark) = (cx.prism().language(), cx.prism().is_dark());
        let glass = language == VisualLanguage::LiquidGlass;
        let lang_ix = VisualLanguage::ALL
            .iter()
            .position(|l| *l == language)
            .unwrap_or(0);
        // A full-bleed page carries its own title, so the toolbar holds only
        // glass controls and the content shows through its scroll edge.
        let title = (!self.page.full_bleed()).then(|| Text::headline(self.page.title()));
        Toolbar::new("gallery-toolbar")
            .when_some(title, |toolbar, title| toolbar.title(title))
            .trailing(
                ToolbarGroup::new("toolbar-language-group").child(
                    // In Liquid Glass the group is the track.
                    SegmentedControl::new("toolbar-language")
                        .size(if glass {
                            ControlSize::Medium
                        } else {
                            ControlSize::Small
                        })
                        .appearance(!glass)
                        .options(["Glass", "Material", "Professional", "Minimal"])
                        .selected(lang_ix)
                        .on_select(|ix, _, cx| {
                            Prism::update(cx, |s| s.language = VisualLanguage::ALL[ix])
                        }),
                ),
            )
            .trailing(
                ToolbarGroup::new("toolbar-actions")
                    .child(
                        IconButton::new(
                            "toggle-appearance",
                            if dark { IconName::Sun } else { IconName::Moon },
                            if dark {
                                "Use light appearance"
                            } else {
                                "Use dark appearance"
                            },
                        )
                        .shortcut("⇧⌘L")
                        .on_click(|_, window, cx| {
                            window.dispatch_action(ToggleAppearance.boxed_clone(), cx)
                        }),
                    )
                    .child(
                        IconButton::new("open-palette", IconName::Search, "Search")
                            .shortcut("⌘K")
                            .on_click(Self::click(cx, |g, window, cx| {
                                g.open_palette(&OpenPalette, window, cx)
                            })),
                    )
                    .child(
                        IconButton::new(
                            "toggle-inspector",
                            IconName::PanelRight,
                            "Theme inspector",
                        )
                        .shortcut("⌘I")
                        .selected(self.show_inspector)
                        .on_click(Self::click(cx, |g, _, _| {
                            g.show_inspector = !g.show_inspector
                        })),
                    ),
            )
            .into_any_element()
    }

    fn inspector(&self, cx: &mut Context<Self>) -> AnyElement {
        let prism = cx.prism();
        let s = *prism.settings();
        let c = *prism.colors();
        let language = prism.language();
        let mode_ix = match s.color_mode {
            ColorMode::System => 0,
            ColorMode::Light => 1,
            ColorMode::Dark => 2,
        };
        let density_ix = Density::ALL
            .iter()
            .position(|d| *d == s.density)
            .unwrap_or(1);
        let policy_ix = PerformancePolicy::ALL
            .iter()
            .position(|p| *p == s.performance_policy)
            .unwrap_or(0);
        let brands: [(Option<Rgba>, &str); 7] = [
            (None, "Language default"),
            (Some(Rgba::hex(0x0A84FF)), "Blue"),
            (Some(Rgba::hex(0x7C3AED)), "Violet"),
            (Some(Rgba::hex(0xE11D48)), "Rose"),
            (Some(Rgba::hex(0xEA580C)), "Orange"),
            (Some(Rgba::hex(0x059669)), "Emerald"),
            (Some(Rgba::hex(0x0F766E)), "Teal"),
        ];
        let ambients: [(Option<Rgba>, &str); 5] = [
            (None, "Neutral"),
            (Some(crate::AMBIENTS[0].1), "Ember"),
            (Some(crate::AMBIENTS[1].1), "Night"),
            (Some(crate::AMBIENTS[2].1), "Wine"),
            (Some(crate::AMBIENTS[3].1), "Moss"),
        ];
        let default_brand = language.default_brand(if prism.is_dark() {
            prism_ui::tokens::Appearance::Dark
        } else {
            prism_ui::tokens::Appearance::Light
        });
        let detected = prism.detected_capabilities().accessibility;
        let override_switch =
            |id: &'static str,
             label: &'static str,
             value: Option<bool>,
             system: bool,
             set: fn(&mut PrismSettings, Option<bool>)| {
                Switch::new(id)
                    .label(label)
                    .size(ControlSize::Small)
                    .checked(value.unwrap_or(system))
                    .on_change(move |on, _, cx| {
                        Prism::update(cx, |s| set(s, if on == system { None } else { Some(on) }));
                    })
            };
        div()
            .id("inspector")
            .w(px(268.))
            .h_full()
            .flex_shrink_0()
            .overflow_y_scroll()
            .border_l_1()
            .border_color(c.separator.hsla())
            .p(px(16.))
            .flex()
            .flex_col()
            .gap(px(18.))
            .child(Text::headline("Theme"))
            .child(Field::new(
                "Visual language",
                div().flex().flex_col().gap(px(8.)).children(
                    VisualLanguage::ALL.iter().enumerate().map(|(i, l)| {
                        let l = *l;
                        Radio::new(SharedString::from(format!("lang-{}", l.slug())), l.name())
                            .checked(l == language)
                            .position(i + 1, VisualLanguage::ALL.len())
                            .on_select(move |_, cx| Prism::update(cx, |s| s.language = l))
                    }),
                ),
            ))
            .child(Field::new(
                "Appearance",
                SegmentedControl::new("inspector-mode")
                    .size(ControlSize::Small)
                    .full_width()
                    .option_with_icon("Auto", IconName::Monitor)
                    .option_with_icon("Light", IconName::Sun)
                    .option_with_icon("Dark", IconName::Moon)
                    .selected(mode_ix)
                    .on_select(|ix, _, cx| {
                        Prism::update(cx, |s| {
                            s.color_mode =
                                [ColorMode::System, ColorMode::Light, ColorMode::Dark][ix]
                        })
                    }),
            ))
            .child(Field::new(
                "Brand color",
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.))
                    .children(brands.iter().enumerate().map(|(i, (brand, label))| {
                        let brand = *brand;
                        let color = brand.unwrap_or(default_brand);
                        let selected = s.brand == brand;
                        div()
                            .id(SharedString::from(format!("brand-{i}")))
                            .size(px(26.))
                            .rounded_full()
                            .bg(color.hsla())
                            .border_2()
                            .border_color(if selected { c.text } else { Rgba::TRANSPARENT }.hsla())
                            .cursor_pointer()
                            .tooltip({
                                let label = label.to_string();
                                move |window, cx| {
                                    prism_ui::kit::Tooltip::new(label.clone()).build(window, cx)
                                }
                            })
                            .on_click(move |_, _, cx| Prism::update(cx, |s| s.brand = brand))
                    })),
            ))
            .child(Field::new(
                "Ambient tint",
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.))
                    .children(ambients.iter().enumerate().map(|(i, (ambient, label))| {
                        let ambient = *ambient;
                        let selected = s.ambient == ambient;
                        div()
                            .id(SharedString::from(format!("ambient-{i}")))
                            .size(px(26.))
                            .rounded_full()
                            .bg(ambient.unwrap_or(c.control).hsla())
                            .border_2()
                            .border_color(if selected { c.text } else { Rgba::TRANSPARENT }.hsla())
                            .cursor_pointer()
                            .tooltip({
                                let label = label.to_string();
                                move |window, cx| {
                                    prism_ui::kit::Tooltip::new(label.clone()).build(window, cx)
                                }
                            })
                            .on_click(move |_, _, cx| Prism::update(cx, |s| s.ambient = ambient))
                    })),
            ))
            .child(Field::new(
                "Density",
                SegmentedControl::new("inspector-density")
                    .size(ControlSize::Small)
                    .full_width()
                    .options(Density::ALL.iter().map(|d| d.name()))
                    .selected(density_ix)
                    .on_select(|ix, _, cx| Prism::update(cx, |s| s.density = Density::ALL[ix])),
            ))
            .child(
                Field::new(
                    "Performance policy",
                    SegmentedControl::new("inspector-policy")
                        .size(ControlSize::Small)
                        .full_width()
                        .options(PerformancePolicy::ALL.iter().map(|p| p.name()))
                        .selected(policy_ix)
                        .on_select(|ix, _, cx| {
                            Prism::update(cx, |s| {
                                s.performance_policy = PerformancePolicy::ALL[ix]
                            })
                        }),
                )
                .description(match s.performance_policy {
                    PerformancePolicy::Balanced => {
                        "Native chrome, emulated inline cards, 8 in-window native materials per window."
                    }
                    PerformancePolicy::Performance => {
                        "In-window surfaces emulated; native only in overlay windows."
                    }
                    PerformancePolicy::VisualFidelity => "Every native material, no budget.",
                }),
            )
            .child(
                Field::new("Text size", prism_ui::Slider::new(&self.text_size))
                    .description(format!("{} pt base", s.text_size)),
            )
            .child(
                Field::new(
                    "Accessibility",
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .child(override_switch(
                            "a11y-contrast",
                            "Increase contrast",
                            s.increase_contrast,
                            detected.increase_contrast,
                            |s, v| s.increase_contrast = v,
                        ))
                        .child(override_switch(
                            "a11y-motion",
                            "Reduce motion",
                            s.reduce_motion,
                            detected.reduce_motion,
                            |s, v| s.reduce_motion = v,
                        ))
                        .child(override_switch(
                            "a11y-transparency",
                            "Reduce transparency",
                            s.reduce_transparency,
                            detected.reduce_transparency,
                            |s, v| s.reduce_transparency = v,
                        )),
                )
                .description("Overrides for previewing fallbacks; off matches the system."),
            )
            .child(
                Button::new("reset-theme", "Reset to defaults")
                    .ghost()
                    .small()
                    .icon(IconName::RotateCcw)
                    .on_click(|_, _, cx| Prism::update(cx, |s| *s = PrismSettings::default())),
            )
            .into_any_element()
    }

    fn tick_bench(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(bench) = self.bench.as_mut() else {
            return;
        };
        let now = Instant::now();
        if bench.first_frame.is_none() {
            bench.first_frame = Some(now.duration_since(bench.started).as_secs_f64() * 1000.0);
        } else if let Some(last) = bench.last {
            bench
                .frames
                .push(now.duration_since(last).as_secs_f64() * 1000.0);
        }
        bench.last = Some(now);
        // Keep the scene changing so every frame does real work.
        self.replay = self.replay.wrapping_add(1);
        if bench.frames.len() >= bench.target_frames {
            let mut f = bench.frames.clone();
            f.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let pct = |p: f64| f[((f.len() as f64 - 1.0) * p).round() as usize];
            let mean = f.iter().sum::<f64>() / f.len() as f64;
            println!(
                "{{\"bench\":\"gallery\",\"page\":\"{}\",\"language\":\"{}\",\"first_frame_ms\":{:.1},\"frames\":{},\"frame_ms_mean\":{:.2},\"frame_ms_p50\":{:.2},\"frame_ms_p95\":{:.2},\"frame_ms_p99\":{:.2},\"frame_ms_max\":{:.2}}}",
                self.page.slug(),
                cx.prism().language().slug(),
                bench.first_frame.unwrap_or_default(),
                f.len(),
                mean,
                pct(0.5),
                pct(0.95),
                pct(0.99),
                f[f.len() - 1]
            );
            cx.quit();
            return;
        }
        window.request_animation_frame();
    }
}

impl Focusable for Gallery {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.tick_bench(window, cx);
        // Every page starts at the top.
        if self
            .shown_page
            .replace(self.page)
            .is_some_and(|shown| shown != self.page)
        {
            crate::story::page_scroll().set_offset(point(px(0.), px(0.)));
        }
        self.compact = window.viewport_size().width < px(900.);
        let body = pages::render(self, window, cx);
        let sidebar = self.sidebar(cx);
        let toolbar = self.toolbar(cx);
        let inspector = self.show_inspector.then(|| self.inspector(cx));
        div()
            .size_full()
            .track_focus(&self.focus)
            .key_context("PrismGallery")
            .on_action(cx.listener(Self::open_palette))
            .on_action(cx.listener(Self::toggle_inspector))
            .on_action(cx.listener(Self::next_language))
            .on_action(cx.listener(Self::toggle_appearance))
            .on_action(cx.listener(Self::go_back))
            .child(
                AppShell::new()
                    .sidebar(sidebar)
                    .toolbar(toolbar)
                    // An open place is one picture: nothing scrolls beneath
                    // the toolbar, whatever the library behind it did.
                    .when(self.page == Page::Atlas && self.atlas.is_open(), |shell| {
                        shell.scroll_edge(ScrollEdge::None)
                    })
                    // Overview and Dashboard are designed to pass beneath the
                    // chrome; the other pages keep clear of it.
                    .full_bleed_content(if self.page.full_bleed() {
                        div().flex_1().min_w_0().h_full().child(body)
                    } else {
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .child(SafeAreaView::new(body))
                    })
                    .when_some(inspector, |shell, i| shell.inspector(i)),
            )
    }
}
