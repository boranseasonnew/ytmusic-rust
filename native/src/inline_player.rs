//! First-party playback in the main HWND. Only the offline audio fixture contains script.
//! No inspection or manipulation of media, cookies, or page content on the service.
use super::*;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};
use webview2_com::{
    AcceleratorKeyPressedEventHandler,
    Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_8, COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN,
        COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED,
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED,
    },
    NavigationCompletedEventHandler, NavigationStartingEventHandler, ProcessFailedEventHandler,
};
use windows_core::{Interface, BOOL};
use windows_sys::Win32::UI::WindowsAndMessaging::{IsChild, IsWindow};
use wry::{
    dpi::{PhysicalPosition, PhysicalSize},
    WebContext, WebView, WebViewBuilder, WebViewExtWindows,
};

const LOAD_TIMEOUT: Duration = Duration::from_secs(25);
const CHECK_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Load {
    Loading(Instant, Option<u64>),
    Ready,
    SignIn,
    Failed,
    Back,
}
impl Load {
    fn starting(self, id: u64, now: Instant) -> Self {
        match self {
            Self::Loading(since, _) => Self::Loading(since, Some(id)),
            Self::Ready => Self::Loading(now, Some(id)),
            other => other,
        }
    }
    fn finished(self, id: u64, ok: bool) -> Self {
        if matches!(self, Self::Loading(_, Some(active)) if active == id) {
            if ok {
                Self::Ready
            } else {
                Self::Failed
            }
        } else {
            self
        }
    }
    fn timed_out(self) -> bool {
        matches!(self, Self::Loading(since, _) if since.elapsed() >= LOAD_TIMEOUT)
    }
}

pub(super) struct Pane {
    view: WebView,
    _context: WebContext,
    size: [u32; 3],
    state: Rc<Cell<Load>>,
    visible: bool,
    test: Option<Check>,
}

fn allowed(raw: &str) -> bool {
    url::Url::parse(raw).is_ok_and(|u| {
        u.scheme() == "https"
            && u.host_str() == Some("music.youtube.com")
            && u.port().is_none()
            && u.username().is_empty()
            && u.password().is_none()
            && !matches!(
                u.path().trim_start_matches('/').split('/').next(),
                Some("signin" | "logout" | "account_switcher")
            )
    })
}
fn dimensions(ctx: &Context) -> [u32; 3] {
    scaled_bounds(ctx.screen_rect().size(), ctx.pixels_per_point())
}
fn scaled_bounds(points: Vec2, scale: f32) -> [u32; 3] {
    let s = points * scale;
    let top = (56. * scale).round() as u32;
    [
        s.x.round().max(1.) as u32,
        (s.y.round() as u32).saturating_sub(top).max(1),
        top,
    ]
}
fn bounds([w, h, y]: [u32; 3]) -> wry::Rect {
    wry::Rect {
        position: PhysicalPosition::new(0, y as i32).into(),
        size: PhysicalSize::new(w, h).into(),
    }
}

// No COM object is captured by its own handler. Wry releases the handlers
// on controller close. No page contents are read or stored.
fn observe(view: &WebView, state: &Rc<Cell<Load>>, ctx: &Context) -> windows_core::Result<()> {
    let web = view.webview();
    let mut token = 0;
    let pending = state.clone();
    let done = state.clone();
    let failed = state.clone();
    let back = state.clone();
    let ready_ctx = ctx.clone();
    let failed_ctx = ctx.clone();
    let back_ctx = ctx.clone();
    // SAFETY: the WebView2 methods and callbacks run on the creating UI
    // thread. Out-parameters point at initialized locals for each call.
    unsafe {
        web.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    let mut cancelled = BOOL::default();
                    args.Cancel(&mut cancelled)?;
                    if !cancelled.as_bool() {
                        let mut id = 0;
                        args.NavigationId(&mut id)?;
                        pending.set(pending.get().starting(id, Instant::now()));
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        web.add_NavigationCompleted(
            &NavigationCompletedEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    let mut id = 0;
                    let mut success = BOOL::default();
                    args.NavigationId(&mut id)?;
                    args.IsSuccess(&mut success)?;
                    done.set(done.get().finished(id, success.as_bool()));
                }
                ready_ctx.request_repaint();
                Ok(())
            })),
            &mut token,
        )?;
        web.add_ProcessFailed(
            &ProcessFailedEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED;
                    args.ProcessFailedKind(&mut kind)?;
                    if matches!(
                        kind,
                        COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED
                            | COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
                    ) {
                        failed.set(Load::Failed);
                        failed_ctx.request_repaint();
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        // Escape must also work when the native child owns keyboard focus.
        view.controller().add_AcceleratorKeyPressed(
            &AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    let mut key = 0;
                    let mut kind = COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN;
                    args.VirtualKey(&mut key)?;
                    args.KeyEventKind(&mut kind)?;
                    if key == 0x1b && kind == COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN {
                        args.SetHandled(true)?;
                        back.set(Load::Back);
                        back_ctx.request_repaint();
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Audio {
    playing: bool,
    muted: bool,
}
impl Audio {
    fn status(self) -> &'static str {
        if self.muted {
            both("Music sessizde", "Music is muted")
        } else if self.playing {
            both(
                "Music ses üretiyor · Duraklatmak için Music’i kullan",
                "Music audio active · Pause in Music",
            )
        } else {
            both(
                "Ses bekleniyor · Music’te oynat",
                "No audio detected · Play in Music",
            )
        }
    }
}

impl Pane {
    fn create(
        ctx: &Context,
        frame: &eframe::Frame,
        id: &str,
        fixture: bool,
        muted: bool,
    ) -> Option<Self> {
        if !catalog::valid(id) {
            return None;
        }
        let dir = if fixture {
            None
        } else {
            Some(
                directories::BaseDirs::new()?
                    .data_local_dir()
                    .join("app.ytmusicrust.desktop")
                    .join("PrismAccount"),
            )
        };
        let mut context = WebContext::new(dir);
        let size = dimensions(ctx);
        let state = Rc::new(Cell::new(Load::Loading(Instant::now(), None)));
        let blocked = state.clone();
        let mut builder = WebViewBuilder::new_with_web_context(&mut context)
            .with_bounds(bounds(size))
            .with_devtools(false)
            .with_visible(false)
            .with_background_color((14, 14, 20, 255))
            .with_incognito(fixture)
            .with_autoplay(true)
            .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
            .with_download_started_handler(|_, _| false)
            .with_navigation_handler(move |raw| {
                if fixture {
                    return raw == "about:blank" || raw.starts_with("data:text/html");
                }
                if allowed(&raw) {
                    return true;
                }
                if raw.starts_with("https://accounts.google.com/")
                    || raw.starts_with("https://music.youtube.com/signin")
                {
                    blocked.set(Load::SignIn);
                }
                false
            });
        let test = fixture.then(Check::new);
        if let Some(check) = &test {
            let title = check.title.clone();
            builder = builder.with_document_title_changed_handler(move |name| {
                title.set(name == "Prism child check");
            });
        }
        let view = builder.build_as_child(frame).ok()?;
        let RawWindowHandle::Win32(parent) = frame.window_handle().ok()?.as_raw() else {
            return None;
        };
        // SAFETY: both HWNDs belong to the still-live frame and view.
        if unsafe { IsChild(parent.hwnd.get() as _, view.hwnd().0 as _) } == 0 {
            return None;
        }
        observe(&view, &state, ctx).ok()?;
        let pane = Self {
            view,
            _context: context,
            size,
            state,
            visible: false,
            test,
        };
        if let Some(check) = &pane.test {
            pane.view.load_html(check.html()).ok()?;
        } else {
            // Respect an explicit local mute, even if the web player has its
            // own volume slider. Never unmute the user's service controls.
            if muted && !pane.set_mute(true) {
                return None;
            }
            pane.view
                .load_url(&format!("https://music.youtube.com/watch?v={id}"))
                .ok()?;
        }
        Some(pane)
    }
    fn audio(&self) -> Option<Audio> {
        let web = self.view.webview().cast::<ICoreWebView2_8>().ok()?;
        let mut playing = BOOL::default();
        let mut muted = BOOL::default();
        // SAFETY: UI-thread WebView2, valid output slots for both calls.
        unsafe {
            web.IsDocumentPlayingAudio(&mut playing).ok()?;
            web.IsMuted(&mut muted).ok()?;
        }
        Some(Audio {
            playing: playing.as_bool(),
            muted: muted.as_bool(),
        })
    }
    fn set_mute(&self, mute: bool) -> bool {
        self.view
            .webview()
            .cast::<ICoreWebView2_8>()
            .is_ok_and(|web| {
                // SAFETY: controlling the owning thread's WebView2 only.
                unsafe { web.SetIsMuted(mute).is_ok() }
            })
    }
    fn resize(&mut self, size: [u32; 3]) -> bool {
        if self.size != size {
            if self.view.set_bounds(bounds(size)).is_err() {
                return false;
            }
            self.size = size;
        }
        true
    }
}
impl Drop for Pane {
    fn drop(&mut self) {
        // Silence this document before Wry closes the controller and destroys
        // the child, including on errors, skip, sleep timer or application exit.
        self.set_mute(true);
        let _ = self.view.set_visible(false);
    }
}

#[path = "inline_check.rs"]
mod check;
use check::Check;

impl App {
    pub(super) fn inline_service(
        &mut self,
        ctx: &Context,
        frame: &eframe::Frame,
        keys: &[i32],
        fixture: bool,
    ) -> bool {
        // Eframe delivers a final close-request frame. Never start a second
        // check after the first child was destroyed and verified.
        if fixture && self.embedded_verified {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return true;
        }
        if fixture
            && (self.home.service_track.as_deref() != Some("fixture_001")
                || !self.home.status.contains("403")
                || !self.home.has_following())
        {
            std::process::exit(56);
        }
        let Some(id) = self.home.service_track.as_deref() else {
            self.web_player = None;
            return false;
        };
        if self.music.running() {
            self.music.toggle();
        }
        if fixture && !self.music.sink_stopped() {
            std::process::exit(57);
        }
        if self.mini {
            self.toggle_mini(ctx);
            return true;
        }
        if self.web_player.is_none() {
            self.web_player = Pane::create(ctx, frame, id, fixture, self.music.volume == 0.);
        }
        let Some(pane) = self.web_player.as_mut() else {
            if fixture {
                std::process::exit(41);
            }
            self.home
                .close_service(both("WebView2 başlatılamadı.", "WebView2 failed to start."));
            return false;
        };
        let size = dimensions(ctx);
        let loaded = pane.state.get() == Load::Ready;
        let mut failed = !pane.resize(size);
        if loaded && !pane.visible {
            pane.visible = pane.view.set_visible(true).is_ok();
            failed |= !pane.visible;
        }
        let audio = pane.audio();
        if fixture {
            let hwnd = pane.view.hwnd().0 as _;
            match pane.verify(ctx, audio, failed) {
                Err(code) => {
                    self.web_player = None;
                    std::process::exit(code);
                }
                Ok(true) => {
                    self.web_player = None;
                    // SAFETY: only test the handle value after dropping its owner.
                    if unsafe { IsWindow(hwnd) } != 0 {
                        std::process::exit(45);
                    }
                    self.embedded_verified = true;
                    self.home.close_service("");
                    if self.home.service_open()
                        || !self.home.has_following()
                        || !self.music.sink_stopped()
                    {
                        std::process::exit(58);
                    }
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
                Ok(false) => ctx.request_repaint_after(Duration::from_millis(30)),
            }
            return true;
        }

        // Consume global keys every frame so a suspended local player never
        // receives stale play/skip commands when the document is closed.
        let mut back = ctx.input(|i| i.key_pressed(Key::Escape) || i.viewport().close_requested());
        let mut skip = self.home.has_following() && keys.contains(&2);
        if keys.contains(&1) {
            // There is no reliable cross-site pause API. Route keyboard
            // focus to the official player and leave playback controls to it.
            let _ = pane.view.focus();
        }
        CentralPanel::default()
            .frame(Frame::NONE.fill(Color32::from_rgb(16, 16, 23)))
            .show(ctx, |ui| {
                let w = ui.max_rect().width();
                crate::prism_mark(ui.painter(), pos2(26., 28.));
                home::browse::text(
                    ui.painter(),
                    50.,
                    18.,
                    w - 456.,
                    self.home.service_title(),
                    15.,
                    WHITE,
                );
                let status = if !loaded {
                    both("Music yükleniyor…", "Loading Music…")
                } else {
                    audio.map_or(
                        both("Oynatma kontrolleri Music’te", "Use the controls in Music"),
                        Audio::status,
                    )
                };
                home::browse::text(ui.painter(), 50., 38., w - 456., status, 12., SOFT);
                if !loaded && !pane.visible {
                    ui.put(
                        Rect::from_center_size(ui.max_rect().center(), vec2(26., 26.)),
                        Spinner::new(),
                    );
                }
                if let Some(audio) = audio {
                    let label = if audio.muted {
                        both("Sesi aç", "Unmute")
                    } else {
                        both("Sessize al", "Mute")
                    };
                    if btn(ui, w - 354., 28., 94., label, audio.muted) {
                        failed |= !pane.set_mute(!audio.muted);
                    }
                }
                if self.home.has_following() {
                    skip |= btn(ui, w - 256., 28., 90., t("Sonraki"), false);
                }
                if loaded && btn(ui, w - 165., 28., 86., both("Yenile", "Reload"), false) {
                    pane.state.set(Load::Loading(Instant::now(), None));
                    failed |= pane.view.reload().is_err();
                }
                back |= btn(ui, w - 65., 28., 110., both("Geri dön", "Back"), true);
            });
        let state = pane.state.get();
        let reason = match state {
            Load::SignIn => Some(both(
                "Hesap bölümünden giriş yap.",
                "Sign in under Account.",
            )),
            _ if back || skip || state == Load::Back => {
                Some(both("Music kapatıldı.", "Music closed."))
            }
            _ if state.timed_out() => Some(both("Music zaman aşımına uğradı.", "Music timed out.")),
            _ if failed || state == Load::Failed => {
                Some(both("Music yüklenemedi.", "Music unavailable."))
            }
            _ => None,
        };
        if let Some(reason) = reason {
            let _ = pane.view.focus_parent();
            self.web_player = None;
            self.home.close_service(reason);
            if skip {
                self.skip_unavailable(ctx);
            }
            ctx.request_repaint();
        }
        ctx.request_repaint_after(Duration::from_millis(300));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_music_can_navigate() {
        assert!(allowed("https://music.youtube.com/watch?v=fixture_001"));
        for raw in [
            "https://music.youtube.com.evil.invalid/",
            "https://x@music.youtube.com/",
            "https://music.youtube.com/signin",
            "https://music.youtube.com/logout/",
            "https://music.youtube.com/account_switcher/?continue=other",
            "https://music.youtube.com:8080/",
            "http://music.youtube.com",
            "https://accounts.google.com/",
        ] {
            assert!(!allowed(raw));
        }
    }
    #[test]
    fn navigation_is_bounded_and_ignores_stale_completions() {
        let start = Instant::now();
        let first = Load::Ready.starting(3, start);
        let second = first.starting(4, start + Duration::from_secs(8));
        assert_eq!(second, Load::Loading(start, Some(4)));
        assert_eq!(second.finished(3, false), second);
        assert_eq!(second.finished(4, false), Load::Failed);
        assert_eq!(second.finished(4, true), Load::Ready);
        assert_eq!(Load::SignIn.finished(4, true), Load::SignIn);
        assert_eq!(Load::Back.finished(4, true), Load::Back);
        assert!(Load::Loading(start - LOAD_TIMEOUT, None).timed_out());
        assert!(!Load::Ready.timed_out());
    }
    #[test]
    fn physical_bounds_keep_the_toolbar_clear_at_fractional_dpi() {
        assert_eq!(scaled_bounds(vec2(760., 520.), 1.), [760, 464, 56]);
        assert_eq!(scaled_bounds(vec2(760., 520.), 1.25), [950, 580, 70]);
        assert_eq!(scaled_bounds(vec2(1160., 740.), 1.5), [1740, 1026, 84]);
        assert_eq!(scaled_bounds(vec2(0., 0.), 2.), [1, 1, 112]);
    }
}
