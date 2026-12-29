use std::sync::Mutex;
#[cfg(windows)]
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
};
#[cfg(windows)]
use windows_core::Interface;

#[cfg(windows)]
pub fn memory_target(window: &WebviewWindow, background: bool) {
    let _ = window.with_webview(move |view| {
        // SAFETY: Tauri invokes this on the owning UI thread. Older runtimes may lack v19.
        unsafe {
            if let Ok(v) = view
                .controller()
                .CoreWebView2()
                .and_then(|w| w.cast::<ICoreWebView2_19>())
            {
                let target = if background {
                    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
                } else {
                    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
                };
                let _ = v.SetMemoryUsageTargetLevel(target);
            }
        }
    });
}
use tauri::{
    menu::MenuBuilder,
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    App, LogicalSize, Manager, PhysicalPosition, PhysicalSize, WebviewWindow,
};

pub struct Normal {
    size: PhysicalSize<u32>,
    position: PhysicalPosition<i32>,
    maximized: bool,
    pinned: bool,
}
type Layout = std::sync::Arc<Mutex<Option<Normal>>>;

#[tauri::command]
pub async fn toggle_mini(
    window: WebviewWindow,
    layout: tauri::State<'_, Layout>,
) -> Result<(), String> {
    let url = window.url().map_err(|e| e.to_string())?;
    if window.label() != "music"
        || !crate::allowed(&url)
        || url.host_str() != Some("music.youtube.com")
    {
        return Err("Invalid origin".into());
    }
    mini(&window, layout.inner()).map_err(|err| err.to_string())
}

fn show(window: &WebviewWindow) -> tauri::Result<()> {
    window.show()?;
    window.unminimize()?;
    window.set_focus()
}

fn mini(window: &WebviewWindow, cache: &Mutex<Option<Normal>>) -> tauri::Result<()> {
    show(window)?;
    let mut slot = cache.lock().unwrap();
    if let Some(normal) = slot.as_ref() {
        window.set_always_on_top(normal.pinned)?;
        window.set_min_size(Some(LogicalSize::new(720., 520.)))?;
        window.set_size(normal.size)?;
        window.set_position(normal.position)?;
        if normal.maximized {
            window.maximize()?;
        }
        *slot = None;
    } else {
        let maximized = window.is_maximized()?;
        if maximized {
            window.unmaximize()?;
        }
        *slot = Some(Normal {
            size: window.inner_size()?,
            position: window.outer_position()?,
            maximized,
            pinned: window.is_always_on_top()?,
        });
        window.set_min_size(Some(LogicalSize::new(360., 110.)))?;
        window.set_size(LogicalSize::new(480., 126.))?;
        window.set_always_on_top(true)?;
    }
    Ok(())
}

pub fn install(
    app: &App,
    presence: crate::presence::Presence,
    dict: &serde_json::Value,
) -> tauri::Result<()> {
    let t = |key: &str| dict[key].as_str().expect("locale label");
    let discord = tauri::menu::CheckMenuItemBuilder::with_id("discord", t("share"))
        .checked(presence.enabled())
        .build(app)?;
    app.manage(discord.clone());
    let create = |i| {
        tauri::menu::CheckMenuItemBuilder::with_id(
            crate::listens::SERVICES[i],
            format!("{} · Scrobble", crate::listens::SERVICES[i]),
        )
        .enabled(crate::listens::configured(i))
        .checked(false)
        .build(app)
    };
    let services = [create(0)?, create(1)?];
    let menu = MenuBuilder::new(app)
        .text("show", t("show"))
        .text("mini", t("mini"))
        .text("pin", t("pin"))
        .text("hide", t("hide"))
        .separator()
        .text("previous", t("prev"))
        .text("play", t("toggle"))
        .text("next", t("next"))
        .separator()
        .text("local", t("local"));
    #[cfg(feature="studio")]
    let menu=menu.text("live","Prism Live · ♫").text("prism",format!("Prism · {}",t("home"))).text("studio","Prism Studio");
    let menu=menu
        .text("patches", t("patches"))
        .text("login", "Google · YouTube Music ↗")
        .text("home", format!("YouTube Music · {}", t("home")))
        .item(&discord)
        .item(&services[0])
        .item(&services[1])
        .text("reload", t("reload"))
        .text("quit", t("quit"))
        .build()?;
    let normal: Layout = Default::default();
    app.manage(normal.clone());
    if std::env::args().any(|arg| arg == "--mini") {
        if let Some(win) = app.get_webview_window("music") {
            mini(&win, &normal)?;
        }
    }
    let mut builder = TrayIconBuilder::new()
        .tooltip("Prism")
        .menu(&menu)
        .show_menu_on_left_click(false);
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.on_tray_icon_event(|tray,event|{
        if let TrayIconEvent::Click{button:MouseButton::Left, button_state:MouseButtonState::Up,..}=event {
            if let Some(win) = tray.app_handle().get_webview_window("music") { let _=show(&win); }
        }
    }).on_menu_event(move |app,event|{
        let Some(win) = app.get_webview_window("music") else {return};
        let command = event.id().as_ref();
        if let Some(i)=crate::listens::SERVICES.iter().position(|&n|n==command){
            let state=app.state::<Mutex<crate::listens::Sharing>>();
            if let Ok(mut s)=state.lock(){
                s.enabled[i]=services[i].is_checked().unwrap_or(false) && crate::listens::configured(i);
            }
            let _=win.eval("if(location.origin==='https://music.youtube.com')window.dispatchEvent(new Event('ytmr-sharing'))");
            return;
        }
        let result = match command {
            #[cfg(feature="studio")]
            "live"=>{
                if let Err(e)=app.state::<crate::live::Live>().toggle(&win){eprintln!("Prism Live {e}")}
                return
            },
            #[cfg(feature="studio")]
            "studio"|"prism"=>{
                if std::env::current_exe().and_then(|exe|{
                    let mut launch=std::process::Command::new(exe);
                    if command=="studio"{launch.arg("--studio");}
                    launch.spawn()
                }).is_ok(){app.exit(0);}
                return
            },
            "local"=>{
                if let Some(w)=app.get_webview_window("local"){let _=show(&w);return;}
                let app=app.clone();
                std::thread::spawn(move ||{
                    let lang=crate::locale::device();
                    let mut dict=crate::locale::strings(&lang);
                    dict["lang"]=lang.into();
                    let _=tauri::WebviewWindowBuilder::new(&app,"local",tauri::WebviewUrl::App("local.html".into()))
                        .title("Prism").inner_size(820.,600.).min_inner_size(660.,550.)
                        .initialization_script(format!("window.localLabels={dict};"))
                        .on_new_window(|_,_|tauri::webview::NewWindowResponse::Deny)
                        .build();
                });
                return;
            }
            "quit"=>{app.exit(0);return},
            "show"=>show(&win),
            "hide"=>win.hide(),
            "mini"=>mini(&win,&normal),
            "pin"=>win.is_always_on_top().and_then(|p|win.set_always_on_top(!p)),
            "reload"=>win.reload(),
            "login"=>{crate::login::sign_in(app);Ok(())},
            "home"=>win.navigate(tauri::Url::parse("https://music.youtube.com/").expect("home URL")),
            "discord"=>{if presence.enable(app,discord.is_checked().unwrap_or(false)).is_err(){let _=discord.set_checked(presence.enabled());}win.eval("window.dispatchEvent(new Event('ytmr-discord'))")},
            "previous"|"next"|"play"|"patches"=>{
                if command=="patches" {
                    if normal.lock().unwrap().is_some(){let _=mini(&win,&normal);}
                    let _=show(&win);
                }
                win.eval(format!("if(location.origin==='https://music.youtube.com')window.dispatchEvent(new Event('ytmr-{command}'))"))
            },
            _=>return,
        };
        if let Err(err)=result { eprintln!("Tray {command}: {err}"); }
    }).build(app)?;
    Ok(())
}
