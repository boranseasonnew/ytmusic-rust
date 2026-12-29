use crate::timeline::{parse, Cue};
use rodio::{OutputStream, Sink, Source};
use std::{fs::File, path::Path, time::Instant};

#[path = "mixer.rs"]
mod mixer;
use crate::{
    catalog::{Failure, Song},
    stream::Network,
};
use mixer::{Mixer, Output, Track};
use std::sync::atomic::{AtomicBool, Ordering};
use std::{
    collections::HashMap,
    sync::{mpsc, Arc, Mutex},
};
pub(crate) enum Entry {
    File(std::path::PathBuf),
    Song(Song),
}
impl Entry {
    fn from_track(t: &Track) -> Self {
        t.song
            .clone()
            .map_or_else(|| Self::File(t.path.clone()), Self::Song)
    }
    fn label(&self) -> String {
        match self {
            Self::File(p) => title(p),
            Self::Song(s) => format!("{}  ·  {}", s.title, s.artist),
        }
    }
}
fn song_key(song: &Song) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    ("prism:youtube", &song.id).hash(&mut h);
    h.finish()
}
struct Loading {
    cancel: Arc<AtomicBool>,
    rx: mpsc::Receiver<Result<Network, Failure>>,
}
impl Loading {
    fn start(id: String) -> Self {
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(crate::catalog::audio(&id, flag));
        });
        Self { cancel, rx }
    }
    fn poll(&self) -> Option<Result<Network, Failure>> {
        match self.rx.try_recv() {
            Ok(result) => Some(result),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(_) => Some(Err(crate::both(
                "Ses işçisi kapandı",
                "Audio worker stopped",
            )
            .into())),
        }
    }
    fn cancel(self) {
        self.cancel.store(true, Ordering::Relaxed)
    }
}
type Bank = HashMap<u64, [f32; 4]>;
pub(crate) fn key(path: &Path) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    path.hash(&mut h);
    h.finish()
}
fn title(path: &Path) -> String {
    path.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
const PREVIEW: &str = "[00:00.00]<00:00.00>Follow <00:00.70>the <00:01.20>light<00:02.70>
[00:03.00]<00:03.00>Every <00:03.90>word <00:04.60>moves <00:05.50>in time<00:08.20>
[00:06.20]v2:<00:06.20>A second <00:07.30>voice <00:08.60>answers<00:10.90>
[00:11.00]
[00:13.50]Watch the letters drift
[00:17.00]v2:Then find their place
[00:20.00]Soft edges, quiet motion
[00:24.00]Back to the beginning";
pub struct Player {
    path: Option<std::path::PathBuf>,
    audio: Option<(Sink, OutputStream)>,
    mix: Option<Arc<Mutex<Mixer>>>,
    serial: u64,
    bank: Bank,
    timing: HashMap<u64, f32>,
    pending: std::collections::VecDeque<Entry>,
    warming: Option<Loading>,
    pub(crate) service_fallback: bool,
    denied_front: Option<(String, String)>,
    previous: std::collections::VecDeque<Entry>,
    returning: Option<Loading>,
    pub song: Option<Song>,
    show_wave: bool,
    pub fade: f32,
    pub smart_loudness: bool,
    pub db: [f32; 4],
    pub peaks: Vec<f32>,
    wave: Option<mpsc::Receiver<Vec<f32>>>,
    clock: Option<Instant>,
    base: f32,
    pub cues: Vec<Cue>,
    pub duration: f32,
    pub title: String,
    pub local_artist: String,
    pub volume: f32,
    pub sound: crate::sound::Sound,
    pub profiles: crate::sound::Profiles,
    pub repeat: bool,
    pub keep_repeat: bool,
    pub pause_on_mute: bool,
    pub queue_favorites: bool,
    pub offset: f32,
    pub error: String,
    pub(crate) queue_query: String,
}
impl Player {
    pub fn new() -> Self {
        Self {
            pending: Default::default(),
            queue_query: String::new(),
            warming: None,
            service_fallback: false,
            denied_front: None,
            song: None,
            previous: Default::default(),
            returning: None,
            show_wave: false,
            path: None,
            audio: None,
            mix: None,
            serial: 0,
            timing: crate::config_dir()
                .and_then(|d| std::fs::read(d.join("timing.json")).ok())
                .and_then(|data| serde_json::from_slice(&data).ok())
                .unwrap_or_default(),
            bank: crate::config_dir()
                .and_then(|dir| std::fs::read(dir.join("eq.json")).ok())
                .and_then(|b| serde_json::from_slice(&b).ok())
                .unwrap_or_default(),
            fade: 0.,
            smart_loudness: false,
            db: [0.; 4],
            peaks: vec![],
            wave: None,
            clock: Some(Instant::now()),
            base: 0.,
            cues: parse(PREVIEW),
            duration: 28.,
            title: "Afterglow".into(),
            local_artist: String::new(),
            volume: 0.5,
            sound: Default::default(),
            profiles: Default::default(),
            repeat: true,
            keep_repeat: false,
            pause_on_mute: false,
            queue_favorites: false,
            offset: 0.,
            error: String::new(),
        }
    }
    pub fn preview(&self) -> bool {
        self.audio.is_none()
    }
    pub fn artist_label(&self) -> &str {
        self.song
            .as_ref()
            .map(|s| s.artist.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| {
                if self.local_artist.is_empty() {
                    crate::t("Yerel dosya")
                } else {
                    &self.local_artist
                }
            })
    }
    #[cfg(windows)]
    pub(crate) fn sink_stopped(&self) -> bool {
        !self.running() && self.audio.as_ref().is_none_or(|(sink, _)| sink.is_paused())
    }
    pub fn running(&self) -> bool {
        self.clock.is_some()
    }

    pub fn time(&self) -> f32 {
        self.mix
            .as_ref()
            .map(|m| {
                let m = m.lock().unwrap();
                if m.ended {
                    self.duration
                } else {
                    m.current.time()
                }
            })
            .unwrap_or_else(|| {
                self.base
                    + self
                        .clock
                        .map_or(0., |c| c.elapsed().as_secs_f32() * self.sound.rate)
            })
            .min(self.duration)
    }
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }
    fn open(&self, path: &Path) -> Result<Track, String> {
        Track::open(path, self.bank.get(&key(path)).copied().unwrap_or_default())
    }
    pub fn load(&mut self, path: &Path) -> Result<(), String> {
        self.replace(self.open(path)?)
    }
    pub fn buffering(&self) -> bool {
        self.running()
            && self.mix.as_ref().is_some_and(|m| {
                m.lock()
                    .unwrap()
                    .current
                    .net
                    .as_ref()
                    .is_some_and(|n| n.waiting)
            })
    }
    pub fn online(
        &mut self,
        bytes: crate::stream::Network,
        song: crate::catalog::Song,
    ) -> Result<(), String> {
        let db = self.bank.get(&song_key(&song)).copied().unwrap_or_default();
        self.replace(Track::network(bytes, song, db))?;
        self.toggle();
        Ok(())
    }
    fn replace(&mut self, track: Track) -> Result<(), String> {
        let mut mixer = Mixer::new(track);
        mixer.fade = self.fade;
        mixer.repeat = self.repeat && self.keep_repeat;
        mixer.smart_loudness = self.smart_loudness;
        let mix = Arc::new(Mutex::new(mixer));
        let (out, handle) = OutputStream::try_default().map_err(|e| e.to_string())?;
        let sink = Sink::try_new(&handle).map_err(|e| e.to_string())?;
        sink.pause();
        sink.set_volume(self.volume);
        sink.set_speed(self.sound.rate);
        sink.append(Output::new(mix.clone()));
        self.cancel_warm();
        self.pending.clear();
        self.queue_query.clear();
        self.mix = Some(mix);
        self.audio = Some((sink, out));
        self.clock = None;
        self.queue_favorites = false;
        if !self.keep_repeat {
            self.repeat = false;
        }
        self.changed();
        Ok(())
    }
    pub fn enqueue(&mut self, path: &Path) -> Result<(), String> {
        let Some(mix) = &self.mix else {
            return self.load(path);
        };
        let prepared = mix.lock().unwrap().queue.len();
        if prepared + self.pending.len() >= 100 {
            return Err(crate::t("Sıra dolu (100)").into());
        }
        // Only keep the next two decoders warm, even for a 100-track queue.
        if prepared >= 2 || !self.pending.is_empty() {
            self.pending.push_back(Entry::File(path.to_owned()));
        } else {
            let track = self.open(path)?;
            mix.lock().unwrap().queue.push_back(track);
        }
        Ok(())
    }
    pub fn track_key(&self) -> Option<u64> {
        self.song
            .as_ref()
            .map(song_key)
            .or_else(|| self.path().map(key))
    }
    pub fn align(&mut self, at: f32) {
        let offset = at - self.time();
        if !(-5.0..=5.0).contains(&offset) {
            self.error = crate::both(
                "Zaman farkı 5 saniyeyi aşıyor",
                "Timing correction exceeds 5 seconds",
            )
            .into();
            return;
        }
        self.offset = (offset * 100.).round() / 100.;
        self.save_offset();
    }
    pub fn save_offset(&mut self) {
        let Some(id) = self.track_key() else { return };
        self.error.clear();
        if self.offset.abs() < 0.005 {
            self.timing.remove(&id);
        } else {
            self.timing.insert(id, self.offset);
        }
        if crate::library::store("timing.json", &self.timing).is_err() {
            self.error = crate::both("Zamanlama kaydedilemedi", "Could not save timing").into()
        }
    }
    fn saved_offset(&self) -> f32 {
        self.track_key()
            .and_then(|k| self.timing.get(&k))
            .copied()
            .unwrap_or(0.)
            .clamp(-5., 5.)
    }
    pub fn progress(&self) -> Option<usize> {
        self.mix
            .as_ref()?
            .lock()
            .unwrap()
            .current
            .net
            .as_ref()
            .map(Network::percent)
    }
    pub fn preparing(&self) -> bool {
        self.warming.is_some() || self.returning.is_some()
    }
    fn cancel_return(&mut self) {
        if let Some(job) = self.returning.take() {
            job.cancel()
        }
    }
    pub fn extra_plays(&self) -> u8 {
        self.mix
            .as_ref()
            .map_or(0, |m| m.lock().unwrap().extra_plays)
    }
    pub(crate) fn set_looping(&mut self, enabled: bool) -> bool {
        if let Some(mix) = &self.mix {
            let mut m = mix.lock().unwrap();
            if m.serial != self.serial {
                return false;
            }
            if let Err(e) = m.set_repeat(enabled) {
                self.error = e;
                return false;
            }
            m.extra_plays = 0;
        }
        self.repeat = enabled;
        true
    }
    pub fn play_count(&mut self, total: u8) {
        if let Some(m) = &self.mix {
            match m.lock().unwrap().play_count(total) {
                Ok(()) => self.repeat = false,
                Err(e) => self.error = e,
            }
        }
    }
    pub fn previous_track(&mut self) -> bool {
        if self.returning.is_some() {
            return false;
        }
        if self.time() > 3. || self.previous.is_empty() {
            self.seek(0.);
            return false;
        }
        let Some(entry) = self.previous.back() else {
            return false;
        };
        match entry {
            Entry::Song(song) => {
                self.returning = Some(Loading::start(song.id.clone()));
                false
            }
            Entry::File(path) => match self.open(path) {
                Ok(track) => self.restore(track),
                Err(e) => {
                    self.error = e;
                    false
                }
            },
        }
    }
    fn poll_return(&mut self) -> bool {
        let Some(result) = self.returning.as_ref().and_then(Loading::poll) else {
            return false;
        };
        self.returning = None;
        let Some(Entry::Song(song)) = self.previous.back() else {
            return false;
        };
        match result {
            Err(e) => {
                self.error = e.message();
                false
            }
            Ok(net) => {
                let db = self.bank.get(&song_key(song)).copied().unwrap_or_default();
                self.restore(Track::network(net, song.clone(), db))
            }
        }
    }
    fn restore(&mut self, track: Track) -> bool {
        let Some(mix) = &self.mix else { return false };
        let mut m = mix.lock().unwrap();
        if m.serial != self.serial {
            return false;
        }
        if m.queue.len() + self.pending.len() >= 100 {
            self.error = crate::t("Sıra dolu (100)").into();
            return false;
        }
        if let Err(e) = m.seek(0.) {
            self.error = e;
            return false;
        }
        let old = std::mem::replace(&mut m.current, track);
        m.queue.push_front(old);
        if m.queue.len() > 2 {
            self.pending
                .push_front(Entry::from_track(&m.queue.pop_back().unwrap()));
        }
        m.region = None;
        m.extra_plays = 0;
        m.serial += 1;
        drop(m);
        self.previous.pop_back();
        self.path = None;
        self.song = None;
        self.changed();
        true
    }
    fn cancel_warm(&mut self) {
        self.denied_front = None;
        if let Some(job) = self.warming.take() {
            job.cancel()
        }
    }
    pub fn enqueue_song(&mut self, song: Song) -> Result<(), String> {
        let mix = self.mix.as_ref().ok_or("Önce bir parça aç")?;
        if mix.lock().unwrap().queue.len() + self.pending.len() >= 100 {
            return Err(crate::t("Sıra dolu (100)").into());
        }
        self.pending.push_back(Entry::Song(song));
        self.prepare();
        Ok(())
    }
    fn prepare(&mut self) {
        let Some(mix) = &self.mix else { return };
        if let Some((id, _)) = &self.denied_front {
            if matches!(self.pending.front(), Some(Entry::Song(song)) if &song.id == id) {
                return;
            }
            self.denied_front = None;
        }
        while !self.pending.is_empty() && mix.lock().unwrap().queue.len() < 2 {
            let result = match self.pending.front().unwrap() {
                Entry::File(p) => self.open(p),
                Entry::Song(song) => {
                    if let Some(job) = &self.warming {
                        let Some(result) = job.poll() else { break };
                        self.warming = None;
                        let db = self.bank.get(&song_key(song)).copied().unwrap_or_default();
                        match result {
                            Ok(net) => Ok(Track::network(net, song.clone(), db)),
                            Err(Failure::Service(reason)) if self.service_fallback => {
                                // Do not silently consume a whole album of denied
                                // requests. Leave both the item and its tail in place.
                                self.denied_front = Some((song.id.clone(), reason));
                                break;
                            }
                            Err(error) => Err(error.message()),
                        }
                    } else {
                        self.warming = Some(Loading::start(song.id.clone()));
                        break;
                    }
                }
            };
            let entry = self.pending.pop_front().unwrap();
            match result {
                Ok(t) => mix.lock().unwrap().queue.push_back(t),
                Err(e) => {
                    self.error = format!(
                        "{} · {} · {e}",
                        crate::both("Atlandı", "Skipped"),
                        entry.label()
                    )
                }
            }
        }
    }
    pub(crate) fn take_denied_front(
        &mut self,
        requested: bool,
    ) -> Option<(Song, String, Vec<Entry>)> {
        let (id, _) = self.denied_front.as_ref()?;
        if self.returning.is_some()
            || !matches!(self.pending.front(), Some(Entry::Song(s)) if &s.id == id)
        {
            return None;
        }
        let m = self.mix.as_ref()?.lock().ok()?;
        if m.serial != self.serial || !m.queue.is_empty() || (!requested && !m.ended) {
            return None;
        }
        drop(m);
        if self.running() {
            self.toggle();
        }
        let (_, reason) = self.denied_front.take()?;
        let Entry::Song(song) = self.pending.pop_front()? else {
            return None;
        };
        Some((song, reason, self.pending.drain(..).collect()))
    }
    pub fn has_next(&self) -> bool {
        self.mix
            .as_ref()
            .is_some_and(|m| !m.lock().unwrap().queue.is_empty())
    }
    pub fn paths(&self) -> Vec<std::path::PathBuf> {
        let Some(mix) = &self.mix else { return vec![] };
        let m = mix.lock().unwrap();
        std::iter::once(&m.current)
            .chain(m.queue.iter())
            .filter(|t| !t.path.as_os_str().is_empty())
            .map(|t| t.path.clone())
            .chain(self.pending.iter().filter_map(|entry| match entry {
                Entry::File(p) => Some(p.clone()),
                Entry::Song(_) => None,
            }))
            .collect()
    }
    pub fn upcoming(&self) -> Vec<String> {
        self.mix
            .as_ref()
            .map(|m| {
                m.lock()
                    .unwrap()
                    .queue
                    .iter()
                    .map(|t| Entry::from_track(t).label())
                    .chain(self.pending.iter().map(Entry::label))
                    .collect()
            })
            .unwrap_or_default()
    }
    pub fn upcoming_ids(&self) -> Vec<Option<String>> {
        let Some(mix) = &self.mix else { return vec![] };
        mix.lock()
            .unwrap()
            .queue
            .iter()
            .map(|track| track.song.as_ref().map(|s| s.id.clone()))
            .chain(self.pending.iter().map(|e| match e {
                Entry::Song(song) => Some(song.id.clone()),
                Entry::File(_) => None,
            }))
            .collect()
    }
    pub fn clear_upcoming(&mut self) {
        self.queue_favorites = false;
        self.cancel_warm();
        self.pending.clear();
        self.queue_query.clear();
        if let Some(mix) = &self.mix {
            let mut m = mix.lock().unwrap();
            m.clear_queue();
        }
    }
    pub fn shuffle_upcoming(&mut self) {
        use std::hash::BuildHasher;
        let Some(mix) = &self.mix else { return };
        let mut m = mix.lock().unwrap();
        if m.serial != self.serial || m.queue.len() + self.pending.len() < 2 {
            return;
        }
        for track in m.queue.iter().rev() {
            self.pending.push_front(Entry::from_track(track));
        }
        m.clear_queue();
        drop(m);
        self.cancel_warm();
        let random = std::collections::hash_map::RandomState::new();
        for i in (1..self.pending.len()).rev() {
            let pick = (random.hash_one(i) as usize) % (i + 1);
            self.pending.swap(i, pick)
        }
        self.prepare()
    }
    pub fn play_next(&mut self, song: Song) -> Result<(), String> {
        let mix = self.mix.as_ref().ok_or("No active player")?;
        let mut m = mix.lock().unwrap();
        if m.queue.len() + self.pending.len() >= 100 {
            return Err(crate::t("Sıra dolu (100)").into());
        }
        for t in m.queue.iter().rev() {
            self.pending.push_front(Entry::from_track(t));
        }
        m.clear_queue();
        drop(m);
        self.cancel_warm();
        self.pending.push_front(Entry::Song(song));
        self.prepare();
        Ok(())
    }
    pub fn edit_queue(&mut self, index: usize, target: Option<usize>) {
        let Some(mix) = &self.mix else { return };
        let mut m = mix.lock().unwrap();
        if m.serial != self.serial || index >= m.queue.len() + self.pending.len() {
            return;
        }
        if target == Some(index) {
            return;
        }
        // Never reopen ready streams just to reorder them. A broken first
        // decoder must also be removable even if it can no longer rewind.
        if index < m.queue.len() && target.is_none_or(|to| to < m.queue.len()) {
            if index == 0 && target.is_none() {
                m.discard_front();
            } else {
                if index == 0 || target == Some(0) {
                    if let Err(e) = m.cancel_overlap() {
                        self.error = e;
                        return;
                    }
                }
                let track = m.queue.remove(index).unwrap();
                if let Some(to) = target {
                    m.queue.insert(to, track);
                }
            }
            drop(m);
            self.prepare();
            return;
        }
        if index == 0 || target == Some(0) {
            if let Err(e) = m.cancel_overlap() {
                self.error = e;
                return;
            }
        }
        let keep = index.min(target.unwrap_or(index)).min(m.queue.len());
        let invalidates_warm = keep < m.queue.len() || index == keep || target == Some(keep);
        let stale = m.queue.split_off(keep);
        for t in stale.iter().rev() {
            self.pending.push_front(Entry::from_track(t));
        }
        if let Some(path) = self.pending.remove(index - keep) {
            if let Some(to) = target {
                self.pending
                    .insert(to.saturating_sub(keep).min(self.pending.len()), path)
            }
        }
        drop(m);
        drop(stale);
        if invalidates_warm {
            self.cancel_warm()
        }
        self.prepare();
    }
    pub fn next_track(&mut self) {
        let Some(mix) = &self.mix else { return };
        let mut m = mix.lock().unwrap();
        // The device can cross a track boundary between UI frames. Consume
        // that transition instead of skipping the song which just started.
        if m.serial == self.serial {
            m.advance();
        }
        if m.serial != self.serial {
            drop(m);
            self.changed();
        }
    }
    pub fn apply_eq(&mut self, save: bool) {
        let Some(k) = self.track_key() else { return };
        if let Some(mix) = &self.mix {
            let mut m = mix.lock().unwrap();
            if self.serial != m.serial {
                return;
            }
            m.current.set(self.db);
            for t in &mut m.queue {
                if t.song.as_ref().map_or_else(|| key(&t.path), song_key) == k {
                    t.set(self.db)
                }
            }
        }
        self.bank.insert(k, self.db);
        if save
            && crate::library::read::<Bank>("eq.json")
                .and_then(|_| crate::library::store("eq.json", &self.bank))
                .is_err()
        {
            self.error = crate::both("EQ kaydedilemedi", "Could not save EQ").into()
        }
    }
    fn changed(&mut self) {
        self.local_artist.clear();
        self.cancel_return();
        // Retain metadata only, scoped to this run. Never keep old decoders or URLs.
        if let Some(old) = self
            .song
            .take()
            .map(Entry::Song)
            .or_else(|| self.path.take().map(Entry::File))
        {
            if self.previous.len() == 100 {
                self.previous.pop_front();
            }
            self.previous.push_back(old);
        }
        let m = self.mix.as_ref().unwrap().lock().unwrap();
        self.song = m.current.song.clone();
        if let Some(song) = &m.current.song {
            self.title = song.title.clone()
        }
        let path = m.current.path.clone();
        self.duration = m.current.duration;
        self.db = m.current.db;
        self.serial = m.serial;
        drop(m);
        if !self.keep_repeat {
            self.set_looping(false);
        }
        self.path = (!path.as_os_str().is_empty()).then(|| path.clone());
        let controls = self.profiles.enter(self.track_key());
        self.install_sound(controls);
        if path.as_os_str().is_empty() {
            self.path = None;
            self.cues.clear();
            self.peaks.clear();
            self.wave = None;
            self.offset = self.saved_offset();
            self.error.clear();
            self.prepare();
            return;
        }
        self.path = Some(path.clone());
        self.title = title(&path);
        self.cues.clear();
        self.offset = self.saved_offset();
        self.error.clear();
        let lrc = path.with_extension("lrc");
        if lrc.is_file() {
            if let Err(e) = self.lyrics(&lrc) {
                self.error = e
            }
        }
        self.prepare();
        self.peaks.clear();
        self.wave = None;
        if self.show_wave {
            self.start_wave(path)
        }
    }
    pub fn wave_enabled(&mut self, enabled: bool) {
        if self.show_wave == enabled {
            return;
        }
        self.show_wave = enabled;
        if enabled {
            if let Some(path) = self.path.clone() {
                self.start_wave(path)
            }
        } else {
            self.wave = None;
            self.peaks.clear()
        }
    }
    fn start_wave(&mut self, path: std::path::PathBuf) {
        let (tx, rx) = mpsc::sync_channel(2);
        self.wave = Some(rx);
        let duration = self.duration;
        std::thread::spawn(move || {
            let Ok(f) = File::open(path) else { return };
            let Ok(d) = crate::media::Media::open(f) else {
                return;
            };
            let total = duration * d.channels() as f32 * d.sample_rate() as f32;
            let mut bins = vec![0f32; 1024];
            let mut last = Instant::now();
            for (i, x) in d.enumerate() {
                let b = ((i as f32 * 1024. / total) as usize).min(1023);
                bins[b] = bins[b].max(x.abs());
                if i % 32768 == 0 && last.elapsed().as_millis() >= 100 {
                    last = Instant::now();
                    if matches!(
                        tx.try_send(bins.clone()),
                        Err(mpsc::TrySendError::Disconnected(_))
                    ) {
                        return;
                    }
                }
            }
            let _ = tx.send(bins);
        });
    }
    pub fn analyzing(&self) -> bool {
        self.wave.is_some()
    }
    pub fn lyrics(&mut self, path: &Path) -> Result<(), String> {
        if path.metadata().map_err(|e| e.to_string())?.len() > 2_000_000 {
            return Err("LRC > 2 MB".into());
        }
        let cues = parse(&std::fs::read_to_string(path).map_err(|e| e.to_string())?);
        if cues.is_empty() {
            return Err("No LRC timestamps".into());
        }
        if self.preview() {
            self.duration = cues.last().unwrap().at + 5.;
            self.seek(0.);
        }
        self.cues = cues;
        self.offset = self.saved_offset();
        self.error.clear();
        Ok(())
    }
    pub fn rate(&self) -> f32 {
        self.sound.rate
    }
    #[cfg(test)]
    pub fn set_rate(&mut self, value: f32) {
        if value.is_finite() && value != self.rate() {
            self.apply_sound(
                crate::sound::Sound {
                    rate: value,
                    ..self.sound
                },
                self.profiles.saved(),
            );
        }
    }
    pub fn apply_sound(&mut self, value: crate::sound::Sound, remember: bool) {
        if let Some(mix) = &self.mix {
            if mix.lock().unwrap().serial != self.serial {
                return;
            }
        }
        let controls = self.profiles.apply(value, remember);
        self.install_sound(controls);
    }
    fn install_sound(&mut self, value: crate::sound::Sound) {
        if self.rate() != value.rate {
            if self.preview() && self.running() {
                self.base = self.time();
                self.clock = Some(Instant::now());
            }
            if let Some((sink, _)) = &self.audio {
                sink.set_speed(value.rate);
            }
        }
        self.sound = value;
        if let Some(mix) = &self.mix {
            let mut m = mix.lock().unwrap();
            if m.serial == self.serial {
                m.sound = value;
            }
        }
    }
    pub fn restore_sound(&mut self, data: &serde_json::Value) {
        self.profiles = serde_json::from_value(data["sound_profiles"].clone()).unwrap_or_default();
        if data.get("sound_profiles").is_none() {
            self.profiles.general.rate = data["playback_rate"].as_f64().unwrap_or(1.) as f32;
            // Preserve the playback behavior of older non-unity speeds.
            self.profiles.general.keep_pitch = self.profiles.general.rate == 1.;
        }
        let value = self.profiles.enter(self.track_key());
        self.install_sound(value);
    }
    pub fn volume(&mut self, v: f32) {
        if !v.is_finite() {
            return;
        }
        let mute = self.volume > 0. && v <= 0.;
        self.volume = v.clamp(0., 1.);
        if mute && self.pause_on_mute && self.running() {
            self.toggle();
        }
        if let Some((s, _)) = &self.audio {
            s.set_volume(self.volume)
        }
    }
    pub fn seek(&mut self, t: f32) {
        if !t.is_finite() {
            return;
        }
        let t = t.clamp(0., self.duration);

        if let Some(m) = &self.mix {
            let mut m = m.lock().unwrap();
            // A drag or lyric click can arrive after the audio callback has
            // advanced but before the UI has displayed the new track.
            if m.serial != self.serial {
                return;
            }
            if let Err(e) = m.seek(t) {
                self.error = e;
                return;
            }
        }
        self.base = t;
        if self.running() {
            self.clock = Some(Instant::now())
        }
    }
    pub fn toggle(&mut self) {
        if self.running() {
            self.base = self.time();
            self.clock = None;
            if let Some((s, _)) = &self.audio {
                s.pause()
            }
        } else {
            if self.time() >= self.duration {
                self.seek(0.);
                if self.time() >= self.duration {
                    return;
                }
            }
            self.clock = Some(Instant::now());
            if let Some((s, _)) = &self.audio {
                s.play()
            }
        }
    }

    pub fn set_region(&mut self, ab: [Option<f32>; 2]) {
        if let Some(mix) = &self.mix {
            let mut m = mix.lock().unwrap();
            if self.serial != m.serial {
                return;
            }
            let region = match ab {
                [Some(a), Some(b)] if a >= 0. && b > a + 0.05 && b <= self.duration => Some((a, b)),
                _ => None,
            };
            if region != m.region && region.is_some() {
                if let Err(e) = m.cancel_overlap() {
                    self.error = e;
                    return;
                }
            }
            m.region = region;
        }
    }
    pub fn tick(&mut self) -> bool {
        if let Some(rx) = &self.wave {
            loop {
                match rx.try_recv() {
                    Ok(b) => self.peaks = b,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        self.wave = None;
                        break;
                    }
                    Err(_) => break,
                }
            }
        }
        if self.poll_return() {
            return true;
        }
        self.prepare();
        let mut changed = false;
        let ended = if let Some(mix) = &self.mix {
            let mut m = mix.lock().unwrap();
            if let Err(e) = m.set_repeat(self.repeat) {
                self.error = e;
                self.repeat = false;
            }
            if let Some(net) = &mut m.current.net {
                if let Some(e) = net.failure() {
                    self.error = e
                }
                net.waveform(self.show_wave, &mut self.peaks);
            }
            m.fade = self.fade;
            m.smart_loudness = self.smart_loudness;
            if m.ended && !m.queue.is_empty() && !self.repeat && self.running() {
                m.advance()
            }
            changed = m.serial != self.serial;
            m.ended
        } else {
            self.time() >= self.duration
        };
        if changed {
            self.changed()
        }
        if self.running() && ended && !self.preparing() {
            if self.repeat {
                self.seek(0.);
                if self.time() >= self.duration {
                    self.toggle()
                }
            } else {
                self.toggle()
            }
        }
        changed
    }
}
impl Drop for Player {
    fn drop(&mut self) {
        self.cancel_warm();
        self.cancel_return()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture_track(id: &str) -> Track {
        Track::network(
            Network::simulated(30.).0,
            Song {
                id: id.into(),
                ..Default::default()
            },
            [0.; 4],
        )
    }

    #[test]
    fn effects_follow_identity_across_queue_steps_and_restart() {
        let mut p = Player::new();
        let first = fixture_track("first");
        let mix = Arc::new(Mutex::new(Mixer::new(first)));
        p.mix = Some(mix.clone());
        p.changed();
        let night = crate::sound::Sound::preset(2);
        p.apply_sound(night, false);
        p.apply_sound(night, true);
        assert_eq!(mix.lock().unwrap().sound, night);
        let data = serde_json::json!({"sound_profiles":p.profiles});
        assert!(!data.to_string().contains("first"));
        mix.lock().unwrap().queue.push_back(fixture_track("second"));
        p.next_track();
        assert_eq!(mix.lock().unwrap().sound, Default::default());
        assert_eq!(p.rate(), 1.);
        p.restore_sound(&data);
        mix.lock().unwrap().queue.push_back(fixture_track("first"));
        p.next_track();
        assert!(p.profiles.saved());
        assert_eq!(p.sound, night);
        assert_eq!(mix.lock().unwrap().sound, night);
        p.apply_sound(night, false);
        assert!(!p.profiles.saved());
        assert_eq!(p.sound, Default::default());
    }

    fn queued_denial() -> Player {
        let mut p = Player::new();
        p.service_fallback = true;
        p.mix = Some(Arc::new(Mutex::new(Mixer::new(fixture_track("current")))));
        let (tx, rx) = mpsc::channel();
        p.warming = Some(Loading {
            cancel: Default::default(),
            rx,
        });
        p.pending.push_back(Entry::Song(Song {
            id: "blocked".into(),
            ..Default::default()
        }));
        p.pending.push_back(Entry::File("tail.wav".into()));
        tx.send(Err(Failure::Service("403 at stream".into())))
            .ok()
            .unwrap();
        p.prepare();
        p
    }

    #[test]
    fn denied_preload_waits_for_the_device_and_preserves_mixed_tail() {
        let mut p = queued_denial();
        for _ in 0..40 {
            p.prepare();
            assert!(p.take_denied_front(false).is_none());
            assert!(!p.preparing() && p.error.is_empty());
            assert_eq!(p.pending.len(), 2);
        }
        let mix = p.mix.as_ref().unwrap().clone();
        mix.lock().unwrap().queue.push_back(fixture_track("ready"));
        assert!(p.take_denied_front(true).is_none());
        mix.lock().unwrap().queue.clear();
        mix.lock().unwrap().serial += 1;
        assert!(p.take_denied_front(true).is_none());
        p.serial += 1;
        mix.lock().unwrap().ended = true;
        let (song, reason, tail) = p.take_denied_front(false).unwrap();
        assert_eq!(song.id, "blocked");
        assert!(reason.contains("403"));
        assert!(matches!(&tail[..], [Entry::File(path)] if path==Path::new("tail.wav")));
        assert!(p.pending.is_empty() && p.take_denied_front(true).is_none());
    }

    #[test]
    fn denied_preload_can_be_skipped_or_cancelled_while_playing() {
        let mut p = queued_denial();
        p.clock = Some(Instant::now());
        assert!(p.take_denied_front(false).is_none() && p.running());
        let (song, _, tail) = p.take_denied_front(true).unwrap();
        assert_eq!(song.id, "blocked");
        assert!(!p.running() && tail.len() == 1);
        let mut cancelled = queued_denial();
        cancelled.clear_upcoming();
        assert!(!cancelled.preparing() && cancelled.take_denied_front(true).is_none());
        assert!(cancelled.pending.is_empty() && cancelled.denied_front.is_none());
    }

    #[test]
    #[ignore = "Needs PRISM_TEST_TRACK (8s or more) and a Windows output device"]
    fn device_loop_effects() {
        use std::time::Duration;
        let path = std::env::var_os("PRISM_TEST_TRACK").expect("Test track");
        let mut p = Player::new();
        p.volume(0.018);
        p.load(Path::new(&path)).unwrap();
        assert!(p.duration >= 8.);
        p.enqueue(Path::new(&path)).unwrap();
        let first = p.serial;
        p.toggle();
        for n in 0..4 {
            let preset = crate::sound::Sound::preset(n);
            p.apply_sound(preset, false);
            let before = p.time();
            let start = Instant::now();
            while start.elapsed() < Duration::from_millis(900) {
                std::thread::sleep(Duration::from_millis(15));
                p.tick();
                assert!(p.error.is_empty() && p.running());
            }
            let measured = (p.time() - before) / start.elapsed().as_secs_f32();
            println!(
                "preset {n}: expected {:.2}x, device clock {measured:.3}x",
                preset.rate
            );
            assert!((measured - preset.rate).abs() < 0.12);
        }
        p.apply_sound(Default::default(), false);
        assert!(p.set_looping(true));
        assert!(p.mix.as_ref().unwrap().lock().unwrap().repeat);
        for looping in [true, true, false] {
            if !looping {
                assert!(p.set_looping(false));
            }
            p.seek(p.duration - 0.52);
            assert!(p.time() > p.duration - 0.75);
            let deadline = Instant::now() + Duration::from_secs(4);
            while p.time() > 1. || p.time() < 0.1 {
                p.tick();
                assert!(Instant::now() < deadline && p.error.is_empty() && p.running());
                std::thread::sleep(Duration::from_millis(15));
            }
            p.tick();
            println!(
                "repeat={looping} serial={} clock={:.3} queued={}",
                p.serial,
                p.time(),
                p.has_next()
            );
            assert_eq!(p.serial == first, looping);
            assert_eq!(p.has_next(), looping);
            assert_eq!(p.repeat, looping);
        }
        p.toggle();
        assert!(!p.running());
    }

    #[test]
    #[ignore = "Requires PRISM_TEST_TRACK with a local test tone and an output device"]
    fn device_transport() {
        use std::time::Duration;

        fn wait_for(p: &mut Player, ready: impl Fn(&Player) -> bool) {
            let started = Instant::now();
            while !ready(p) {
                p.tick();
                assert!(p.error.is_empty(), "Transport error");
                assert!(started.elapsed() < Duration::from_secs(6), "Device stalled");
                std::thread::sleep(Duration::from_millis(20));
            }
        }

        let file = std::env::var_os("PRISM_TEST_TRACK").expect("Local test signal required");
        let path = Path::new(&file);
        let mut p = Player::new();
        p.volume(0.025);
        p.wave_enabled(true);
        p.load(path).expect("Open the test signal");
        assert!(!p.preview() && !p.running() && p.duration >= 8.);
        assert!(p.audio.as_ref().unwrap().0.is_paused());
        p.enqueue(path).expect("Queue test signal again");
        assert!(p.has_next());
        p.toggle();
        wait_for(&mut p, |p| {
            p.time() > 0.45 && p.peaks.iter().any(|v| *v > 0.0001)
        });
        assert!(!p.audio.as_ref().unwrap().0.is_paused());
        p.volume(0.01);
        assert!((p.audio.as_ref().unwrap().0.volume() - 0.01).abs() < f32::EPSILON);
        p.toggle();
        assert!(!p.running() && p.audio.as_ref().unwrap().0.is_paused());
        std::thread::sleep(Duration::from_millis(120));
        let paused = p.time();
        std::thread::sleep(Duration::from_millis(250));
        assert!((p.time() - paused).abs() < 0.03);
        p.seek(4.);
        assert!((p.time() - 4.).abs() < 0.25 && !p.running());
        p.toggle();
        wait_for(&mut p, |p| p.time() > 4.35);
        let serial = p.serial;
        p.next_track();
        assert_ne!(p.serial, serial);
        assert!(p.running() && p.time() < 0.5 && !p.has_next());
        wait_for(&mut p, |p| p.time() > 0.3);
        assert!(p.previous_track() && p.has_next());
        p.pause_on_mute = true;
        p.volume(0.);
        assert!(!p.running() && p.audio.as_ref().unwrap().0.is_paused());
        p.volume(0.015);
        assert!(!p.running());
        println!("Device clock, source signal, volume, pause, seek, next, previous and mute OK");
    }

    #[test]
    #[ignore = "Requires local music, a matching AAC test conversion and an output device"]
    fn library_playback() {
        use std::time::Duration;
        struct Paced(std::io::Cursor<Vec<u8>>);
        impl std::io::Read for Paced {
            fn read(&mut self, dst: &mut [u8]) -> std::io::Result<usize> {
                std::thread::sleep(Duration::from_millis(18));
                let n = dst.len().min(8192);
                self.0.read(&mut dst[..n])
            }
        }
        let file = std::env::var_os("PRISM_TEST_TRACK").expect("Local music path");
        let mut p = Player::new();
        p.volume(0.);
        p.load(Path::new(&file)).expect("local open");
        let length = p.duration;
        assert!(length > 15.);
        p.wave_enabled(true);
        p.toggle();
        let start = Instant::now();
        while p.time() < 2. {
            p.tick();
            assert!(start.elapsed().as_secs() < 10 && p.error.is_empty());
            std::thread::sleep(Duration::from_millis(40));
        }
        p.toggle();
        std::thread::sleep(Duration::from_millis(150));
        p.tick();
        assert!(p.peaks.iter().any(|x| *x > 0.01));
        println!(
            "Local music {:.3}s, played {:.3}s, peaks above threshold {}",
            length,
            p.time(),
            p.peaks.iter().filter(|x| **x > 0.01).count()
        );
        p.seek(length * 0.6);
        p.toggle();
        std::thread::sleep(Duration::from_millis(750));
        assert!(p.time() > length * 0.6 + 0.45);
        let bytes = std::fs::read("qa-track.m4a").unwrap();
        let size = bytes.len();
        let net =
            Network::start(Paced(std::io::Cursor::new(bytes)), size, Default::default()).unwrap();
        assert!(net.has_signal() && net.percent() < 100);
        let duration = net.duration;
        assert!((duration - length).abs() < 0.25);
        println!(
            "Progressive AAC {:.3}s, start buffer {}%",
            duration,
            net.percent()
        );
        p.online(
            net,
            Song {
                title: "Local music test".into(),
                id: "localtest01".into(),
                ..Default::default()
            },
        )
        .unwrap();
        p.fade = 1.5;
        p.enqueue(Path::new(&file)).unwrap();
        let began = Instant::now();
        let mut last = 0.;
        let mut progressed = Instant::now();
        loop {
            if p.tick() {
                break;
            }
            assert!(p.error.is_empty() && p.running());
            let pos = p.time();
            if pos != last {
                last = pos;
                progressed = Instant::now()
            }
            assert!(
                progressed.elapsed().as_secs() < 5
                    && began.elapsed().as_secs_f32() < duration + 15.
            );
            std::thread::sleep(Duration::from_millis(35));
        }
        println!(
            "AAC playback elapsed {:.3}s, local track after crossfade {:.3}s",
            began.elapsed().as_secs_f32(),
            p.time()
        );
        assert!((began.elapsed().as_secs_f32() - duration).abs() < 2.);
        assert!((1.2..2.).contains(&p.time()));
        assert!(p.path().is_some());
    }
    #[test]
    #[ignore = "Requires generated local silence.m4a and an audio output device"]
    fn device_soak() {
        use std::time::Duration;
        let fixture = std::fs::read("silence.m4a").unwrap();
        let mut player = Player::new();
        player.volume(0.);
        let duration = std::env::var("PRISM_SOAK_SECONDS")
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(60)
            .clamp(10, 7200);
        let start = Instant::now();
        let mut transitions = 0;
        let mut last = Instant::now();
        let mut last_sample = 0.;
        let mut log = 0;
        let make = || {
            Network::start(
                std::io::Cursor::new(fixture.clone()),
                fixture.len(),
                Arc::new(AtomicBool::new(false)),
            )
            .unwrap()
        };
        let song = Song {
            id: "localtest01".into(),
            title: "Silent device test".into(),
            ..Default::default()
        };
        player.online(make(), song.clone()).unwrap();
        player.fade = 1.;
        while start.elapsed().as_secs() < duration {
            if player.tick() {
                transitions += 1;
                assert!(player.time() > 0.5 && player.time() < 1.7);
            }
            if !player.has_next() {
                let t = Track::network(make(), song.clone(), [0., 1., 0., -1.]);
                player
                    .mix
                    .as_ref()
                    .unwrap()
                    .lock()
                    .unwrap()
                    .queue
                    .push_back(t);
            }
            assert!(
                player.error.is_empty() && player.running(),
                "{}",
                player.error
            );
            let pos = player.time();
            if last_sample != pos {
                last = Instant::now();
                last_sample = pos;
            }
            assert!(last.elapsed() < Duration::from_secs(4), "stalled at {pos}");
            if start.elapsed().as_secs() >= log {
                println!(
                    "elapsed={} transitions={} position={pos:.3}",
                    start.elapsed().as_secs(),
                    transitions
                );
                log += 30;
            }
            std::thread::sleep(Duration::from_millis(60));
        }
        assert!(transitions >= duration / (player.duration.ceil() as u64 + 1));
        println!("Finished {:?}, {} crossfades", start.elapsed(), transitions)
    }
    #[test]
    fn silent_clock_and_end() {
        let mut p = Player::new();
        p.toggle();
        p.seek(12.);
        assert_eq!(p.time(), 12.);
        p.seek(f32::NAN);
        assert_eq!(p.time(), 12.);
        p.seek(-5.);
        assert_eq!(p.time(), 0.);
        p.toggle();
        p.seek(30.);
        p.tick();
        assert!(p.time() < 1. && p.running());
        p.repeat = false;
        p.seek(p.duration);
        p.tick();
        assert!(!p.running());
    }
    #[test]
    fn online_identity_is_stable_across_titles() {
        let mut p = Player::new();
        p.toggle();
        p.seek(8.);
        p.song = Some(Song {
            id: "12345678901".into(),
            title: "Test".into(),
            ..Default::default()
        });
        p.align(8.725);
        let first = p.track_key().unwrap();
        p.song.as_mut().unwrap().title = "Changed".into();
        assert_eq!(p.track_key(), Some(first));
        assert!((p.saved_offset() - 0.73).abs() < 0.02);
        p.song.as_mut().unwrap().id = "12345678902".into();
        assert_ne!(p.track_key(), Some(first));
        assert_eq!(p.saved_offset(), 0.);
        p.align(20.);
        assert!(!p.error.is_empty());
    }
    #[test]
    fn rate_keeps_position_and_rejects_nonfinite_values() {
        let mut p = Player::new();
        p.toggle();
        p.seek(6.);
        p.set_rate(0.);
        assert_eq!(p.rate(), 0.5);
        p.set_rate(9.);
        p.set_rate(f32::NAN);
        assert_eq!(p.rate(), 2.);
        assert_eq!(p.time(), 6.);
        p.toggle();
        p.set_rate(1.);
        assert!((p.time() - 6.).abs() < 0.2);
    }
    #[test]
    #[ignore = "Generated local silence and an output device"]
    fn local_rate_check() {
        use std::time::Duration;
        let mut p = Player::new();
        p.volume(0.);
        p.set_rate(1.5);
        p.load(Path::new("silence.m4a")).unwrap();
        p.toggle();
        std::thread::sleep(Duration::from_millis(300));
        for rate in [1.5, 0.75, 1.] {
            p.set_rate(rate);
            std::thread::sleep(Duration::from_millis(250));
            let before = p.time();
            let now = Instant::now();
            std::thread::sleep(Duration::from_secs(2));
            let measured = (p.time() - before) / now.elapsed().as_secs_f32();
            println!("Target {rate}, measured {measured:.3}");
            assert!((measured - rate).abs() < 0.18);
        }
        p.toggle();
    }
    #[test]
    fn pause_only_when_crossing_mute_boundary() {
        let mut player = Player::new();
        if !player.running() {
            player.toggle();
        }
        player.volume(0.5);
        player.pause_on_mute = true;
        player.volume(0.);
        assert!(!player.running());
        player.volume(0.2);
        assert!(!player.running());
        player.toggle();
        player.pause_on_mute = false;
        player.volume(0.);
        assert!(player.running());
        player.volume(f32::NAN);
        assert_eq!(player.volume, 0.);
    }
    #[test]
    fn clamp_volume() {
        let mut p = Player::new();
        p.volume(-0.5);
        assert_eq!(p.volume, 0.);
        p.volume(1.5);
        assert_eq!(p.volume, 1.);
    }
}
