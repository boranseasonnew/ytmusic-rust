use super::*;
use catalog::Song;
#[path = "browse.rs"]
pub(crate) mod browse;
#[path = "commands.rs"]
mod commands;
#[derive(Default)]
struct Quick {
    generation: u64,
    offset: usize,
    open: bool,
    typed: String,
    due: f64,
    fetched: bool,
    busy: bool,
    cursor: Option<usize>,
    recent: Vec<String>,
    picks: catalog::Suggestions,
    local: Vec<Song>,
}
#[cfg(test)]
#[path = "home_tests.rs"]
mod tests;
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    #[default]
    Home,
    Explore,
    Device,
    Search,
    Favorites,
    History,
    Lists,
    List(usize),
}
enum PendingTrack {
    Catalog(Song),
    Local(std::path::PathBuf),
}
enum Dialog {
    Details(Box<Song>),
    Create,
    Import,
    Rename(usize),
    Remove(usize),
    Clear,
}

use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc::{channel, Receiver, Sender},
    Arc,
};
enum Update {
    Suggest(u64, String, catalog::Suggestions),
    Hits(u64, Result<Vec<Song>, String>),
    Cover(String, Option<image::DynamicImage>),
    Feed(Result<catalog::Feed, String>),
    Local(u64, Song, std::path::PathBuf),
    Audio(
        u64,
        Song,
        Box<Result<crate::stream::Network, catalog::Failure>>,
    ),
    Words(String, Option<String>, bool),
}
// Keep successful searches in memory while navigating. Never serialize them.
#[derive(Default, Clone, Copy, PartialEq)]
enum SortOrder {
    #[default]
    Original,
    Title,
    Artist,
}
#[derive(Default)]
struct Filter {
    open: bool,
    text: String,
    order: SortOrder,
}
struct Visit {
    filter: Filter,
    page: Page,
    scroll: f32,
    rail_pos: [usize; 8],
    picks: usize,
    offset: usize,
    results: Vec<Song>,
    heading: String,
    term: String,
}
pub struct Home {
    quick: Quick,
    commands: commands::Palette,
    pub live_search: bool,
    pub remember_queries: bool,
    pub local_suggestions: bool,
    pub last_volume: f32,
    pub open: bool,
    pub inline_lyrics: bool,
    pub current: Option<Song>,
    retry: Option<Song>,
    offer_service: bool,
    pub(crate) service_track: Option<String>,
    pub status: String,
    query: String,
    results: Vec<Song>,
    library: library::Library,
    page: Page,
    dialog: Option<Dialog>,
    draft: String,
    tag_draft: String,
    list_query: String,
    bad_name: bool,
    pub gallery_enabled: bool,
    pub double_rows: bool,
    pub show_artists: bool,
    pub show_saved: bool,
    pub show_history: bool,
    pub show_picks: bool,
    pub tile_size: f32,
    rail_pos: [usize; 8],
    pub moods: bool,
    pub shelves_enabled: bool,
    pub continue_list: bool,
    pub keep_shuffle: bool,
    pub shuffle_lists: bool,
    pub flat_home: bool,
    pub flat_player: bool,
    pub show_personal: bool,
    pub show_account_history: bool,
    pub show_account_likes: bool,
    pub file_links: std::collections::HashMap<String, std::path::PathBuf>,
    pub reduce_motion: bool,
    pub left_labels: bool,
    feed: Vec<Song>,
    shelves: Vec<catalog::Collection>,
    heading: String,
    filter: Filter,
    back: Vec<Visit>,
    forward: Vec<Visit>,
    submitted: String,
    fetched: bool,
    fetching: bool,
    pub auto_feed: bool,
    feed_error: bool,
    after: Vec<PendingTrack>,
    offset: usize,
    picks: usize,
    cover_jobs: std::collections::HashSet<String>,
    missed: std::collections::HashSet<String>,
    queue_notice: Option<(String, f64)>,
    pub words_loading: bool,
    pub words_failed: bool,
    tints: std::collections::HashMap<String, [[f32; 3]; 2]>,
    covers: std::collections::HashMap<String, TextureHandle>,
    sender: Sender<Update>,
    rx: Receiver<Update>,
    search_id: u64,
    play_id: u64,
    searching: bool,
    pub(super) loading: bool,
    cancel: Arc<AtomicBool>,
    cancel_art: Arc<AtomicBool>,
    focus: bool,
    scroll: f32,
    started: f64,
    pub request_words: bool,
}
impl Drop for Home {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
        self.cancel_art.store(true, Ordering::Relaxed);
    }
}
impl Default for Home {
    fn default() -> Self {
        let (sender, rx) = channel();
        Self {
            last_volume: 0.5,
            quick: Default::default(),
            commands: Default::default(),
            live_search: true,
            remember_queries: true,
            local_suggestions: true,
            open: false,
            inline_lyrics: false,
            current: None,
            retry: None,
            offer_service: false,
            service_track: None,
            status: String::new(),
            library: library::Library::load(),
            dialog: None,
            draft: String::new(),
            tag_draft: String::new(),
            list_query: String::new(),
            bad_name: false,
            gallery_enabled: true,
            double_rows: true,
            show_artists: true,
            show_saved: true,
            show_history: true,
            show_picks: true,
            tile_size: 157.,
            rail_pos: [0; 8],
            moods: true,
            shelves_enabled: true,
            continue_list: false,
            keep_shuffle: false,
            shuffle_lists: false,
            flat_home: false,
            flat_player: false,
            show_personal: true,
            show_account_history: true,
            show_account_likes: true,
            file_links: Default::default(),
            reduce_motion: false,
            left_labels: false,
            page: Page::Home,
            feed: vec![],
            shelves: vec![],
            heading: String::new(),
            filter: Filter::default(),
            back: vec![],
            forward: vec![],
            submitted: String::new(),
            fetched: false,
            fetching: false,
            auto_feed: !cfg!(any(test, feature = "visual-test")) && !*crate::SMOKE,
            feed_error: false,
            after: vec![],
            offset: 0,
            picks: 0,
            cover_jobs: Default::default(),
            missed: Default::default(),
            queue_notice: None,
            words_loading: false,
            words_failed: false,
            query: String::new(),
            results: vec![],

            tints: Default::default(),
            covers: Default::default(),
            sender,
            rx,
            search_id: 0,
            play_id: 0,
            searching: false,
            loading: false,
            cancel: Default::default(),
            cancel_art: Default::default(),
            focus: false,
            scroll: 0.,
            started: 0.,
            request_words: false,
        }
    }
}
impl Home {
    #[cfg(feature = "visual-test")]
    pub fn demo_filter(&mut self, ctx: &Context) {
        self.go(Page::Explore, ctx);
        self.filter.open = true;
        self.filter.order = SortOrder::Artist;
    }
    #[cfg(feature = "visual-test")]
    pub fn demo_search(&mut self) {
        self.query = "se".into();
        self.focus = true;
        self.quick.open = true;
    }
    pub fn on_device(&self) -> bool {
        self.page == Page::Device
    }
    pub fn device_page(&mut self, ctx: &Context) {
        self.go(Page::Device, ctx);
    }
    pub fn library_start(&mut self, playlists: bool) {
        self.page = if playlists {
            Page::Lists
        } else {
            Page::Favorites
        };
    }
    pub fn clear_recent_queries(&mut self) {
        self.quick.recent.clear();
        self.quick.cursor = None;
    }
    pub fn has_recent_queries(&self) -> bool {
        !self.quick.recent.is_empty()
    }
    pub fn reset_suggestions(&mut self) {
        self.quick.generation = self.quick.generation.wrapping_add(1);
        self.quick.offset = 0;
        self.quick.typed.clear();
        self.quick.local.clear();
        self.quick.picks = Default::default();
        self.quick.fetched = false;
        self.quick.cursor = None;
    }
    pub fn focus_search(&mut self) {
        self.focus = true
    }
    pub fn cancel_play(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
        self.service_track = None;
        self.offer_service = false;
        self.play_id += 1;
        self.loading = false;
        self.after.clear();
        self.queue_notice = None;
        self.retry = None;
        self.status.clear();
    }
    fn remember_term(&mut self) {
        let term = self.query.trim();
        if !self.remember_queries
            || term.is_empty()
            || term.contains("://")
            || term.contains('@')
            || term.chars().count() > 140
        {
            return;
        }
        self.quick.recent.retain(|s| !s.eq_ignore_ascii_case(term));
        self.quick.recent.insert(0, term.to_string());
        self.quick.recent.truncate(12);
    }
    fn search(&mut self, ctx: &Context) {
        self.quick.open = false;
        self.quick.cursor = None;
        if self.query.trim().is_empty() {
            return;
        }
        self.remember_term();
        self.go(Page::Search, ctx);
        self.submitted = self.query.clone();
        self.search_id += 1;
        self.searching = true;
        self.results.clear();
        let tx = self.sender.clone();
        let ctx = ctx.clone();
        let id = self.search_id;
        let term = self
            .query
            .trim()
            .chars()
            .take(if self.query.contains("://") { 500 } else { 140 })
            .collect::<String>();
        std::thread::spawn(move || {
            let _ = tx.send(Update::Hits(id, catalog::search_for(&term, i18n::lang())));
            ctx.request_repaint()
        });
    }
    fn collection(&mut self, ctx: &Context, id: String, name: String) {
        self.go(Page::Search, ctx);
        self.heading = name;
        self.submitted = self.query.clone();
        self.searching = true;
        self.search_id += 1;
        let request = self.search_id;
        let tx = self.sender.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Update::Hits(
                request,
                catalog::collection(&id, i18n::lang()),
            ));
            ctx.request_repaint();
        });
    }
    pub fn dialog_open(&self) -> bool {
        self.dialog.is_some() || self.commands.active
    }
    pub fn lyrics_status(&self) -> &'static str {
        if self.words_loading {
            both("Sözler aranıyor…", "Looking up lyrics…")
        } else if self.words_failed {
            both("Zamanlı söz bulunamadı", "No synced lyrics found")
        } else {
            t("Zamanlı sözler için LRC aç")
        }
    }
    fn items(&self) -> &[Song] {
        match self.page {
            Page::Home | Page::Explore => &self.feed,
            Page::Search => &self.results,
            Page::Favorites => &self.library.favorites,
            Page::History => &self.library.recent,
            Page::List(i) => self
                .library
                .lists
                .get(i)
                .map_or(&[], |l| l.songs.as_slice()),
            Page::Lists | Page::Device => &[],
        }
    }
    fn filtered_items(&self) -> Vec<&Song> {
        let q = self.filter.text.trim();
        let mut items: Vec<_> = self
            .items()
            .iter()
            .filter(|s| q.is_empty() || browse::local_match(s, q))
            .collect();
        match self.filter.order {
            SortOrder::Title => items.sort_by_cached_key(|s| s.title.to_lowercase()),
            SortOrder::Artist => items.sort_by_cached_key(|s| s.artist.to_lowercase()),
            SortOrder::Original => {}
        }
        items
    }
    fn following(&self, song: &Song) -> Vec<Song> {
        if !self.continue_list || matches!(self.page, Page::History | Page::Home) {
            return vec![];
        }
        let shown = self.filtered_items();
        let Some(i) = shown.iter().position(|v| v.id == song.id) else {
            return vec![];
        };
        let mut rest: Vec<_> = shown.into_iter().skip(i + 1).take(100).cloned().collect();
        if self.shuffle_lists {
            Self::shuffle_batch(&mut rest);
        }
        rest
    }

    // Randomize a copy only. Preserve the local playlist, its filters, and all
    // tracks before the selected one. Never reorder a partly played queue here.
    fn shuffle_batch(songs: &mut [Song]) {
        use std::hash::BuildHasher;
        let seed = std::collections::hash_map::RandomState::new();
        for i in (1..songs.len()).rev() {
            let j = (seed.hash_one(i) % (i as u64 + 1)) as usize;
            songs.swap(i, j);
        }
    }

    fn batch<'a>(items: impl Iterator<Item = &'a Song>, shuffle: bool) -> Vec<Song> {
        let mut batch: Vec<_> = items.take(101).cloned().collect();
        if shuffle {
            Self::shuffle_batch(&mut batch);
        }
        batch
    }
    pub fn reset_paging(&mut self) {
        self.rail_pos = [0; 8];
        self.scroll = 0.;
        self.offset = 0;
        self.picks = 0;
    }
    fn leave(&mut self) -> Option<Visit> {
        self.quick.open = false;
        self.search_id += 1;
        if std::mem::take(&mut self.searching) {
            self.results.clear();
            self.filter = Filter::default();
            self.heading.clear();
            self.submitted.clear();
            return None;
        }
        Some(Visit {
            filter: std::mem::take(&mut self.filter),
            page: self.page,
            scroll: self.scroll,
            rail_pos: self.rail_pos,
            picks: self.picks,
            offset: self.offset,
            results: std::mem::take(&mut self.results),
            heading: std::mem::take(&mut self.heading),
            term: std::mem::take(&mut self.submitted),
        })
    }
    fn travel(&mut self, ctx: &Context, forward: bool) {
        let Some(target) = (if forward {
            self.forward.pop()
        } else {
            self.back.pop()
        }) else {
            return;
        };
        if let Some(current) = self.leave() {
            if forward {
                self.back.push(current)
            } else {
                self.forward.push(current)
            }
        }
        self.filter = target.filter;
        self.page = target.page;
        self.results = target.results;
        self.heading = target.heading;
        self.query = target.term.clone();
        self.submitted = target.term;
        self.scroll = target.scroll;
        self.picks = target.picks;
        self.rail_pos = target.rail_pos;
        self.offset = target.offset;
        self.started = ctx.input(|i| i.time);
        ctx.request_repaint();
    }
    fn go(&mut self, page: Page, ctx: &Context) {
        self.inline_lyrics = false;
        if page != self.page || page == Page::Search {
            if let Some(v) = self.leave() {
                if self.back.len() >= 16 {
                    self.back.remove(0);
                }
                self.back.push(v);
            }
            self.forward.clear();
        }
        if page != Page::Search {
            self.query.clear()
        }
        self.page = page;
        self.quick.open = false;
        self.reset_paging();
        self.started = ctx.input(|i| i.time);
        if page == Page::Home && !self.fetched && self.auto_feed {
            self.fetch(ctx)
        }
    }
    pub fn fetch(&mut self, ctx: &Context) {
        if self.fetching || cfg!(test) {
            return;
        }
        self.fetching = true;
        self.fetched = true;
        self.feed_error = false;
        let tx = self.sender.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Update::Feed(catalog::discover(i18n::lang())));
            ctx.request_repaint()
        });
    }
    fn covers(&mut self, ctx: &Context, songs: Vec<(String, String)>) {
        for (id, url) in songs {
            if self.cover_jobs.len() >= 4 {
                break;
            }
            if url.is_empty()
                || self.covers.contains_key(&id)
                || self.missed.contains(&id)
                || !self.cover_jobs.insert(id.clone())
            {
                continue;
            }
            let tx = self.sender.clone();
            let ctx = ctx.clone();
            let cancel = self.cancel_art.clone();
            std::thread::spawn(move || {
                if cancel.load(Ordering::Relaxed) {
                    return;
                }
                let img = catalog::thumbnail(&url);
                let _ = tx.send(Update::Cover(id, img));
                ctx.request_repaint()
            });
        }
    }
    fn queue_after(&mut self, song: Song, first: bool, ctx: &Context) {
        self.pending_track(PendingTrack::Catalog(song), first, ctx);
    }
    pub fn pending_file(&mut self, path: std::path::PathBuf, ctx: &Context) {
        self.pending_track(PendingTrack::Local(path), false, ctx);
    }
    fn pending_track(&mut self, song: PendingTrack, first: bool, ctx: &Context) {
        if self.after.len() >= 100 {
            self.status = t("Sıra dolu (100)").into();
            return;
        }
        if first {
            self.after.insert(0, song)
        } else {
            self.after.push(song)
        }
        self.queue_notice = Some((
            format!("{}  ·  {}", t("Sıraya eklendi"), self.after.len()),
            ctx.input(|i| i.time) + 2.,
        ));
    }
    pub fn play_first(&mut self, ctx: &Context) {
        if self.loading {
            return;
        }
        let first = self.filtered_items().into_iter().next().cloned();
        if let Some(first) = first {
            let next = self.following(&first);
            self.play(ctx, first);
            self.after = next.into_iter().map(PendingTrack::Catalog).collect();
        } else {
            self.status = both(
                "Çalmak için bir şarkı seç veya yerel dosya aç.",
                "Choose a song or open a local file to play.",
            )
            .into();
        }
    }
    fn retry_play(&mut self, ctx: &Context, song: Song) {
        let pending = std::mem::take(&mut self.after);
        self.play(ctx, song);
        self.after = pending;
    }
    fn play(&mut self, ctx: &Context, song: Song) {
        self.cancel_play();
        self.retry = None;
        self.loading = true;
        self.status = format!("{}  ·  {}", both("Hazırlanıyor", "Preparing"), song.title);
        self.cancel = Default::default();
        let tx = self.sender.clone();
        let ctx = ctx.clone();
        let id = self.play_id;
        if let Some(path) = self.file_links.get(&song.id) {
            let _ = tx.send(Update::Local(id, song, path.clone()));
            ctx.request_repaint();
            return;
        }
        let cancel = self.cancel.clone();
        std::thread::spawn(move || {
            let result = catalog::audio(&song.id, cancel);
            let _ = tx.send(Update::Audio(id, song, Box::new(result)));
            ctx.request_repaint()
        });
    }
}
impl App {
    pub fn lookup(&mut self, ctx: &Context) {
        if self.home.request_words {
            self.request_lyrics(ctx, false)
        }
    }
    pub fn request_lyrics(&mut self, ctx: &Context, manual: bool) {
        let Some(song) = self.home.current.clone() else {
            return;
        };
        if !self.music.cues.is_empty() || self.home.words_loading {
            return;
        }
        self.home.words_loading = true;
        self.home.words_failed = false;
        let tx = self.home.sender.clone();
        let ctx = ctx.clone();
        let duration = self.music.duration;
        std::thread::spawn(move || {
            let text = catalog::lyrics(&song, duration);
            let _ = tx.send(Update::Words(song.id, text, manual));
            ctx.request_repaint()
        });
    }
    pub fn online_changed(&mut self, ctx: &Context, song: Song) {
        self.home.words_loading = false;
        self.home.words_failed = false;
        if !song.from_account {
            self.home.library.played(song.clone());
        }
        self.home.current = Some(song.clone());
        self.style.texts.sources.clear();
        self.style.texts.translations.clear();
        self.style.texts.selected = None;
        self.previous = Some((self.cover.clone(), ctx.input(|i| i.time)));
        self.cover = self
            .home
            .covers
            .get(&song.id)
            .cloned()
            .unwrap_or_else(|| self.default_art.clone());
        self.colors = self
            .home
            .tints
            .get(&song.id)
            .copied()
            .unwrap_or([[21., 49., 87.], [63., 26., 74.]]);
        if !song.art.is_empty() {
            self.home.covers(ctx, vec![(song.id, song.art)]);
        }
        if !song.from_account {
            self.lookup(ctx);
        }
    }
    pub fn home_updates(&mut self, ctx: &Context) {
        while let Ok(msg) = self.home.rx.try_recv() {
            match msg {
                Update::Feed(result) => {
                    #[cfg(feature = "visual-test")]
                    {
                        let _ = std::fs::write(
                            "qa-feed.log",
                            format!(
                                "{} {:?}",
                                i18n::lang(),
                                result
                                    .as_ref()
                                    .map(|feed| (feed.songs.len(), feed.shelves.len()))
                            ),
                        );
                    }
                    self.home.fetching = false;
                    match result {
                        Ok(feed) if !feed.songs.is_empty() || !feed.shelves.is_empty() => {
                            self.home.feed = feed.songs;
                            self.home.shelves = feed.shelves;
                            self.home.started = ctx.input(|i| i.time);
                        }
                        _ => self.home.feed_error = true,
                    }
                }
                Update::Suggest(generation, term, picks) => {
                    let q = &mut self.home.quick;
                    q.busy = false;
                    if self.home.live_search && generation == q.generation && term == q.typed {
                        q.cursor = None;
                        q.offset = 0;
                        q.picks = picks;
                        q.fetched = true;
                    }
                }
                Update::Hits(id, result) if id == self.home.search_id => {
                    self.home.searching = false;
                    self.home.started = ctx.input(|i| i.time);
                    match result {
                        Ok(items) => self.home.results = items,
                        Err(e) => self.home.status = e,
                    }
                }
                Update::Cover(key, image) => {
                    self.home.cover_jobs.remove(&key);
                    let Some(img) = image else {
                        if self.home.missed.len() > 150 {
                            self.home.missed.clear()
                        }
                        self.home.missed.insert(key);
                        continue;
                    };
                    if self.home.covers.len() >= 72 {
                        let visible: std::collections::HashSet<_> = self
                            .home
                            .items()
                            .iter()
                            .skip((self.home.scroll / 62.) as usize)
                            .take(32)
                            .map(|s| s.id.clone())
                            .collect();
                        self.home.tints.retain(|k, _| visible.contains(k));
                        self.home.covers.retain(|k, _| visible.contains(k));
                    }
                    let bytes = img.to_rgb8();
                    let tex = ctx.load_texture(
                        key.clone(),
                        ColorImage::from_rgb(
                            [bytes.width() as usize, bytes.height() as usize],
                            bytes.as_raw(),
                        ),
                        TextureOptions::LINEAR,
                    );
                    self.home
                        .tints
                        .insert(key.clone(), Self::cover_colors(&img));
                    self.home.covers.insert(key.clone(), tex);
                    if self.home.current.as_ref().is_some_and(|s| s.id == key) {
                        self.set_cover(ctx, img)
                    }
                }
                Update::Local(id, song, path) if id == self.home.play_id => {
                    self.home.loading = false;
                    match self.music.load(&path) {
                        Ok(()) => {
                            let rest = std::mem::take(&mut self.home.after);
                            self.home.cancel_play();
                            self.track_changed(ctx);
                            self.music.toggle();
                            self.append_selection(rest);
                        }
                        Err(_) => {
                            self.home.status = both(
                                "Eşleşen dosya açılamadı. Başka dosya seç.",
                                "Linked file unavailable. Choose another file.",
                            )
                            .into();
                            self.home.retry = Some(song);
                        }
                    }
                }
                Update::Audio(id, song, result) if id == self.home.play_id => {
                    self.home.loading = false;
                    self.home.cancel = Default::default();
                    self.home.offer_service = matches!(&*result, Err(catalog::Failure::Service(_)));
                    match (*result)
                        .map_err(catalog::Failure::message)
                        .and_then(|net| self.music.online(net, song.clone()))
                    {
                        Err(e) => {
                            if self.home.offer_service
                                && self.legacy
                                && self.home.open
                                && !self.mini
                                && !self.account.open
                                && !self.account.service_active()
                                && !self.settings
                                && !self.show_queue
                                && !self.home.dialog_open()
                            {
                                self.home.launch_service(&song.id);
                            }
                            self.home.retry = Some(song);
                            self.home.status = e;
                            self.home.queue_notice = None;
                        }
                        Ok(()) => {
                            self.home.status.clear();
                            let rest = std::mem::take(&mut self.home.after);
                            self.append_selection(rest);
                            self.track_changed(ctx);
                        }
                    }
                }
                Update::Words(id, text, manual)
                    if self.home.current.as_ref().is_some_and(|s| s.id == id) =>
                {
                    self.home.words_loading = false;
                    if (manual || self.home.request_words) && self.music.cues.is_empty() {
                        self.music.cues = text.map(|s| timeline::parse(&s)).unwrap_or_default();
                        self.home.words_failed = self.music.cues.is_empty()
                    }
                }
                _ => {}
            }
        }
        if let Some(warning) = self.home.library.warning.take() {
            self.home.status = warning
        }
        self.offer_queued_service(false);
    }
}

impl Home {
    fn link_file(&mut self, ctx: &Context, song: Song, path: std::path::PathBuf) -> bool {
        if !catalog::valid(&song.id) || !device::supported(&path) || !path.is_file() {
            self.status = both(
                "Desteklenen bir ses dosyası seç.",
                "Choose a supported audio file.",
            )
            .into();
            return false;
        }
        if !self.file_links.contains_key(&song.id) && self.file_links.len() >= 500 {
            self.status = both(
                "En fazla 500 dosya eşleştirilebilir.",
                "Up to 500 files can be linked.",
            )
            .into();
            return false;
        }
        self.file_links.insert(song.id.clone(), path);
        if self.retry.as_ref().is_some_and(|s| s.id == song.id) {
            self.retry_play(ctx, song);
        } else {
            self.play(ctx, song);
        }
        true
    }
}
impl App {
    fn enqueue_selection(&mut self, song: Song, first: bool) -> Result<(), String> {
        if let Some(path) = self.home.file_links.get(&song.id) {
            let n = self.music.upcoming().len();
            self.music.enqueue(path)?;
            if first && n > 0 {
                self.music.edit_queue(n, Some(0));
            }
            Ok(())
        } else if first {
            self.music.play_next(song)
        } else {
            self.music.enqueue_song(song)
        }
    }
    fn append_selection(&mut self, rest: Vec<PendingTrack>) {
        for item in rest {
            let result = match item {
                PendingTrack::Catalog(song) => self.enqueue_selection(song, false),
                PendingTrack::Local(path) => self.music.enqueue(&path),
            };
            if let Err(e) = result {
                self.home.status = e;
            }
        }
    }
    pub fn account_selection(&mut self, ctx: &Context, action: account::Action) {
        self.home.open = true;
        self.account.open = false;
        match action {
            account::Action::PlayMany(songs) => {
                let mut iter = songs.into_iter();
                if let Some(song) = iter.next() {
                    self.home.play(ctx, song);
                    self.home.after = iter.take(100).map(PendingTrack::Catalog).collect();
                }
            }
            account::Action::Play(song) => self.home.play(ctx, song),
            account::Action::Queue(song) if self.home.loading => {
                self.home.queue_after(song, false, ctx)
            }
            account::Action::Queue(song) if self.music.preview() => self.home.play(ctx, song),
            account::Action::Queue(song) => match self.enqueue_selection(song, false) {
                Ok(()) => {
                    self.home.queue_notice =
                        Some((t("Sıraya eklendi").into(), ctx.input(|i| i.time) + 2.))
                }
                Err(e) => self.home.status = e,
            },
        }
    }
}

impl Home {
    pub fn is_favorite_id(&self, id: &str) -> bool {
        self.library.favorites.iter().any(|s| s.id == id)
    }
    pub(crate) fn has_following(&self) -> bool {
        !self.after.is_empty()
    }
    pub fn service_open(&self) -> bool {
        self.service_track.is_some()
    }
    fn launch_service(&mut self, id: &str) -> bool {
        if !cfg!(windows)
            || self.service_open()
            || !catalog::valid(id)
            || cfg!(any(test, feature = "visual-test"))
            || (*crate::SMOKE
                && !(id == "fixture_001" && std::env::args_os().any(|a| a == "--verify-embedded")))
        {
            return false;
        }
        self.service_track = Some(id.into());
        true
    }
    pub(crate) fn close_service(&mut self, message: &str) {
        self.service_track = None;
        if message.is_empty() || self.status.is_empty() || !self.offer_service {
            self.status = message.into();
        } else {
            // Keep the original denial stage available when returning from
            // Music. Manual reopen/close cycles must not stack messages.
            let original = self.status.split(" • ").next().unwrap_or_default();
            self.status = format!("{original} • {message}");
        }
    }
    pub(crate) fn service_title(&self) -> &str {
        self.retry
            .as_ref()
            .map_or("YouTube Music", |s| s.title.as_str())
    }
}

impl App {
    // A preloaded item's denial must never open a profile by itself. Wait
    // until the prepared tracks finish and offer the user an explicit choice.
    fn offer_queued_service(&mut self, requested: bool) -> bool {
        if !self.home.open
            || self.mini
            || self.home.loading
            || self.home.retry.is_some()
            || self.home.service_open()
            || self.home.has_following()
        {
            return false;
        }
        let Some((song, reason, tail)) = self.music.take_denied_front(requested) else {
            return false;
        };
        self.home.after = tail
            .into_iter()
            .map(|item| match item {
                player::Entry::Song(s) => PendingTrack::Catalog(s),
                player::Entry::File(path) => PendingTrack::Local(path),
            })
            .collect();
        self.home.status = format!("{reason} · {}", song.title);
        self.home.retry = Some(song);
        self.home.offer_service = true;
        self.home.queue_notice = None;
        true
    }
    pub(crate) fn advance_queue(&mut self, ctx: &Context) -> bool {
        if self.home.retry.is_some() && self.home.has_following() {
            self.skip_unavailable(ctx);
        } else if self.music.has_next() {
            self.music.next_track();
            self.track_changed(ctx);
        } else {
            return self.offer_queued_service(true);
        }
        true
    }
    pub(crate) fn skip_unavailable(&mut self, ctx: &Context) {
        if self.home.retry.is_none() || self.home.after.is_empty() || self.home.service_open() {
            return;
        }
        let mut rest = std::mem::take(&mut self.home.after).into_iter();
        self.home.cancel_play();
        for next in rest.by_ref() {
            match next {
                PendingTrack::Catalog(song) => {
                    self.home.play(ctx, song);
                    self.home.after = rest.collect();
                    return;
                }
                PendingTrack::Local(path) => {
                    if self.music.load(&path).is_ok() {
                        self.track_changed(ctx);
                        self.music.toggle();
                        self.append_selection(rest.collect());
                        return;
                    }
                }
            }
        }
        self.home.status = both(
            "Sıradaki dosyalar açılamadı.",
            "Unable to open the remaining files.",
        )
        .into();
    }
}

impl Home {
    pub fn demo_denied(&mut self) {
        let song = catalog::Song {
            id: "fixture_001".into(),
            title: "Prism QA".into(),
            ..Default::default()
        };
        self.after.push(PendingTrack::Catalog(song.clone()));
        let _ = self.sender.send(Update::Audio(
            self.play_id,
            song,
            Box::new(Err(catalog::fixture_denial())),
        ));
    }
}

#[cfg(feature = "visual-test")]
impl Home {
    pub fn dismiss_suggestions(&mut self) {
        self.quick.open = false;
        self.focus = false;
    }
    pub fn demo_list(&mut self) {
        let index = self.library.create("Gece yolculuğu").unwrap();
        self.page = Page::List(index);
        self.shuffle_lists = true;
        let songs: Vec<_> = [
            "Yansıma",
            "Rıhtım",
            "İkinci durak",
            "Dönüş",
            "Şehir ışıkları",
            "Dalgalar",
        ]
        .iter()
        .enumerate()
        .map(|(i, title)| Song {
            id: format!("fixture_{i:03}"),
            title: title.to_string(),
            artist: "Prism QA".into(),
            duration: format!("3:{:02}", 13 + i * 3),
            ..Default::default()
        })
        .collect();
        self.library.fill(index, &songs);
    }
    pub fn demo_tags(&mut self) {
        self.page = Page::Lists;
        for (title, tags) in [
            ("Gün batımı", "Gece, Sahil"),
            ("Şehirde bir tur", "Yol, Gece"),
            ("Odak", "Çalışma"),
        ] {
            if let Some(index) = self.library.create(title) {
                self.library.edit(index, title, tags);
                let items: Vec<_> = (0..(4 + index * 3))
                    .map(|i| Song {
                        id: format!("fixture_{i:03}"),
                        title: format!("Prism QA {}", i + 1),
                        artist: "Prism QA".into(),
                        ..Default::default()
                    })
                    .collect();
                self.library.fill(index, &items);
            }
        }
        self.list_query = "#gece".into();
    }
}
