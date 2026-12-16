// the home page, a full bleed hero carousel and then youtube music's own home shelves over pure black and the top Aurora

use super::artwork::CoverStyle;
use super::hero::{Hero, HeroAction, Personal};
use super::sections::{self, Look, Own, Row};
use super::shelves::{self, Frame};
use super::Covers;
use crate::backend::LOCAL_LIKED_ID;
use crate::gfx::{Backdrop, Color, Edge, Fill, Rect, RuntimeShader, Scene};
use crate::theme::{bold, font, PLAY_BG, PLAY_INK, SURFACE, TEXT, TEXT_SECONDARY};
use crate::ui::{col, div, id, row, text, El, Ui};
use crate::widgets::bounce;
use kuro_core::library::{LibrarySnapshot, PlaylistSummary};
use kuro_core::recommend::RowKind;
use kuro_core::youtube::models::{FeedSection, HomePage, PlaylistItem, SongItem, YTItem};
use std::collections::HashMap;
use std::rc::Rc;

// the top bar's height, deep enough for the floating pill and sharp where it meets the page
const TOP_BAR: f32 = 112.0;

#[derive(Clone)]
pub struct AuroraLook {
    pub shader: Option<Rc<RuntimeShader>>,
    pub primary: Color,
    pub secondary: Color,
    pub time: f32,
    pub scroll_y: f32,
}

pub enum Feed {
    Loading,
    Ready(HomePage),
    Failed,
}

pub struct Home {
    pub feed: Feed,
    pub hero: Hero,
    library: Option<LibrarySnapshot>,
    recommended: Recommended,
    // built once when the feed, library or recommendations change, never inside a frame
    rows: Vec<Row>,
    rows_built: bool,
}

// home's recommendation rows by kind as they arrive, put in the phone's order, and the video rows from the artists played most
#[derive(Default)]
struct Recommended {
    by_kind: HashMap<RowKind, Vec<FeedSection>>,
    categories: Vec<FeedSection>,
    // every row for the carousel, new releases from your artists first, then what grew from your songs, your genres and your artists
    picks: Vec<FeedSection>,
    live_shows: Vec<SongItem>,
    music_videos: Vec<SongItem>,
}

impl Home {
    pub fn new() -> Self {
        Self {
            feed: Feed::Loading,
            hero: Hero::new(greeting()),
            library: None,
            recommended: Recommended::default(),
            rows: Vec::new(),
            rows_built: false,
        }
    }

    // one kind of recommendation row landed, and an empty one is a failed request so the rows already shown stay
    pub fn set_recommended(&mut self, kind: RowKind, rows: Vec<FeedSection>) {
        if rows.is_empty() {
            return;
        }
        let r = &mut self.recommended;
        r.by_kind.insert(kind, rows);
        let of = |kind| r.by_kind.get(&kind).map_or(&[][..], Vec::as_slice);
        r.categories = sections::categories(of(RowKind::BecauseYouLike), of(RowKind::MoreLike), of(RowKind::YourGenre), of(RowKind::NewFromArtists), of(RowKind::NewGenre));
        let order = [RowKind::NewFromArtists, RowKind::BecauseYouLike, RowKind::YourGenre, RowKind::MoreLike, RowKind::NewGenre];
        r.picks = order.iter().flat_map(|&k| of(k).iter().cloned()).collect();
        self.rebuild_rows();
    }

    pub fn set_artist_videos(&mut self, live: Vec<SongItem>, music: Vec<SongItem>) {
        if !live.is_empty() {
            self.recommended.live_shows = live;
        }
        if !music.is_empty() {
            self.recommended.music_videos = music;
        }
        self.rebuild_rows();
    }

    // updates the hero greeting when the user sets a profile name in onboarding
    pub fn set_greeting_name(&mut self, name: &str) {
        let trimmed = name.trim();
        let next = if trimmed.is_empty() { greeting() } else { format!("Hello, {trimmed}") };
        self.hero.set_greeting(next);
    }

    // stores a new feed state and rebuilds the ordered rows once
    #[allow(dead_code)]
    pub fn set_feed(&mut self, feed: Feed) {
        self.feed = feed;
        self.rebuild_rows();
    }

    // stores a fresh library snapshot and rebuilds the ordered rows once
    #[allow(dead_code)]
    pub fn set_library(&mut self, snapshot: LibrarySnapshot) {
        self.library = Some(snapshot);
        self.rebuild_rows();
    }

    fn rebuild_rows(&mut self) {
        let Feed::Ready(page) = &self.feed else {
            self.rows.clear();
            self.rows_built = false;
            return;
        };
        self.rows = arrange_rows(&page.sections, self.library.as_ref(), &self.recommended);
        self.rows_built = true;
    }

    // the first cover on the page, which colours the wash until something's picked
    pub fn first_cover(&self) -> Option<&str> {
        if let Some(url) = self.hero.active_cover() {
            return Some(url);
        }
        let Feed::Ready(page) = &self.feed else { return None };
        page.sections.iter().flat_map(|s| s.items.iter()).find_map(|i| i.thumbnail())
    }

    // updates the hero carousel cards, transitions, gacha spin, and swipe/click input
    pub fn update_hero(&mut self, ui: &Ui, viewport_h: f32, current: Option<&SongItem>, playing: bool, time: f32, aurora_active: bool) -> HeroAction {
        let page = match &self.feed {
            Feed::Ready(p) => Some(p),
            _ => None,
        };
        let personal = match &self.library {
            Some(lib) => Personal { recent: lib.recent_songs.first().or(lib.on_repeat.as_ref()), gacha: &lib.gacha_pool, picks: &self.recommended.picks },
            None => Personal { picks: &self.recommended.picks, ..Personal::default() },
        };
        self.hero.sync(page, current, personal, time);
        let scroll_y = ui.scroll_offset(id("home"));
        let scroll_p = (scroll_y / Hero::height_for(viewport_h, aurora_active).max(1.0)).clamp(0.0, 1.0);
        self.hero.update(ui, current, playing, scroll_p, time)
    }

    // renders the drifting KuroMusic Aurora glow over pure black across the full backdrop in Aurora-only mode
    pub fn backdrop(&self, scene: &mut Scene, area: Rect, aurora: Option<&AuroraLook>, show_hero: bool) {
        if show_hero && matches!(self.feed, Feed::Ready(_)) {
            return;
        }
        let Some(look) = aurora else { return };
        let max_scroll = (Hero::height_for(area.h, true) * 0.95).max(460.0);
        let p = (look.scroll_y / max_scroll).clamp(0.0, 1.0);
        let u = ((p - 0.15) / (0.85 - 0.15)).clamp(0.0, 1.0);
        let opacity = 1.0 - (u * u * (3.0 - 2.0 * u));
        paint_aurora(scene, area, look, opacity);
    }

    // the page under the top floating pill, sharp where it meets the content and blurring harder toward the window edge
    #[allow(dead_code)]
    pub fn top_bar(&self, scene: &mut Scene, area: Rect) {
        let bar = Rect::new(area.x, area.y, area.w, TOP_BAR);
        scene.backdrop(Backdrop::progressive(bar, 48.0, Edge::Top));
        let scrim = Fill::Linear { from: (0.0, bar.y), to: (0.0, bar.bottom()), start: Color::BLACK.with_alpha(0.45), end: Color::TRANSPARENT };
        scene.fill(bar, 0.0, scrim);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn view<'a>(
        &'a self,
        ui: &mut Ui,
        covers: &mut Covers<'_>,
        frame: &Frame,
        viewport_h: f32,
        current: Option<&SongItem>,
        playing: bool,
        time: f32,
        aurora: Option<AuroraLook>,
        show_hero: bool,
    ) -> El<'a> {
        let scroll_y = ui.scroll_offset(id("home"));
        let page = col().scroll_y(id("home")).w_full().h_full().pad(0.0, 0.0, 92.0, 0.0);
        match &self.feed {
            Feed::Loading => {
                let head_h = if show_hero { Hero::height_for(viewport_h, aurora.is_some()) } else { frame.top + 60.0 };
                let head = if aurora.is_some() {
                    div().w_full().h(head_h).no_shrink()
                } else {
                    div().w_full().h(head_h).no_shrink().bg(SURFACE.with_alpha(0.45))
                };
                page.child(head).children((0..3).map(|i| skeleton_shelf(i, frame)))
            }
            Feed::Failed => page.pad(96.0, 0.0, 92.0, 0.0).child(failed(ui, frame)),
            Feed::Ready(home) => {
                let (head_el, mut y, mut body) = if show_hero {
                    let has_aurora = aurora.is_some();
                    let h = Hero::height_for(viewport_h, has_aurora);
                    (
                        self.hero.view(ui, covers, frame, viewport_h, scroll_y, current, playing, time, aurora),
                        h - 6.0,
                        col().margin(-6.0, 0.0, 0.0, 0.0),
                    )
                } else {
                    let h = frame.top + 56.0;
                    (aurora_header(frame, h, scroll_y), h, col())
                };
                // only build shelves overlapping the viewport plus a generous overscan, replacing far ones with exact-height spacers
                let vis_top = scroll_y - 360.0;
                let vis_bot = scroll_y + viewport_h + 360.0;
                if self.rows_built {
                    for (i, row) in self.rows.iter().enumerate() {
                        let h = shelves::shelf_height(&row.section, row.look);
                        if y + h >= vis_top && y <= vis_bot {
                            body = body.child(shelves::shelf(ui, covers, &row.section, row.look, i, frame, self.library.as_ref()));
                        } else {
                            body = body.child(div().w_full().h(h).no_shrink());
                        }
                        y += h;
                    }
                } else {
                    for (i, s) in home.sections.iter().enumerate() {
                        let h = shelves::shelf_height(s, Look::Auto);
                        if y + h >= vis_top && y <= vis_bot {
                            body = body.child(shelves::shelf(ui, covers, s, Look::Auto, i, frame, self.library.as_ref()));
                        } else {
                            body = body.child(div().w_full().h(h).no_shrink());
                        }
                        y += h;
                    }
                }
                page.child(head_el).child(body)
            }
        }
    }
}

// shared painter for the KuroMusic Aurora glow coming down from the top edge over pure black
pub(crate) fn paint_aurora(scene: &mut Scene, area: Rect, look: &AuroraLook, opacity: f32) {
    if opacity <= 0.001 {
        return;
    }
    if let Some(shader) = &look.shader {
        let scale = scene.scale();
        let scroll_norm = (look.scroll_y / area.h.max(1.0)).clamp(0.0, 1.5);
        let effect = shader
            .effect()
            .float2("resolution", area.w * scale, area.h * scale)
            .float("time", look.time)
            .float("scrollNorm", scroll_norm)
            .float("opacity", opacity)
            .color("primary", look.primary)
            .color("secondary", look.secondary);
        scene.shader_scaled(area, effect, 0.35);
    } else {
        let ty = -look.scroll_y * 0.5;
        let r = (area.w * 0.44).clamp(320.0, 560.0);
        scene.fill(
            area,
            0.0,
            Fill::Radial {
                center: (area.x + area.w * 0.5, area.y - area.h * 0.16 + ty),
                radius: (r * 1.45, r * 1.15),
                inner: look.primary.with_alpha(0.30 * opacity),
                outer: Color::TRANSPARENT,
                eased: true,
            },
        );
        scene.fill(
            area,
            0.0,
            Fill::Radial {
                center: (area.x - area.w * 0.06, area.y - area.h * 0.04 + ty),
                radius: (r, r * 0.85),
                inner: look.primary.with_alpha(0.32 * opacity),
                outer: Color::TRANSPARENT,
                eased: true,
            },
        );
        scene.fill(
            area,
            0.0,
            Fill::Radial {
                center: (area.right() + area.w * 0.04, area.y - area.h * 0.10 + ty),
                radius: (r * 0.9, r * 0.8),
                inner: look.secondary.lerp(look.primary, 0.5).with_alpha(0.26 * opacity),
                outer: Color::TRANSPARENT,
                eased: true,
            },
        );
    }
}

fn aurora_header<'a>(frame: &Frame, height: f32, scroll_y: f32) -> El<'a> {
    let t = (scroll_y / 72.0).clamp(0.0, 1.0);
    let alpha = 0.78 * (1.0 - t);
    let top = if crate::system::MOBILE {
        frame.top + 4.0
    } else if cfg!(target_os = "macos") {
        frame.top + 8.0
    } else {
        18.0
    };
    row()
        .w_full()
        .h(height)
        .no_shrink()
        .justify_center()
        .align_start()
        .pad(top, frame.gutter, 8.0, frame.gutter)
        .opacity(alpha)
        .scale(1.0 - t * 0.06)
        .offset(0.0, -t * 14.0)
        .child(text("KuroMusic", bold(20.0, Color::WHITE.with_alpha(0.88)).tracking(-0.01).lines(1)))
}

// a shelf's shape in plain blocks while the real one is on its way
fn skeleton_shelf<'a>(index: usize, frame: &Frame) -> El<'a> {
    let block = |w: f32, h: f32| div().size(w, h).no_shrink().radius(6.0).bg(SURFACE);
    let mut cards = row().align_start().gap(16.0).pad(2.0, 0.0, 6.0, frame.content_x).clip();
    for _ in 0..8 {
        cards = cards.child(col().gap(8.0).p(6.0).child(block(126.0, 126.0).radius(10.0)).child(block(104.0, 12.0)).child(block(68.0, 10.0)));
    }
    col()
        .pad(12.0, 0.0, 16.0, 0.0)
        .opacity(1.0 - index as f32 * 0.25)
        .child(block(150.0, 18.0).margin(4.0, 0.0, 10.0, frame.content_x))
        .child(cards)
}

// said plainly, with a way to try again
fn failed<'a>(ui: &mut Ui, frame: &Frame) -> El<'a> {
    let retry = id("home-retry");
    let press = bounce(ui, retry, 1.04, 0.94);
    col()
        .gap(8.0)
        .pad(0.0, frame.gutter, 0.0, frame.content_x)
        .child(text("Couldn't load your home.", bold(20.0, TEXT)))
        .child(text("Check your connection and try again.", font(14.0, TEXT_SECONDARY)))
        .child(row().id(retry).self_start().h(34.0).px(18.0).radius(17.0).margin(8.0, 0.0, 0.0, 0.0).bg(PLAY_BG).scale(press).child(text("Try again", bold(13.0, PLAY_INK))))
}

// says hello with the name from this computer's account, or a plain welcome when there's no name
fn greeting() -> String {
    let name = whoami::realname().ok().and_then(|n| n.split_whitespace().next().map(str::to_string)).unwrap_or_default();
    if name.is_empty() {
        "Welcome back".into()
    } else {
        format!("Hello, {name}")
    }
}

// fills the own sections from the library snapshot and the recommendations, and orders every home row the phone's way
fn arrange_rows(feed: &[FeedSection], library: Option<&LibrarySnapshot>, picked: &Recommended) -> Vec<Row> {
    let recommended = Own { categories: &picked.categories, live_shows: &picked.live_shows, music_videos: &picked.music_videos, ..Own::default() };
    let Some(snap) = library else {
        return sections::arrange(feed, &recommended);
    };
    let liked = (!snap.liked_songs.is_empty()).then(|| PlaylistItem {
        id: LOCAL_LIKED_ID.to_string(),
        title: "Liked songs".into(),
        author: None,
        song_count_text: Some(song_count(snap.liked_songs.len())),
        thumbnail: snap.liked_songs.first().map(|s| s.thumbnail.clone()).filter(|u| !u.is_empty()),
    });
    let pinned: Vec<YTItem> = snap.playlists.iter().filter(|p| p.is_pinned).map(|p| YTItem::Playlist(playlist_card(p))).collect();
    let most_played: Vec<SongItem> = snap.recap.top_songs.iter().map(|e| e.song.clone()).collect();
    let your_playlists: Vec<YTItem> = snap.playlists.iter().chain(&snap.device_playlists).map(|p| YTItem::Playlist(playlist_card(p))).collect();
    let own = Own {
        recent_songs: &snap.recent_songs,
        liked: liked.as_ref(),
        pinned: &pinned,
        most_played: &most_played,
        // the phone's history is the same recent plays, shown as a track list
        history: &snap.recent_songs,
        your_playlists: &your_playlists,
        forgotten: &snap.forgotten_favorites,
        ..recommended
    };
    sections::arrange(feed, &own)
}

fn playlist_card(summary: &PlaylistSummary) -> PlaylistItem {
    let picked = summary
        .cover
        .as_deref()
        .map(str::trim)
        .filter(|c| !c.is_empty() && CoverStyle::from_key(c).is_none())
        .map(str::to_string);
    PlaylistItem {
        id: summary.id.clone(),
        title: summary.name.clone(),
        author: summary.device_name.clone(),
        song_count_text: Some(song_count(summary.song_ids.len())),
        thumbnail: picked.or_else(|| summary.covers.first().cloned()),
    }
}

fn song_count(count: usize) -> String {
    let words = match count {
        0 => "No songs yet".into(),
        1 => "1 song".into(),
        n => format!("{n} songs"),
    };
    crate::i18n::tr(words.into()).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::sections::Kind;
    use kuro_core::library::{MonthRecap, TopSongEntry};

    fn song(id: &str) -> SongItem {
        SongItem { id: id.into(), title: id.into(), artists: vec![], album: None, duration: None, thumbnail: format!("https://covers/{id}"), explicit: false, music_video_type: None, source: None }
    }

    #[test]
    fn library_snapshot_feeds_home_rows_in_phone_order() {
        let snap = LibrarySnapshot {
            liked_ids: vec!["l1".into()],
            liked_songs: vec![song("l1")],
            recent_songs: vec![song("r1")],
            playlists: vec![
                PlaylistSummary { id: "p1".into(), name: "Gym".into(), created_at: 1, song_ids: vec!["r1".into()], is_pinned: true, covers: vec!["https://covers/r1".into()], cover: Some("bl".into()), description: None, device_name: None, device_id: None, in_my_playlists: false },
                PlaylistSummary { id: "p2".into(), name: "Chill".into(), created_at: 2, song_ids: vec![], is_pinned: false, covers: vec![], cover: None, description: None, device_name: None, device_id: None, in_my_playlists: false },
            ],
            on_repeat: None,
            forgotten_favorites: vec![song("f1")],
            gacha_pool: vec![],
            recap: MonthRecap { month_label: "NOVEMBER".into(), plays: 5, minutes: 15, top_songs: vec![TopSongEntry { song: song("m1"), plays: 5 }], top_artists: vec![] },
            device_playlists: vec![],
            lyrics_offsets: std::collections::HashMap::new(),
        };
        let feed = vec![FeedSection { title: "Quick picks".into(), label: None, thumbnail: None, more_browse_id: None, more_params: None, items: vec![YTItem::Song(song("y1"))] }];
        let rows = arrange_rows(&feed, Some(&snap), &Recommended::default());
        let summary: Vec<(Kind, Look)> = rows.iter().map(|r| (r.kind, r.look)).collect();
        assert_eq!(
            summary,
            vec![
                (Kind::RecentlyPlayed, Look::Covers),
                (Kind::Pinned, Look::Covers),
                (Kind::MostPlayed, Look::Ranked),
                (Kind::History, Look::Tracks),
                (Kind::YourPlaylists, Look::Covers),
                (Kind::DontForget, Look::Tracks),
                (Kind::Feed(0), Look::Auto),
            ]
        );
    }
}
