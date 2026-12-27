//! Credentials stay in Rust. Only the native tray can opt in, independently per service.
use serde_json::json;
use std::{
    sync::Mutex,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tauri::{Manager, WebviewWindow};

pub const SERVICES: [&str; 2] = ["ListenBrainz", "Last.fm"];
const KEYS: [&str; 4] = [
    "YTMUSIC_LISTENBRAINZ_TOKEN",
    "YTMUSIC_LASTFM_KEY",
    "YTMUSIC_LASTFM_SECRET",
    "YTMUSIC_LASTFM_SESSION",
];

#[derive(Default)]
pub struct Sharing {
    pub enabled: [bool; 2],
    last: Option<Instant>,
}
fn key(i: usize) -> Option<String> {
    std::env::var(KEYS[i])
        .ok()
        .filter(|v| !v.is_empty() && v.len() <= 256 && v.bytes().all(|b| b.is_ascii_graphic()))
}
pub fn configured(i: usize) -> bool {
    if i == 0 {
        key(0).is_some()
    } else {
        (1..=3).all(|n| key(n).is_some())
    }
}
fn valid(s: &str) -> bool {
    !s.trim().is_empty() && s.len() <= 1024 && !s.chars().any(char::is_control)
}
fn send(i: usize, title: &str, artist: &str, start: u64) -> Option<bool> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(10)))
        .build()
        .into();
    let reply = if i == 0 {
        agent.post("https://api.listenbrainz.org/1/submit-listens")
            .header("Authorization",format!("Token {}",key(0)?))
            .send_json(json!({"listen_type":"single","payload":[{"listened_at":start,"track_metadata":{"artist_name":artist,"track_name":title}}]})).ok()?
    } else {
        let (api, secret, session) = (key(1)?, key(2)?, key(3)?);
        let timestamp = start.to_string();
        let mut fields = vec![
            ("api_key", api.as_str()),
            ("artist", artist),
            ("method", "track.scrobble"),
            ("sk", session.as_str()),
            ("timestamp", &timestamp),
            ("track", title),
        ];
        let mut message = String::new();
        for (k, v) in &fields {
            message.push_str(k);
            message.push_str(v);
        }
        message.push_str(&secret);
        // Last.fm requires MD5 for its request signature.
        let signature = format!("{:x}", md5::compute(message));
        fields.extend([("api_sig", signature.as_str()), ("format", "json")]);
        agent
            .post("https://ws.audioscrobbler.com/2.0/")
            .send_form(fields)
            .ok()?
    };
    if !reply.status().is_success() {
        return None;
    }
    let data: serde_json::Value = reply
        .into_body()
        .with_config()
        .limit(65536)
        .read_json()
        .ok()?;
    Some(if i == 0 {
        data["status"] == "ok"
    } else {
        let n = &data["scrobbles"]["@attr"]["accepted"];
        n == "1" || n == 1
    })
}

#[tauri::command]
pub async fn record_listen(
    window: WebviewWindow,
    title: String,
    artist: String,
    elapsed: u64,
) -> Result<[Option<bool>; 2], ()> {
    let url = window.url().map_err(|_| ())?;
    if window.label() != "music"
        || !crate::allowed(&url)
        || url.host_str() != Some("music.youtube.com")
        || !valid(&title)
        || !valid(&artist)
        || !(15..=86400).contains(&elapsed)
    {
        return Err(());
    }
    let state = window.state::<Mutex<Sharing>>();
    let enabled = {
        let mut s = state.lock().map_err(|_| ())?;
        if !s.enabled.contains(&true)
            || s.last
                .is_some_and(|t| t.elapsed() < Duration::from_secs(14))
        {
            return Err(());
        }
        s.last = Some(Instant::now());
        s.enabled
    };
    let start = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| ())?
        .as_secs()
        .saturating_sub(elapsed);
    tauri::async_runtime::spawn_blocking(move || {
        let mut result = [None; 2];
        for i in 0..2 {
            if enabled[i]
                && window
                    .state::<Mutex<Sharing>>()
                    .lock()
                    .is_ok_and(|s| s.enabled[i])
            {
                result[i] = Some(send(i, &title, &artist, start).unwrap_or(false));
            }
        }
        result
    })
    .await
    .map_err(|_| ())
}

#[test]
fn metadata_limits() {
    assert!(valid("Bölüm 1"));
    assert!(!valid("\n"));
    assert!(!valid("a\rb"));
    assert!(!valid(&"a".repeat(1025)));
}
#[tauri::command]
pub fn sharing(state: tauri::State<'_, Mutex<Sharing>>) -> [bool; 2] {
    state.lock().map(|s| s.enabled).unwrap_or_default()
}
