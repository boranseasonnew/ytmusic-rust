//! Only the native tray can create a reader. The web origin may feed an existing
//! one with bounded display snapshots. There is no socket or persistent history.
use std::{
    io::{BufRead, BufReader, Write},
    process::{Command, Stdio},
    sync::{
        mpsc::{sync_channel, Receiver, SyncSender},
        Mutex,
    },
};
use tauri::WebviewWindow;
struct Session {
    connected: std::sync::Arc<std::sync::atomic::AtomicBool>,
    send: SyncSender<String>,
    actions: Receiver<String>,
}
#[derive(Default)]
pub struct Live(Mutex<Option<Session>>);
pub const WAKE: &str =
    "if(location.origin==='https://music.youtube.com')window.dispatchEvent(new Event('ytmr-live'))";
impl Live {
    pub fn toggle(&self, win: &WebviewWindow) -> std::io::Result<()> {
        let mut guard = self.0.lock().unwrap();
        if let Some(old) = guard.take() {
            if old.connected.load(std::sync::atomic::Ordering::Acquire) {
                return Ok(());
            }
        }
        let mut child = Command::new(std::env::current_exe()?)
            .arg("--live-lyrics")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let mut pipe = child.stdin.take().unwrap();
        let output = child.stdout.take().unwrap();
        let (send, rx) = sync_channel::<String>(2);
        let (tx, actions) = sync_channel(12);
        let connected = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
        let link = connected.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                if line.len() < 180 {
                    let _ = tx.try_send(line);
                }
            }
            link.store(false, std::sync::atomic::Ordering::Release);
            let _ = child.wait();
        });
        std::thread::spawn(move || {
            for data in rx {
                if writeln!(pipe, "{data}").is_err() {
                    break;
                }
            }
        });
        *guard = Some(Session {
            send,
            actions,
            connected,
        });
        let _ = win.eval(WAKE);
        Ok(())
    }
}
#[tauri::command]
pub async fn live_frame(
    window: WebviewWindow,
    live: tauri::State<'_, Live>,
    frame: String,
) -> Result<Option<Vec<String>>, ()> {
    let url = window.url().map_err(|_| ())?;
    if window.label() != "music"
        || !crate::allowed(&url)
        || url.host_str() != Some("music.youtube.com")
        || frame.len() > 512_000
        || frame.contains(['\n', '\r'])
    {
        return Err(());
    }
    let mut guard = live.0.lock().map_err(|_| ())?;
    let Some(s) = guard.as_ref() else {
        return Ok(None);
    };
    if !s.connected.load(std::sync::atomic::Ordering::Acquire) {
        *guard = None;
        return Ok(None);
    }
    match s.send.try_send(frame) {
        Ok(()) => Ok(Some(s.actions.try_iter().take(12).collect())),
        Err(std::sync::mpsc::TrySendError::Full(_)) => Err(()),
        Err(_) => {
            *guard = None;
            Ok(None)
        }
    }
}
