//! Account-only graphics and shelves. Cleared together when switching accounts.
use super::*;
use crate::catalog::Song;
use std::collections::{HashMap, HashSet};

struct Download {
    id: String,
    url: String,
    image: Option<image::DynamicImage>,
}

#[derive(Default)]
pub struct Profile {
    pub name: String,
    pub lists: Vec<(String, String)>,
    pub picks: Vec<Song>,
    pub history: Vec<Song>,
    pub likes: Vec<Song>,
    pub covers: HashMap<String, String>,
    pub avatar: Option<TextureHandle>,
    pub thumbs: HashMap<String, TextureHandle>,
    waiting: HashSet<String>,
    images: Option<mpsc::Receiver<Download>>,
    sender: Option<mpsc::Sender<Download>>,
    avatar_url: String,
}
impl Profile {
    pub(super) fn missing_identity(&self, s: &crate::picker::Snapshot) -> bool {
        !self.avatar_url.is_empty() && s.avatar.is_empty()
    }

    fn portrait(url: &str) -> &str {
        // A different render size of the same account photo is common on
        // compact and full views. Keep the host and complete image key.
        let path = url.split(['?', '#']).next().unwrap_or_default();
        match path.rsplit_once('=') {
            Some((key, args))
                if args
                    .strip_prefix(['s', 'w'])
                    .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit())) =>
            {
                key
            }
            _ => path,
        }
    }
    // These visible hints only detect disagreement. Neither a matching name
    // nor an avatar is proof of authorization.
    pub(super) fn conflicts_with(&self, s: &crate::picker::Snapshot) -> bool {
        (!self.name.is_empty() && !s.name.is_empty() && self.name != s.name)
            || (!self.avatar_url.is_empty()
                && !s.avatar.is_empty()
                && Self::portrait(&self.avatar_url) != Self::portrait(&s.avatar))
    }
    pub(super) fn matches_snapshot(&self, s: &crate::picker::Snapshot) -> bool {
        if self.conflicts_with(s) {
            return false;
        }
        if !self.avatar_url.is_empty() || !s.avatar.is_empty() {
            return !self.avatar_url.is_empty() && !s.avatar.is_empty();
        }
        !self.name.is_empty() && self.name == s.name
    }

    pub fn observe(&mut self, ctx: &Context, s: &crate::picker::Snapshot, view: &View) {
        if !s.name.is_empty() {
            self.name = s.name.clone();
        }
        if !s.avatar.is_empty() && (self.avatar_url != s.avatar || self.avatar.is_none()) {
            if self.avatar_url != s.avatar {
                self.avatar = None;
            }
            self.avatar_url = s.avatar.clone();
            self.image(ctx, &s.avatar, s.avatar.clone());
        }
        if self.covers.len() > 1200 {
            self.covers.clear();
            self.thumbs.clear();
        }
        for row in &s.page.rows {
            if self.covers.get(&row.id) != s.covers.get(&row.id) {
                self.thumbs.remove(&row.id);
                self.covers.remove(&row.id);
            }
        }
        self.covers.extend(s.covers.clone());
        self.sync_page(view, &s.page);
    }
    // The read-only API and rendered library share the same in-memory shelves.
    // Call this after merging a continuation so the first page stays visible.
    pub(super) fn sync_page(&mut self, view: &View, page: &Page) {
        if *view == View::Playlists {
            self.lists = page
                .rows
                .iter()
                .take(300)
                .map(|r| (r.id.clone(), r.title.clone()))
                .collect();
        }
        let shelf = match view {
            View::History => &mut self.history,
            View::Likes => &mut self.likes,
            View::Home => &mut self.picks,
            _ => return,
        };
        *shelf = page
            .rows
            .iter()
            .take(100)
            .map(|r| Song {
                from_account: true,
                id: r.id.clone(),
                title: r.title.clone(),
                artist: r.by.clone(),
                art: self.covers.get(&r.id).cloned().unwrap_or_default(),
                ..Default::default()
            })
            .collect();
    }
    pub fn image(&mut self, ctx: &Context, key: &str, url: String) {
        if cfg!(any(test, feature = "visual-test"))
            || *crate::SMOKE
            || (self.waiting.len() >= 4 && key != self.avatar_url)
            || self.thumbs.contains_key(key)
            || !self.waiting.insert(key.into())
        {
            return;
        }
        if self.sender.is_none() {
            let (tx, rx) = mpsc::channel();
            self.sender = Some(tx);
            self.images = Some(rx);
        }
        let tx = self.sender.as_ref().unwrap().clone();
        let ctx = ctx.clone();
        let key = key.to_owned();
        std::thread::spawn(move || {
            let image = crate::catalog::thumbnail(&url);
            let _ = tx.send(Download {
                id: key,
                url,
                image,
            });
            ctx.request_repaint();
        });
    }
    pub fn poll(&mut self, ctx: &Context) {
        let Some(rx) = &self.images else { return };
        while let Ok(Download { id, url, image }) = rx.try_recv() {
            self.waiting.remove(&id);
            if id != self.avatar_url && self.covers.get(&id) != Some(&url) {
                continue;
            }
            let Some(img) = image else {
                self.covers.remove(&id);
                continue;
            };
            let pixels = img.thumbnail(128, 128).into_rgb8();
            let texture = ctx.load_texture(
                "account-picture",
                ColorImage::from_rgb(
                    [pixels.width() as usize, pixels.height() as usize],
                    pixels.as_raw(),
                ),
                TextureOptions::LINEAR,
            );
            if id == self.avatar_url {
                self.avatar = Some(texture);
            } else {
                if id.starts_with("https://") {
                    continue;
                }
                if self.thumbs.len() >= 96 {
                    self.thumbs.clear();
                }
                self.thumbs.insert(id, texture);
            }
        }
    }
    pub fn paint(&self, ui: &Ui, r: Rect) {
        let p = ui.painter();
        if let Some(tex) = &self.avatar {
            Image::new(tex).corner_radius(32.).paint_at(ui, r);
        } else if let Some(first) = self.name.chars().next() {
            p.text(
                r.center(),
                Align2::CENTER_CENTER,
                first.to_uppercase().to_string(),
                display(16.),
                WHITE,
            );
        } else {
            crate::home::browse::glyph(p, r.center(), "account", Color32::from_rgb(183, 166, 255));
        }
    }
}
