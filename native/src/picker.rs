//! The companion uses the Prism WebView profile. Only bounded link labels
//! and IDs, display names and image URLs come back through the private child pipe. Never persist the result.
use crate::google::{Page, Row, View};
use std::{
    io::{Read, Write},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

#[derive(serde::Deserialize)]
struct Rendered {
    rows: Vec<[String; 4]>,
    name: String,
    avatar: String,
    #[serde(default)]
    empty: bool,
    #[serde(default)]
    pending: bool,
    #[serde(default)]
    fragment: bool,
}
#[derive(Default)]
pub struct Snapshot {
    pub page: Page,
    pub partial: bool,
    pub name: String,
    pub avatar: String,
    pub covers: std::collections::HashMap<String, String>,
}
fn picture(raw: &str) -> String {
    if raw.len() <= 1024
        && [
            "https://yt3.googleusercontent.com/",
            "https://lh3.googleusercontent.com/",
            "https://i.ytimg.com/",
            "https://yt3.ggpht.com/",
        ]
        .iter()
        .any(|prefix| raw.starts_with(prefix))
    {
        raw.into()
    } else {
        String::new()
    }
}
fn decode(view: &View, data: &[u8]) -> Result<Snapshot, &'static str> {
    let Rendered {
        rows,
        name,
        avatar,
        empty,
        pending,
        fragment,
    } = serde_json::from_slice(data).map_err(|_| "Bad library data")?;
    let explicit_empty = rows.is_empty() && empty && !pending;
    let partial = pending || fragment || rows.len() >= 300;
    let mut covers = std::collections::HashMap::new();
    let avatar = picture(&avatar);
    let name = if name.contains('@') {
        String::new()
    } else {
        name.trim()
            .chars()
            .filter(|c| !c.is_control())
            .take(64)
            .collect()
    };
    if *view == View::Home && avatar.is_empty() {
        return Err("Empty web library");
    }
    let mut seen = std::collections::HashSet::new();
    let rows: Vec<_> = rows
        .into_iter()
        .take(300)
        .filter_map(|[id, title, by, art]| {
            let valid = if *view == View::Playlists {
                (matches!(id.as_str(), "LM" | "LL") || (6..=128).contains(&id.len()))
                    && id
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
            } else {
                crate::catalog::valid(&id)
            };
            if !valid || title.trim().is_empty() || !seen.insert(id.clone()) {
                return None;
            }
            let clean = |s: &str| {
                s.trim()
                    .chars()
                    .filter(|c| !c.is_control())
                    .take(170)
                    .collect::<String>()
            };
            let art = picture(&art);
            if !art.is_empty() {
                covers.insert(id.clone(), art);
            }
            Some(Row {
                id,
                title: clean(&title),
                by: clean(&by),
            })
        })
        .collect();
    if rows.is_empty() && (!explicit_empty || (avatar.is_empty() && name.is_empty())) {
        return Err("Empty web library");
    }
    if *view == View::Playlists
        && avatar.is_empty()
        && name.is_empty()
        && rows
            .iter()
            .all(|row| matches!(row.id.as_str(), "LM" | "LL"))
    {
        return Err("Empty web library");
    }
    Ok(Snapshot {
        page: Page { rows, next: None },
        partial,
        name,
        avatar,
        covers,
    })
}
pub(crate) fn fetch(
    view: &View,
    cancel: &AtomicBool,
    fixture: bool,
) -> Result<Snapshot, &'static str> {
    run(
        view,
        cancel,
        if fixture {
            "--prism-library-fixture"
        } else {
            "--prism-library-reader"
        },
    )
}
pub fn check_public_library() -> i32 {
    let Ok(feed) = crate::catalog::discover("en") else {
        return 20;
    };
    let Some(id) = feed.shelves.iter().find_map(|s| {
        s.id.strip_prefix("VL")
            .filter(|i| i.starts_with("PL") || i.starts_with("RDCLAK"))
    }) else {
        return 21;
    };
    match run(
        &View::Items(id.into()),
        &AtomicBool::new(false),
        "--prism-library-public",
    ) {
        Ok(page) if page.page.rows.len() >= 2 => 0,
        Ok(_) => 22,
        Err("Empty web library") => 23,
        Err("Bad library data") => 24,
        Err(_) => 25,
    }
}
fn run(view: &View, cancel: &AtomicBool, mode: &str) -> Result<Snapshot, &'static str> {
    let key = match view {
        View::Playlists => "lists",
        View::Likes => "LM",
        View::Home => "@home",
        View::History => "@history",
        View::Items(key) => key.as_str(),
    };
    if cancel.load(Ordering::Relaxed) {
        return Err("Cancelled");
    }
    let mut child = Command::new(std::env::current_exe().map_err(|_| "Reader unavailable")?)
        .arg(mode)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "Reader unavailable")?;
    let send = child.stdin.take().unwrap().write_all(key.as_bytes());
    let stdout = child.stdout.take().unwrap();
    let reader = std::thread::spawn(move || {
        let mut data = Vec::new();
        stdout.take(1_000_001).read_to_end(&mut data).ok()?;
        (data.len() <= 1_000_000).then_some(data)
    });
    let start = Instant::now();
    loop {
        if send.is_err()
            || cancel.load(Ordering::Relaxed)
            || start.elapsed() > Duration::from_secs(29)
        {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Reader unavailable");
        }
        if let Some(status) = child.try_wait().map_err(|_| "Reader unavailable")? {
            if !status.success() {
                return Err(if status.code() == Some(8) {
                    "Empty web library"
                } else {
                    "Reader unavailable"
                });
            }
            break;
        }
        std::thread::sleep(Duration::from_millis(70));
    }
    let data = reader.join().ok().flatten().ok_or("Bad library data")?;
    decode(view, &data)
}
pub fn check_picker() -> bool {
    let cancel = AtomicBool::new(false);
    let Ok(lists) = fetch(&View::Playlists, &cancel, true) else {
        return false;
    };
    if lists.name != "Prism QA"
        || lists.page.rows.len() != 2
        || lists.page.rows[1].id != "PLsecond"
        || lists.page.rows[0].id != "PLprism123"
        || lists.page.rows[0].title != "Gece"
    {
        return false;
    }
    let Ok(tracks) = fetch(&View::Items(lists.page.rows[0].id.clone()), &cancel, true) else {
        return false;
    };
    tracks.page.rows.len() == 1
        && tracks.page.rows[0].id == "fixture_001"
        && tracks.page.rows[0].title == "Parça"
        && tracks.page.rows[0].by == "Prism QA"
}
#[test]
fn isolate_metadata_and_validate_ids() {
    let sample=br#"{"name":"private@example.org","avatar":"https://unknown.invalid/image","rows":[["fixture_001","First","Band","https://i.ytimg.com/a"],["fixture_001","Duplicate","Band",""],["https://test","invalid","",""],["bad","bad","",""]]}"#;
    let result = decode(&View::Likes, sample).unwrap();
    assert!(result.name.is_empty() && result.avatar.is_empty());
    assert_eq!(result.page.rows.len(), 1);
    assert_eq!(result.covers.len(), 1);
    assert_eq!(result.page.rows[0].title, "First");
    assert!(decode(
        &View::Playlists,
        br#"{"rows":[["../watch","x","",""]],"avatar":"","name":""}"#
    )
    .is_err());
    assert!(decode(&View::Likes, b"[]").is_err());
}

#[test]
fn require_account_for_personal_home() {
    let public = br#"{"rows":[["fixture_001","song","",""]],"avatar":"","name":""}"#;
    assert!(decode(&View::Home, public).is_err());
    assert!(decode(&View::Items("PLtest".into()), public).is_ok());
    assert!(picture("https://yt3.googleusercontent.com.evil.invalid/x").is_empty());
    assert!(picture("https://yt3.googleusercontent.com@example.org/x").is_empty());
}

#[test]
fn a_loading_grid_or_invalid_rows_are_not_a_confirmed_empty_playlist() {
    let view = View::Items("PLsample".into());
    let mut sample = serde_json::json!({"name":"Prism QA","avatar":"","rows":[]});
    let read = |payload: &serde_json::Value| decode(&view, &serde_json::to_vec(payload).unwrap());
    assert!(read(&sample).is_err());
    sample["empty"] = true.into();
    assert!(read(&sample).unwrap().page.rows.is_empty());
    sample["pending"] = true.into();
    assert!(read(&sample).is_err());
    sample["pending"] = false.into();
    sample["rows"] = serde_json::json!([["not-an-id", "Song", "", ""]]);
    assert!(read(&sample).is_err());
    sample["rows"] = serde_json::json!([["fixture_001", "Song", "", ""]]);
    sample["pending"] = true.into();
    assert!(read(&sample).unwrap().partial);
    assert!(decode(
        &View::Playlists,
        br#"{"name":"","avatar":"","rows":[["LM","Likes","",""]]}"#
    )
    .is_err());
}
