//! Opt-in desktop Discord IPC. Only a song title, never an account or page URL, may be sent.
use serde_json::{json, Value};
use std::{
    io::{self, Read, Write},
    sync::{mpsc, Arc, Mutex},
    time::Duration,
};
#[derive(Clone)]
pub struct Presence {
    pub configured: bool,
    state: Arc<Mutex<(bool, Option<String>)>>,
    tx: mpsc::SyncSender<()>,
}

fn identifier() -> Option<String> {
    let value = std::env::var("YTMUSIC_DISCORD_ID").ok()?;
    if (16..=20).contains(&value.len()) && value.bytes().all(|v| v.is_ascii_digit()) {
        Some(value)
    } else {
        None
    }
}

fn track(title: &str) -> Option<String> {
    let title = title.strip_suffix(" - YouTube Music")?.trim();
    if title.chars().count() < 2 {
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
    pub fn new() -> Self {
        let (tx, rx) = mpsc::sync_channel(1);
        let state = Arc::new(Mutex::new((false, None::<String>)));
        let id = identifier();
        let result = Self {
            configured: id.is_some(),
            state: state.clone(),
            tx,
        };
        if let Some(id) = id {
            std::thread::spawn(move || {
                let mut stream: Option<Transport> = None;
                let mut last = None;
                let mut nonce = 0_u64;
                loop {
                    match rx.recv_timeout(Duration::from_secs(20)) {
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                        Err(mpsc::RecvTimeoutError::Timeout) if stream.is_some() => continue,
                        _ => {}
                    }
                    let (enabled, title) = state.lock().unwrap().clone();
                    if !enabled || title.is_none() {
                        stream = None;
                        last = None;
                        continue;
                    }
                    if last == title {
                        continue;
                    }
                    if stream.is_none() {
                        stream = connect(&id).ok();
                    }
                    let Some(pipe) = &mut stream else { continue };
                    if *state.lock().unwrap() != (true, title.clone()) {
                        continue;
                    }
                    nonce += 1;
                    let body = json!({"cmd":"SET_ACTIVITY","args":{"pid":std::process::id(),
                        "activity":{"type":2,"details":title,"state":"YouTube Music"}},
                        "nonce":nonce.to_string()});
                    match packet(pipe, 1, body).and_then(|_| receive(pipe)) {
                        Ok(reply) if reply["evt"] != "ERROR" => last = title,
                        _ => {
                            stream = None;
                            last = None;
                        }
                    }
                }
            });
        }
        result
    }
    pub fn enable(&self, value: bool) {
        self.state.lock().unwrap().0 = value && self.configured;
        let _ = self.tx.try_send(());
    }
    pub fn update(&self, title: &str) {
        self.state.lock().unwrap().1 = track(title);
        let _ = self.tx.try_send(());
    }
}
#[test]
fn ipc_frame() {
    let mut buf = Vec::new();
    packet(&mut buf, 1, json!({"evt":"READY"})).unwrap();
    assert_eq!(receive(&mut buf.as_slice()).unwrap()["evt"], "READY");
    assert!(receive(&mut [1, 0, 0, 0, 255, 255, 255, 255].as_slice()).is_err());
    assert_eq!(track("YouTube Music"), None);
    assert_eq!(track("Deneme - YouTube Music").as_deref(), Some("Deneme"));
}
