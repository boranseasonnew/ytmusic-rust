#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use tauri::{webview::NewWindowResponse, Url, WebviewUrl, WebviewWindowBuilder};
mod desktop;
mod locale;
mod presence;

fn allowed(url: &Url) -> bool {
    url.scheme() == "https"
        && url.port().is_none()
        && matches!(
            url.host_str(),
            Some(
                "music.youtube.com"
                    | "accounts.google.com"
                    | "accounts.youtube.com"
                    | "consent.youtube.com"
                    | "consent.google.com"
                    | "www.youtube.com"
            )
        )
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![desktop::toggle_mini])
        .setup(|app| {
            let presence = presence::Presence::new();
            let listener = presence.clone();
            let language = locale::device();
            let localized = locale::strings(&language);
            let _main_window=WebviewWindowBuilder::new(
                app,
                "music",
                WebviewUrl::External("https://music.youtube.com/".parse()?),
            )
            .title("ytmusic-rust")
            .inner_size(1240., 820.)
            .min_inner_size(720., 520.)
            .on_navigation(allowed)
            .on_document_title_changed(move |win, title| {
                if listener.configured {
                    let watch = win.url().is_ok_and(|u| {
                        u.host_str() == Some("music.youtube.com") && u.path() == "/watch"
                    });
                    listener.update(if watch { &title } else { "" });
                }
            })
            .on_new_window(|_, _| NewWindowResponse::Deny)
            .initialization_script(
                concat!(
                    "(()=>{'use strict';if (window !== top || location.origin !== 'https://music.youtube.com') return;\n",
                    "const deviceLanguage='__DEVICE_LANGUAGE__'; const languages=",
                    include_str!("../ui/locales.json"),
                    ";\n",
                    include_str!("../ui/core.js"),
                    "\n",
                    include_str!("../ui/playback.js"),
                    "\n",include_str!("../ui/audio.js"),
                    "\nconst theme=\x60",
                    include_str!("../ui/theme.css"),
                    "\x60;\n",
                    include_str!("../ui/view.js"),
                    "\n})();"
                )
                .replace("__DEVICE_LANGUAGE__", &language),
            )
            .build()?;
            #[cfg(windows)]
            let handle=_main_window.clone();
            #[cfg(windows)]
            _main_window.on_window_event(move |e|{
                if let tauri::WindowEvent::Focused(focused)=e{
                    desktop::memory_target(&handle,!focused);
                }
            });
            desktop::install(app, presence, &localized)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("WebView2 başlatılamadı");
}

#[test]
fn navigation() {
    for (url, ok) in [
        ("https://music.youtube.com/", true),
        ("https://accounts.google.com/", true),
        ("http://music.youtube.com/", false),
        ("https://music.youtube.com.example.com/", false),
    ] {
        assert_eq!(allowed(&Url::parse(url).unwrap()), ok);
    }
}
