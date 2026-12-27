//! Opt-in desktop Discord IPC. The tray controls sharing. No account identifiers or URLs.
use serde_json::{json, Value};
use std::{
    io::{self, Read, Write},
    sync::{mpsc, Arc, Mutex},
    time::Duration,
};
#[derive(Clone)]
pub struct Presence {
    state: Arc<Mutex<Rpc>>,
    tx: mpsc::SyncSender<()>,
}
#[derive(Default, Clone)]
struct Rpc {
    enabled: bool,
    decided: bool,
    id: Option<String>,
    activity: Option<Value>,
    status: &'static str,
}

const DEFAULT_ID: &str = "1586865706191028296";
fn identifier(value: String) -> Option<String> {
    if (16..=20).contains(&value.len()) && value.bytes().all(|v| v.is_ascii_digit()) {
        Some(value)
    } else {
        None
    }
}

fn track(title: &str) -> Option<String> {
    let title = title
        .strip_suffix(" - YouTube Music")
        .unwrap_or(title)
        .trim();
    if title.is_empty() || title == "YouTube Music" {
        return None;
    }
    Some(
        title
            .chars()
            .filter(|c| !c.is_control())
            .take(100)
            .collect(),
    )
}

fn packet(stream: &mut impl Write, op: u32, body: Value) -> io::Result<()> {
    let body = body.to_string();
    let mut bytes = Vec::with_capacity(8 + body.len());
    bytes.extend(op.to_le_bytes());
    bytes.extend((body.len() as u32).to_le_bytes());
    bytes.extend(body.as_bytes());
    stream.write_all(&bytes)
}

fn receive(reader: &mut impl Read) -> io::Result<Value> {
    let mut header = [0; 8];
    reader.read_exact(&mut header)?;
    let n = u32::from_le_bytes(header[4..].try_into().unwrap()) as usize;
    if header[..4] != 1_u32.to_le_bytes() || n > 65536 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut body = vec![0; n];
    reader.read_exact(&mut body)?;
    Ok(serde_json::from_slice(&body)?)
}

#[cfg(windows)]
type Transport = std::fs::File;
#[cfg(unix)]
type Transport = std::os::unix::net::UnixStream;

#[cfg(windows)]
fn open_transport(i: u8) -> io::Result<Transport> {
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(format!(r"\\?\pipe\discord-ipc-{i}"))
}

#[cfg(unix)]
fn open_transport(i: u8) -> io::Result<Transport> {
    use std::os::unix::fs::MetadataExt;
    let name = format!("discord-ipc-{i}");
    let mut bases: Vec<_> = ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(std::path::PathBuf::from)
        .filter(|p| p.is_absolute())
        .collect();
    bases.push("/tmp".into());
    let owner = std::env::var_os("HOME")
        .and_then(|p| std::fs::metadata(p).ok())
        .map(|m| m.uid());
    for base in bases {
        for dir in [base.clone(), base.join("app/com.discordapp.Discord")] {
            let path = dir.join(&name);
            if owner.is_none() || std::fs::metadata(&path).ok().map(|m| m.uid()) != owner {
                continue;
            }
            if let Ok(socket) = Transport::connect(path) {
                socket.set_read_timeout(Some(Duration::from_secs(3)))?;
                socket.set_write_timeout(Some(Duration::from_secs(3)))?;
                return Ok(socket);
            }
        }
    }
    Err(io::ErrorKind::NotConnected.into())
}
fn connect(id: &str) -> io::Result<Transport> {
    for i in 0..10 {
        if let Ok(mut f) = open_transport(i) {
            packet(&mut f, 0, json!({"v":1,"client_id":id}))?;
            if receive(&mut f)?["evt"] == "READY" {
                return Ok(f);
            }
        }
    }
    Err(io::ErrorKind::NotConnected.into())
}

impl Presence {
    pub fn new(app: &tauri::App) -> Self {
        let id = std::env::var("YTMUSIC_DISCORD_ID")
            .ok()
            .and_then(identifier)
            .or_else(|| identifier(DEFAULT_ID.into()));
        let choice = tauri::Manager::path(app)
            .app_local_data_dir()
            .ok()
            .and_then(|p| std::fs::read_to_string(p.join("discord-sharing")).ok());
        let state = Arc::new(Mutex::new(Rpc {
            id,
            enabled: choice.as_deref() == Some("on"),
            decided: choice.is_some(),
            status: "waiting",
            ..Default::default()
        }));
        let (tx, rx) = mpsc::sync_channel(1);
        let result = Self {
            state: state.clone(),
            tx,
        };
        std::thread::spawn(move || {
            let mut stream = None;
            let mut connected = None;
            let mut last = None;
            let mut nonce = 0_u64;
            loop {
                if matches!(
                    rx.recv_timeout(Duration::from_secs(15)),
                    Err(mpsc::RecvTimeoutError::Disconnected)
                ) {
                    break;
                }
                let info = state.lock().unwrap().clone();
                if !info.enabled || info.id.is_none() || info.activity.is_none() {
                    stream = None;
                    last = None;
                    connected = None;
                    state.lock().unwrap().status = "waiting";
                    continue;
                }
                if connected != info.id {
                    stream = None;
                    last = None;
                }
                if stream.is_none() {
                    stream = connect(info.id.as_deref().unwrap()).ok();
                    connected = info.id.clone();
                }
                let Some(pipe) = &mut stream else {
                    state.lock().unwrap().status = "unavailable";
                    continue;
                };
                if last == info.activity {
                    continue;
                }
                {
                    let s = state.lock().unwrap();
                    if !s.enabled || s.id != info.id || s.activity != info.activity {
                        continue;
                    }
                }
                nonce += 1;
                let body = json!({"cmd":"SET_ACTIVITY","args":{"pid":std::process::id(),"activity":info.activity},"nonce":nonce.to_string()});
                match packet(pipe, 1, body).and_then(|_| receive(pipe)) {
                    Ok(reply) if reply["evt"] != "ERROR" => {
                        last = info.activity;
                        state.lock().unwrap().status = "connected";
                    }
                    _ => {
                        stream = None;
                        last = None;
                        state.lock().unwrap().status = "error";
                    }
                }
            }
        });
        result
    }
    pub fn enabled(&self) -> bool {
        self.state.lock().unwrap().enabled
    }
    pub fn enable(&self, app: &tauri::AppHandle, value: bool) -> Result<(), ()> {
        let dir = tauri::Manager::path(app)
            .app_local_data_dir()
            .map_err(|_| ())?;
        std::fs::create_dir_all(&dir).map_err(|_| ())?;
        std::fs::write(
            dir.join("discord-sharing"),
            if value { "on" } else { "off" },
        )
        .map_err(|_| ())?;
        let mut s = self.state.lock().unwrap();
        s.enabled = value;
        s.decided = true;
        s.activity = None;
        s.status = "waiting";
        let _ = self.tx.try_send(());
        Ok(())
    }
    pub fn clear(&self) {
        self.state.lock().unwrap().activity = None;
        let _ = self.tx.try_send(());
    }
}

#[tauri::command]
pub fn discord_status(state: tauri::State<'_, Presence>) -> Value {
    let s = state.state.lock().unwrap();
    let status = if s.id.is_none() {
        "needId"
    } else if !s.enabled {
        "off"
    } else {
        s.status
    };
    json!({"enabled":s.enabled&&s.id.is_some(),"status":status,"ask":!s.decided})
}

fn artwork(raw: &str) -> Option<String> {
    if raw.len() > 1024 {
        return None;
    }
    let mut url = tauri::Url::parse(raw).ok()?;
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
        || !matches!(
            url.host_str(),
            Some(
                "lh3.googleusercontent.com"
                    | "yt3.ggpht.com"
                    | "i.ytimg.com"
                    | "i1.ytimg.com"
                    | "i2.ytimg.com"
                    | "i3.ytimg.com"
                    | "i4.ytimg.com"
            )
        )
    {
        return None;
    }
    url.set_query(None);
    url.set_fragment(None);
    Some(url.to_string())
}

#[tauri::command]
pub fn discord_activity(
    state: tauri::State<'_, Presence>,
    title: String,
    artist: String,
    cover: String,
    position: u64,
    duration: u64,
) {
    let mut s = state.state.lock().unwrap();
    if !s.enabled || s.id.is_none() {
        return;
    }
    s.activity=track(&title).map(|name|{
        let mut activity=json!({"type":2,"details":name,"state":track(&artist).unwrap_or_else(||"YouTube Music".into())});
        if let Some(image)=artwork(&cover){
            activity["assets"]=json!({"large_image":image,"large_text":name});
        }
        if position<duration&&duration<=86400{
            let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
            activity["timestamps"]=json!({"start":now.saturating_sub(position),"end":now+duration-position});
        }
        activity
    });
    let _ = state.tx.try_send(());
}

#[tauri::command]
pub fn set_discord_sharing(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, Presence>,
    enabled: bool,
) -> Result<(), ()> {
    use tauri::Manager;
    if window.label() != "registration" {
        return Err(());
    }
    state.enable(window.app_handle(), enabled)?;
    let item = window.state::<tauri::menu::CheckMenuItem<tauri::Wry>>();
    let _ = item.set_checked(enabled);
    if let Some(w) = window.get_webview_window("music") {
        let _ = w.eval("window.dispatchEvent(new Event('ytmr-discord'))");
    }
    window.close().map_err(|_| ())
}

#[test]
fn cover_urls() {
    assert_eq!(
        artwork("https://lh3.googleusercontent.com/example=w544-h544?source=test#part").as_deref(),
        Some("https://lh3.googleusercontent.com/example=w544-h544")
    );
    for url in [
        "",
        "http://i.ytimg.com/a",
        "https://i.ytimg.com.invalid/a",
        "https://foo@i.ytimg.com/a",
        "file:///test",
    ] {
        assert!(artwork(url).is_none());
    }
}
#[test]
fn ipc_frame() {
    assert!(identifier(DEFAULT_ID.into()).is_some());
    assert!(identifier("not a discord id".into()).is_none());
    let mut buf = Vec::new();
    packet(&mut buf, 1, json!({"evt":"READY"})).unwrap();
    assert_eq!(receive(&mut buf.as_slice()).unwrap()["evt"], "READY");
    assert!(receive(&mut [1, 0, 0, 0, 255, 255, 255, 255].as_slice()).is_err());
    assert_eq!(track("YouTube Music"), None);
    assert_eq!(track("Deneme - YouTube Music").as_deref(), Some("Deneme"));
}
