#[path = "account_editor.rs"]
mod editor;
#[path = "profile.rs"]
pub(crate) mod profile;
use super::*;
use crate::google::{self, Page, Session, View};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc, Arc,
};

pub enum Action {
    Play(crate::catalog::Song),
    Queue(crate::catalog::Song),
    PlayMany(Vec<crate::catalog::Song>),
}

#[derive(Default)]
struct Listing {
    view: View,
    title: String,
    filter: String,
    page: Page,
    partial: bool,
    consumed: std::collections::HashSet<String>,
}

impl Listing {
    // A reader snapshot is the whole view. Pagination cursors belong only to
    // the previous result set. The title, selected view and filter stay put.
    fn replace(&mut self, page: Page) {
        self.page = page;
        self.partial = false;
        self.consumed.clear();
    }

    fn append(&mut self, mut page: Page) {
        if let Some(cursor) = self.page.next.take() {
            self.consumed.insert(cursor);
        }
        self.page.rows.append(&mut page.rows);
        self.page.next = page.next.filter(|cursor| !self.consumed.contains(cursor));
    }

    // Only an explicit selection can leave this account view. Never include the
    // session, playlist identifiers, filter text or the rest of the library.
    fn action(&self, index: usize, queue: bool) -> Option<Action> {
        let row = self.page.rows.get(index)?;
        if self.view == View::Playlists || !crate::catalog::valid(&row.id) {
            return None;
        }
        let song = crate::catalog::Song {
            from_account: true,
            id: row.id.clone(),
            title: row.title.clone(),
            artist: row.by.clone(),
            ..Default::default()
        };
        Some(if queue {
            Action::Queue(song)
        } else {
            Action::Play(song)
        })
    }
}

enum Reply {
    Login(Session),
    FirstPage(Page),
    Rows(Page),
    Snapshot(crate::picker::Snapshot),
}
type Response = Result<Reply, &'static str>;
#[derive(Default)]
pub struct Account {
    pub open: bool,
    pub player_window_open: bool,
    pub profile: profile::Profile,
    startup_checked: bool,
    restore: bool,
    personal_rx: Option<mpsc::Receiver<crate::picker::Snapshot>>,
    personal_stop: Arc<AtomicBool>,
    pub popup_returned: bool,
    switch_requested: bool,
    web_library: bool,
    ending: bool,
    // A redirect back to Music is not proof of a signed-in user.
    pub returned_to_music: bool,
    service: Option<std::process::Child>,
    editor: editor::Editor,
    session: Option<Arc<Session>>,
    client: Option<google::ClientSource>,
    checked_config: bool,
    action: Option<Action>,
    listing: Listing,
    playlists: Option<Listing>,
    rx: Option<mpsc::Receiver<Response>>,
    first_page: bool,
    cancel: Arc<AtomicBool>,
    status: &'static str,
}
impl Drop for Account {
    fn drop(&mut self) {
        self.personal_stop.store(true, Ordering::Relaxed);
        self.cancel.store(true, Ordering::Relaxed)
    }
}
impl Account {
    fn run(
        &mut self,
        ctx: &Context,
        task: impl FnOnce(Arc<AtomicBool>) -> Response + Send + 'static,
    ) {
        self.stop();
        self.cancel = Default::default();
        let cancel = self.cancel.clone();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.status = "";
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(task(cancel));
            ctx.request_repaint();
        });
    }
    fn stop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
        self.restore_editor_backup();
        self.rx = None
    }
    fn stop_personal(&mut self) {
        self.personal_stop.store(true, Ordering::Relaxed);
        self.personal_rx = None;
    }
    fn reset(&mut self) {
        self.editor.detach();
        self.stop_personal();
        self.profile = Default::default();
        self.stop();
        self.listing = Listing::default();
        self.playlists = None;
        self.action = None;
        self.session = None;
        self.first_page = false;
        self.web_library = false;
        self.popup_returned = false;
        self.switch_requested = false;
        self.returned_to_music = false;
        self.status = "";
    }
    pub fn take_action(&mut self) -> Option<Action> {
        self.action.take()
    }
    fn selection(&self, index: usize, queue: bool) -> Option<Action> {
        let mut action = self.listing.action(index, queue)?;
        if let Action::Play(s) | Action::Queue(s) = &mut action {
            s.art = self.profile.covers.get(&s.id).cloned().unwrap_or_default();
        }
        Some(action)
    }
    fn load(&mut self, ctx: &Context) {
        self.request(ctx, self.listing.page.next.clone());
    }
    fn request(&mut self, ctx: &Context, cursor: Option<String>) {
        // A failed full refresh must not retry by appending the old cursor.
        self.first_page = cursor.is_none();
        if self.web_library && cfg!(any(test, feature = "visual-test")) {
            return;
        }
        if self.web_library {
            let view = self.listing.view.clone();
            if matches!(view, View::Playlists | View::Home) {
                self.stop_personal();
            }
            self.run(ctx, move |cancel| {
                crate::picker::fetch(&view, &cancel, *crate::SMOKE).map(Reply::Snapshot)
            });
            return;
        }
        let Some(session) = self.session.clone() else {
            return;
        };
        let view = self.listing.view.clone();
        self.run(ctx, move |cancel| {
            if cancel.load(Ordering::Relaxed) {
                return Err("Cancelled");
            }
            let page = google::fetch(&session, &view, cursor.as_deref())?;
            Ok(if cursor.is_some() {
                Reply::Rows(page)
            } else {
                Reply::FirstPage(page)
            })
        })
    }
    fn open_picker(&mut self, ctx: &Context) {
        if self.player_window_open
            || cfg!(any(test, feature = "visual-test"))
            || self.service_active()
            || self.connected()
        {
            return;
        }
        // These flags communicate the popup result to the parent smoke check.
        let returned = (self.popup_returned, self.returned_to_music);
        self.reset();
        (self.popup_returned, self.returned_to_music) = returned;
        self.web_library = true;
        self.select(ctx, View::Playlists, String::new());
    }
    pub fn library_visible(&self) -> bool {
        self.connected() || self.web_library
    }
    pub fn open_list(&mut self, ctx: &Context, id: String, name: String) {
        self.open = true;
        self.select(ctx, View::Items(id), name);
    }
    pub fn personal_page(&mut self, ctx: &Context, view: View) {
        self.open = true;
        self.select(ctx, view, String::new());
    }
    fn select(&mut self, ctx: &Context, view: View, title: String) {
        if self.editor.active() || self.ending {
            return;
        }
        if self.listing.view == view && !self.listing.page.rows.is_empty() {
            return;
        }
        self.stop();
        self.editor.reopen = None;
        self.editor.retry = false;
        self.editor.message = "";
        self.status = "";
        if view == View::Playlists {
            if let Some(listing) = self.playlists.take() {
                self.listing = listing;
                return;
            }
        }
        if self.listing.view == View::Playlists
            && view != View::Playlists
            && !self.listing.page.rows.is_empty()
        {
            self.playlists = Some(std::mem::take(&mut self.listing));
        }
        self.listing = Listing {
            view,
            title,
            ..Default::default()
        };
        self.load(ctx);
    }
    pub fn setup_library(&mut self) {
        if !self.checked_config {
            self.client = google::configured_client();
            self.checked_config = true;
        }
    }
    pub fn service_active(&self) -> bool {
        self.editor.active()
            || self.service.is_some()
            || (!self.library_visible() && self.rx.is_some())
    }
    fn launch(mode: &str) -> std::io::Result<std::process::Child> {
        std::process::Command::new(std::env::current_exe()?)
            .arg(mode)
            .stdin(std::process::Stdio::piped())
            .spawn()
    }
    pub fn finish_window(&mut self, check: bool) {
        use std::io::Write;
        if let Some(pipe) = self
            .service
            .as_mut()
            .and_then(|process| process.stdin.as_mut())
        {
            if pipe.write_all(if check { b"R" } else { b"C" }).is_err() {
                self.status = both(
                    "Google penceresini kapatıp Çalma listelerini getir’e bas.",
                    "Close the Google window and select Get playlists.",
                );
            }
        }
    }
    // Stable failure codes identify the failed stage without logging UI data.
    pub fn login_check_error(&self) -> i32 {
        if self.service.is_some() {
            59
        } else if !self.popup_returned {
            5
        } else if self.rx.is_some() {
            60
        } else if !self.web_library {
            61
        } else if !self.open {
            62
        } else {
            63
        }
    }
    pub fn smoke_complete(&self) -> bool {
        self.popup_returned
            && self.open
            && self.web_library
            && self.rx.is_none()
            && self
                .listing
                .page
                .rows
                .first()
                .is_some_and(|r| r.id == "PLprism123")
    }
    fn popup_mode(&self) -> &'static str {
        if self.switch_requested || self.returned_to_music {
            "--music-switch"
        } else {
            "--music-login"
        }
    }
    fn switch_account(&mut self, ctx: &Context) {
        let web = self.web_library;
        self.reset();
        // A cancelled chooser may be reopened. Never claim a redirect or
        // restore cached rows solely because the user clicked Switch account.
        self.switch_requested = web;
        self.start_service(ctx, web);
    }
    pub fn start_service(&mut self, ctx: &Context, legacy: bool) {
        self.open = true;
        if self.player_window_open
            || self.service_active()
            || self.library_visible()
            || cfg!(any(test, feature = "visual-test"))
        {
            return;
        }
        if *crate::SMOKE {
            // Simulate the final navigation and a library read in temporary profiles.
            if legacy && std::env::args_os().any(|v| v == "--verify-login") {
                self.popup_returned = false;
                self.returned_to_music = false;
                let manual = std::env::args_os().any(|v| v == "--manual-return");
                self.service = Self::launch(if manual {
                    "--music-login-manual-test"
                } else {
                    "--music-login-return-test"
                })
                .ok();
                if manual {
                    self.finish_window(true);
                }
                self.open = false;
                ctx.request_repaint_after(std::time::Duration::from_millis(450));
            }
            return;
        }
        if self.client.is_none() {
            self.checked_config = false;
        }
        self.setup_library();
        self.status = "";
        if let Some(client) = self.client.clone() {
            self.run(ctx, move |cancel| {
                google::sign_in(client, &cancel).map(Reply::Login)
            });
        } else if legacy {
            let mode = self.popup_mode();
            self.popup_returned = false;
            self.returned_to_music = false;
            match Self::launch(mode) {
                Ok(child) => {
                    self.service = Some(child);
                    ctx.request_repaint_after(std::time::Duration::from_millis(450));
                }
                Err(_) => {
                    self.status = both(
                        "Giriş penceresi açılamadı.",
                        "Could not open the sign-in window.",
                    )
                }
            }
        }
    }
    #[cfg(windows)]
    fn disconnect_web(&mut self, ctx: &Context) {
        if self.player_window_open
            || cfg!(any(test, feature = "visual-test"))
            || *crate::SMOKE
            || self.service.is_some()
        {
            return;
        }
        // The companion still needs the user's confirmation. Cancelling the
        // dialog must not drop the visible library or a saved startup choice.
        self.stop();
        self.stop_personal();
        self.ending = true;
        match std::env::current_exe().and_then(|exe| {
            std::process::Command::new(exe)
                .arg("--music-disconnect")
                .spawn()
        }) {
            Ok(child) => {
                self.service = Some(child);
                ctx.request_repaint_after(std::time::Duration::from_millis(400));
            }
            Err(_) => {
                self.ending = false;
                self.status = both(
                    "Oturum penceresi açılamadı.",
                    "Could not open session window.",
                );
            }
        }
    }
    fn service_result(&mut self, code: Option<i32>) {
        if std::mem::take(&mut self.ending) {
            self.popup_returned = false;
            match code {
                Some(12) => {
                    self.reset();
                    if !cfg!(any(test, feature = "visual-test")) {
                        self.remember(false);
                    } else {
                        self.restore = false;
                    }
                }
                Some(0) => self.status = "",
                _ => {
                    self.status = both(
                        "Oturumun kapatıldığı doğrulanamadı. Yeniden dene.",
                        "Could not confirm sign-out. Try again.",
                    )
                }
            }
            return;
        }
        self.returned_to_music = code == Some(10);
        self.popup_returned = matches!(code, Some(10 | 11));
        self.status = match code {
            Some(0 | 10 | 11) => "",
            Some(6) => both(
                "Google yönlendirmesi tamamlanmadı. Giriş yaptıysan Çalma listelerini getir’e bas.",
                "Sign-in did not redirect. If you signed in, choose Get playlists.",
            ),
            Some(4) => both(
                "Google bu pencerede girişi desteklemiyor.",
                "Google does not support sign-in in this window.",
            ),
            _ => both(
                "Giriş penceresi beklenmedik şekilde kapandı.",
                "The sign-in window closed unexpectedly.",
            ),
        };
    }
    fn poll_service(&mut self, ctx: &Context) {
        let Some(child) = &mut self.service else {
            return;
        };
        match child.try_wait() {
            Ok(None) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(550));
                return;
            }
            Ok(Some(status)) => self.service_result(status.code()),
            Err(_) => self.service_result(None),
        }
        self.service = None;
        if self.popup_returned {
            // A manual return requests a library check, never an authenticated status.
            self.open = true;
            if !*crate::SMOKE {
                ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(ViewportCommand::Focus);
            }
            self.open_picker(ctx);
        }
        ctx.request_repaint();
    }
    fn remember(&mut self, on: bool) {
        if crate::library::store("web-start.json", &on).is_ok() {
            self.restore = on;
        } else if !cfg!(any(test, feature = "visual-test")) {
            self.status = both("Tercih kaydedilemedi", "Could not save preference");
        }
    }
    pub fn startup(&mut self, ctx: &Context, legacy: bool) {
        if self.startup_checked
            || !legacy
            || cfg!(any(test, feature = "visual-test"))
            || *crate::SMOKE
        {
            return;
        }
        self.startup_checked = true;
        self.setup_library();
        self.restore = crate::config_dir()
            .and_then(|d| std::fs::read(d.join("web-start.json")).ok())
            .and_then(|d| serde_json::from_slice(&d).ok())
            .unwrap_or(false);
        if self.restore && self.client.is_none() {
            self.open_picker(ctx);
        }
    }
    fn fetch_personal(&mut self, ctx: &Context) {
        if !self.web_library || cfg!(any(test, feature = "visual-test")) || *crate::SMOKE {
            return;
        }
        self.stop_personal();
        self.personal_stop = Default::default();
        let stop = self.personal_stop.clone();
        let (tx, rx) = mpsc::channel();
        self.personal_rx = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            if let Ok(snapshot) = crate::picker::fetch(&View::Home, &stop, false) {
                if !stop.load(Ordering::Relaxed) && !snapshot.avatar.is_empty() {
                    let _ = tx.send(snapshot);
                }
            }
            drop(tx);
            ctx.request_repaint();
        });
    }
    fn accept_snapshot(&mut self, ctx: &Context, data: crate::picker::Snapshot) {
        let lists = self.listing.view == View::Playlists;
        if self.profile.conflicts_with(&data) {
            // A site-side switch can happen outside the native account menu.
            // Do not carry a selection, cached artwork or editor backup across it.
            self.reset();
            self.web_library = true;
            if !lists {
                self.load(ctx);
                return;
            }
        }
        if self.profile.missing_identity(&data) {
            self.restore_editor_backup();
            self.status = both(
                "Profil doğrulanamadı. Hesabını kontrol edip yeniden dene.",
                "Could not match the profile. Check your account and try again.",
            );
            return;
        }
        if data.partial && data.page.rows.len() < self.previous_row_count() {
            self.restore_editor_backup();
            self.status = both(
                "Liste eksik yüklendi. Önceki görünüm korundu.",
                "Only part of the list loaded. Your previous view was kept.",
            );
            return;
        }
        self.editor_snapshot(&data);
        self.profile.observe(ctx, &data, &self.listing.view);
        if lists && !data.avatar.is_empty() {
            self.fetch_personal(ctx);
        }
        self.listing.replace(data.page);
        self.listing.partial = data.partial;
        if lists {
            self.reopen_edited_list(ctx);
        }
    }
    pub fn poll(&mut self, ctx: &Context) {
        self.poll_editor(ctx);
        self.profile.poll(ctx);
        if let Some(rx) = &self.personal_rx {
            match rx.try_recv() {
                Ok(data) => {
                    self.personal_rx = None;
                    if self.web_library && self.profile.matches_snapshot(&data) {
                        self.profile.observe(ctx, &data, &View::Home);
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => self.personal_rx = None,
                Err(_) => {}
            }
        }
        self.poll_service(ctx);
        if self.session.as_ref().is_some_and(|s| s.expired()) {
            self.reset();
            self.status = both("Oturum sona erdi", "Session expired");
        } else if let Some(session) = &self.session {
            ctx.request_repaint_after(session.remaining());
        }
        if let Some(rx) = &self.rx {
            let msg = match rx.try_recv() {
                Err(mpsc::TryRecvError::Empty) => return,
                Err(_) => Err("Account task closed"),
                Ok(r) => r,
            };
            self.rx = None;
            match msg {
                Err("Sign in again") => {
                    self.reset();
                    self.status = both(
                        "Google oturumu sona erdi. Tekrar bağlan.",
                        "Google session expired. Sign in again.",
                    )
                }
                Err(e) => {
                    self.restore_editor_backup();
                    self.status = match e {
                        "Access denied. Check YouTube Data API access and quota." => {
                            both("YouTube Data API iznini ve kotasını kontrol et.", e)
                        }
                        "Reader unavailable" | "Bad library data" => both("Kitaplık penceresi yanıt vermedi. Yeniden dene.", "Library window unavailable. Try again."),
                        "Empty web library" => both("Öğe bulunamadı. Liste boş olabilir veya Google girişini yenilemen gerekebilir.", "No items found. The list may be empty or you may need to sign in again."),
                        "Could not load YouTube library" => {
                            both("YouTube kitaplığı yüklenemedi.", e)
                        }
                        "YouTube read permission missing" => {
                            both("YouTube okuma izni eksik veya izin süresi doldu.", e)
                        }
                        "Cannot open browser" => both("Varsayılan tarayıcı açılamadı.", e),
                        "Cannot start private callback" => both(
                            "Google bağlantısı başlatılamadı.",
                            "Could not start Google sign-in.",
                        ),
                        "Cannot open client file"
                        | "Invalid desktop client"
                        | "Choose a Google Desktop OAuth JSON file" => both(
                            "Bu sürümde Google girişi yapılandırılmamış.",
                            "Google sign-in is not configured in this build.",
                        ),
                        "Sign-in expired or cancelled" | "Google authorization cancelled" => both(
                            "Bağlantı iptal edildi veya izin süresi doldu.",
                            "Sign-in expired or was cancelled.",
                        ),
                        "Google token exchange failed" => both(
                            "Google bağlantısı kurulamadı. Tekrar dene.",
                            "Could not connect to Google. Try again.",
                        ),
                        "Invalid library response" => both("YouTube geçersiz bir yanıt verdi.", e),
                        "Playlist unavailable" => both("Bu liste artık erişilebilir değil.", e),
                        "Too many requests" => {
                            both("Çok fazla istek gönderildi. Biraz sonra tekrar dene.", e)
                        }
                        _ => e,
                    }
                }
                Ok(Reply::Login(s)) => {
                    if s.expired() {
                        self.reset();
                        self.status = both("Oturum sona erdi", "Session expired");
                        return;
                    }
                    ctx.request_repaint_after(s.remaining());
                    self.session = Some(Arc::new(s));
                    self.load(ctx)
                }
                Ok(Reply::FirstPage(page)) => {
                    self.listing.replace(page);
                    self.profile
                        .sync_page(&self.listing.view, &self.listing.page);
                }
                Ok(Reply::Rows(page)) => {
                    self.listing.append(page);
                    self.profile
                        .sync_page(&self.listing.view, &self.listing.page);
                }
                Ok(Reply::Snapshot(data)) => self.accept_snapshot(ctx, data),
            }
        }
    }
    #[cfg(feature = "visual-test")]
    pub fn fixture_library(&mut self) {
        self.profile.name = "Prism QA".into();
        self.session = Some(Arc::new(Session::fixture(std::time::Duration::from_secs(
            120,
        ))));
        if std::env::args_os().any(|a| a == "--legacy-test") {
            self.session = None;
            self.web_library = true;
        }
        self.listing.view = View::Items("PL_fixture".into());
        self.listing.title = both("Örnek liste · Gece", "Sample playlist · Night").into();
        self.listing.page.rows = [
            "Afterglow",
            "Glass House",
            "Paper Planes",
            "The Last Train",
            "Moonrise",
            "City Lights",
        ]
        .iter()
        .enumerate()
        .map(|(i, name)| google::Row {
            title: name.to_string(),
            by: "Prism QA".to_string(),
            id: format!("fixture_{i:03}"),
        })
        .collect();
        self.open = true;
    }
    pub fn connected(&self) -> bool {
        self.session.as_ref().is_some_and(|s| !s.expired())
    }

    fn connect_ui(&mut self, ui: &mut Ui, ctx: &Context, legacy: bool) {
        if self.player_window_open {
            ui.label(Self::player_notice());
            return;
        }
        if self.client.is_some() {
            ui.label(both(
                "YouTube listelerini ve beğendiğin videoları Prism’de gör. Google, salt okunur izni tarayıcında sorar. Oturum yalnızca bellekte tutulur.",
                "See your YouTube playlists and liked videos in Prism. Google asks for read-only access in your browser. The session stays in memory."
            ));
            if self.rx.is_none()
                && ui
                    .button(both("Google ile giriş yap ↗", "Sign in with Google ↗"))
                    .clicked()
            {
                self.start_service(ctx, legacy);
            }
            return;
        }
        if !legacy {
            ui.label(both(
                "Bu sürümde Google girişi kullanılamıyor.",
                "Google sign-in is unavailable in this build.",
            ));
            return;
        }
        ui.label(
            RichText::new(both("Müziğini Prism’e getir", "Bring your music to Prism"))
                .font(display(23.))
                .color(WHITE),
        );
        ui.label(both(
            "Google ile giriş yapınca çalma listelerin ve beğenilerin burada açılır. Oturum bu cihazdaki ayrı Prism profilinde kalabilir.",
            "Sign in with Google to view your playlists and likes. Your session may stay in this device’s dedicated Prism profile."
        ));
        ui.add_space(6.);
        if self.ending {
            ui.spinner();
            ui.label(both(
                "Prism oturum penceresi açık.",
                "Prism session window is open.",
            ));
            return;
        }
        if self.service.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.strong(both("Giriş penceresi açık", "Sign-in window open"));
            });
            ui.label(both(
                "Google adımlarını tamamla. Pencere açık kaldıysa buradan kitaplığını kontrol edebilirsin.",
                "Finish signing in with Google. If the window stays open, check your library here.",
            ));
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add(
                        Button::new(
                            RichText::new(both("Girişi tamamladım", "Check my library"))
                                .strong()
                                .color(Color32::from_rgb(26, 24, 32)),
                        )
                        .corner_radius(18)
                        .fill(WHITE)
                        .min_size(vec2(158., 36.)),
                    )
                    .clicked()
                {
                    self.finish_window(true);
                }
                if ui.button(t("Vazgeç")).clicked() {
                    self.finish_window(false);
                }
            });
            return;
        }
        if self.returned_to_music {
            ui.small(both(
                "YouTube Music’e dönüldü. Hesabını liste seçicisinde kontrol edebilirsin.",
                "Returned to YouTube Music. Check your account in the playlist picker.",
            ));
        }
        ui.horizontal_wrapped(|ui| {
            let sign_in = if self.popup_mode() == "--music-switch" {
                both("Hesap değiştir", "Switch account")
            } else {
                both("Google ile giriş yap", "Sign in with Google")
            };
            if ui
                .add(
                    Button::new(
                        RichText::new(sign_in)
                            .color(Color32::from_rgb(24, 23, 30))
                            .strong(),
                    )
                    .corner_radius(19)
                    .fill(WHITE)
                    .min_size(vec2(175., 38.)),
                )
                .clicked()
            {
                self.start_service(ctx, legacy);
            }
            if ui
                .add(
                    Button::new(both("Çalma listelerini getir", "Get playlists"))
                        .corner_radius(19)
                        .min_size(vec2(176., 38.)),
                )
                .clicked()
            {
                self.open_picker(ctx);
            }
        });
        #[cfg(windows)]
        if ui
            .link(both(
                "Bu cihazda oturumu kapat…",
                "Sign out on this device…",
            ))
            .clicked()
        {
            self.disconnect_web(ctx);
        }
    }

    fn account_actions(&mut self, ui: &mut Ui, ctx: &Context) {
        if self.player_window_open || self.editor.active() || self.ending || !self.library_visible()
        {
            return;
        }
        if ui
            .button(if self.web_library && !cfg!(windows) {
                both("Geri", "Back")
            } else {
                both("Oturumu kapat", "Sign out")
            })
            .clicked()
        {
            #[cfg(windows)]
            if self.web_library {
                self.disconnect_web(ctx);
                return;
            }
            self.reset();
        } else if ui
            .button(both("Hesap değiştir", "Switch account"))
            .clicked()
        {
            self.switch_account(ctx);
        }
    }

    fn library_ui(&mut self, ui: &mut Ui, ctx: &Context) {
        if self.ending {
            ui.spinner();
            ui.label(both(
                "Oturumu kapatma onayı bekleniyor.",
                "Waiting for sign-out confirmation.",
            ));
            return;
        }
        if self.player_window_open {
            ui.small(Self::player_notice());
        }
        if self.editor.active() {
            ui.strong(both(
                "YouTube Music penceresi açık",
                "YouTube Music window open",
            ));
            ui.label(both(
                "Değişiklikleri YouTube Music’te yap. Pencereyi kapattığında Prism kitaplığını yenileyecek.",
                "Make changes in YouTube Music. Close that window to refresh your library in Prism.",
            ));
            return;
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().button_padding.x = 7.;
            ui.spacing_mut().item_spacing.x = 5.;
            if ui
                .selectable_label(self.listing.view == View::Playlists, t("Çalma listeleri"))
                .clicked()
            {
                self.select(ctx, View::Playlists, String::new());
            }
            if ui
                .selectable_label(
                    self.listing.view == View::Likes,
                    both("Beğendiklerim", "Liked videos"),
                )
                .clicked()
            {
                self.select(ctx, View::Likes, String::new());
            }
            if self.web_library
                && ui
                    .selectable_label(self.listing.view == View::History, t("Geçmiş"))
                    .clicked()
            {
                self.select(ctx, View::History, String::new());
            }
            if self.web_library
                && ui
                    .selectable_label(
                        self.listing.view == View::Home,
                        both("Sana özel", "For you"),
                    )
                    .clicked()
            {
                self.personal_page(ctx, View::Home);
            }
        });
        if matches!(self.listing.view, View::Items(_)) {
            let mut back = false;
            ui.horizontal(|ui| {
                let reserve = if self.editor_target().is_some() {
                    148.
                } else {
                    0.
                };
                back = ui
                    .add_sized(
                        [(ui.available_width() - reserve).max(62.), 30.],
                        Button::new(format!("←   {}", self.listing.title)).truncate(),
                    )
                    .clicked();
                self.editor_button(ui, ctx);
            });
            if back {
                self.select(ctx, View::Playlists, String::new());
                return;
            }
        } else if self.listing.view == View::Playlists {
            self.editor_button(ui, ctx);
        }
        if self.editor.active() {
            return;
        }
        if !self.editor.message.is_empty() {
            ui.colored_label(Color32::LIGHT_RED, self.editor.message);
        }
        ui.horizontal(|ui| {
            let label = ui.label(both("Filtre", "Filter"));
            ui.add(
                TextEdit::singleline(&mut self.listing.filter)
                    .hint_text(both("Yüklenenlerde ara", "Filter loaded items"))
                    .char_limit(100)
                    .desired_width((ui.available_width() - 14.).max(90.)),
            )
            .labelled_by(label.id);
        });
        let fold = |text: &str| {
            text.trim()
                .to_lowercase()
                .replace('ı', "i")
                .replace('\u{307}', "")
        };
        let key = fold(&self.listing.filter);
        let playlists = self.listing.view == View::Playlists;
        if !playlists && !self.listing.page.rows.is_empty() {
            let tracks: Vec<_> = self
                .listing
                .page
                .rows
                .iter()
                .enumerate()
                .filter(|(_, row)| {
                    key.is_empty()
                        || fold(&row.title).contains(&key)
                        || fold(&row.by).contains(&key)
                })
                .filter_map(|(i, _)| match self.selection(i, false) {
                    Some(Action::Play(song)) => Some(song),
                    _ => None,
                })
                .take(101)
                .collect();
            if !tracks.is_empty()
                && ui
                    .button(format!(
                        "▶   {}  ·  {}",
                        if !self.web_library
                            && self.listing.page.next.is_none()
                            && key.is_empty()
                            && self.listing.page.rows.len() <= 101
                        {
                            both("Tümünü çal", "Play all")
                        } else if key.is_empty() && self.listing.page.rows.len() <= 101 {
                            both("Yüklenenleri çal", "Play loaded tracks")
                        } else {
                            both("Seçimi çal", "Play selection")
                        },
                        tracks.len()
                    ))
                    .clicked()
            {
                self.action = Some(Action::PlayMany(tracks));
                self.open = false;
                return;
            }
        }
        let mut selected = None;
        let mut any = false;
        // Each music row occupies 46 points, separated by an eight-point gap.
        let reserved = if playlists {
            274.
        } else if matches!(self.listing.view, View::Items(_)) {
            346.
        } else {
            310.
        };
        let rows = ((ctx.screen_rect().height() - reserved) / 54.)
            .floor()
            .clamp(1., if playlists { 7. } else { 6. });
        let height = rows * 54. - 8.;
        ScrollArea::vertical()
            .id_salt(("google-rows", &self.listing.view, &key))
            .max_height(height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (i, row) in self.listing.page.rows.iter().enumerate() {
                    if !key.is_empty()
                        && !fold(&row.title).contains(&key)
                        && !fold(&row.by).contains(&key)
                    {
                        continue;
                    }
                    any = true;
                    ui.horizontal(|ui| {
                        use crate::home::browse::{glyph, text};
                        let narrow = ui.available_width() < 350.;
                        let w = (ui.available_width()
                            - if playlists {
                                12.
                            } else if narrow {
                                68.
                            } else {
                                132.
                            })
                        .max(80.);
                        let tip = if playlists {
                            both("Listeyi aç", "Open playlist")
                        } else {
                            both("Oynat", "Play")
                        };
                        let (r, h) = ui.allocate_exact_size(vec2(w, 46.), Sense::click());
                        let p = ui.painter();
                        h.widget_info(|| {
                            WidgetInfo::labeled(
                                WidgetType::Button,
                                true,
                                format!("{} · {}", tip, row.title),
                            )
                        });
                        if h.gained_focus() {
                            h.scroll_to_me(None);
                        }
                        if h.hovered() || h.has_focus() {
                            p.rect_filled(r, 8., Color32::from_rgb(46, 43, 61));
                        }
                        if h.has_focus() {
                            p.rect_stroke(
                                r,
                                8.,
                                Stroke::new(1.5_f32, Color32::from_rgb(209, 189, 255)),
                                StrokeKind::Inside,
                            );
                        }
                        let cy = r.center().y;
                        let icon = pos2(r.left() + 22., cy);
                        if let Some(tex) = self.profile.thumbs.get(&row.id) {
                            Image::new(tex)
                                .corner_radius(6.)
                                .paint_at(ui, Rect::from_center_size(icon, Vec2::splat(38.)));
                        } else {
                            if ui.is_rect_visible(r) {
                                if let Some(url) = self.profile.covers.get(&row.id).cloned() {
                                    self.profile.image(ctx, &row.id, url);
                                }
                            }
                            p.circle_filled(icon, 17., Color32::from_rgb(53, 46, 73));
                            glyph(
                                p,
                                icon,
                                if playlists { "lists" } else { "play" },
                                Color32::from_rgb(209, 189, 255),
                            );
                        }
                        text(
                            p,
                            r.left() + 51.,
                            if row.by.is_empty() { cy } else { cy - 9. },
                            w - 62.,
                            &row.title,
                            15.,
                            WHITE,
                        );
                        if !row.by.is_empty() {
                            text(p, r.left() + 51., cy + 10., w - 62., &row.by, 12.5, SOFT);
                        }
                        if h.on_hover_cursor(CursorIcon::PointingHand)
                            .on_hover_text(format!("{} · {}", tip, row.title))
                            .clicked()
                        {
                            selected = Some((i, false));
                        }
                        if !playlists
                            && ui
                                .add(
                                    Button::new(if narrow {
                                        "+"
                                    } else {
                                        both("+ Sıraya ekle", "+ Queue")
                                    })
                                    .corner_radius(15),
                                )
                                .on_hover_text(both("Sıraya ekle", "Add to queue"))
                                .clicked()
                        {
                            selected = Some((i, true));
                        }
                    });
                }
                if !any && !self.listing.page.rows.is_empty() {
                    ui.small(both("Eşleşme yok", "No matches"));
                } else if !any && self.rx.is_none() && self.status.is_empty() {
                    ui.label(if self.listing.page.next.is_some() {
                        both(
                            "Bu sayfada gösterilecek öğe yok.",
                            "No available items on this page.",
                        )
                    } else {
                        t("Liste boş")
                    });
                }
            });
        if let Some((index, queue)) = selected {
            if playlists {
                let row = &self.listing.page.rows[index];
                self.select(ctx, View::Items(row.id.clone()), row.title.clone());
            } else if let Some(action) = self.selection(index, queue) {
                self.action = Some(action);
                self.open = false;
            }
            return;
        }
        if self.rx.is_none() {
            ui.horizontal_wrapped(|ui| {
                ui.small(format!(
                    "{} {}",
                    self.listing.page.rows.len(),
                    both("öğe", "items")
                ));
                if self.status.is_empty()
                    && self.listing.page.next.is_some()
                    && ui.button(both("Daha fazla yükle", "Load more")).clicked()
                {
                    self.load(ctx);
                }
                if ui.link(both("Yenile", "Refresh")).clicked() {
                    if self.editor.retry {
                        self.retry_library(ctx);
                    } else {
                        self.request(ctx, None);
                    }
                }
                if self.web_library {
                    let mut on = self.restore;
                    if ui
                        .checkbox(
                            &mut on,
                            both("Açılışta kitaplığımı yükle", "Load my library on startup"),
                        )
                        .changed()
                    {
                        self.remember(on);
                    }
                } else if ui
                    .link(both("Erişimi yönet ↗", "Manage access ↗"))
                    .clicked()
                {
                    let _ = webbrowser::open("https://myaccount.google.com/connections");
                }
            });
            if self.listing.partial {
                ui.small(both(
                    "Yalnızca yüklenen öğeler gösteriliyor. Bir seferde en fazla 300 öğe okunabilir.",
                    "Only loaded items are shown. Up to 300 items can be read at a time.",
                ));
            }
        }
    }

    pub fn show(&mut self, ctx: &Context, legacy: bool) {
        self.setup_library();
        let mut close = false;
        let modal = Modal::new(Id::new("google-account"))
            .frame(
                Frame::new()
                    .inner_margin(24)
                    .corner_radius(18)
                    .fill(Color32::from_rgb(26, 26, 34))
                    .stroke(Stroke::new(1_f32, Color32::from_white_alpha(32))),
            )
            .show(ctx, |ui| {
                let width = (ctx.screen_rect().width() - 72.).clamp(260., 545.);
                ui.set_width(width);
                if self.library_visible() {
                    ui.set_height((ctx.screen_rect().height() - 110.).clamp(160., 565.));
                }
                let body_h = (ctx.screen_rect().height() - 165.).clamp(110., 515.);
                ui.spacing_mut().item_spacing = vec2(
                    11.,
                    if ctx.screen_rect().height() < 610. {
                        8.
                    } else {
                        12.
                    },
                );
                ui.spacing_mut().button_padding = vec2(12., 7.);
                ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::from_rgb(49, 47, 64);
                ui.horizontal(|ui| {
                    if self.library_visible() {
                        let (rect, _) = ui.allocate_exact_size(vec2(34., 34.), Sense::hover());
                        self.profile.paint(ui, rect);
                    }
                    let title = if self.library_visible() && !self.profile.name.is_empty() {
                        &self.profile.name
                    } else if self.library_visible() {
                        both("YouTube kitaplığım", "My YouTube library")
                    } else {
                        both("YouTube hesabı", "YouTube account")
                    };
                    let reserve = if self.library_visible() && width >= 460. {
                        314.
                    } else {
                        80.
                    };
                    let title_width = (ui.available_width() - reserve).max(65.);
                    ui.allocate_ui_with_layout(
                        vec2(title_width, 34.),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.add(Label::new(RichText::new(title).heading()).truncate())
                                .on_hover_text(title);
                        },
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().button_padding.x = 8.;
                        ui.spacing_mut().item_spacing.x = 5.;
                        if ui.button(t("Kapat")).clicked() {
                            close = true
                        }
                        if width >= 460. {
                            self.account_actions(ui, ctx);
                        }
                    })
                });
                ui.separator();
                ScrollArea::vertical()
                    .id_salt(("account-content", self.library_visible()))
                    .max_height(body_h)
                    .show(ui, |ui| {
                        ui.set_width(width - 21.);
                        ui.spacing_mut().item_spacing.y = 8.;
                        if width < 460. && self.library_visible() {
                            ui.horizontal_wrapped(|ui| self.account_actions(ui, ctx));
                        }
                        if self.library_visible() {
                            self.library_ui(ui, ctx);
                        } else {
                            self.connect_ui(ui, ctx, legacy);
                        }
                        if self.rx.is_some() {
                            ui.horizontal_wrapped(|ui| {
                                ui.spinner();
                                ui.label(if self.library_visible() {
                                    if self.listing.page.rows.is_empty() {
                                        both("Kitaplık yükleniyor…", "Loading library…")
                                    } else if self.first_page {
                                        both("Yenileniyor…", "Refreshing…")
                                    } else {
                                        both("Sonraki sayfa yükleniyor…", "Loading next page…")
                                    }
                                } else {
                                    both(
                                        "Tarayıcıda Google izni bekleniyor…",
                                        "Waiting for Google in your browser…",
                                    )
                                });
                                if ui.button(t("Vazgeç")).clicked() {
                                    self.stop();
                                    self.status = both("İşlem iptal edildi.", "Cancelled.");
                                }
                            });
                        }
                        if !self.status.is_empty() {
                            ui.colored_label(Color32::LIGHT_RED, self.status);
                            if self.library_visible() && ui.button(t("Yeniden dene")).clicked() {
                                self.retry_library(ctx);
                            }
                        }
                    });
            });
        if close || modal.should_close() {
            // Hiding the panel must not cancel an outstanding browser approval.
            // The explicit Cancel action still signals the worker immediately.
            self.open = false;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    #[test]
    fn hiding_pending_login_keeps_callback_alive_until_explicit_cancel() {
        let ctx = Context::default();
        crate::set_fonts(&ctx);
        let (tx, rx) = mpsc::channel();
        let mut account = Account::default();
        account.open = true;
        account.rx = Some(rx);
        let _ = ctx.run(RawInput::default(), |ctx| account.show(ctx, false));
        let escape = Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let _ = ctx.run(
            RawInput {
                events: vec![escape],
                ..Default::default()
            },
            |ctx| account.show(ctx, false),
        );
        assert!(!account.open && account.service_active());
        assert!(!account.cancel.load(Ordering::Relaxed));
        account.stop();
        assert!(account.cancel.load(Ordering::Relaxed));
        assert!(tx.send(Err("cancelled")).is_err());
    }
    #[test]
    fn web_window_cannot_establish_an_oauth_session() {
        let mut account = Account::default();
        account.start_service(&Context::default(), true);
        assert!(account.open && !account.service_active());
        account.service_result(Some(10));
        assert!(account.returned_to_music && !account.connected() && !account.web_library);
        account.service_result(Some(4));
        assert!(!account.returned_to_music && !account.status.is_empty());
        assert!(!account.connected());
    }
    #[test]
    fn manual_return_only_opens_library_check_and_cancellation_does_not() {
        let mut account = Account::default();
        account.service_result(Some(11));
        assert!(account.popup_returned && !account.returned_to_music && !account.connected());
        for status in [Some(6), Some(4), Some(0), None] {
            account.service_result(status);
            assert!(!account.popup_returned && !account.connected() && !account.returned_to_music);
        }
    }
    #[test]
    fn reopening_cancelled_switch_uses_chooser_without_fabricating_a_return() {
        let mut account = Account::default();
        assert_eq!(account.popup_mode(), "--music-login");
        account.web_library = true;
        account.listing.page = page("PL_old1", None);
        account.switch_account(&Context::default());
        assert!(account.open && !account.library_visible());
        assert!(account.listing.page.rows.is_empty());
        assert!(!account.returned_to_music);
        account.service_result(Some(0));
        assert_eq!(account.popup_mode(), "--music-switch");
        assert!(!account.popup_returned && !account.returned_to_music);
        account.service_result(Some(10));
        assert!(account.popup_returned && account.returned_to_music && !account.connected());
        account.reset();
        assert_eq!(account.popup_mode(), "--music-login");
    }
    #[test]
    fn expiry_clears_visible_account_data_and_pending_requests() {
        let mut account = Account::default();
        account.session = Some(Arc::new(Session::fixture(Duration::ZERO)));
        account.listing.page.next = Some("marker".into());
        account.listing.page.rows.push(google::Row {
            id: "dummy".into(),
            title: "private".into(),
            by: String::new(),
        });
        let (tx, rx) = mpsc::channel();
        account.rx = Some(rx);
        account.poll(&Context::default());
        assert!(!account.connected());
        assert!(account.listing.page.rows.is_empty() && account.listing.page.next.is_none());
        assert!(account.cancel.load(Ordering::Relaxed));
        assert!(tx.send(Ok(Reply::Rows(Page::default()))).is_err());
    }

    fn page(id: &str, next: Option<&str>) -> Page {
        Page {
            rows: vec![google::Row {
                id: id.into(),
                title: "Title".into(),
                by: "Artist".into(),
            }],
            next: next.map(str::to_owned),
        }
    }
    fn deliver(account: &mut Account, reply: Response) {
        let (tx, rx) = mpsc::channel();
        account.rx = Some(rx);
        account.status = "";
        assert!(tx.send(reply).is_ok());
        account.poll(&Context::default());
        assert!(account.rx.is_none());
    }
    fn snapshot(id: &str, owner: &str) -> crate::picker::Snapshot {
        crate::picker::Snapshot {
            page: page(id, None),
            name: "Test".into(),
            avatar: format!("https://yt3.ggpht.com/{owner}=s88-c"),
            ..Default::default()
        }
    }

    #[test]
    fn refresh_link_in_compact_window_keeps_rows_filter_and_selection_on_failure() {
        let mut a = Account::default();
        a.open = true;
        a.web_library = true;
        a.listing.view = View::Items("PL_saved".into());
        a.listing.title = "Sample".into();
        a.listing.filter = "tit".into();
        a.listing.page = page("fixture_001", None);
        let ctx = Context::default();
        crate::set_fonts(&ctx);
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(760., 520.));
        let frame = |a: &mut Account, events| {
            ctx.run(
                RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ctx| a.show(ctx, true),
            )
        };
        for _ in 0..3 {
            frame(&mut a, vec![]);
        }
        let output = frame(&mut a, vec![]);
        let pos = output
            .shapes
            .into_iter()
            .find_map(|shape| {
                if let Shape::Text(label) = shape.shape {
                    let rect = label.visual_bounding_rect();
                    if label.galley.text() == both("Yenile", "Refresh")
                        && shape.clip_rect.contains(rect.center())
                    {
                        return Some(rect.center());
                    }
                }
                None
            })
            .expect("Refresh must be visible without scrolling");
        assert!(screen.contains(pos));
        frame(&mut a, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(
                &mut a,
                vec![Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                }],
            );
        }
        assert!(a.first_page, "Click must request a full snapshot");
        assert_eq!(a.listing.page.rows[0].id, "fixture_001");
        deliver(&mut a, Err("Reader unavailable"));
        assert!(!a.status.is_empty());
        assert!(a.listing.view == View::Items("PL_saved".into()));
        assert_eq!(a.listing.title, "Sample");
        assert_eq!(a.listing.filter, "tit");
        assert!(matches!(a.selection(0,false),Some(Action::Play(s)) if s.id=="fixture_001"));
    }
    #[test]
    fn full_snapshot_replaces_old_rows_each_time_but_a_partial_regression_does_not() {
        let mut a = Account::default();
        a.web_library = true;
        a.listing.view = View::Likes;
        a.listing.filter = "Title".into();
        a.listing.append(page("fixture_001", Some("A")));
        a.listing.append(page("fixture_002", Some("B")));
        let mut partial = snapshot("fixture_003", "first");
        partial.partial = true;
        deliver(&mut a, Ok(Reply::Snapshot(partial)));
        assert_eq!(a.listing.page.rows.len(), 2);
        assert!(!a.status.is_empty());
        for _ in 0..2 {
            deliver(
                &mut a,
                Ok(Reply::Snapshot(snapshot("fixture_003", "first"))),
            );
            assert_eq!(a.listing.page.rows.len(), 1);
            assert_eq!(a.listing.page.rows[0].id, "fixture_003");
            assert_eq!(a.listing.filter, "Title");
            assert!(a.listing.page.next.is_none() && a.listing.consumed.is_empty());
            assert_eq!(a.profile.likes.len(), 1);
            assert_eq!(a.profile.likes[0].id, "fixture_003");
            assert!(a.profile.likes[0].from_account);
        }
        let mut empty = snapshot("fixture_003", "first");
        empty.page = Page::default();
        deliver(&mut a, Ok(Reply::Snapshot(empty)));
        assert!(a.profile.likes.is_empty() && a.listing.page.rows.is_empty());
    }
    #[test]
    fn cursor_pages_append_and_a_new_first_page_restarts_pagination() {
        let mut a = Account::default();
        a.listing.filter = "previous".into();
        for _ in 0..2 {
            deliver(&mut a, Ok(Reply::FirstPage(page("PL_one1", Some("A")))));
            assert_eq!(a.listing.page.rows.len(), 1);
            assert_eq!(a.profile.lists.len(), 1);
            assert!(a.listing.consumed.is_empty());
            deliver(&mut a, Ok(Reply::Rows(page("PL_two2", Some("B")))));
            assert_eq!(a.listing.page.rows.len(), 2);
            assert_eq!(a.listing.page.next.as_deref(), Some("B"));
            deliver(&mut a, Ok(Reply::Rows(page("PL_three3", Some("A")))));
            assert_eq!(a.listing.page.rows.len(), 3);
            assert_eq!(a.profile.lists.len(), 3);
            assert_eq!(a.profile.lists[2].0, "PL_three3");
            assert!(a.listing.page.next.is_none());
            assert_eq!(a.listing.filter, "previous");
        }
    }

    #[test]
    fn paginated_likes_stay_in_the_account_and_refresh_in_place() {
        let mut a = Account::default();
        a.session = Some(Arc::new(Session::fixture(Duration::from_secs(60))));
        a.listing.view = View::Likes;
        deliver(&mut a, Ok(Reply::FirstPage(page("fixture_001", Some("A")))));
        deliver(&mut a, Ok(Reply::Rows(page("fixture_002", None))));
        assert_eq!(a.profile.likes.len(), 2);
        assert!(a.profile.likes.iter().all(|s| s.from_account));
        assert!(a.editor_target().is_none());
        deliver(&mut a, Err("Too many requests"));
        assert_eq!(a.profile.likes.len(), 2);
        deliver(&mut a, Ok(Reply::FirstPage(page("fixture_003", None))));
        assert_eq!(a.profile.likes.len(), 1);
        assert_eq!(a.profile.likes[0].id, "fixture_003");
        a.reset();
        assert!(a.profile.likes.is_empty());
    }
    #[test]
    fn switching_accounts_invalidates_both_receivers_even_after_an_old_reply_arrived() {
        let mut a = Account::default();
        a.web_library = true;
        let (tx, rx) = mpsc::channel();
        let (personal_tx, personal_rx) = mpsc::channel();
        a.rx = Some(rx);
        a.personal_rx = Some(personal_rx);
        assert!(tx
            .send(Ok(Reply::Snapshot(snapshot("PL_old1", "first"))))
            .is_ok());
        assert!(personal_tx.send(snapshot("fixture_001", "first")).is_ok());
        a.reset();
        assert!(a.cancel.load(Ordering::Relaxed) && a.personal_stop.load(Ordering::Relaxed));
        assert!(tx.send(Err("Cancelled")).is_err());
        assert!(personal_tx.send(snapshot("fixture_002", "first")).is_err());
        a.web_library = true;
        deliver(&mut a, Ok(Reply::Snapshot(snapshot("PL_new1", "second"))));
        assert_eq!(a.profile.lists[0].0, "PL_new1");
        assert!(a.profile.picks.is_empty());
    }
    #[test]
    fn changed_portrait_invalidates_previous_filter_and_personal_shelves_even_with_same_name() {
        let mut a = Account::default();
        a.web_library = true;
        let ctx = Context::default();
        deliver(&mut a, Ok(Reply::Snapshot(snapshot("PL_old1", "first"))));
        a.listing.filter = "old".into();
        a.profile
            .observe(&ctx, &snapshot("fixture_001", "first"), &View::Likes);
        let mut resized = snapshot("PL_old1", "first");
        resized.avatar = "https://yt3.ggpht.com/first=s128-c?size=128".into();
        deliver(&mut a, Ok(Reply::Snapshot(resized)));
        assert_eq!(a.listing.filter, "old");
        let mut unknown = snapshot("PL_other", "first");
        unknown.avatar.clear();
        deliver(&mut a, Ok(Reply::Snapshot(unknown)));
        assert!(!a.status.is_empty());
        assert_eq!(a.profile.lists[0].0, "PL_old1");
        deliver(&mut a, Ok(Reply::Snapshot(snapshot("PL_new1", "second"))));
        assert_eq!(a.profile.lists[0].0, "PL_new1");
        assert!(a.listing.filter.is_empty() && a.profile.likes.is_empty());
        let (tx, rx) = mpsc::channel();
        a.personal_rx = Some(rx);
        assert!(tx.send(snapshot("fixture_002", "first")).is_ok());
        a.poll(&ctx);
        assert!(a.profile.picks.is_empty());
    }
    #[test]
    fn cancelling_or_failing_sign_out_preserves_library_only_confirmation_resets_it() {
        let mut a = Account::default();
        a.web_library = true;
        a.restore = true;
        deliver(&mut a, Ok(Reply::Snapshot(snapshot("PL_old1", "first"))));
        for code in [Some(0), Some(2), None] {
            a.ending = true;
            a.service_result(code);
            assert!(!a.ending && !a.popup_returned && a.web_library && a.restore);
            assert_eq!(a.profile.lists[0].0, "PL_old1");
            assert_eq!(a.status.is_empty(), code == Some(0));
        }
        a.ending = true;
        a.service_result(Some(12));
        assert!(!a.ending && !a.library_visible() && !a.restore);
        assert!(a.listing.page.rows.is_empty() && a.profile.lists.is_empty());
    }
    #[test]
    fn profile_art_and_shelves_follow_session() {
        let mut a = Account::default();
        let ctx = Context::default();
        let data = crate::picker::Snapshot {
            name: "Example".into(),
            partial: false,
            avatar: "https://yt3.ggpht.com/a".into(),
            page: page("fixture_001", None),
            covers: [("fixture_001".into(), "https://i.ytimg.com/a".into())].into(),
        };
        a.profile.observe(&ctx, &data, &View::Home);
        a.profile.observe(&ctx, &data, &View::History);
        a.profile.observe(&ctx, &data, &View::Likes);
        a.listing.view = View::Likes;
        a.listing.append(data.page);
        assert!(a.profile.picks[0].from_account);
        assert!(
            matches!(a.selection(0,true),Some(Action::Queue(s)) if s.from_account && s.art=="https://i.ytimg.com/a")
        );
        a.reset();
        assert!(
            a.profile.picks.is_empty()
                && a.profile.history.is_empty()
                && a.profile.likes.is_empty()
        );
        assert!(
            a.profile.covers.is_empty()
                && a.profile.name.is_empty()
                && a.selection(0, false).is_none()
        );
    }
    #[test]
    fn failed_page_can_retry_and_cursor_loops_stop() {
        let mut a = Account::default();
        a.session = Some(Arc::new(Session::fixture(Duration::from_secs(60))));
        a.listing.append(page("PL_first", Some("A")));
        let (tx, rx) = mpsc::channel();
        a.rx = Some(rx);
        assert!(tx.send(Err("Could not load YouTube library")).is_ok());
        a.poll(&Context::default());
        assert!(!a.status.is_empty());
        assert_eq!(a.listing.page.next.as_deref(), Some("A"));
        assert_eq!(a.listing.page.rows.len(), 1);
        a.listing.append(page("PL_second", Some("B")));
        a.listing.append(page("PL_third", Some("A")));
        assert_eq!(a.listing.page.rows.len(), 3);
        assert!(a.listing.page.next.is_none());
    }
    #[test]
    fn only_selected_videos_leave_the_account_view() {
        let mut l = Listing::default();
        l.append(page("video_00001", None));
        assert!(l.action(0, false).is_none());
        l.view = View::Items("PL_hidden".into());
        l.append(page("video_00002", None));
        let Some(Action::Play(song)) = l.action(1, false) else {
            panic!("missing play")
        };
        assert_eq!(song.id, "video_00002");
        assert_eq!(song.artist, "Artist");
        assert!(song.art.is_empty() && song.album_id.is_empty());
        l.view = View::Likes;
        assert!(matches!(l.action(0,true),Some(Action::Queue(song)) if song.id=="video_00001"));
        assert!(l.action(2, true).is_none());
    }
    #[test]
    fn back_restores_filtered_playlists_and_sign_out_clears_everything() {
        let mut a = Account::default();
        let mut cache = Listing {
            filter: "private".into(),
            ..Default::default()
        };
        cache.append(page("PL_saved", Some("cursor")));
        a.playlists = Some(cache);
        a.listing.view = View::Items("PL_saved".into());
        a.listing.append(page("video_00001", None));
        a.action = a.listing.action(0, true);
        a.select(&Context::default(), View::Playlists, String::new());
        assert_eq!(a.listing.filter, "private");
        assert_eq!(a.listing.page.next.as_deref(), Some("cursor"));
        assert!(a.rx.is_none());
        a.reset();
        assert!(a.take_action().is_none());
        assert!(
            a.listing.filter.is_empty() && a.listing.page.rows.is_empty() && a.playlists.is_none()
        );
    }
}
