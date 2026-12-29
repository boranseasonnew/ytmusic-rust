//! Session-only Discord IPC. Public music artwork requires separate consent.
use crate::i18n::both;
use serde_json::{json, Value};
use std::{
    io::{self, Read, Write},
    sync::{mpsc, Arc, Mutex},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
const CLIENT_ID: &str = "1586865706191028296";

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
struct Transport(std::fs::File);

#[cfg(windows)]
impl Transport {
    fn available(&self) -> io::Result<u32> {
        use std::{os::windows::io::AsRawHandle, ptr::null_mut};
        let mut count = 0;
        // SAFETY: the file owns the handle for this call. Only count is written.
        let ok = unsafe {
            windows_sys::Win32::System::Pipes::PeekNamedPipe(
                self.0.as_raw_handle(),
                null_mut(),
                0,
                null_mut(),
                &mut count,
                null_mut(),
            )
        };
        if ok == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(count)
        }
    }
}
#[cfg(windows)]
impl Read for Transport {
    fn read(&mut self, dst: &mut [u8]) -> io::Result<usize> {
        if dst.is_empty() {
            return Ok(0);
        }
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(3) {
            let n = dst.len().min(self.available()? as usize);
            if n > 0 {
                return self.0.read(&mut dst[..n]);
            }
            std::thread::sleep(Duration::from_millis(12));
        }
        Err(io::ErrorKind::TimedOut.into())
    }
}
#[cfg(windows)]
impl Write for Transport {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}
#[cfg(unix)]
type Transport = std::os::unix::net::UnixStream;

#[cfg(windows)]
fn open_transport(i: u8) -> io::Result<Transport> {
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(format!(r"\\?\pipe\discord-ipc-{i}"))
        .map(Transport)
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

#[derive(Default)]
struct State {
    activity: Option<Value>,
    status: &'static str,
}
pub struct Sharing {
    state: Arc<Mutex<State>>,
    wake: mpsc::SyncSender<()>,
    check: Option<(Instant, String, bool, bool)>,
}
fn clean(text: &str) -> String {
    text.trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(100)
        .collect()
}
pub(super) fn artwork(raw: &str) -> Option<String> {
    if raw.len() > 1024 || raw.chars().any(char::is_control) {
        return None;
    }
    // Do not forward tracking parameters or fragments to Discord.
    let path = raw.split(['?', '#']).next()?;
    let url = url::Url::parse(path).ok()?;
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
        || url.path() == "/"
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
    Some(url.to_string())
}
fn activity(
    header: &str,
    detail: &str,
    timing: Option<(u64, u64)>,
    song: Option<&crate::catalog::Song>,
    share_cover: bool,
) -> Option<Value> {
    if !song.is_some_and(|s| !s.from_account && crate::catalog::valid(&s.id)) {
        return None;
    }
    let detail = clean(detail);
    if detail.chars().count() < 2 {
        return None;
    }
    let mut value = json!({"type":2,"details":detail});
    if let Some(image) = song.filter(|_| share_cover).and_then(|s| artwork(&s.art)) {
        value["assets"] = json!({"large_image":image,"large_text":detail});
    }
    let header = clean(header);
    if header.chars().count() >= 2 {
        value["state"] = json!(header)
    }
    if let Some((start, duration)) = timing {
        value["timestamps"] = json!({"start":start,"end":start+duration});
    }
    Some(value)
}
impl Sharing {
    pub fn new() -> Self {
        let state = Arc::new(Mutex::new(State {
            activity: None,
            status: both("Oynatma bekleniyor", "Waiting for playback"),
        }));
        let (wake, rx) = mpsc::sync_channel(1);
        let copy = state.clone();
        std::thread::spawn(move || worker(copy, rx, || connect(CLIENT_ID), Duration::from_secs(4)));
        Self {
            state,
            wake,
            check: None,
        }
    }
    pub fn status(&self) -> &'static str {
        self.state.lock().unwrap().status
    }
    pub fn forget_cover(&mut self) {
        self.check = None;
        let mut state = self.state.lock().unwrap();
        if let Some(value) = state.activity.as_mut().and_then(Value::as_object_mut) {
            if value.remove("assets").is_some() {
                state.status = both("Kapak kaldırılıyor…", "Removing artwork…");
                let _ = self.wake.try_send(());
            }
        }
    }
    pub fn update(
        &mut self,
        m: &crate::Player,
        header: &str,
        detail: &str,
        progress: bool,
        share_cover: bool,
    ) {
        let active = m.song.as_ref().filter(|song| {
            m.running()
                && !m.preview()
                && !m.buffering()
                && m.path().is_none()
                && !song.from_account
                && crate::catalog::valid(&song.id)
        });
        let next = if let Some(song) = active {
            if self.check.as_ref().is_some_and(|(at, id, timing, cover)| {
                id == &song.id
                    && progress == *timing
                    && share_cover == *cover
                    && at.elapsed() < Duration::from_secs(1)
            }) {
                return;
            }
            self.check = Some((Instant::now(), song.id.clone(), progress, share_cover));
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs_f64();
            let start = (now - (m.time() / m.rate()) as f64).round() as u64;
            let timing = progress.then_some((start, (m.duration / m.rate()).ceil() as u64));
            let artist = m.song.as_ref().map_or("", |s| s.artist.as_str());
            activity(
                &header
                    .replace("{artist}", artist)
                    .replace("{title}", &m.title),
                &detail
                    .replace("{artist}", artist)
                    .replace("{title}", &m.title),
                timing,
                m.song.as_ref(),
                share_cover,
            )
        } else {
            self.check = None;
            None
        };
        self.set(next);
    }
    pub fn clear(&mut self) {
        self.check = None;
        self.set(None);
    }
    fn set(&self, next: Option<Value>) {
        let mut state = self.state.lock().unwrap();
        if state.activity != next {
            state.activity = next;
            state.status = if state.activity.is_some() {
                both("Discord yanıtı bekleniyor…", "Waiting for Discord…")
            } else {
                both(
                    "Paylaşılabilir parça ve metin bekleniyor",
                    "Waiting for a public track and valid text",
                )
            };
            let _ = self.wake.try_send(());
        }
    }
}
impl Drop for Sharing {
    fn drop(&mut self) {
        self.state.lock().unwrap().activity = None;
        let _ = self.wake.try_send(());
    }
}
fn acknowledged(activity: Option<&Value>) -> &'static str {
    if activity.is_some_and(|v| v.get("assets").is_some()) {
        both(
            "Discord, kapak bağlantılı isteği onayladı.",
            "Discord acknowledged the artwork request.",
        )
    } else {
        both(
            "Discord, kapaksız isteği onayladı.",
            "Discord acknowledged a text-only request.",
        )
    }
}
fn worker<T: Read + Write>(
    state: Arc<Mutex<State>>,
    rx: mpsc::Receiver<()>,
    mut dial: impl FnMut() -> io::Result<T>,
    interval: Duration,
) {
    let mut pipe = None;
    let mut last = None;
    let mut nonce = 0u64;
    let mut sent: Option<Instant> = None;
    // Coalesce rapid changes. Renew an acknowledged activity periodically so a
    // client restart cannot leave an unchanged song unpublished forever.
    let renewal = interval.saturating_mul(8);
    loop {
        let pending = state.lock().unwrap().activity != last;
        let timeout = match sent {
            Some(at) if pending => interval.saturating_sub(at.elapsed()),
            Some(at) => renewal.saturating_sub(at.elapsed()),
            None => Duration::from_secs(30),
        };
        let closed = matches!(
            rx.recv_timeout(timeout),
            Err(mpsc::RecvTimeoutError::Disconnected)
        );
        let current = state.lock().unwrap().activity.clone();
        if closed || current.is_none() {
            if let Some(mut p) = pipe.take() {
                let _ = packet(
                    &mut p,
                    1,
                    json!({"cmd":"SET_ACTIVITY","args":{"pid":std::process::id(),"activity":null},"nonce":"clear"}),
                );
            }
            if closed {
                return;
            }
            last = None;
            sent = None;
            continue;
        }
        let removing_cover = last
            .as_ref()
            .is_some_and(|v: &Value| v.get("assets").is_some())
            && current.as_ref().is_some_and(|v| v.get("assets").is_none());
        if !removing_cover
            && sent.is_some_and(|t| t.elapsed() < if last == current { renewal } else { interval })
        {
            // A → B → A can be coalesced without writing a second frame.
            if last == current {
                let mut s = state.lock().unwrap();
                if s.activity == last {
                    s.status = acknowledged(last.as_ref());
                }
            }
            continue;
        }
        sent = Some(Instant::now());
        if pipe.is_none() {
            pipe = dial().ok()
        }
        let Some(stream) = &mut pipe else {
            let mut s = state.lock().unwrap();
            if s.activity == current {
                s.status = both(
                    "Discord masaüstü bulunamadı. Tekrar denenecek.",
                    "Discord desktop unavailable. Retrying.",
                );
            }
            continue;
        };
        if state.lock().unwrap().activity != current {
            continue;
        }
        nonce += 1;
        let expected = nonce.to_string();
        let body = json!({"cmd":"SET_ACTIVITY","args":{"pid":std::process::id(),"activity":current},"nonce":expected});
        let reply = packet(stream, 1, body).and_then(|_| receive(stream));
        let mut s = state.lock().unwrap();
        if matches!(reply,Ok(ref v) if v["evt"]!="ERROR" && v["nonce"].as_str()==Some(expected.as_str()))
        {
            last = current;
            if s.activity == last {
                s.status = acknowledged(last.as_ref());
            }
        } else {
            if s.activity == current {
                s.status = both(
                    "Discord isteği doğrulanamadı. Yeniden bağlanılıyor.",
                    "No acknowledgement. Reconnecting.",
                );
            }
            if last.is_some() {
                sent = None;
            }
            pipe = None;
            last = None;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_only_frame() {
        let mut bytes = vec![];
        let song = crate::catalog::Song {
            id: "example_123".into(),
            ..Default::default()
        };
        assert!(activity("Test", "Local file", None, None, true).is_none());
        let value = activity("Test", " Örnek ", None, Some(&song), false).unwrap();
        assert_eq!(value, json!({"details":"Örnek","state":"Test","type":2}));
        packet(&mut bytes, 1, value.clone()).unwrap();
        assert_eq!(receive(&mut bytes.as_slice()).unwrap(), value);
        assert!(receive(&mut [1, 0, 0, 0, 255, 255, 255, 255].as_slice()).is_err());
        assert!(activity("demo", " ", None, None, false).is_none());
    }

    #[test]
    fn cover_requires_consent_and_public_track_metadata() {
        let mut song = crate::catalog::Song {
            id: "example_123".into(),
            art: "https://lh3.googleusercontent.com/cover=w544-h544?private=value#part".into(),
            ..Default::default()
        };
        let payload = |s, consent| activity("Prism", "Song", None, s, consent);
        assert!(payload(None, true).is_none());
        assert!(payload(Some(&song), false).unwrap().get("assets").is_none());
        assert_eq!(
            payload(Some(&song), true).unwrap()["assets"],
            json!({
                "large_image":"https://lh3.googleusercontent.com/cover=w544-h544", "large_text":"Song"
            })
        );
        song.from_account = true;
        assert!(activity("Prism", "Song", None, Some(&song), true).is_none());
    }
    #[test]
    fn unsafe_images_leave_activity_text_only() {
        for raw in [
            "file:///test",
            "https://i.ytimg.com.fake/a",
            "https://foo@i.ytimg.com/a",
            "http://i.ytimg.com/a",
            "https://i.ytimg.com:9443/a",
            "https://i.ytimg.com/",
            "https://i.ytimg.com/a\nb",
        ] {
            let song = crate::catalog::Song {
                id: "example_123".into(),
                art: raw.into(),
                ..Default::default()
            };
            assert_eq!(
                activity("Prism", "Song", None, Some(&song), true).unwrap(),
                json!({"type":2,"state":"Prism","details":"Song"})
            );
        }
    }

    // Exercise the real worker and wire encoding, with an in-memory peer only.
    struct Peer {
        frames: mpsc::Sender<Value>,
        reply: io::Cursor<Vec<u8>>,
        fail: bool,
    }
    impl Read for Peer {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            self.reply.read(buffer)
        }
    }
    impl Write for Peer {
        fn write(&mut self, data: &[u8]) -> io::Result<usize> {
            let cmd = receive(&mut &data[..])?;
            assert_eq!(cmd["cmd"], "SET_ACTIVITY");
            self.frames.send(cmd["args"]["activity"].clone()).unwrap();
            let mut bytes = vec![];
            let nonce = if self.fail {
                json!("incorrect")
            } else {
                cmd["nonce"].clone()
            };
            packet(&mut bytes, 1, json!({"nonce":nonce,"cmd":"SET_ACTIVITY"}))?;
            self.reply = io::Cursor::new(bytes);
            Ok(data.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    #[test]
    fn worker_reconnects_coalesces_and_clears_on_stop_and_revocation() {
        let (out, rx) = mpsc::channel();
        let (wake, inbox) = mpsc::sync_channel(1);
        let state = Arc::new(Mutex::new(State::default()));
        let mut session = Sharing {
            state: state.clone(),
            wake,
            check: None,
        };
        let task = std::thread::spawn(move || {
            let mut count = 0;
            worker(
                state,
                inbox,
                move || {
                    count += 1;
                    Ok(Peer {
                        frames: out.clone(),
                        reply: io::Cursor::default(),
                        fail: count == 1,
                    })
                },
                Duration::from_millis(100),
            );
        });
        let recv = || rx.recv_timeout(Duration::from_secs(3)).unwrap();
        let song = crate::catalog::Song {
            id: "example_123".into(),
            art: "https://i.ytimg.com/art.png#x".into(),
            ..Default::default()
        };
        let data = |title| activity("test", title, None, Some(&song), true);
        session.set(data("First"));
        assert_eq!(recv()["details"], "First");
        assert_eq!(
            recv()["assets"]["large_image"],
            "https://i.ytimg.com/art.png"
        );
        session.set(data("Transient"));
        session.set(data("First"));
        let until = Instant::now() + Duration::from_secs(3);
        while session.status() != acknowledged(data("First").as_ref()) {
            assert!(Instant::now() < until);
            std::thread::sleep(Duration::from_millis(1));
        }
        session.set(data("Next"));
        session.set(data("Latest"));
        assert_eq!(recv()["details"], "Latest");
        session.forget_cover();
        let clean = recv();
        assert_eq!(clean["details"], "Latest");
        assert!(clean.get("assets").is_none());
        session.clear();
        assert!(recv().is_null());
        session.set(data("Playing again"));
        assert_eq!(recv()["details"], "Playing again");
        drop(session);
        assert!(recv().is_null());
        task.join().unwrap();
    }

    #[test]
    fn invalid_or_missing_catalog_identity_is_private_even_with_consent() {
        for id in ["", "short", "C:/test.mp3"] {
            let song = crate::catalog::Song {
                id: id.into(),
                ..Default::default()
            };
            assert!(activity("Header", "Local name", None, Some(&song), true).is_none());
        }
    }
}
