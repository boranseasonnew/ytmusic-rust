#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use tauri::{webview::NewWindowResponse, Url, WebviewUrl, WebviewWindowBuilder};
mod desktop;
mod listens;
mod locale;
mod login;
mod presence;
mod updates;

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
                    | "youtube.com"
            )
        )
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![desktop::toggle_mini, listens::record_listen, listens::sharing,updates::show_updates,updates::check_release,updates::install_release,presence::discord_activity,presence::discord_status,presence::set_discord_sharing,updates::show_discord])
        .manage(std::sync::Mutex::new(listens::Sharing::default()))
        .setup(|app| {
            if std::env::args().any(|a|a=="--smoke-test"){
                let handle=app.handle().clone();
                std::thread::spawn(||{
                    std::thread::sleep(std::time::Duration::from_secs(30));
                    std::process::exit(2);
                });
                WebviewWindowBuilder::new(app,"check",WebviewUrl::App("index.html".into()))
                    .visible(false)
                    .on_document_title_changed(move |_,title|{
                        if title=="ytmr-ready"{handle.exit(0);}
                    })
                    .on_page_load(|win,event|{
                        if matches!(event.event(),tauri::webview::PageLoadEvent::Finished){
                            let _=win.eval("if(document.body?.textContent.trim()==='ytmusic-rust') document.title='ytmr-ready'");
                        }
                    })
                    .build()?;
                return Ok(());
            }
            login::init(app);
            let nav_app=app.handle().clone();
            let popup_app=app.handle().clone();
            let presence = presence::Presence::new(app);
            tauri::Manager::manage(app,presence.clone());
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
            .on_navigation(move |url|{
                listener.clear();
                if login::is_sign_in(url){
                    login::open(nav_app.clone(),url.clone());
                    return false;
                }
                let ok=allowed(url);
                login::trace(if ok{"main.navigate"}else{"main.blocked"},login::site(url));
                ok
            })
            .on_page_load(|_,payload|{
                if matches!(payload.event(),tauri::webview::PageLoadEvent::Finished){
                    login::trace("main.loaded",login::site(payload.url()));
                }
            })

            .on_new_window(move |url, _| {
                if login::is_sign_in(&url){login::open(popup_app.clone(),url);}
                else{login::trace("main.popup-blocked",login::site(&url));}
                NewWindowResponse::Deny
            })
            .initialization_script(
                concat!(
                    "(()=>{'use strict';if (window !== top || location.origin !== 'https://music.youtube.com') return;\n",
                    "const deviceLanguage='__DEVICE_LANGUAGE__'; const languages=",
                    include_str!("../ui/locales.json"),
                    ";\n",
                    include_str!("../ui/core.js"),
                    "\n",include_str!("../ui/ads.js"),
                    "\n",include_str!("../ui/lyrics.js"),
                    "\n",include_str!("../ui/panel.js"),
                    "\n",include_str!("../ui/navigation.js"),
                    "\n",include_str!("../ui/volume.js"),
                    "\n",
                    include_str!("../ui/playback.js"),
                    "\n",include_str!("../ui/audio.js"),
                    "\n",include_str!("../ui/extras.js"),
                    "\nconst theme=\x60",
                    include_str!("../ui/theme.css"),
                    "\x60;\n",
                    include_str!("../ui/view.js"),
                    "\n})();"
                )
                .replace("__DEVICE_LANGUAGE__", &language),
            )
            .build()?;
            let handle=app.handle().clone();
            _main_window.on_window_event(move |e|{
                use tauri::Manager;
                if matches!(e,tauri::WindowEvent::Destroyed){
                    for label in ["updates","registration"]{if let Some(w)=handle.get_webview_window(label){let _=w.close();}}
                    if let Some(local)=handle.get_webview_window("local"){let _=local.close();}
                    if let Some(login)=handle.get_webview_window("login"){let _=login.close();}
                }
                #[cfg(windows)]
                if let tauri::WindowEvent::Focused(focused)=e{
                    if let Some(main)=handle.get_webview_window("music"){desktop::memory_target(&main,!focused);}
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
