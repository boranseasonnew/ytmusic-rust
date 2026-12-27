//! The sign-in window is deliberately unpatched. Both views use the system's
//! default profile. No cookies, account identifiers or form contents enter Rust.
use std::{
    fs::{self, File},
    io::Write,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex, OnceLock,
    },
    time::Instant,
};
use tauri::{
    webview::{NewWindowResponse, PageLoadEvent},
    AppHandle, Manager, Url, WebviewUrl, WebviewWindowBuilder, WindowEvent,
};

const HOME: &str = "https://music.youtube.com/";
// Let YouTube finish its own account handoff before returning to Music.
const SIGN_IN: &str = concat!(
    "https://accounts.google.com/ServiceLogin?ltmpl=music&service=youtube",
    "&continue=https%3A%2F%2Fwww.youtube.com%2Fsignin%3Faction_handle_signin%3Dtrue",
    "%26next%3Dhttps%253A%252F%252Fmusic.youtube.com%252F"
);
static OPENING: AtomicBool = AtomicBool::new(false);
static LOG: OnceLock<Mutex<Trace>> = OnceLock::new();
struct Trace {
    file: File,
    started: Instant,
    lines: u32,
}

pub fn init(app: &tauri::App) {
    if let Ok(dir) = app.path().app_local_data_dir() {
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("navigation.log");
        if fs::metadata(&path).is_ok_and(|m| m.len() < 32768) {
            let _ = fs::copy(&path, dir.join("navigation.previous.log"));
        }
        if let Ok(file) = File::create(path) {
            let _ = LOG.set(Mutex::new(Trace {
                file,
                started: Instant::now(),
                lines: 0,
            }));
        }
    }
    trace("start", "app");
}

// Only compile-time constants are accepted. No raw URL, error message or page title.
pub fn trace(event: &'static str, site: &'static str) {
    if let Some(mut x) = LOG.get().and_then(|m| m.lock().ok()) {
        if x.lines >= 300 {
            return;
        }
        let elapsed = x.started.elapsed().as_millis();
        x.lines += 1;
        let _ = writeln!(x.file, "{elapsed}ms {event} {site}");
    }
}
pub fn site(u: &Url) -> &'static str {
    match u.host_str() {
        Some("music.youtube.com") => "music",
        Some("accounts.google.com") => "google-login",
        Some("accounts.youtube.com") => "youtube-login",
        Some("consent.youtube.com" | "consent.google.com") => "consent",
        Some("www.youtube.com" | "youtube.com") => "youtube",
        Some("www.google.com") => "google",
        Some(h) if h.starts_with("accounts.google.") => "regional-google",
        _ => "other",
    }
}
pub fn is_sign_in(u: &Url) -> bool {
    crate::allowed(u)
        && match u.host_str() {
            Some("accounts.google.com") => true,
            Some("www.youtube.com" | "youtube.com" | "accounts.youtube.com") => matches!(
                u.path().trim_end_matches('/'),
                "/signin" | "/account_switcher" | "/select_site"
            ),
            _ => false,
        }
}
pub fn sign_in(app: &AppHandle) {
    open(app.clone(), Url::parse(SIGN_IN).unwrap());
}
pub fn open(app: AppHandle, url: Url) {
    if !is_sign_in(&url) || OPENING.swap(true, Ordering::AcqRel) {
        return;
    }
    // WebView2 cannot create a second webview synchronously inside a navigation callback.
    std::thread::spawn(move || {
        if let Some(existing) = app.get_webview_window("login") {
            let _ = existing.show();
            let _ = existing.unminimize();
            let _ = existing.set_focus();
            OPENING.store(false, Ordering::Release);
            return;
        }
        trace("open", site(&url));
        let child = WebviewWindowBuilder::new(&app, "login", WebviewUrl::External(url))
            .title("Google · ytmusic-rust")
            .inner_size(980., 720.)
            .min_inner_size(500., 480.)
            .center()
            .on_navigation(|u| {
                let ok = crate::allowed(u);
                trace(
                    if ok {
                        "login.navigate"
                    } else {
                        "login.blocked"
                    },
                    site(u),
                );
                ok
            })
            .on_new_window(|u, _| {
                trace("login.popup-blocked", site(&u));
                NewWindowResponse::Deny
            })
            .on_page_load(|win, payload| {
                if matches!(payload.event(), PageLoadEvent::Finished) {
                    let dest = site(payload.url());
                    trace("login.loaded", dest);
                    if dest == "music"
                        && !matches!(
                            payload.url().path(),
                            "/signin" | "/signin/" | "/account_switcher"
                        )
                    {
                        let window = win.clone();
                        std::thread::spawn(move || {
                            let _ = window.close();
                        });
                    }
                }
            })
            .build();
        match child {
            Ok(window) => {
                let handle = app.clone();
                window.on_window_event(move |event| {
                    if matches!(event, WindowEvent::Destroyed) {
                        trace("login.closed", "refresh");
                        let app = handle.clone();
                        std::thread::spawn(move || {
                            if let Some(main) = app.get_webview_window("music") {
                                let _ = main.navigate(Url::parse(HOME).unwrap());
                                let _ = main.set_focus();
                            }
                        });
                    }
                });
            }
            Err(_) => trace("open-failed", "google-login"),
        }
        OPENING.store(false, Ordering::Release);
    });
}

#[test]
fn session_boundaries() {
    let start = Url::parse(SIGN_IN).unwrap();
    assert!(is_sign_in(&start));
    let target = start
        .query_pairs()
        .find(|(k, _)| k == "continue")
        .unwrap()
        .1;
    let callback = Url::parse(&target).unwrap();
    assert!(is_sign_in(&callback));
    assert!(callback
        .query_pairs()
        .any(|(k, v)| k == "next" && v == HOME));
    assert!(is_sign_in(
        &Url::parse("https://www.youtube.com/signin?next=x").unwrap()
    ));
    assert!(!is_sign_in(
        &Url::parse("https://www.youtube.com/watch").unwrap()
    ));
    assert!(!is_sign_in(
        &Url::parse("https://accounts.youtube.com/RotateCookies").unwrap()
    ));
    assert_eq!(site(&start), "google-login");
    assert_eq!(
        site(&Url::parse("https://music.youtube.com/watch?v=private").unwrap()),
        "music"
    );
    for raw in [
        "http://accounts.google.com/",
        "https://accounts.google.com.example.org/",
        "https://accounts.google.com:999/",
        "https://music.youtube.com/",
    ] {
        assert!(!is_sign_in(&Url::parse(raw).unwrap()));
    }
}
