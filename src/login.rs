//! The sign-in window is deliberately unpatched. Windows gives Prism its own
//! account profile, separate from the old desktop client. No cookies, account identifiers or form contents enter Rust.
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
// Direct Music return, without an intermediate www.youtube.com sign-in hop.
const SIGN_IN: &str = "https://accounts.google.com/ServiceLogin?service=youtube&continue=https%3A%2F%2Fmusic.youtube.com%2F";
static OPENING: AtomicBool = AtomicBool::new(false);
static LOG: OnceLock<Mutex<Trace>> = OnceLock::new();
struct Trace {
    file: File,
    started: Instant,
    lines: u32,
}

// The service's own first-party sign-in lives in its dedicated profile. This
// window is never an OAuth user-agent for the native YouTube Data API flow.
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Popup {
    Service,
    Switch,
    #[cfg(windows)]
    Disconnect,
    OfflineCheck,
    ReturnCheck,
    ManualCheck,
    LandingCheck,
}
impl Popup {
    pub fn from_args(args: impl Iterator<Item = std::ffi::OsString>) -> Option<Self> {
        args.skip(1).find_map(|arg| match arg.to_str()? {
            "--music-login" => Some(Self::Service),
            "--music-switch" => Some(Self::Switch),
            #[cfg(windows)]
            "--music-disconnect" => Some(Self::Disconnect),
            "--music-login-smoke-test" => Some(Self::OfflineCheck),
            "--music-login-landing-test" => Some(Self::LandingCheck),
            "--music-login-return-test" => Some(Self::ReturnCheck),
            "--music-login-manual-test" => Some(Self::ManualCheck),
            _ => None,
        })
    }
}
fn returned_to_music(url: &Url) -> bool {
    allowed_login_page(url)
        && url.host_str() == Some("music.youtube.com")
        && !matches!(
            url.path().trim_end_matches('/'),
            "/signin" | "/account_switcher" | "/logout" | "/signout"
        )
}
fn identifier_page(url: &Url) -> bool {
    allowed_login_page(url)
        && url.host_str() == Some("accounts.google.com")
        && url.path().trim_end_matches('/').ends_with("/identifier")
}
fn login_title(title: &str) -> bool {
    title.contains("youtube") || (title.contains("sign in") && title.contains("google"))
}
fn rejected_sign_in(url: &Url) -> bool {
    let path = url.path().to_ascii_lowercase();
    url.host_str() == Some("accounts.google.com")
        && ["denied", "rejected", "unsupported", "blocked"]
            .iter()
            .any(|word| path.contains(word))
}
fn allowed_login_page(url: &Url) -> bool {
    // Google's localized cookie handoff must not get stuck on a cancelled navigation.
    // Keep this exception narrow and never log the redirect URL.
    let regional = url.scheme() == "https"
        && url.port().is_none()
        && url.host_str() == Some("accounts.google.com.tr")
        && matches!(
            url.path(),
            "/accounts/SetSID" | "/accounts/CheckCookie" | "/accounts/RotateCookies"
        );
    (crate::allowed(url) || regional)
        && url.username().is_empty()
        && url.password().is_none()
        && !(url.host_str() == Some("accounts.google.com")
            && (url.path().starts_with("/o/oauth2") || url.path().starts_with("/signin/oauth")))
}
pub fn popup(mode: Popup) {
    let offline = matches!(
        mode,
        Popup::OfflineCheck | Popup::ReturnCheck | Popup::ManualCheck
    );
    let test = offline || mode == Popup::LandingCheck;

    let result = tauri::Builder::default()
        .setup(move |app| {
            let handle = app.handle().clone();
            #[cfg(windows)]
            if mode == Popup::Disconnect {
                // A local confirmation is required even if invoked via command line.
                // No external origin can initiate or confirm this action.
                let tr=sys_locale::get_locale().is_some_and(|v|v.to_lowercase().starts_with("tr"));
                let title=if tr {"Prism oturumunu kapat"} else {"Sign out of Prism"};
                let message=if tr {"Bu cihazdaki Prism giriş profilinin oturum ve site verileri temizlensin mi? Tarayıcın ve yerel listelerin etkilenmez."} else {"Clear the sign-in and site data for this Prism profile? Your browser and local playlists are unaffected."};
                let view=WebviewWindowBuilder::new(app,"prism-disconnect",WebviewUrl::App("index.html".into()))
                    .data_directory(app.path().app_local_data_dir()?.join("PrismAccount"))
                    .title(title).inner_size(460.,245.).center().devtools(false)
                    .on_navigation(|url|matches!(url.scheme(),"tauri"|"https"|"http") && matches!(url.host_str(),Some("localhost"|"tauri.localhost")))
                    .on_new_window(|_,_| NewWindowResponse::Deny)
                    .on_page_load(move |window,event|{
                        if !matches!(event.event(),PageLoadEvent::Finished){return;}
                        let local=window.clone();
                        let done=handle.clone();
                        let script=format!("window.confirm({})",serde_json::to_string(message).unwrap());
                        if window.eval_with_callback(script,move |answer|{
                            if answer!="true" {done.exit(0);return;}
                            if local.clear_all_browsing_data().is_err() {done.exit(2);return;}
                            // Closing a still-visible window during the asynchronous
                            // clear would otherwise look like a cancellation.
                            let _=local.hide();
                            let exit=done.clone();
                            std::thread::spawn(move ||{
                                std::thread::sleep(std::time::Duration::from_millis(1600));
                                // Zero also covers declining or closing the confirmation.
                                // Only this path requested a local profile clear.
                                exit.exit(12);
                            });
                        }).is_err(){handle.exit(2);}
                    }).build()?;
                let _=view.set_focus();
                return Ok(());
            }
            let dest = if offline {
                WebviewUrl::App("index.html".into())
            } else {
                WebviewUrl::External(match mode {
                    Popup::LandingCheck => {
                        let mut url = Url::parse(SIGN_IN)?;
                        url.query_pairs_mut().append_pair("hl", "en");
                        url
                    }
                    Popup::Switch => Url::parse(&SIGN_IN.replace("/ServiceLogin?", "/AccountChooser?"))?,
                    _ => Url::parse(SIGN_IN)?,
                })
            };
            let sign_in_title = std::sync::Arc::new(AtomicBool::new(false));
            let checked_title = sign_in_title.clone();
            let popup_handle=app.handle().clone();
            let blocked=std::sync::Arc::new(AtomicBool::new(false));
            let blocked_navigation=blocked.clone();
            let mut win = WebviewWindowBuilder::new(app, "service-login", dest)
                .title("Google  ·  Prism")
                .inner_size(880., 720.)
                .min_inner_size(480., 480.)
                .center()
                .devtools(false)
                .visible(!test)
                .on_navigation(move |url| {
                    if offline {
                        return matches!(url.scheme(), "tauri" | "https" | "http")
                            && matches!(url.host_str(), Some("localhost" | "tauri.localhost"));
                    }
                    let allowed=allowed_login_page(url);
                    if !test {blocked_navigation.store(!allowed, Ordering::Release);}
                    allowed
                })
                .on_new_window(move |url, _| {
                    if !test && returned_to_music(&url) {
                        // Complete a Music handoff in this profile without opening another window.
                        let app=popup_handle.clone();
                        std::thread::spawn(move || {
                            if let Some(view)=app.get_webview_window("service-login") {
                                let _=view.navigate(url);
                            }
                        });
                    }
                    NewWindowResponse::Deny
                })
                .on_page_load(move |_window, event| {
                    if !matches!(event.event(), PageLoadEvent::Finished) {
                        return;
                    }
                    if matches!(mode,Popup::ReturnCheck|Popup::ManualCheck) {
                        // Exercise the path with no Finished event on the final route.
                        return;
                    }
                    if test {
                        let status = if offline {
                            if matches!(
                                event.url().host_str(),
                                Some("localhost" | "tauri.localhost")
                            ) {
                                Some(0)
                            } else {
                                None
                            }
                        } else if event.url().host_str() == Some("accounts.google.com") {
                            if rejected_sign_in(event.url())
                                || event.url().path().to_ascii_lowercase().contains("error")
                            {
                                Some(4)
                            } else {
                                // A successful navigation can still display an error page.
                                // Check the signed-out document in the isolated test only.
                                let seen = checked_title.clone();
                                let done = handle.clone();
                                let identifier = identifier_page(event.url());
                                std::thread::spawn(move || {
                                    std::thread::sleep(std::time::Duration::from_millis(1250));
                                    done.exit(if identifier && seen.load(Ordering::Acquire) {
                                        0
                                    } else {
                                        5
                                    });
                                });
                                None
                            }
                        } else {
                            None
                        };
                        if let Some(code) = status {
                            handle.exit(code);
                        }
                    } else if rejected_sign_in(event.url()) {
                        handle.exit(4);
                    } else if returned_to_music(event.url()) {
                        // A redirect by itself does not assert who signed in.
                        handle.exit(10);
                    }
                });
            #[cfg(windows)]
            if !test {
                win = win.data_directory(app.path().app_local_data_dir()?.join("PrismAccount"));
            }
            if test {
                std::thread::spawn(|| {
                    std::thread::sleep(std::time::Duration::from_secs(25));
                    std::process::exit(3);
                });
                win = win.incognito(true);
            }
            if mode == Popup::LandingCheck {
                win = win.on_document_title_changed(move |_, title| {
                    let title = title.to_ascii_lowercase();
                    // YouTube's identifier page can use the service name as its title.
                    sign_in_title.store(login_title(&title), Ordering::Release);
                });
            }
            #[cfg(windows)]
            if !test || matches!(mode,Popup::ReturnCheck|Popup::ManualCheck) {
                use tauri::menu::{Menu,MenuItem};
                let tr=sys_locale::get_locale().is_some_and(|v|v.to_ascii_lowercase().starts_with("tr"));
                let back=MenuItem::with_id(app,"prism-return",if tr {"Prism’e dön"}else{"Return to Prism"},true,Some("Ctrl+Enter"))?;
                let menu=Menu::with_items(app,&[&back])?;
                win=win.menu(menu).on_menu_event(|window,event|{
                    if event.id().as_ref()=="prism-return" {window.app_handle().exit(11);}
                });
            }
            let login=win.build()?;
            if !test || matches!(mode,Popup::ReturnCheck|Popup::ManualCheck) {
                // The parent may send Return before the event loop has started.
                // Queue the command until the first successful UI-thread round trip.
                let (send, commands) = std::sync::mpsc::sync_channel(1);
                std::thread::spawn(move || {
                    use std::io::Read;
                    let mut command = [0u8; 1];
                    if std::io::stdin().read_exact(&mut command).is_ok() {
                        let _ = send.send(command[0]);
                    }
                });
                let done=app.handle().clone();
                std::thread::spawn(move ||{
                    let mut settled=0;
                    let mut denied=0;
                    loop {
                        std::thread::sleep(std::time::Duration::from_millis(400));
                        let url = login.url();
                        match commands.try_recv() {
                            Ok(b'R') => { done.exit(11); return; }
                            Ok(b'C') => { done.exit(0); return; }
                            _ => {}
                        }
                        let Ok(url)=url else {continue;};
                        if blocked.load(Ordering::Acquire) {
                            denied+=1;
                            if denied>=5 {done.exit(6);return;}
                        }else{denied=0;}
                        if mode==Popup::ReturnCheck && matches!(url.host_str(),Some("localhost"|"tauri.localhost")) && url.fragment()!=Some("returned") {
                            let mut changed=url;
                            changed.set_fragment(Some("returned"));
                            let _=login.navigate(changed);
                            continue;
                        }
                        let reached=if offline {
                            mode==Popup::ReturnCheck && url.fragment()==Some("returned") && matches!(url.host_str(),Some("localhost"|"tauri.localhost"))
                        } else {returned_to_music(&url)};
                        if reached {settled+=1;} else {settled=0;}
                        if settled>=3 {done.exit(10);return;}
                        if !offline && rejected_sign_in(&url) {done.exit(4);return;}
                    }
                });
            }
            Ok(())
        })
        .run(tauri::generate_context!());
    if result.is_err() {
        std::process::exit(2)
    }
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
            .title("Google · Prism")
            .inner_size(980., 720.)
            .min_inner_size(500., 480.)
            .center()
            .on_navigation(|u| {
                let ok = allowed_login_page(u);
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
                    if returned_to_music(payload.url()) {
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
    assert_eq!(target, HOME);
    assert!(returned_to_music(&Url::parse(&target).unwrap()));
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

#[test]
fn independent_window_only_opens_the_fixed_service_flow() {
    assert_eq!(
        Popup::from_args(["app", "--music-login"].into_iter().map(Into::into)),
        Some(Popup::Service)
    );
    assert_eq!(
        Popup::from_args(
            ["app", "--music-login=https://example.com"]
                .into_iter()
                .map(Into::into)
        ),
        None
    );
    assert!(allowed_login_page(&Url::parse(SIGN_IN).unwrap()));
    assert!(returned_to_music(&Url::parse(HOME).unwrap()));
    assert!(rejected_sign_in(
        &Url::parse("https://accounts.google.com/signin/v2/deniedsigninrejected").unwrap()
    ));
    assert!(!rejected_sign_in(
        &Url::parse("https://accounts.google.com/signin/v2/identifier?continue=blocked").unwrap()
    ));
    for target in [
        "https://music.youtube.com/signin/",
        "https://music.youtube.com/account_switcher/",
        "https://music.youtube.com/logout",
        "https://music.youtube.com/signout/",
        "https://www.youtube.com/",
    ] {
        assert!(!returned_to_music(&Url::parse(target).unwrap()));
    }
    for url in [
        "https://accounts.google.com/o/oauth2/v2/auth",
        "https://accounts.google.com/signin/oauth/consent",
        "https://unrelated.example/",
        "https://user@accounts.google.com/",
        "http://accounts.google.com/",
    ] {
        assert!(!allowed_login_page(&Url::parse(url).unwrap()));
    }
}

#[test]
fn incognito_landing_requires_the_identifier_route() {
    assert!(identifier_page(
        &Url::parse("https://accounts.google.com/v3/signin/identifier?service=youtube").unwrap()
    ));
    for raw in [
        "https://accounts.google.com/signin/rejected?next=/identifier",
        "https://accounts.google.com/signin/v2/challenge",
        "https://www.youtube.com/identifier",
        "http://accounts.google.com/signin/identifier",
    ] {
        assert!(!identifier_page(&Url::parse(raw).unwrap()));
    }
    assert!(login_title("youtube music"));
    assert!(login_title("sign in - google accounts"));
    assert!(!login_title("page unavailable"));
}

#[test]
fn only_trusted_return_and_regional_handoff_routes() {
    for raw in [
        "https://music.youtube.com/?authuser=0",
        "https://music.youtube.com/library/playlists",
    ] {
        assert!(returned_to_music(&Url::parse(raw).unwrap()));
    }
    for raw in [
        "https://accounts.google.com.tr/accounts/SetSID",
        "https://accounts.google.com/ServiceLogin",
    ] {
        let url = Url::parse(raw).unwrap();
        assert!(allowed_login_page(&url));
        assert!(!returned_to_music(&url));
    }
    for raw in [
        "https://accounts.google.com.tr/oauth",
        "https://accounts.google.com.tr.evil.invalid/accounts/SetSID",
        "https://user@music.youtube.com/",
        "https://music.youtube.com:4433/",
        "http://accounts.google.com.tr/accounts/SetSID",
    ] {
        let url = Url::parse(raw).unwrap();
        assert!(!allowed_login_page(&url));
        assert!(!returned_to_music(&url));
    }
}
