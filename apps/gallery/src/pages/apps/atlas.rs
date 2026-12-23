//! Atlas: a personal library of places. A picture leads, the collection
//! follows as a mosaic, and the place you choose grows to fill the window.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use prism_ui::gpui::{
    self, AnyElement, App, AppContext as _, Bounds, Context, Entity, Image, ImageFormat,
    ImageSource, IntoElement, ParentElement, Pixels, RenderImage, SharedString, Styled, Window,
    div, px,
};
use prism_ui::kit::{Input, InputState};
use prism_ui::prelude::*;

use super::atlas_art::{SCENES, paint};
use crate::app::{Gallery, Page as Route};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Mountains,
    Water,
    Deserts,
    Night,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Mountains, Kind::Water, Kind::Deserts, Kind::Night];

    pub const fn title(self) -> &'static str {
        match self {
            Kind::Mountains => "Mountains",
            Kind::Water => "Coasts & Lakes",
            Kind::Deserts => "Deserts",
            Kind::Night => "Night Skies",
        }
    }

    pub const fn icon(self) -> IconName {
        match self {
            Kind::Mountains => IconName::Mountain,
            Kind::Water => IconName::WavesHorizontal,
            Kind::Deserts => IconName::Sun,
            Kind::Night => IconName::Moon,
        }
    }
}

struct Place {
    name: &'static str,
    country: &'static str,
    /// When it was visited; `None` for a place still on the list.
    visited: Option<&'static str>,
    kind: Kind,
    /// What the picture shows.
    picture: &'static str,
    note: &'static str,
    /// Cells in the mosaic of the whole library.
    span: (usize, usize),
}

/// In the order of `atlas_art::SCENES`. The first is the one featured.
const PLACES: [Place; 12] = [
    Place {
        name: "Lofoten",
        country: "Norway",
        visited: Some("March 2024"),
        kind: Kind::Water,
        picture: "Peaks above a fjord at dusk",
        note: "Four days in Reine. The road to Å ends at the sea.",
        span: (1, 1),
    },
    Place {
        name: "Torres del Paine",
        country: "Chile",
        visited: Some("January 2023"),
        kind: Kind::Mountains,
        picture: "Granite towers on a clear morning",
        note: "The W trek, east to west. Start before six for the towers.",
        span: (2, 2),
    },
    Place {
        name: "Wadi Rum",
        country: "Jordan",
        visited: Some("October 2022"),
        kind: Kind::Deserts,
        picture: "Sandstone hills in the late afternoon",
        note: "Slept in the open. The sand keeps the heat until midnight.",
        span: (1, 1),
    },
    Place {
        name: "Tromsø",
        country: "Norway",
        visited: Some("February 2024"),
        kind: Kind::Night,
        picture: "Green aurora over a dark fjord",
        note: "Clear on the third night, an hour north of the city.",
        span: (1, 1),
    },
    Place {
        name: "Isle of Skye",
        country: "Scotland",
        visited: None,
        kind: Kind::Mountains,
        picture: "Green hills fading into mist",
        note: "The Quiraing loop, in May, before the midges.",
        span: (2, 1),
    },
    Place {
        name: "Kawaguchiko",
        country: "Japan",
        visited: Some("November 2023"),
        kind: Kind::Water,
        picture: "A still lake before sunrise",
        note: "North shore at five in the morning. Nobody else was there.",
        span: (1, 1),
    },
    Place {
        name: "Sossusvlei",
        country: "Namibia",
        visited: None,
        kind: Kind::Deserts,
        picture: "Red dunes under a high sun",
        note: "Dune 45 at dawn, then Deadvlei while the shadows are long.",
        span: (2, 1),
    },
    Place {
        name: "Dolomites",
        country: "Italy",
        visited: Some("September 2021"),
        kind: Kind::Mountains,
        picture: "Pale ridges in pink evening light",
        note: "Tre Cime from Rifugio Locatelli. Book the hut in spring.",
        span: (1, 1),
    },
    Place {
        name: "Big Sur",
        country: "United States",
        visited: Some("June 2022"),
        kind: Kind::Water,
        picture: "The sun low over the Pacific",
        note: "Highway 1, north to south, so the ocean is on your side.",
        span: (1, 1),
    },
    Place {
        name: "Atacama",
        country: "Chile",
        visited: None,
        kind: Kind::Night,
        picture: "Stars over dark dunes",
        note: "New moon in April. Bring the tripod and a second battery.",
        span: (1, 1),
    },
    Place {
        name: "Banff",
        country: "Canada",
        visited: Some("July 2019"),
        kind: Kind::Water,
        picture: "Peaks mirrored in a glacial lake",
        note: "Moraine Lake by the first shuttle. The colour peaks in July.",
        span: (2, 2),
    },
    Place {
        name: "Serengeti",
        country: "Tanzania",
        visited: None,
        kind: Kind::Deserts,
        picture: "The sun setting over the plain",
        note: "The crossing at the Mara river, late August.",
        span: (2, 1),
    },
];

/// The place the hero shows.
const FEATURED: usize = 0;

impl Place {
    fn subtitle(&self) -> String {
        match self.visited {
            Some(when) => format!("{} · {when}", self.country),
            None => format!("{} · On your list", self.country),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Detail {
    /// For a tile of the mosaic.
    Tile,
    /// For the hero, which is much wider than it is tall.
    Wide,
    /// For an open place.
    Full,
}

impl Detail {
    const fn size(self) -> (u32, u32) {
        match self {
            Detail::Tile => (720, 480),
            Detail::Wide => (2240, 960),
            Detail::Full => (1920, 1200),
        }
    }
}

#[derive(Clone, Copy)]
struct Open {
    place: usize,
    /// The tile it grew from, in the window.
    from: Bounds<Pixels>,
    closing: bool,
}

pub struct AtlasState {
    query: Entity<InputState>,
    /// All, visited, or still on the list.
    view: usize,
    collection: Option<Kind>,
    open: Option<Open>,
    images: HashMap<(usize, Detail), Arc<RenderImage>>,
    painting: HashSet<(usize, Detail)>,
}

impl AtlasState {
    pub fn new(window: &mut Window, cx: &mut Context<Gallery>) -> Self {
        let query = cx.new(|cx| InputState::new(window, cx).placeholder("Search"));
        cx.observe(&query, |_, _, cx| cx.notify()).detach();
        Self {
            query,
            view: 0,
            collection: None,
            open: None,
            images: HashMap::new(),
            painting: HashSet::new(),
        }
    }

    /// Whether a place fills the window.
    pub fn is_open(&self) -> bool {
        self.open.is_some_and(|open| !open.closing)
    }

    /// Opens a place by its position in the library, as a click on its tile
    /// would (for captures).
    pub fn open_place(&mut self, place: usize, window: &Window) {
        let size = window.viewport_size();
        self.open = Some(Open {
            place: place.min(PLACES.len() - 1),
            from: Bounds {
                origin: prism_ui::gpui::point(size.width * 0.4, size.height * 0.4),
                size: size.map(|side| side * 0.2),
            },
            closing: false,
        });
    }

    /// Starts closing the open place. `false` if none is open.
    pub fn close(&mut self) -> bool {
        match &mut self.open {
            Some(open) if !open.closing => {
                open.closing = true;
                true
            }
            _ => false,
        }
    }
}

/// The picture of `place`, painted off the main thread the first time it is
/// asked for. `None` until it is ready.
fn image(
    g: &mut Gallery,
    place: usize,
    detail: Detail,
    cx: &mut Context<Gallery>,
) -> Option<Arc<RenderImage>> {
    let key = (place, detail);
    if let Some(image) = g.atlas.images.get(&key) {
        return Some(image.clone());
    }
    if g.atlas.painting.insert(key) {
        let renderer = cx.svg_renderer();
        cx.spawn(async move |g, cx| {
            let image = cx
                .background_spawn(async move {
                    let (width, height) = detail.size();
                    let file = paint(&SCENES[place], width, height);
                    Image::from_bytes(ImageFormat::Bmp, file)
                        .to_image_data(renderer)
                        .ok()
                })
                .await;
            let _ = g.update(cx, |g, cx| {
                g.atlas.painting.remove(&key);
                if let Some(image) = image {
                    g.atlas.images.insert(key, image);
                    cx.notify();
                }
            });
        })
        .detach();
    }
    None
}

/// The best picture of `place` there is right now: the one asked for, or
/// the tile's while that one is painted.
fn best_image(
    g: &mut Gallery,
    place: usize,
    detail: Detail,
    cx: &mut Context<Gallery>,
) -> Option<ImageSource> {
    let wanted = image(g, place, detail, cx);
    wanted
        .or_else(|| g.atlas.images.get(&(place, Detail::Tile)).cloned())
        .map(ImageSource::Render)
}

/// A small picture of the n-th place, for the component stories.
pub fn sample(g: &mut Gallery, place: usize, cx: &mut Context<Gallery>) -> Option<ImageSource> {
    image(g, place % PLACES.len(), Detail::Tile, cx).map(ImageSource::Render)
}

/// What stands in for a picture that is still being painted.
fn placeholder(cx: &App) -> gpui::Div {
    div()
        .size_full()
        .rounded(px(cx.prism().tokens().geometry.card_radius))
        .bg(cx.prism().colors().surface_sunken.hsla())
}

fn open_handler(
    place: usize,
    cx: &Context<Gallery>,
) -> impl Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static {
    let this = cx.entity().downgrade();
    move |from, _, cx| {
        let _ = this.update(cx, |g, cx| {
            g.atlas.open = Some(Open {
                place,
                from,
                closing: false,
            });
            cx.notify();
        });
    }
}

/// The places the sidebar, the view and the search leave.
fn shown(g: &Gallery, cx: &App) -> Vec<usize> {
    let query = g.atlas.query.read(cx).value().trim().to_lowercase();
    (0..PLACES.len())
        .filter(|&ix| {
            let place = &PLACES[ix];
            let in_view = match g.atlas.view {
                1 => place.visited.is_some(),
                2 => place.visited.is_none(),
                _ => true,
            };
            in_view
                && g.atlas.collection.is_none_or(|kind| place.kind == kind)
                && (query.is_empty()
                    || place.name.to_lowercase().contains(&query)
                    || place.country.to_lowercase().contains(&query))
        })
        .collect()
}

pub fn atlas(g: &mut Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let featured = &PLACES[FEATURED];
    let hero_height = (window.viewport_size().height.as_f32() * 0.56).clamp(280.0, 620.0);
    let hero = match best_image(g, FEATURED, Detail::Wide, cx) {
        Some(picture) => Picture::new("atlas-hero", picture, featured.picture)
            .full_bleed()
            .title(featured.name)
            .subtitle(featured.subtitle())
            .title_role(TextRole::LargeTitle)
            .on_open(open_handler(FEATURED, cx))
            .w_full()
            .h(px(hero_height))
            .into_any_element(),
        None => placeholder(cx)
            .rounded(px(0.0))
            .h(px(hero_height))
            .into_any_element(),
    };

    let places = shown(g, cx);
    // The whole library has a composed rhythm; a filtered one is a result.
    let whole = places.len() == PLACES.len();
    let heading = match (g.atlas.collection, g.atlas.view) {
        (Some(kind), _) => kind.title(),
        (None, 1) => "Visited",
        (None, 2) => "On Your List",
        _ => "All Places",
    };
    let visited = places
        .iter()
        .filter(|&&ix| PLACES[ix].visited.is_some())
        .count();
    let summary = match places.len() {
        0 => String::new(),
        1 => "1 place".into(),
        n if visited == n || visited == 0 => format!("{n} places"),
        n => format!("{n} places, {visited} visited"),
    };
    let collection: AnyElement = if places.is_empty() {
        EmptyState::new(IconName::MapPin, "No places match")
            .message("Try another name, or look in all places.")
            .into_any_element()
    } else {
        let mut mosaic = Mosaic::new("atlas-places", 240.0);
        for ix in places.into_iter().filter(|&ix| !whole || ix != FEATURED) {
            let place = &PLACES[ix];
            let (columns, rows) = if whole { place.span } else { (1, 1) };
            let tile = match image(g, ix, Detail::Tile, cx) {
                Some(picture) => Picture::new(
                    SharedString::from(format!("atlas-place-{ix}")),
                    picture,
                    place.picture,
                )
                .title(place.name)
                .subtitle(place.subtitle())
                .on_open(open_handler(ix, cx))
                .size_full()
                .into_any_element(),
                None => placeholder(cx).into_any_element(),
            };
            mosaic = mosaic.tile_spanning(columns, rows, tile);
        }
        mosaic.into_any_element()
    };

    let page = Page::untitled("atlas")
        .track_scroll(&crate::story::page_scroll())
        .max_width(1680.0)
        .hero(hero)
        .child(Section::new(heading).description(summary).child(collection));

    let detail = g.atlas.open.map(|open| {
        let place = &PLACES[open.place];
        let picture = best_image(g, open.place, Detail::Full, cx);
        let radius = cx.prism().tokens().geometry.card_radius;
        let this = cx.entity().downgrade();
        Expand::new(
            "atlas-detail",
            open.from,
            !open.closing,
            move |progress, _, cx| match picture {
                Some(picture) => Picture::new("atlas-open", picture, place.picture)
                    .full_bleed()
                    .radius(radius * (1.0 - progress))
                    .title(place.name)
                    .subtitle(place.subtitle())
                    .note(place.note)
                    .title_role(TextRole::LargeTitle)
                    .legend_opacity(progress)
                    .size_full()
                    .into_any_element(),
                None => placeholder(cx).into_any_element(),
            },
        )
        .on_closed(move |window, cx| {
            let _ = this.update(cx, |g, cx| {
                let Some(open) = g.atlas.open.take_if(|open| open.closing) else {
                    return;
                };
                // Only the open place needs its large picture.
                if let Some(image) = g.atlas.images.remove(&(open.place, Detail::Full)) {
                    let _ = window.drop_image(image);
                }
                cx.notify();
            });
        })
    });

    div()
        .relative()
        .size_full()
        .child(page)
        .children(detail)
        .into_any_element()
}

/// The sidebar while Atlas is shown: its own collections, and the way back.
pub fn sidebar(g: &Gallery, cx: &mut Context<Gallery>) -> Sidebar {
    let mut collections = SidebarSection::new("Collections");
    for kind in Kind::ALL {
        collections = collections.item(
            SidebarItem::new(
                SharedString::from(format!("atlas-{}", kind.title())),
                kind.title(),
                kind.icon(),
            )
            .selected(g.atlas.collection == Some(kind))
            .on_click(Gallery::click(cx, move |g, _, _| {
                g.atlas.collection = Some(kind);
                g.atlas.close();
            })),
        );
    }
    Sidebar::new("atlas-nav")
        .width(228.)
        .header(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(Icon::new(IconName::Earth).size(18.))
                .child(Text::headline("Atlas")),
        )
        .section(
            SidebarSection::untitled().item(
                SidebarItem::new("atlas-all", "All Places", IconName::Images)
                    .selected(g.atlas.collection.is_none())
                    .on_click(Gallery::click(cx, |g, _, _| {
                        g.atlas.collection = None;
                        g.atlas.close();
                    })),
            ),
        )
        .section(collections)
        .footer_section(
            SidebarSection::untitled().item(
                SidebarItem::new("atlas-leave", "PRISM Gallery", IconName::ArrowLeft)
                    .on_click(Gallery::click(cx, |g, _, _| g.page = Route::Overview)),
            ),
        )
}

/// The toolbar while Atlas is shown: few controls, and one tinted action.
pub fn toolbar(g: &Gallery, cx: &mut Context<Gallery>) -> Toolbar {
    let toolbar = Toolbar::new("atlas-toolbar");
    if let Some(open) = g.atlas.open.filter(|open| !open.closing) {
        let place = &PLACES[open.place];
        return toolbar
            .leading(
                ToolbarGroup::new("atlas-back").child(
                    IconButton::new("atlas-back-button", IconName::ChevronLeft, "Back")
                        .shortcut("esc")
                        .on_click(Gallery::click(cx, |g, _, _| {
                            g.atlas.close();
                        })),
                ),
            )
            .trailing(
                Button::new(
                    "atlas-plan",
                    if place.visited.is_some() {
                        "Plan Another Visit"
                    } else {
                        "Plan a Visit"
                    },
                )
                .primary()
                .toolbar_item(),
            );
    }
    toolbar
        .trailing(
            ToolbarGroup::new("atlas-view-group").child(
                SegmentedControl::new("atlas-view")
                    .size(ControlSize::Small)
                    .appearance(false)
                    .options(["All", "Visited", "On Your List"])
                    .selected(g.atlas.view)
                    .on_select({
                        let this = cx.entity().downgrade();
                        move |ix, _, cx| {
                            let _ = this.update(cx, |g, cx| {
                                g.atlas.view = ix;
                                cx.notify();
                            });
                        }
                    }),
            ),
        )
        .trailing(
            ToolbarGroup::new("atlas-search-group").child(
                div().w(px(if g.compact { 120. } else { 180. })).child(
                    control_sized(Input::new(&g.atlas.query), ControlSize::Small, cx)
                        .appearance(false)
                        .prefix(Icon::new(IconName::Search).tone(Tone::Tertiary)),
                ),
            ),
        )
        // A narrow window keeps the action and drops its label.
        .trailing(if g.compact {
            IconButton::new("atlas-add", IconName::Plus, "Add Place")
                .variant(ButtonVariant::Primary)
                .toolbar_item()
                .into_any_element()
        } else {
            Button::new("atlas-add", "Add Place")
                .icon(IconName::Plus)
                .primary()
                .toolbar_item()
                .into_any_element()
        })
}
