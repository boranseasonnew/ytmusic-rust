#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use tauri::{webview::NewWindowResponse, Url, WebviewUrl, WebviewWindowBuilder};
mod desktop;
mod live;
mod listens;
mod locale;
mod login;
mod library_view;
mod service_window;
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

fn start_url(song:Option<&str>)->Url {
    let mut url=Url::parse("https://music.youtube.com/").unwrap();
    if let Some(id)=song.filter(|id|id.len()==11&&id.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'-'||b==b'_')){
        url.set_path("/watch");
        url.query_pairs_mut().append_pair("v",id);
    }
    url
}
fn main() {
    if let Some(mode) = std::env::args_os().nth(1) {
        if mode=="--prism-edit-list" || mode=="--prism-window-check" {
            service_window::run(mode=="--prism-edit-list",mode=="--prism-window-check");
            return;
        }
        if mode=="--prism-library-reader" || mode=="--prism-library-fixture" || mode=="--prism-library-public" {
            library_view::run(mode=="--prism-library-fixture",mode=="--prism-library-public");
            return;
        }
        #[cfg(feature="studio")]
        if mode=="--prism-public-check" {
            std::process::exit(ytmusic_rust_native::check_public_library());
        }
        #[cfg(feature="studio")]
        if mode=="--prism-library-check" {
            std::process::exit(if ytmusic_rust_native::check_picker() {0} else {1});
        }
    }
    if let Some(mode)=login::Popup::from_args(std::env::args_os()){
        login::popup(mode);
        return;
    }
    #[cfg(feature="studio")]
    if std::env::args_os().any(|arg|arg=="--live-lyrics"){
        ytmusic_rust_native::live::run().expect("Live window");
        return;
    }
    #[cfg(feature="studio")]
    if !std::env::args_os().any(|arg|arg=="--smoke-test") {
        ytmusic_rust_native::run(true).expect("Could not start the native player");
        return;
    }
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![live::live_frame,desktop::toggle_mini, listens::record_listen, listens::sharing,updates::show_updates,updates::check_release,updates::install_release,presence::discord_activity,presence::discord_status,presence::set_discord_sharing,updates::show_discord])
        .manage(live::Live::default())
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
                            let _=win.eval("if(document.body?.textContent.trim()==='Prism') document.title='ytmr-ready'");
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
                WebviewUrl::External(start_url(std::env::args().find_map(|arg|arg.strip_prefix("--song=").map(str::to_owned)).as_deref())),
            )
            .title("Prism  ·  YouTube Music")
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
            .on_page_load(|win,payload|{
                if matches!(payload.event(),tauri::webview::PageLoadEvent::Finished){
                    login::trace("main.loaded",login::site(payload.url()));
                    let _=win.eval(live::WAKE);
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
                    include_str!("../ui/sync.js"),"\n",include_str!("../ui/moments.js"),"\n",include_str!("../ui/live.js"),"\n",include_str!("../ui/view.js"),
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

#[test]
fn official_song_destination() {
    assert_eq!(start_url(Some("123456789_0")).as_str(), "https://music.youtube.com/watch?v=123456789_0");
    for bad in [None, Some(""), Some("123456789&0"),Some("https://example.com/")] {
        assert_eq!(start_url(bad).as_str(),"https://music.youtube.com/");
    }
}
