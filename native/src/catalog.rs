#[path = "direct.rs"]
mod direct;
pub(crate) use direct::{audio, fixture_denial, Failure};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Duration,
};
#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct Song {
    // Persist the privacy flag if a user explicitly saves an account selection
    // to a local favorite/list. Reloading it must never opt it in to sharing.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub from_account: bool,
    pub id: String,
    pub title: String,
    pub artist: String,
    pub duration: String,
    pub art: String,
    #[serde(default)]
    pub artist_id: String,
    #[serde(default)]
    pub album_id: String,
    #[serde(default)]
    pub album: String,
}
pub fn valid(id: &str) -> bool {
    id.len() == 11
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}
pub(crate) fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .https_only(true)
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(12)))
        .build()
        .into()
}
fn identifier(id: &str) -> bool {
    (8..=128).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
}
fn linked(runs: &Value, prefix: &str) -> (String, String) {
    runs.as_array()
        .into_iter()
        .flatten()
        .find_map(|r| {
            let id = r
                .pointer("/navigationEndpoint/browseEndpoint/browseId")?
                .as_str()?;
            let name = r["text"].as_str()?;
            (id.starts_with(prefix) && identifier(id))
                .then(|| (id.to_string(), name.chars().take(120).collect()))
        })
        .unwrap_or_default()
}
fn extract(data: &Value, out: &mut Vec<Song>, limit: usize) {
    if out.len() >= limit {
        return;
    }
    if let Some(row) = data.get("musicTwoRowItemRenderer") {
        let id = row
            .pointer("/navigationEndpoint/watchEndpoint/videoId")
            .or_else(|| row.pointer("/title/runs/0/navigationEndpoint/watchEndpoint/videoId"))
            .and_then(Value::as_str)
            .unwrap_or("");
        let title = row
            .pointer("/title/runs/0/text")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        if !valid(id) || title.is_empty() || out.iter().any(|s| s.id == id) {
            return;
        }
        let by = row.pointer("/subtitle/runs").and_then(Value::as_array);
        let artist = by
            .and_then(|a| {
                a.iter()
                    .find(|r| r.pointer("/navigationEndpoint/browseEndpoint").is_some())
                    .or_else(|| a.first())
            })
            .and_then(|r| r["text"].as_str())
            .unwrap_or("");
        let art = row
            .pointer("/thumbnailRenderer/musicThumbnailRenderer/thumbnail/thumbnails")
            .and_then(Value::as_array)
            .and_then(|v| v.last())
            .and_then(|r| r["url"].as_str())
            .unwrap_or("");
        let (artist_id, _) = linked(&row["subtitle"]["runs"], "UC");
        let (album_id, album) = linked(&row["subtitle"]["runs"], "MPRE");
        out.push(Song {
            from_account: false,
            artist_id,
            album_id,
            album,
            id: id.into(),
            title: title.chars().take(170).collect(),
            artist: artist.chars().take(110).collect(),
            art: art.into(),
            duration: String::new(),
        });
        return;
    }
    if let Some(row) = data.get("musicResponsiveListItemRenderer") {
        let id = row
            .pointer("/playlistItemData/videoId").or_else(||row.pointer("/navigationEndpoint/watchEndpoint/videoId")).or_else(||row.pointer("/flexColumns/0/musicResponsiveListItemFlexColumnRenderer/text/runs/0/navigationEndpoint/watchEndpoint/videoId"))
            .and_then(Value::as_str)
            .unwrap_or_default();
        if !valid(id) || out.iter().any(|s| s.id == id) {
            return;
        }
        let runs = |n: usize| {
            &row["flexColumns"][n]["musicResponsiveListItemFlexColumnRenderer"]["text"]["runs"]
        };
        let title = runs(0)[0]["text"].as_str().unwrap_or("").trim();
        if title.is_empty() {
            return;
        }
        let (artist_id, linked_artist) = linked(runs(1), "UC");
        let (mut album_id, mut album) = linked(runs(1), "MPRE");
        if album_id.is_empty() {
            (album_id, album) = linked(runs(2), "MPRE");
        }
        let artist = if linked_artist.is_empty() {
            runs(1)[0]["text"].as_str().unwrap_or("")
        } else {
            &linked_artist
        };
        let duration = runs(1)
            .as_array()
            .and_then(|a| a.last())
            .and_then(|r| r["text"].as_str())
            .filter(|s| s.contains(':') && s.len() < 10)
            .unwrap_or("");
        let art = row
            .pointer("/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails")
            .and_then(Value::as_array)
            .and_then(|a| a.last())
            .and_then(|r| r["url"].as_str())
            .unwrap_or("");
        out.push(Song {
            from_account: false,
            artist_id,
            album_id,
            album,
            id: id.into(),
            title: title.chars().take(170).collect(),
            artist: artist.chars().take(110).collect(),
            duration: duration.into(),
            art: art.into(),
        });
        return;
    }
    match data {
        Value::Object(o) => {
            for v in o.values() {
                extract(v, out, limit)
            }
        }
        Value::Array(a) => {
            for v in a {
                extract(v, out, limit)
            }
        }
        _ => {}
    }
}
// Anonymous session metadata from this process's own public search response.
static VISITOR: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

// Search, browse and suggestion requests share one public Music context.
fn music_context(lang: &str) -> Value {
    json!({"client":{"clientName":"WEB_REMIX","clientVersion":"1.20261221.01.00","hl":lang}})
}
#[cfg(test)]
pub fn search(term: &str) -> Result<Vec<Song>, String> {
    search_for(term, "tr")
}
pub fn collection(id: &str, lang: &str) -> Result<Vec<Song>, String> {
    if !identifier(id) || !["VL", "MPRE", "UC"].iter().any(|p| id.starts_with(p)) {
        return Err("Invalid collection".into());
    }
    let data = browse(id, lang)?;
    parse_response(data, 101)
}
fn playlist_link(input: &str) -> Option<String> {
    let u = url::Url::parse(input).ok()?;
    if u.scheme() != "https"
        || !matches!(
            u.host_str(),
            Some("music.youtube.com" | "youtube.com" | "www.youtube.com")
        )
        || u.path() != "/playlist"
        || !u.username().is_empty()
        || u.password().is_some()
        || u.port().is_some()
    {
        return None;
    }
    let (_, id) = u.query_pairs().find(|(k, _)| k == "list")?;
    identifier(&id).then(|| format!("VL{id}"))
}
pub fn search_for(term: &str, lang: &str) -> Result<Vec<Song>, String> {
    if term.contains("://") {
        let id = playlist_link(term).ok_or_else(|| {
            crate::both(
                "Geçerli bir YouTube çalma listesi bağlantısı gir.",
                "Enter a valid YouTube playlist link.",
            )
            .to_owned()
        })?;
        return collection(&id, lang);
    }

    let data:Value=agent().post("https://music.youtube.com/youtubei/v1/search?prettyPrint=false")
        .send_json(json!({"context":music_context(lang),"query":term,"params":"EgWKAQIIAWoKEAkQBRAKEAMQBA%3D%3D"}))
        .map_err(|_|crate::t("Arama başarısız"))?.into_body().with_config().limit(6_000_000).read_json().map_err(|_|"Arama yanıtı okunamadı")?;
    parse_response(data, 24)
}
#[derive(Clone)]
pub struct Collection {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub art: String,
}
pub struct Feed {
    pub songs: Vec<Song>,
    pub shelves: Vec<Collection>,
}
fn collections(data: &Value, out: &mut Vec<Collection>) {
    if out.len() >= 36 {
        return;
    }
    if let Some(row) = data.get("musicTwoRowItemRenderer") {
        let id = row
            .pointer("/navigationEndpoint/browseEndpoint/browseId")
            .or_else(|| row.pointer("/title/runs/0/navigationEndpoint/browseEndpoint/browseId"))
            .and_then(Value::as_str)
            .unwrap_or("");
        if !identifier(id)
            || !["VL", "MPRE", "UC"].iter().any(|p| id.starts_with(p))
            || out.iter().any(|item| item.id == id)
        {
            return;
        }
        let title = row
            .pointer("/title/runs/0/text")
            .and_then(Value::as_str)
            .unwrap_or("");
        let subtitle = row
            .pointer("/subtitle/runs")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|v| v["text"].as_str())
            .collect::<String>();
        let art = row
            .pointer("/thumbnailRenderer/musicThumbnailRenderer/thumbnail/thumbnails")
            .and_then(Value::as_array)
            .and_then(|v| v.last())
            .and_then(|v| v["url"].as_str())
            .unwrap_or("");
        if !title.is_empty() {
            out.push(Collection {
                id: id.into(),
                title: title.chars().take(120).collect(),
                subtitle: subtitle.chars().take(120).collect(),
                art: art.into(),
            })
        }
        return;
    }
    match data {
        Value::Array(a) => {
            for item in a {
                collections(item, out)
            }
        }
        Value::Object(o) => {
            for item in o.values() {
                collections(item, out)
            }
        }
        _ => {}
    }
}
pub fn discover(lang: &str) -> Result<Feed, String> {
    let data = browse("FEmusic_home", lang)?;
    let mut shelves = vec![];
    collections(&data["contents"], &mut shelves);
    let mut songs = parse_response(data, 24)?;
    if songs.is_empty() {
        // Some public homes only include collections. Get metadata for one
        // highlighted playlist; never start playback without a user gesture.
        if let Some(item) = shelves
            .iter()
            .find(|c| c.id.starts_with("VL"))
            .or_else(|| shelves.first())
        {
            if let Ok(list) = collection(&item.id, lang) {
                songs = list.into_iter().take(24).collect()
            }
        } else {
            songs = parse_response(browse("FEmusic_charts", lang)?, 24)?;
        }
    }
    Ok(Feed { songs, shelves })
}
fn browse(id: &str, lang: &str) -> Result<Value, String> {
    let data: Value = agent()
        .post("https://music.youtube.com/youtubei/v1/browse?prettyPrint=false")
        .send_json(json!({"context":music_context(lang),"browseId":id}))
        .map_err(|e| match e {
            ureq::Error::StatusCode(code) => format!("HTTP {code}"),
            ureq::Error::Io(err) => format!("IO {:?} {:?}", err.kind(), err.raw_os_error()),
            ureq::Error::Timeout(_) => "Timeout".into(),
            _ => "YouTube Music connection error".into(),
        })?
        .into_body()
        .with_config()
        .limit(8_000_000)
        .read_json()
        .map_err(|_| "Ana sayfa okunamadı")?;
    #[cfg(test)]
    {
        let body = data["contents"].to_string();
        println!(
            "{id}: {} bytes, rows: {}, cards: {}, video ids: {}",
            body.len(),
            body.matches("musicResponsiveListItemRenderer").count(),
            body.matches("musicTwoRowItemRenderer").count(),
            body.matches("videoId").count()
        );
    }
    Ok(data)
}
fn parse_response(data: Value, limit: usize) -> Result<Vec<Song>, String> {
    if let Some(s) = data
        .pointer("/responseContext/visitorData")
        .and_then(Value::as_str)
        .filter(|s| s.len() < 4096 && s.bytes().all(|c| c.is_ascii_graphic()))
    {
        *VISITOR.lock().unwrap() = s.to_owned();
    }
    let mut hits = vec![];
    extract(&data["contents"], &mut hits, limit);
    Ok(hits)
}
pub fn thumbnail(url: &str) -> Option<image::DynamicImage> {
    if ![
        "https://yt3.googleusercontent.com/",
        "https://lh3.googleusercontent.com/",
        "https://i.ytimg.com/",
        "https://yt3.ggpht.com/",
    ]
    .iter()
    .any(|prefix| url.starts_with(prefix))
    {
        return None;
    }
    let bytes = agent()
        .get(url)
        .call()
        .ok()?
        .into_body()
        .with_config()
        .limit(950_000)
        .read_to_vec()
        .ok()?;
    image::load_from_memory(&bytes)
        .ok()
        .map(|i| i.thumbnail(240, 240))
}
pub fn lyrics(song: &Song, duration: f32) -> Option<String> {
    if song.artist.trim().is_empty() || song.title.trim().is_empty() {
        return None;
    }
    let result: Value = agent()
        .get("https://lrclib.net/api/search")
        .header(
            "User-Agent",
            concat!(
                "Prism/",
                env!("CARGO_PKG_VERSION"),
                " (https://github.com/boranseasonnew/ytmusic-rust)"
            ),
        )
        .query("track_name", &song.title)
        .query("artist_name", &song.artist)
        .call()
        .ok()?
        .into_body()
        .with_config()
        .limit(2_000_000)
        .read_json()
        .ok()?;
    best_lyrics(&result, song, duration).map(str::to_owned)
}
fn words(s: &str) -> String {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
}
fn best_lyrics<'a>(result: &'a Value, song: &Song, duration: f32) -> Option<&'a str> {
    let title = words(&song.title);
    let artist = words(&song.artist);
    if title.is_empty() || artist.is_empty() || !duration.is_finite() {
        return None;
    }
    result
        .as_array()?
        .iter()
        .take(100)
        .filter_map(|r| {
            let delta = (r["duration"].as_f64()? as f32 - duration).abs();
            if delta > 4.5 || words(r["trackName"].as_str()?) != title {
                return None;
            }
            let by = r["artistName"].as_str()?;
            let exact = words(by) == artist;
            if !exact && !by.split([',', '&', ';']).any(|name| words(name) == artist) {
                return None;
            }
            let lrc = r["syncedLyrics"].as_str()?.trim();
            if lrc.is_empty() || lrc.len() > 300000 || !lrc.contains('[') {
                return None;
            }
            let score = delta + if exact { 0. } else { 1.5 };
            Some((score, lrc))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, s)| s)
}
#[test]
fn lyrics_rank_exact_track_and_duration() {
    let song = Song {
        title: "One / Two".into(),
        artist: "Ann".into(),
        ..Default::default()
    };
    let data = json!([
        {"trackName":"One Two","artistName":"Annabelle","duration":80,"syncedLyrics":"[00:01]bad"},
        {"trackName":"One Two","artistName":"Ann","duration":77,"syncedLyrics":"[00:01]older"},
        {"trackName":"ONE TWO","artistName":"Ann","duration":80.1,"syncedLyrics":"[00:01]match"},
        {"trackName":"One Two","artistName":"Ann","duration":80,"syncedLyrics":""}
    ]);
    assert_eq!(best_lyrics(&data, &song, 80.), Some("[00:01]match"));
    assert!(best_lyrics(&data, &song, 110.).is_none());
    assert!(best_lyrics(&data, &Song::default(), 80.).is_none());
}
#[test]
#[ignore = "Public home metadata only"]
fn public_home() {
    for lang in ["tr", "en"] {
        let feed = discover(lang).unwrap();
        let items = feed.songs;
        println!("Collection cards: {}", feed.shelves.len());
        println!("Language {lang}");
        println!(
            "Home tracks {}, covers {}, artists {}",
            items.len(),
            items.iter().filter(|s| !s.art.is_empty()).count(),
            items.iter().filter(|s| !s.artist.is_empty()).count()
        );
        assert!(items.len() >= 6 || !feed.shelves.is_empty());
        if items.is_empty() {
            assert!(thumbnail(&feed.shelves[0].art).is_some());
            continue;
        }
        assert!(items.iter().all(|s| valid(&s.id)));
        assert!(thumbnail(&items[0].art).is_some());
        println!(
            "Artists: {}, albums: {}",
            items.iter().filter(|s| !s.artist_id.is_empty()).count(),
            items.iter().filter(|s| !s.album_id.is_empty()).count()
        );
        if lang == "tr" {
            for id in [
                items
                    .iter()
                    .find(|s| !s.artist_id.is_empty())
                    .map(|s| &s.artist_id),
                items
                    .iter()
                    .find(|s| !s.album_id.is_empty())
                    .map(|s| &s.album_id),
            ]
            .into_iter()
            .flatten()
            {
                let n = collection(id, lang).unwrap().len();
                println!(
                    "{} tracks: {n}",
                    if id.starts_with("UC") {
                        "Artist"
                    } else {
                        "Album"
                    }
                );
                assert!(n > 0);
            }
        }
    }
}
#[test]
fn cards_do_not_become_audio_ids() {
    let card = json!({"musicTwoRowItemRenderer":{"title":{"runs":[{"text":"Mix"}]},"navigationEndpoint":{"browseEndpoint":{"browseId":"VLPL123456789"}}}});
    let mut list = vec![];
    collections(&card, &mut list);
    assert_eq!(list.len(), 1);
    let mut songs = vec![];
    extract(&card, &mut songs, 24);
    assert!(songs.is_empty());
}
#[test]
fn shared_playlist_is_parsed_locally() {
    assert_eq!(
        playlist_link("https://music.youtube.com/playlist?list=PL12345678&si=not-forwarded")
            .as_deref(),
        Some("VLPL12345678")
    );
    for invalid in [
        "http://www.youtube.com/playlist?list=PL12345678",
        "https://music.youtube.com.bad/playlist?list=PL12345678",
        "https://music.youtube.com/playlist?list=PL12345678%26bad",
        "https://user@music.youtube.com/playlist?list=PL12345678",
    ] {
        assert!(playlist_link(invalid).is_none());
    }
}
#[test]
fn old_favorite_keeps_working() {
    let s: Song = serde_json::from_value(
        json!({"title":"Old","artist":"A","id":"12345678901","duration":"1:34","art":""}),
    )
    .unwrap();
    assert!(s.album.is_empty() && s.artist_id.is_empty());
}
#[test]
fn ids_only() {
    assert!(!valid("https://bad"));
    assert!(valid("sMcWOaJFuw0"));
    assert!(!valid("../../files"))
}
#[test]
#[ignore = "Public speech clip, no credentials, muted output device"]
fn public_audio() {
    let began = std::time::Instant::now();
    let hits = search("Kevin MacLeod Carefree").unwrap();
    assert!(hits.len() >= 2);
    println!(
        "Results {}, artwork {}",
        hits.len(),
        thumbnail(&hits[0].art).is_some()
    );
    let data = direct::audio("jNQXAC9IVRw", Arc::new(AtomicBool::new(false))).unwrap();
    let dur = data.duration;
    println!(
        "First PCM after {:?}, duration {dur:.3}s, received {}%",
        began.elapsed(),
        data.percent()
    );
    assert!((17.0..=21.0).contains(&dur));
    assert!(data.has_signal());
    let mut p = crate::Player::new();
    p.volume(0.);
    p.online(
        data,
        Song {
            title: "Speech test".into(),
            id: "jNQXAC9IVRw".into(),
            ..Default::default()
        },
    )
    .unwrap();
    std::thread::sleep(Duration::from_millis(1250));
    assert!(p.time() > 0.5);
    println!("Device consuming audio at {:.3}s", p.time());
    p.toggle();
    std::thread::sleep(Duration::from_millis(100));
    let paused = p.time();
    std::thread::sleep(Duration::from_millis(220));
    assert_eq!(p.time(), paused);
    p.seek(8.);
    assert!(p.error.is_empty(), "{}", p.error);
    p.toggle();
    let deadline = std::time::Instant::now() + Duration::from_secs(25);
    while p.time() < 9. || p.buffering() {
        p.tick();
        assert!(p.error.is_empty(), "{}", p.error);
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(50));
    }
    println!("Device after resume {:.3}s", p.time());
    assert!(p.time() > 8.5);
    p.db = [3., 0., -2., -3.];
    p.apply_eq(false);
    p.fade = 1.;
    p.enqueue_song(p.song.clone().unwrap()).unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(35);
    while !p.tick() {
        assert!(
            std::time::Instant::now() < deadline,
            "transition timeout {}",
            p.error
        );
        assert!(p.error.is_empty(), "{}", p.error);
        std::thread::sleep(Duration::from_millis(50));
    }
    println!(
        "Transition at {:.3}s on next track, EQ {:?}",
        p.time(),
        p.db
    );
    assert!(p.time() >= 0.85 && p.time() < 1.6);
    assert_eq!(p.db, [3., 0., -2., -3.]);
    p.seek(0.);
    std::thread::sleep(Duration::from_millis(500));
    assert!(p.time() > 0.20 && p.time() < 1.);
}

#[derive(Default)]
pub struct Suggestions {
    pub queries: Vec<String>,
    pub songs: Vec<Song>,
    pub artists: Vec<Collection>,
    pub albums: Vec<Collection>,
    // Transient, localized display text. Never save audience counts to the library.
    pub details: std::collections::HashMap<String, String>,
}
fn suggestion_detail(row: &Value) -> String {
    let parts = &row["flexColumns"][1]["musicResponsiveListItemFlexColumnRenderer"]["text"]["runs"];
    parts
        .as_array()
        .into_iter()
        .flatten()
        .take(18)
        .filter_map(|part| part["text"].as_str())
        .flat_map(str::chars)
        .take(220)
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
fn suggest_rows(data: &Value, out: &mut Suggestions) {
    if let Some(item) = data.get("searchSuggestionRenderer") {
        if let Some(term) = item
            .pointer("/navigationEndpoint/searchEndpoint/query")
            .and_then(Value::as_str)
        {
            let term = term.trim().chars().take(140).collect::<String>();
            if !term.is_empty()
                && !term.contains("://")
                && !out.queries.contains(&term)
                && out.queries.len() < 5
            {
                out.queries.push(term)
            }
        }
        return;
    }
    if let Some(row) = data.get("musicResponsiveListItemRenderer") {
        let id = row
            .pointer("/navigationEndpoint/browseEndpoint/browseId")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if (id.starts_with("UC") || id.starts_with("MPRE")) && identifier(id) {
            let target = if id.starts_with("UC") {
                &mut out.artists
            } else {
                &mut out.albums
            };
            let title = row
                .pointer(
                    "/flexColumns/0/musicResponsiveListItemFlexColumnRenderer/text/runs/0/text",
                )
                .and_then(Value::as_str)
                .unwrap_or_default();
            let art = row
                .pointer("/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails")
                .and_then(Value::as_array)
                .and_then(|a| a.last())
                .and_then(|v| v["url"].as_str())
                .unwrap_or_default();
            if target.len() < 3 && !title.is_empty() && !target.iter().any(|v| v.id == id) {
                target.push(Collection {
                    id: id.into(),
                    title: title.chars().take(100).collect(),
                    art: art.into(),
                    subtitle: suggestion_detail(row),
                });
            }
        } else {
            let before = out.songs.len();
            extract(data, &mut out.songs, 6);
            if let Some(song) = out.songs.get(before) {
                let detail = suggestion_detail(row);
                if !detail.is_empty() {
                    out.details.insert(song.id.clone(), detail);
                }
            }
        }
        return;
    }
    match data {
        Value::Array(a) => a.iter().for_each(|v| suggest_rows(v, out)),
        Value::Object(o) => o.values().for_each(|v| suggest_rows(v, out)),
        _ => {}
    }
}
impl Suggestions {
    pub(super) fn include_albums(&mut self) {
        for song in &self.songs {
            if self.albums.len() >= 3 {
                break;
            }
            if song.album_id.starts_with("MPRE")
                && identifier(&song.album_id)
                && !song.album.trim().is_empty()
                && !self.albums.iter().any(|a| a.id == song.album_id)
            {
                self.albums.push(Collection {
                    id: song.album_id.clone(),
                    title: song.album.clone(),
                    art: song.art.clone(),
                    subtitle: song.artist.clone(),
                });
            }
        }
    }
}
pub fn suggest(term: &str, lang: &str) -> Suggestions {
    let mut out = Suggestions::default();
    if term.chars().count() < 2 || term.chars().count() > 140 || term.contains("://") {
        return out;
    }
    let data = agent()
        .post(
            "https://music.youtube.com/youtubei/v1/music/get_search_suggestions?prettyPrint=false",
        )
        .send_json(json!({"context":music_context(lang),"input":term}))
        .ok()
        .and_then(|r| {
            r.into_body()
                .with_config()
                .limit(2_000_000)
                .read_json::<Value>()
                .ok()
        });
    if let Some(data) = data {
        suggest_rows(&data["contents"], &mut out)
    }
    if out.songs.is_empty() {
        out.songs = search_for(term, lang).unwrap_or_default();
        out.songs.truncate(5)
    }
    out.include_albums();
    out
}
#[test]
#[ignore = "Public search suggestions, metadata only"]
fn public_suggest() {
    let picks = suggest("se", "tr");
    println!(
        "Suggestions {}, tracks {}, artists {}",
        picks.queries.len(),
        picks.songs.len(),
        picks.artists.len()
    );
    assert!(!picks.songs.is_empty());
    assert!(picks.songs.iter().any(|song| !song.art.is_empty()));
}

#[test]
fn suggestion_metadata_stays_out_of_artist_and_library() {
    let row = json!({"musicResponsiveListItemRenderer":{
        "playlistItemData":{"videoId":"fixture_000"},
        "flexColumns":[
            {"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Example"}]}}},
            {"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Video"},{"text":" • "},{"text":"Example artist","navigationEndpoint":{"browseEndpoint":{"browseId":"UC123456789"}}},{"text":" •  "},{"text":"42 views"}]}}}
        ]
    }});
    let mut picks = Suggestions::default();
    suggest_rows(&row, &mut picks);
    suggest_rows(&row, &mut picks);
    assert_eq!(picks.songs.len(), 1);
    assert_eq!(picks.songs[0].artist, "Example artist");
    assert_eq!(
        picks.details["fixture_000"],
        "Video • Example artist • 42 views"
    );
}

#[test]
fn album_suggestions_use_real_browse_ids_and_ignore_duplicates() {
    let mut picks = Suggestions::default();
    let item = json!({"musicResponsiveListItemRenderer":{
        "navigationEndpoint":{"browseEndpoint":{"browseId":"MPRE_album1"}},
        "thumbnail":{"musicThumbnailRenderer":{"thumbnail":{"thumbnails":[{"url":"cover"}]}}},
        "flexColumns":[{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"First"}]}}}]
    }});
    suggest_rows(&json!([item, item]), &mut picks);
    for album_id in ["MPRE_album1", "MPRE_album2", "invalid", "MPRE_../../bad"] {
        picks.songs.push(Song {
            album_id: album_id.into(),
            album: "Album".into(),
            ..Song::default()
        });
    }
    picks.include_albums();
    assert_eq!(picks.albums.len(), 2);
    assert_eq!(picks.albums[0].title, "First");
    assert_eq!(picks.albums[0].art, "cover");
    assert_eq!(picks.albums[1].id, "MPRE_album2");
    assert!(picks.artists.is_empty());
}
