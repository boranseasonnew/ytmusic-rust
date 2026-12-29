// A short-lived companion for the native account view. Only accepts a known page
// or playlist identifier through the parent pipe. No file or HTTP bridge.
use std::{
    io::{Read, Write},
    time::Duration,
};
use tauri::{webview::NewWindowResponse, Manager, Url, WebviewUrl, WebviewWindowBuilder};

pub(crate) fn target(key: &str) -> Option<Url> {
    if key == "@home" {
        return Url::parse("https://music.youtube.com/").ok();
    }
    if key == "@history" {
        return Url::parse("https://music.youtube.com/history").ok();
    }
    if key == "lists" {
        return Url::parse("https://music.youtube.com/library/playlists").ok();
    }
    if !(matches!(key, "LM" | "LL") || (6..=128).contains(&key.len()))
        || !key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
    {
        return None;
    }
    let mut url = Url::parse("https://music.youtube.com/playlist").ok()?;
    url.query_pairs_mut().append_pair("list", key);
    Some(url)
}
fn permitted(url: &Url, expected: &Url) -> bool {
    url.origin() == expected.origin()
        && url.username().is_empty()
        && url.password().is_none()
        && (url.path() == expected.path()
            || (expected.path() != "/" && url.path().strip_suffix('/') == Some(expected.path())))
        && url
            .query_pairs()
            .filter(|(k, _)| k == "list")
            .eq(expected.query_pairs().filter(|(k, _)| k == "list"))
}

// A library often renders the automatic Likes tile before user playlists.
// Don't replace a populated view with an unfinished DOM or a signed-in shell.
fn snapshot_ready(
    key: &str,
    packet: &serde_json::Value,
    attempt: u8,
    stable: u8,
    fixture: bool,
) -> bool {
    let Some(rows) = packet["rows"].as_array() else {
        return false;
    };
    let identified = ["avatar", "name"].iter().any(|&field| {
        packet[field]
            .as_str()
            .is_some_and(|text| !text.trim().is_empty())
    });
    if rows.is_empty() && !(identified && packet["empty"] == true) {
        return false;
    }
    if fixture {
        return true;
    }
    let only_likes = key == "lists"
        && rows
            .iter()
            .all(|row| matches!(row[0].as_str(), Some("LM" | "LL")));
    if only_likes && !identified {
        return false;
    }
    // The script drives the service's normal lazy loading by scrolling. Allow
    // more time for a continuation or slow initial grid, but stay bounded.
    let minimum = if only_likes || rows.is_empty() || packet["fragment"] == true {
        12
    } else {
        4
    };
    attempt >= minimum && stable >= 2 && (packet["pending"] != true || attempt >= 22)
}
fn fixture_page(url: &Url) -> bool {
    matches!(url.scheme(), "tauri" | "https" | "http")
        && matches!(url.host_str(), Some("tauri.localhost" | "localhost"))
}
pub fn run(fixture: bool, public: bool) {
    let mut key = String::new();
    if std::io::stdin().take(140).read_to_string(&mut key).is_err() {
        std::process::exit(6)
    }
    let Some(expected) = target(&key) else {
        std::process::exit(6)
    };
    let result=tauri::Builder::default().setup(move |app|{
        let dest=if fixture { WebviewUrl::App("index.html".into()) }else{WebviewUrl::External(expected.clone())};
        let check=expected.clone();
        let mut builder=WebviewWindowBuilder::new(app,"prism-library-reader",dest)
            .visible(false).devtools(false).inner_size(1140.,880.)
            .on_new_window(|_,_|NewWindowResponse::Deny)
            .on_navigation(move |url|if fixture {fixture_page(url)}else{permitted(url,&check)});
        if fixture || public {builder=builder.incognito(true);}
        #[cfg(windows)]
        if !fixture && !public {builder=builder.data_directory(app.path().app_local_data_dir()?.join("PrismAccount"));}
        let view=builder.build()?;
        let handle=app.handle().clone();

        let setup=if fixture {r#"if (['localhost','tauri.localhost'].includes(location.hostname)) {
          document.body.innerHTML='<ytmusic-account-header-renderer><span id="account-name">Prism QA</span></ytmusic-account-header-renderer><main><article><a href="/playlist?list=PLprism123">Gece</a><a href="/browse/VLPLprism123">Repeat</a><a href="/browse/VLPLsecond">Second</a><a href="/watch?v=fixture_001">Parça</a><a href="/channel/UC123">Prism QA</a><a href="https://example.com/watch?v=fixture_002">Other</a></article></main>';
        }"#}else{""};
        let script=format!("(()=>{{ const expected={}; const fixture={fixture}; {setup} return ({}); }})()",serde_json::to_string(&key)?,include_str!("library_view.js"));
        std::thread::spawn(move ||{
            let mut previous=None;
            let mut stable=0u8;
            for attempt in 0..32 {
                std::thread::sleep(Duration::from_millis(450));

                let Ok(url)=view.url() else {continue};
                if !(if fixture {fixture_page(&url)}else{permitted(&url,&expected)}) {continue;}
                let (tx,rx)=std::sync::mpsc::channel();
                if view.eval_with_callback(script.clone(),move |s|{let _=tx.send(s);}).is_err(){break;}
                let Ok(data)=rx.recv_timeout(Duration::from_secs(1)) else {continue};
                if data.len()>1_000_000 {break;}
                let Ok(packet)=serde_json::from_str::<serde_json::Value>(&data) else {continue};
                stable=if previous.as_ref()==Some(&data) {stable+1} else {0};
                if !snapshot_ready(&key,&packet,attempt,stable,fixture) {previous=Some(data);continue;}
                let mut output=std::io::stdout().lock();
                let written=output.write_all(data.as_bytes()).and_then(|_|output.flush()).is_ok();

                handle.exit(if written {0}else{7});
                return;
            }
            handle.exit(8);
        });
        std::thread::spawn(|| {std::thread::sleep(Duration::from_secs(25));std::process::exit(8);});
        Ok(())
    }).run(tauri::generate_context!());
    if result.is_err() {
        std::process::exit(2)
    }
}
#[test]
fn only_requested_library_destinations() {
    let p = target("PLprism123").unwrap();
    assert!(permitted(&p, &p));
    for s in [
        "../watch",
        "?list=123",
        "https://evil.invalid",
        "a&b",
        "",
        "A/B",
    ] {
        assert!(target(s).is_none());
    }
    for s in [
        "https://music.youtube.com/playlist?list=PLother123",
        "https://music.youtube.com/playlist?list=PLprism123&list=PLother123",
        "https://accounts.google.com/playlist?list=PLprism123",
        "https://music.youtube.com/watch?list=PLprism123",
        "https://x@music.youtube.com/playlist?list=PLprism123",
    ] {
        assert!(!permitted(&Url::parse(s).unwrap(), &p));
    }
}

#[test]
fn home_and_library_navigation_match_both_sides_of_the_route() {
    for key in ["@home", "@history", "lists", "LM", "PLprism123"] {
        let expected = target(key).unwrap();
        assert!(permitted(&expected, &expected));
        let mut with_locale = expected.clone();
        with_locale.query_pairs_mut().append_pair("hl", "tr");
        assert!(permitted(&with_locale, &expected));
        let mut other = expected.clone();
        other.set_path("/watch");
        assert!(!permitted(&other, &expected));
    }
    let home = target("@home").unwrap();
    assert!(!permitted(&target("@history").unwrap(), &home));
    assert!(!permitted(
        &Url::parse("https://music.youtube.com/?list=LM").unwrap(),
        &home
    ));
    let lists = target("lists").unwrap();
    assert!(permitted(
        &Url::parse("https://music.youtube.com/library/playlists/").unwrap(),
        &lists
    ));
}
#[test]
fn wait_for_dynamic_lists_and_never_accept_an_empty_shell() {
    use serde_json::json;
    let mut packet = json!({"rows":[],"avatar":"https://yt3.ggpht.com/sample","name":""});
    assert!(!snapshot_ready("lists", &packet, 31, 29, false));
    packet["empty"] = json!(true);
    assert!(snapshot_ready("lists", &packet, 15, 4, false));
    packet["empty"] = json!(false);
    packet["rows"] = json!([["LM", "Likes", "", ""]]);
    assert!(!snapshot_ready("lists", &packet, 5, 3, false));
    assert!(snapshot_ready("lists", &packet, 12, 3, false));
    packet["avatar"] = json!("");
    assert!(!snapshot_ready("lists", &packet, 31, 29, false));
    packet["rows"] = json!([["LM", "Likes", "", ""], ["PLdemo01", "New", "", ""]]);
    assert!(!snapshot_ready("lists", &packet, 6, 0, false));
    assert!(snapshot_ready("lists", &packet, 8, 2, false));
    packet["pending"] = json!(true);
    assert!(!snapshot_ready("lists", &packet, 8, 2, false));
}
