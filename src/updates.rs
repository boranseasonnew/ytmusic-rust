use semver::Version;
use serde_json::{json, Value};
use std::{
    io::Read,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use tauri::{Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

const REPO: &str = "boranseasonnew/ytmusic-rust";
const MAX: u64 = 64 * 1024 * 1024;
static BUSY: AtomicBool = AtomicBool::new(false);

#[tauri::command]
pub async fn show_updates(window: WebviewWindow, lang: String) -> Result<(), ()> {
    open_dialog(window, lang, "updates", "updates.html")
}

#[tauri::command]
pub async fn show_discord(window: WebviewWindow, lang: String) -> Result<(), ()> {
    open_dialog(window, lang, "registration", "discord.html")
}

fn open_dialog(
    window: WebviewWindow,
    lang: String,
    label: &'static str,
    page: &'static str,
) -> Result<(), ()> {
    let url = window.url().map_err(|_| ())?;
    if window.label() != "music"
        || url.origin().ascii_serialization() != "https://music.youtube.com"
    {
        return Err(());
    }
    let app = window.app_handle();
    if let Some(w) = app.get_webview_window(label) {
        return w.set_focus().map_err(|_| ());
    }
    let labels = crate::locale::strings(&lang);
    WebviewWindowBuilder::new(app, label, WebviewUrl::App(page.into()))
        .title("ytmusic-rust")
        .inner_size(460., 285.)
        .resizable(false)
        .center()
        .initialization_script(format!("window.labels={labels};"))
        .on_new_window(|_, _| tauri::webview::NewWindowResponse::Deny)
        .on_navigation(move |u| {
            matches!(u.host_str(), Some("tauri.localhost" | "localhost"))
                && u.path() == format!("/{page}")
                && matches!(u.scheme(), "tauri" | "http" | "https")
        })
        .build()
        .map_err(|_| ())?;
    Ok(())
}

fn local(w: &WebviewWindow) -> Result<(), ()> {
    if w.label() != "updates" || w.url().map_err(|_| ())?.path() != "/updates.html" {
        return Err(());
    }
    Ok(())
}
fn get(url: &str) -> Result<ureq::Body, ()> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .https_only(true)
        .timeout_global(Some(Duration::from_secs(150)))
        .build()
        .into();
    let r = agent
        .get(url)
        .header("User-Agent", "ytmusic-rust updater")
        .call()
        .map_err(|_| ())?;
    if !r.status().is_success() {
        return Err(());
    }
    Ok(r.into_body())
}
fn parse_release(data: &Value) -> Result<Value, ()> {
    let tag = data["tag_name"].as_str().ok_or(())?;
    let v = Version::parse(tag.strip_prefix('v').ok_or(())?).map_err(|_| ())?;
    if data["draft"] != false
        || data["prerelease"] != false
        || !v.pre.is_empty()
        || !v.build.is_empty()
    {
        return Err(());
    }
    let current = env!("CARGO_PKG_VERSION");
    let newer = v > Version::parse(current).map_err(|_| ())?;
    let file = format!("ytmusic-rust_{v}_x64-setup.exe");
    let assets = data["assets"].as_array().ok_or(())?;
    let size = assets
        .iter()
        .find(|a| a["name"] == file)
        .and_then(|a| a["size"].as_u64())
        .unwrap_or(0);
    let signed = assets
        .iter()
        .any(|a| a["name"] == format!("{file}.sig") && a["size"] == 64);
    Ok(
        json!({"current":current,"version":v.to_string(),"newer":newer,"size":size,
        "installable":newer && cfg!(all(windows,target_arch="x86_64")) && signed && (1..=MAX).contains(&size)}),
    )
}
fn latest() -> Result<Value, ()> {
    let data: Value = get(&format!(
        "https://api.github.com/repos/{REPO}/releases/latest"
    ))?
    .with_config()
    .limit(1048576)
    .read_json()
    .map_err(|_| ())?;
    parse_release(&data)
}
#[tauri::command]
pub async fn check_release(window: WebviewWindow) -> Result<Value, ()> {
    local(&window)?;
    tauri::async_runtime::spawn_blocking(latest)
        .await
        .map_err(|_| ())?
}
fn verify(file: &str, bytes: &[u8], sig: &[u8]) -> Result<(), ()> {
    use aws_lc_rs::signature::{UnparsedPublicKey, ED25519};
    let hex = include_str!("update.pub").trim();
    if hex.len() != 64 || !hex.is_ascii() {
        return Err(());
    }
    let public = (0..64)
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| ())?;
    let msg = [file.as_bytes(), b"\n", bytes].concat();
    UnparsedPublicKey::new(&ED25519, public)
        .verify(&msg, sig)
        .map_err(|_| ())
}
fn install(w: WebviewWindow, version: String) -> Result<(), ()> {
    let data = latest()?;
    if data["installable"] != true || data["version"] != version {
        return Err(());
    }
    let size = data["size"].as_u64().ok_or(())?;
    let file = format!("ytmusic-rust_{version}_x64-setup.exe");
    let url = format!("https://github.com/{REPO}/releases/download/v{version}/{file}");
    let sig = get(&format!("{url}.sig"))?
        .with_config()
        .limit(128)
        .read_to_vec()
        .map_err(|_| ())?;
    let mut body = get(&url)?;
    let mut stream = body.as_reader().take(size + 1);
    let mut bytes = Vec::with_capacity(size as usize);
    let mut buf = [0; 65536];
    let mut last = 0;
    loop {
        let n = stream.read(&mut buf).map_err(|_| ())?;
        if n == 0 {
            break;
        }
        bytes.extend_from_slice(&buf[..n]);
        let pct = bytes.len() as u64 * 100 / size;
        if pct > last {
            last = pct;
            w.eval(format!("window.progress({pct})")).map_err(|_| ())?;
        }
    }
    if bytes.len() as u64 != size {
        return Err(());
    }
    verify(&file, &bytes, &sig)?;
    local(&w)?;
    let dir = w
        .app_handle()
        .path()
        .app_local_data_dir()
        .map_err(|_| ())?
        .join("updates");
    std::fs::create_dir_all(&dir).map_err(|_| ())?;
    let path = dir.join(format!("{}-{file}", std::process::id()));
    {
        use std::io::Write;
        let mut output = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|_| ())?;
        output.write_all(&bytes).map_err(|_| ())?;
        output.sync_all().map_err(|_| ())?;
    }
    w.eval("window.progress(101)").map_err(|_| ())?;
    std::process::Command::new(path)
        .args(["/P", "/R"])
        .spawn()
        .map_err(|_| ())?;
    w.app_handle().exit(0);
    Ok(())
}
#[tauri::command]
pub async fn install_release(window: WebviewWindow, version: String) -> Result<(), ()> {
    local(&window)?;
    if BUSY.swap(true, Ordering::AcqRel) {
        return Err(());
    }
    let result = tauri::async_runtime::spawn_blocking(move || install(window, version)).await;
    BUSY.store(false, Ordering::Release);
    result.map_err(|_| ())?
}

#[test]
fn reject_invalid_updates() {
    let mut data = json!({"tag_name":"v9.0.0","draft":false,"prerelease":false,"assets":[]});
    assert_eq!(parse_release(&data).unwrap()["installable"], false);
    data["tag_name"] = json!("v8.0.0/../../bad");
    assert!(parse_release(&data).is_err());
    assert!(verify("setup", b"bad", &[0; 64]).is_err());
}
