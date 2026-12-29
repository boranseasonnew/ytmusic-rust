//! First-party UI. No scripts, IPC handlers, cookies or media URLs are copied out.
use std::io::Read;
use tauri::{webview::NewWindowResponse, Manager, Url, WebviewUrl, WebviewWindowBuilder};

fn destination(edit: bool, key: &str) -> Option<Url> {
    if edit {
        if key == "lists" || (key.starts_with("PL") && (6..=128).contains(&key.len())) {
            return crate::library_view::target(key);
        }
        return None;
    }
    None
}
fn allowed(url: &Url) -> bool {
    url.scheme() == "https"
        && url.host_str() == Some("music.youtube.com")
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && !matches!(
            url.path().trim_start_matches('/').split('/').next(),
            Some("signin" | "account_switcher" | "logout" | "watch" | "shorts")
        )
}
pub fn run(edit: bool, check: bool) {
    let dest = if check {
        WebviewUrl::App("index.html".into())
    } else {
        let mut key = String::new();
        if std::io::stdin().take(130).read_to_string(&mut key).is_err() {
            std::process::exit(6)
        }
        let Some(url) = destination(edit, &key) else {
            std::process::exit(6)
        };
        WebviewUrl::External(url)
    };
    let result = tauri::Builder::default()
        .setup(move |app| {
            let handle = app.handle().clone();
            let mut win = WebviewWindowBuilder::new(app, "prism-service", dest)
                .title(if edit {
                    "Çalma listeleri  ·  Prism"
                } else {
                    "YouTube Music  ·  Prism"
                })
                .inner_size(1060., 730.)
                .min_inner_size(560., 450.)
                .center()
                .visible(!check)
                .devtools(false)
                .on_new_window(|_, _| NewWindowResponse::Deny)
                .on_navigation(move |url| {
                    if check {
                        return matches!(url.host_str(), Some("localhost" | "tauri.localhost"));
                    }
                    if matches!(
                        url.host_str(),
                        Some("accounts.google.com" | "accounts.youtube.com")
                    ) || (url.host_str() == Some("music.youtube.com")
                        && url.path().trim_end_matches('/') == "/signin")
                    {
                        handle.exit(9);
                        return false;
                    }
                    allowed(url)
                });
            if check {
                win = win.incognito(true);
            }
            #[cfg(windows)]
            if !check {
                win = win.data_directory(app.path().app_local_data_dir()?.join("PrismAccount"));
            }
            let view = win.build()?;
            // Keep the editing window silent, including client-side navigation.
            // Run the same WebView2 check in the incognito window smoke test.
            #[cfg(windows)]
            {
                use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_8;
                use windows_core::{Interface, BOOL};
                view.with_webview(move |web| {
                    // SAFETY: WebView2 is called on its owning thread.
                    let ok = unsafe {
                        web.controller()
                            .CoreWebView2()
                            .and_then(|w| w.cast::<ICoreWebView2_8>())
                            .and_then(|api| {
                                let mut muted = BOOL::default();
                                api.SetIsMuted(true)?;
                                api.IsMuted(&mut muted)?;
                                Ok(muted.as_bool())
                            })
                    };
                    if !matches!(ok, Ok(true)) {
                        std::process::exit(10);
                    }
                })?;
            }
            if check {
                let h = app.handle().clone();
                std::thread::spawn(move || {
                    for _ in 0..50 {
                        std::thread::sleep(std::time::Duration::from_millis(100));
                        if view.url().is_ok_and(|url| {
                            matches!(url.host_str(), Some("localhost" | "tauri.localhost"))
                        }) {
                            h.exit(0);
                            return;
                        }
                    }
                    h.exit(8)
                });
            }
            Ok(())
        })
        .run(tauri::generate_context!());
    if result.is_err() {
        std::process::exit(7)
    }
}
#[test]
fn service_routes_are_scoped() {
    for id in [
        "LM",
        "LL",
        "@home",
        "PLtest&v=1",
        "PL../bad",
        "https://test.invalid",
        "RDtest",
        "PL",
    ] {
        assert!(destination(true, id).is_none());
    }
    assert_eq!(
        destination(true, "lists").unwrap().path(),
        "/library/playlists"
    );
    assert_eq!(
        destination(true, "PLfixture").unwrap().query(),
        Some("list=PLfixture")
    );
    assert!(destination(false, "bad&v=11111").is_none());
    assert!(destination(false, "fixture_001").is_none());
    for s in [
        "https://music.youtube.com.evil.invalid",
        "https://music.youtube.com/signin",
        "https://music.youtube.com/watch?v=fixture_001",
        "http://music.youtube.com",
        "https://x@music.youtube.com",
        "https://music.youtube.com:9000/",
    ] {
        assert!(!allowed(&Url::parse(s).unwrap()));
    }
    assert!(allowed(&destination(true, "PLfixture").unwrap()));
}
