//! Local-only lists. Old favorites.json is retained for backwards compatibility.
use crate::{
    catalog::{valid, Song},
    config_dir,
};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::time::{Duration, Instant};

enum Removal {
    Favorite(usize, Song),
    Track(usize, String, usize, Song),
    Playlist(usize, List),
}

struct Pending {
    expires: Instant,
    removal: Removal,
    // Detect changes made through the public vectors, including shifted indices.
    order: Vec<String>,
}

fn same_order<'a>(keys: impl Iterator<Item = &'a String>, order: &[String]) -> bool {
    keys.eq(order.iter())
}

impl Pending {
    fn new<'a>(removal: Removal, keys: impl Iterator<Item = &'a String>) -> Self {
        Self {
            expires: Instant::now() + Duration::from_secs(8),
            removal,
            order: keys.cloned().collect(),
        }
    }
    fn valid(&self, lib: &Library) -> bool {
        Instant::now() < self.expires
            && match &self.removal {
                Removal::Favorite(..) => {
                    same_order(lib.favorites.iter().map(|s| &s.id), &self.order)
                }
                Removal::Track(i, name, ..) => lib.lists.get(*i).is_some_and(|list| {
                    &list.name == name && same_order(list.songs.iter().map(|s| &s.id), &self.order)
                }),
                Removal::Playlist(..) => same_order(lib.lists.iter().map(|l| &l.name), &self.order),
            }
    }
}
#[derive(Default, Serialize, Deserialize)]
pub struct List {
    pub name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    pub songs: Vec<Song>,
}
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Library {
    pub lists: Vec<List>,
    pub recent: Vec<Song>,
    pub remember: bool,
    #[serde(skip)]
    pub favorites: Vec<Song>,
    #[serde(skip)]
    pub warning: Option<String>,
    #[serde(skip)]
    protected: bool,
    #[serde(skip)]
    protect_favorites: bool,
    #[serde(skip)]
    pending: std::cell::RefCell<Option<Pending>>,
}
pub(crate) fn read<T: serde::de::DeserializeOwned + Default>(name: &str) -> std::io::Result<T> {
    let Some(dir) = config_dir() else {
        return Ok(T::default());
    };
    let f = match std::fs::File::open(dir.join(name)) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(T::default()),
        Err(e) => return Err(e),
    };
    if f.metadata()?.len() > 16 * 1024 * 1024 {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    Ok(serde_json::from_reader(f.take(16 * 1024 * 1024))?)
}
pub fn store(name: &str, value: &impl Serialize) -> std::io::Result<()> {
    if cfg!(any(test, feature = "visual-test")) {
        return Ok(());
    }
    let dir = config_dir().ok_or(std::io::ErrorKind::NotFound)?;
    let tmp = dir.join(format!("{name}.{}.tmp", std::process::id()));
    let data = serde_json::to_vec(value)?;
    if data.len() > 16 * 1024 * 1024 {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    let mut file = std::fs::File::create_new(&tmp)?;
    file.write_all(&data)?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(tmp, dir.join(name))
}
fn clean(songs: &mut Vec<Song>, limit: usize) {
    let mut seen = std::collections::HashSet::new();
    songs.retain(|s| valid(&s.id) && !s.title.is_empty() && seen.insert(s.id.clone()));
    songs.truncate(limit);
}
fn tag_key(text: &str) -> String {
    text.to_lowercase().replace('ı', "i").replace('\u{307}', "")
}
impl Library {
    pub fn load() -> Self {
        let mut this = read::<Self>("library.json").unwrap_or_else(|_| Self {
            protected: true,
            ..Default::default()
        });
        this.favorites = read("favorites.json").unwrap_or_else(|_| {
            this.protect_favorites = true;
            vec![]
        });
        if this.protected || this.protect_favorites {
            this.warning = Some("Kitaplık okunamadı. Mevcut dosya korunuyor.".into())
        }
        clean(&mut this.favorites, 300);
        if !this.remember {
            this.recent.clear()
        }
        clean(&mut this.recent, 100);
        this.lists.truncate(40);
        for list in &mut this.lists {
            list.tags = Self::tags(&list.tags.join(","));
            clean(&mut list.songs, 300)
        }
        this
    }
    fn save(&mut self) {
        if self.protected || store("library.json", self).is_err() {
            self.warning = Some("Kitaplık kaydedilemedi".into())
        }
    }
    pub fn favorite(&mut self, song: Song) {
        if let Some(i) = self.favorites.iter().position(|s| s.id == song.id) {
            let removed = self.favorites.remove(i);
            *self.pending.get_mut() = Some(Pending::new(
                Removal::Favorite(i, removed),
                self.favorites.iter().map(|s| &s.id),
            ));
        } else if self.favorites.len() >= 300 {
            self.warning = Some("Favori sınırı 300".into());
            return;
        } else {
            self.pending.get_mut().take();
            self.favorites.insert(0, song)
        }
        self.save_favorites();
    }
    fn save_favorites(&mut self) {
        if self.protect_favorites || store("favorites.json", &self.favorites).is_err() {
            self.warning = Some("Favoriler kaydedilemedi".into())
        }
    }
    pub fn undo_available(&self) -> bool {
        let mut pending = self.pending.borrow_mut();
        if pending.as_ref().is_some_and(|p| !p.valid(self)) {
            pending.take();
        }
        pending.is_some()
    }
    pub fn undo(&mut self) -> bool {
        let Some(pending) = self.pending.get_mut().take() else {
            return false;
        };
        if !pending.valid(self) {
            return false;
        }
        match pending.removal {
            Removal::Favorite(i, song) => {
                self.favorites.insert(i, song);
                self.save_favorites();
            }
            Removal::Track(i, _, j, song) => {
                self.lists[i].songs.insert(j, song);
                self.save();
            }
            Removal::Playlist(i, list) => {
                self.lists.insert(i, list);
                self.save();
            }
        }
        true
    }
    pub fn played(&mut self, song: Song) {
        if song.from_account || !self.remember {
            return;
        }
        self.recent.retain(|s| s.id != song.id);
        self.recent.insert(0, song);
        self.recent.truncate(100);
        self.save()
    }
    pub fn history(&mut self, enabled: bool) {
        self.remember = enabled;
        if !enabled {
            self.recent.clear()
        }
        self.save()
    }
    fn name(&self, raw: &str, except: Option<usize>) -> Option<String> {
        let name = raw.chars().filter(|c| !c.is_control()).collect::<String>();
        let name = name.trim().chars().take(52).collect::<String>();
        if name.is_empty()
            || self
                .lists
                .iter()
                .enumerate()
                .any(|(i, l)| Some(i) != except && l.name.to_lowercase() == name.to_lowercase())
        {
            return None;
        }
        Some(name)
    }
    fn tags(text: &str) -> Vec<String> {
        let mut tags = Vec::new();
        let mut keys = std::collections::HashSet::new();
        for value in text.split([',', ';']) {
            let clean: String = value
                .trim()
                .trim_start_matches('#')
                .trim()
                .chars()
                .filter(|c| !c.is_control())
                .take(24)
                .collect();
            if !clean.is_empty() && keys.insert(tag_key(&clean)) {
                tags.push(clean);
                if tags.len() == 6 {
                    break;
                }
            }
        }
        tags
    }
    pub fn matching_lists(&self, raw: &str) -> Vec<usize> {
        let key = tag_key(raw.trim().trim_start_matches('#'));
        self.lists
            .iter()
            .enumerate()
            .filter_map(|(i, list)| {
                (key.is_empty()
                    || (!raw.trim().starts_with('#') && tag_key(&list.name).contains(&key))
                    || list.tags.iter().any(|t| tag_key(t).contains(&key)))
                .then_some(i)
            })
            .collect()
    }
    #[cfg(test)]
    pub fn rename(&mut self, i: usize, raw: &str) -> bool {
        let tags = self
            .lists
            .get(i)
            .map(|l| l.tags.join(","))
            .unwrap_or_default();
        self.edit(i, raw, &tags)
    }
    pub fn edit(&mut self, i: usize, raw: &str, tag_input: &str) -> bool {
        let Some(name) = self.name(raw, Some(i)) else {
            return false;
        };
        let Some(list) = self.lists.get_mut(i) else {
            return false;
        };
        list.name = name;
        list.tags = Self::tags(tag_input);
        self.pending.get_mut().take();
        self.save();
        true
    }
    pub fn reorder(&mut self, i: usize, src: usize, dst: usize) {
        if let Some(list) = self.lists.get_mut(i) {
            if src != dst && src < list.songs.len() && dst < list.songs.len() {
                let item = list.songs.remove(src);
                list.songs.insert(dst, item);
                self.pending.get_mut().take();
                self.save()
            }
        }
    }
    pub fn create(&mut self, name: &str) -> Option<usize> {
        if self.lists.len() >= 40 {
            return None;
        }
        let name = self.name(name, None)?;
        self.pending.get_mut().take();
        self.lists.push(List {
            name,
            tags: vec![],
            songs: vec![],
        });
        self.save();
        Some(self.lists.len() - 1)
    }
    pub fn fill(&mut self, i: usize, songs: &[Song]) {
        if let Some(list) = self.lists.get_mut(i) {
            list.songs.extend_from_slice(songs);
            clean(&mut list.songs, 300);
            self.pending.get_mut().take();
            self.save()
        }
    }
    pub fn toggle(&mut self, i: usize, song: Song) {
        let Some(list) = self.lists.get_mut(i) else {
            return;
        };
        if let Some(j) = list.songs.iter().position(|s| s.id == song.id) {
            let removed = list.songs.remove(j);
            *self.pending.get_mut() = Some(Pending::new(
                Removal::Track(i, list.name.clone(), j, removed),
                list.songs.iter().map(|s| &s.id),
            ));
        } else if list.songs.len() < 300 {
            self.pending.get_mut().take();
            list.songs.push(song)
        } else {
            self.warning = Some("Liste sınırı 300".into());
            return;
        }
        self.save()
    }
    pub fn remove(&mut self, i: usize) {
        if i < self.lists.len() {
            let removed = self.lists.remove(i);
            *self.pending.get_mut() = Some(Pending::new(
                Removal::Playlist(i, removed),
                self.lists.iter().map(|l| &l.name),
            ));
            self.save()
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn song(n: usize) -> Song {
        Song {
            id: format!("fixture_{n:03}"),
            title: n.to_string(),
            ..Default::default()
        }
    }
    #[test]
    fn undo_favorite_is_single_use_and_never_serialized() {
        let mut lib = Library::default();
        for n in 0..3 {
            lib.favorite(song(n));
        }
        lib.favorite(song(1));
        assert!(lib.undo_available());
        assert!(serde_json::to_value(&lib).unwrap().get("pending").is_none());
        assert!(lib.undo());
        assert_eq!(lib.favorites[1].id, song(1).id);
        assert!(!lib.undo());
        lib.favorite(song(0));
        lib.pending.get_mut().as_mut().unwrap().expires = Instant::now();
        assert!(!lib.undo_available());
        assert!(!lib.undo());
    }
    #[test]
    fn undo_restores_track_and_playlist_order_without_restoring_history() {
        let mut lib = Library::default();
        for name in ["A", "B", "C"] {
            lib.create(name).unwrap();
        }
        lib.fill(1, &[song(0), song(1), song(2)]);
        lib.toggle(1, song(1));
        assert!(lib.undo());
        assert_eq!(lib.lists[1].songs[1].title, "1");
        lib.history(true);
        lib.played(song(2));
        lib.remove(1);
        lib.history(false);
        assert!(lib.undo());
        assert_eq!(lib.lists[1].name, "B");
        assert_eq!(lib.lists[1].songs.len(), 3);
        assert_eq!(lib.lists[2].name, "C");
        assert!(lib.recent.is_empty() && !lib.remember);
    }
    #[test]
    fn undo_rejects_shifted_targets_and_is_replaced_by_new_edits() {
        let mut lib = Library::default();
        lib.create("A").unwrap();
        lib.create("B").unwrap();
        lib.toggle(0, song(0));
        lib.toggle(0, song(0));
        lib.lists.swap(0, 1);
        assert!(!lib.undo());
        lib.remove(0);
        lib.rename(0, "Renamed");
        assert!(!lib.undo_available());
        lib.remove(0);
        lib.favorite(song(0));
        assert!(!lib.undo());
    }
    #[test]
    fn edits_are_ordered_and_do_not_overwrite_other_playlists() {
        let mut lib = Library::default();
        let a = lib.create("A").unwrap();
        lib.create("B").unwrap();
        assert!(!lib.rename(a, " b "));
        assert!(lib.rename(a, " Night "));
        assert_eq!(lib.lists[a].name, "Night");
        assert!(!lib.rename(4, "No list"));
        let songs: Vec<_> = (0..4)
            .map(|n| Song {
                id: format!("fixture_{n:03}"),
                title: n.to_string(),
                ..Default::default()
            })
            .collect();
        lib.fill(a, &songs);
        lib.reorder(a, 0, 3);
        lib.reorder(a, 9, 0);
        lib.reorder(a, 0, 4);
        assert_eq!(
            lib.lists[a]
                .songs
                .iter()
                .map(|s| s.title.as_str())
                .collect::<Vec<_>>(),
            ["1", "2", "3", "0"]
        );
    }
    #[test]
    fn private_history_and_lists() {
        let mut lib = Library::default();
        let song = Song {
            id: "12345678901".into(),
            title: "Local test".into(),
            ..Default::default()
        };
        lib.played(song.clone());
        assert!(lib.recent.is_empty());
        lib.history(true);
        lib.played(song.clone());
        lib.played(song.clone());
        assert_eq!(lib.recent.len(), 1);
        lib.history(false);
        assert!(lib.recent.is_empty());
        let i = lib.create("  Road  ").unwrap();
        assert!(lib.create("road").is_none());
        lib.toggle(i, song.clone());
        lib.favorite(song.clone());
        let data = serde_json::to_value(&lib).unwrap();
        assert!(data.get("favorites").is_none());
        assert_eq!(data["lists"][0]["songs"][0]["id"], song.id);
        lib.toggle(i, song);
        assert!(lib.lists[i].songs.is_empty());
        assert_eq!(lib.favorites.len(), 1);
        lib.remove(i);
        assert!(lib.lists.is_empty());
    }
}

#[test]
fn playlist_tags_migrate_filter_and_round_trip_without_changing_the_source_order() {
    let mut lib: Library =
        serde_json::from_str(r#"{"lists":[{"name":"Gece","songs":[]},{"name":"Yol","songs":[]}]}"#)
            .unwrap();
    assert!(lib.lists[0].tags.is_empty());
    assert!(lib.edit(1, "Yol", " #Gece, gece, İZMİR; sıcak, , #, konuk"));
    assert_eq!(lib.lists[1].tags, ["Gece", "İZMİR", "sıcak", "konuk"]);
    assert!(!lib.edit(1, "Gece", "rejected"));
    let mut restored: Library =
        serde_json::from_value(serde_json::to_value(&lib).unwrap()).unwrap();
    assert_eq!(restored.matching_lists("GECe"), [0, 1]);
    assert_eq!(restored.matching_lists("#gece"), [1]);
    assert_eq!(restored.matching_lists("izmir"), [1]);
    assert_eq!(restored.matching_lists("#sicak"), [1]);
    assert!(restored.edit(1, "Yol", ""));
    assert!(restored.matching_lists("#gece").is_empty());
    assert_eq!(Library::tags("a,b,c,d,e,f,g").len(), 6);
}

#[test]
fn an_explicit_local_copy_keeps_account_privacy_after_reload() {
    let mut lib = Library::default();
    let private = Song {
        from_account: true,
        id: "fixture_099".into(),
        title: "Sample".into(),
        ..Default::default()
    };
    lib.history(true);
    lib.played(private.clone());
    assert!(lib.recent.is_empty());
    let i = lib.create("Local").unwrap();
    lib.toggle(i, private.clone());
    lib.favorite(private);
    let restored: Library = serde_json::from_slice(&serde_json::to_vec(&lib).unwrap()).unwrap();
    let favorites: Vec<Song> =
        serde_json::from_slice(&serde_json::to_vec(&lib.favorites).unwrap()).unwrap();
    assert!(restored.lists[i].songs[0].from_account && favorites[0].from_account);
    let old: Song = serde_json::from_str(
        r#"{"id":"fixture_001","title":"old","artist":"artist","duration":"0:11","art":""}"#,
    )
    .unwrap();
    assert!(!old.from_account);
}
