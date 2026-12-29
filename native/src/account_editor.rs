//! The user edits the playlist in the service's own window. No write API.
use super::*;
use std::{io::Write, process::Child, time::Duration};

#[derive(Default)]
pub(super) struct Editor {
    child: Option<Child>,
    backup: Option<Listing>,
    pub(super) retry: bool,
    pub(super) reopen: Option<String>,
    pub(super) message: &'static str,
}
impl Editor {
    pub(super) fn active(&self) -> bool {
        self.child.is_some()
    }
    pub(super) fn detach(&mut self) {
        if let Some(mut child) = self.child.take() {
            // Do not terminate an editor with potentially unsaved user input.
            std::thread::spawn(move || {
                let _ = child.wait();
            });
        }
        self.reopen = None;
        self.backup = None;
        self.retry = false;
        self.message = "";
    }
}

impl Account {
    pub(super) fn player_notice() -> &'static str {
        both(
            "Hesap işlemleri ve liste düzenleme için önce YouTube Music penceresini kapat.",
            "Close the YouTube Music window before changing accounts or editing playlists.",
        )
    }
    pub(super) fn restore_editor_backup(&mut self) {
        if let Some(old) = self.editor.backup.take() {
            self.listing = old;
            self.editor.reopen = None;
            self.editor.retry = true;
        }
    }
    pub(super) fn retry_library(&mut self, ctx: &Context) {
        if self.editor.retry && self.web_library {
            if !self.player_window_open {
                self.editor_result(ctx, Some(0));
            }
        } else if self.first_page {
            self.request(ctx, None);
        } else {
            self.load(ctx);
        }
    }
    pub(super) fn previous_row_count(&self) -> usize {
        if let Some(old) = self
            .editor
            .backup
            .as_ref()
            .filter(|backup| backup.view == self.listing.view)
        {
            return old.page.rows.len();
        }
        self.listing.page.rows.len()
    }
    pub(super) fn editor_snapshot(&mut self, data: &crate::picker::Snapshot) {
        if self.editor.backup.is_none() {
            return;
        }
        if self.listing.view == View::Playlists {
            let same = self.profile.matches_snapshot(data);
            if same {
                let old = self.editor.backup.as_ref().unwrap();
                if old.view == View::Playlists {
                    self.listing.filter.clone_from(&old.filter);
                } else if let Some(lists) = &self.playlists {
                    self.listing.filter.clone_from(&lists.filter);
                }
            } else {
                self.profile = Default::default();
                self.listing.filter.clear();
                self.editor.reopen = None;
            }
            self.playlists = None;
            if !same || self.editor.reopen.is_none() {
                self.editor.backup = None;
            }
        } else {
            self.editor.backup = None;
        }
    }

    pub(super) fn editor_target(&self) -> Option<&str> {
        if self.player_window_open || !self.web_library || self.session.is_some() {
            return None;
        }
        match &self.listing.view {
            View::Playlists => Some("lists"),
            View::Items(id)
                if id.starts_with("PL")
                    && (6..=128).contains(&id.len())
                    && id
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-')) =>
            {
                Some(id)
            }
            _ => None,
        }
    }

    pub(super) fn editor_button(&mut self, ui: &mut Ui, ctx: &Context) {
        let Some(target) = self.editor_target() else {
            return;
        };
        let label = if target == "lists" {
            both("Yeni liste ↗", "New playlist ↗")
        } else {
            both("Listeyi düzenle ↗", "Edit playlist ↗")
        };
        let allowed = self.rx.is_none()
            && self.service.is_none()
            && !self.editor.active()
            && (self.status.is_empty() || !self.listing.page.rows.is_empty());
        if !ui
            .add_enabled(allowed, Button::new(label).corner_radius(12))
            .on_hover_text(both(
                "Listeyi YouTube Music’te oluştur, yeniden adlandır veya parçaları ekle, çıkar ve sırala. Seçenekler liste izinlerine bağlı.",
                "Create or rename a playlist, add, remove or reorder tracks in YouTube Music. Available actions depend on playlist permissions.",
            ))
            .clicked()
            || cfg!(any(test, feature = "visual-test"))
            || *crate::SMOKE
        {
            return;
        }
        let launch = Self::launch("--prism-edit-list").and_then(|mut child| {
            // Dropping stdin signals EOF. Nothing identifying the account goes in argv.
            let result = child
                .stdin
                .take()
                .ok_or(std::io::ErrorKind::BrokenPipe)
                .map_err(std::io::Error::from)
                .and_then(|mut pipe| pipe.write_all(target.as_bytes()));
            if let Err(e) = result {
                let _ = child.kill();
                let _ = child.wait();
                return Err(e);
            }
            Ok(child)
        });
        match launch {
            Ok(child) => {
                self.stop_personal();
                self.editor.child = Some(child);
                self.editor.message = "";
                self.status = "";
                ctx.request_repaint_after(Duration::from_millis(350));
            }
            Err(_) => self.editor_result(ctx, Some(7)),
        }
    }

    pub(super) fn poll_editor(&mut self, ctx: &Context) {
        let Some(child) = self.editor.child.as_mut() else {
            return;
        };
        let code = match child.try_wait() {
            Ok(None) => {
                ctx.request_repaint_after(Duration::from_millis(350));
                return;
            }
            Ok(Some(exit)) => exit.code(),
            Err(_) => {
                self.editor.detach();
                None
            }
        };
        self.editor.child = None;
        self.editor_result(ctx, code);
        ctx.request_repaint();
    }

    fn editor_result(&mut self, ctx: &Context, code: Option<i32>) {
        if self.editor_target().is_none() {
            return;
        }
        self.editor.message = match code {
            Some(0) => {
                let reopen = match &self.listing.view {
                    View::Items(id) => Some(id.clone()),
                    _ => None,
                };
                self.stop_personal();
                let old = std::mem::take(&mut self.listing);
                self.editor.retry = false;
                self.status = "";
                self.editor.reopen = reopen;
                self.load(ctx);
                self.editor.backup = Some(old);
                ""
            }
            Some(6) => both("Liste bağlantısı geçersiz.", "Invalid playlist link."),
            Some(7) => both("YouTube Music açılamadı.", "Could not open YouTube Music."),
            Some(8) => both(
                "Pencere zaman aşımına uğradı. Listeyi yenile.",
                "Window timed out. Refresh the playlist.",
            ),
            Some(9) => both(
                "YouTube Music oturumu gerekli. Hesabını kontrol et.",
                "Sign in to YouTube Music. Check your account.",
            ),
            _ => both(
                "Düzenleme penceresi kapandı. Liste yenilenmedi.",
                "Editor closed. Playlist was not refreshed.",
            ),
        };
    }

    pub(super) fn reopen_edited_list(&mut self, ctx: &Context) {
        let backup = self.editor.backup.take();
        let Some(id) = self.editor.reopen.take() else {
            return;
        };
        if let Some(row) = self.listing.page.rows.iter().find(|r| r.id == id) {
            self.select(ctx, View::Items(id), row.title.clone());
            self.editor.backup = backup.map(|mut old| {
                old.title = self.listing.title.clone();
                self.listing.filter.clone_from(&old.filter);
                old
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Account {
        let mut a = Account::default();
        a.web_library = true;
        a.listing.view = View::Items("PL_test123".into());
        a
    }

    #[test]
    fn editor_uses_only_web_library_and_plain_playlist_ids() {
        let mut a = fixture();
        assert_eq!(a.editor_target(), Some("PL_test123"));
        for id in [
            "LM",
            "LL",
            "PL_test\n",
            "PL_test?x",
            "RD123456",
            "PL",
            "lists",
        ] {
            a.listing.view = View::Items(id.into());
            assert!(a.editor_target().is_none());
        }
        a.listing.view = View::Playlists;
        assert_eq!(a.editor_target(), Some("lists"));
        a.session = Some(Arc::new(Session::fixture(Duration::from_secs(60))));
        assert!(a.editor_target().is_none());
        a.web_library = false;
        assert!(a.editor_target().is_none());
    }

    fn sample(rows: &[(&str, &str)]) -> crate::picker::Snapshot {
        crate::picker::Snapshot {
            page: Page {
                rows: rows
                    .iter()
                    .map(|(id, title)| google::Row {
                        id: (*id).into(),
                        title: (*title).into(),
                        by: String::new(),
                    })
                    .collect(),
                next: None,
            },
            name: "Prism QA".into(),
            avatar: "https://yt3.ggpht.com/account".into(),
            ..Default::default()
        }
    }

    #[test]
    fn editor_reflects_only_reread_playlist_rename_add_remove_and_order() {
        let ctx = Context::default();
        let mut a = Account::default();
        a.web_library = true;
        let initial = [("PL_test123", "Original")];
        a.accept_snapshot(&ctx, sample(&initial));
        a.listing.filter = "original".into();
        a.open_list(&ctx, "PL_test123".into(), "Original".into());
        let before = [
            ("fixture_001", "One"),
            ("fixture_002", "Two"),
            ("fixture_003", "Three"),
        ];
        a.accept_snapshot(&ctx, sample(&before));
        a.listing.filter = "Two".into();
        a.editor_result(&ctx, Some(0));
        assert!(a.editor.message.is_empty() && a.editor.backup.is_some());
        assert_eq!(a.profile.lists[0].1, "Original");
        assert!(a.listing.view == View::Playlists);
        a.accept_snapshot(&ctx, sample(&[("PL_test123", "Renamed")]));
        assert!(a.listing.view == View::Items("PL_test123".into()));
        assert_eq!(a.listing.title, "Renamed");
        assert_eq!(a.listing.filter, "Two");
        let after = [
            ("fixture_003", "Three"),
            ("fixture_002", "Two"),
            ("fixture_004", "Four"),
        ];
        a.accept_snapshot(&ctx, sample(&after));
        assert!(a.editor.backup.is_none() && !a.editor.retry);
        let actual: Vec<_> = a
            .listing
            .page
            .rows
            .iter()
            .map(|row| (row.id.as_str(), row.title.as_str()))
            .collect();
        assert_eq!(actual, after);
        assert!(
            matches!(a.selection(0,true),Some(Action::Queue(song)) if song.from_account && song.id=="fixture_003")
        );
        a.select(&ctx, View::Playlists, String::new());
        assert_eq!(a.listing.page.rows[0].title, "Renamed");
        assert_eq!(a.listing.filter, "original");
    }
    #[test]
    fn editor_without_a_new_playlist_in_the_snapshot_does_not_report_creation() {
        let ctx = Context::default();
        let mut a = Account::default();
        a.web_library = true;
        let original = [("PL_test123", "Original")];
        a.accept_snapshot(&ctx, sample(&original));
        a.editor_result(&ctx, Some(0));
        a.accept_snapshot(&ctx, sample(&original));
        assert!(a.editor.message.is_empty() && a.status.is_empty());
        assert_eq!(a.profile.lists.len(), 1);
        a.editor_result(&ctx, Some(0));
        a.accept_snapshot(
            &ctx,
            sample(&[("PL_test123", "Original"), ("PL_created", "New")]),
        );
        assert_eq!(a.profile.lists.len(), 2);
        assert_eq!(a.listing.page.rows[1].title, "New");
        assert!(a.editor.backup.is_none() && a.editor.reopen.is_none());
    }

    #[test]
    fn a_different_account_cannot_reopen_an_old_edits_shared_playlist() {
        let ctx = Context::default();
        let mut a = fixture();
        a.accept_snapshot(&ctx, sample(&[("fixture_001", "Old")]));
        a.listing.filter = "private".into();
        a.editor_result(&ctx, Some(0));
        let mut other = sample(&[("PL_test123", "Shared")]);
        other.avatar = "https://yt3.ggpht.com/other-account".into();
        a.accept_snapshot(&ctx, other);
        assert!(a.listing.view == View::Playlists && a.listing.filter.is_empty());
        assert!(a.editor.backup.is_none() && a.editor.reopen.is_none());
        assert_eq!(a.listing.page.rows[0].title, "Shared");
        assert!(a.selection(0, false).is_none());
    }

    #[test]
    fn normal_close_reloads_and_reopens_only_a_still_visible_list() {
        let ctx = Context::default();
        for (id, found) in [("PL_test123", true), ("PL_other", false)] {
            let mut a = fixture();
            a.listing.filter = "old".into();
            a.listing.page.next = Some("stale".into());
            a.profile.name = "previous".into();
            a.editor_result(&ctx, Some(0));
            assert!(a.listing.view == View::Playlists);
            assert!(a.listing.page.next.is_none());
            a.listing.page.rows.push(google::Row {
                id: id.into(),
                title: "Renamed".into(),
                by: String::new(),
            });
            a.reopen_edited_list(&ctx);
            assert_eq!(matches!(a.listing.view, View::Items(_)), found);
            if found {
                assert_eq!(a.listing.title, "Renamed");
                assert!(a.listing.page.rows.is_empty());
            }
        }
    }

    #[test]
    fn creating_a_list_invalidates_the_old_library_without_reopening_a_list() {
        let mut a = fixture();
        a.listing.view = View::Playlists;
        a.listing.page.rows.push(google::Row {
            id: "PL_test123".into(),
            title: "Old".into(),
            by: String::new(),
        });
        a.playlists = Some(Listing::default());
        a.editor_result(&Context::default(), Some(0));
        assert!(a.listing.view == View::Playlists && a.listing.page.rows.is_empty());
        assert!(a.editor.reopen.is_none());
        assert!(a.web_library && a.editor.message.is_empty());
    }

    #[test]
    fn failed_refresh_restores_rows_and_retry_starts_from_the_library() {
        let ctx = Context::default();
        let mut a = fixture();
        a.listing.filter = "private".into();
        a.listing.page.rows.push(google::Row {
            id: "track_00001".into(),
            title: "Saved".into(),
            by: String::new(),
        });
        a.editor_result(&ctx, Some(0));
        let (tx, rx) = mpsc::channel();
        a.rx = Some(rx);
        assert!(tx.send(Err("Reader unavailable")).is_ok());
        a.poll(&ctx);
        assert_eq!(a.listing.page.rows[0].title, "Saved");
        assert!(a.editor.retry && a.listing.filter == "private");
        a.retry_library(&ctx);
        assert!(a.listing.view == View::Playlists && !a.editor.retry);
        a.stop();
        assert_eq!(a.listing.page.rows.len(), 1);
        a.reset();
        assert!(a.listing.page.rows.is_empty() && !a.editor.retry);
    }

    #[test]
    fn failed_second_read_preserves_the_previous_tracks_under_the_new_title() {
        let ctx = Context::default();
        let mut a = fixture();
        a.profile.name = "Test".into();
        a.listing.page.rows.push(google::Row {
            id: "fixture_001".into(),
            title: "Saved".into(),
            by: String::new(),
        });
        a.editor_result(&ctx, Some(0));
        let data = crate::picker::Snapshot {
            name: "Test".into(),
            partial: false,
            avatar: String::new(),
            covers: Default::default(),
            page: Page {
                rows: vec![google::Row {
                    id: "PL_test123".into(),
                    title: "Renamed".into(),
                    by: String::new(),
                }],
                next: None,
            },
        };
        a.editor_snapshot(&data);
        a.listing.append(data.page);
        a.reopen_edited_list(&ctx);
        a.restore_editor_backup();
        assert_eq!(a.listing.title, "Renamed");
        assert_eq!(a.listing.page.rows[0].title, "Saved");
        assert!(a.editor.retry);
    }

    #[test]
    fn new_profile_cannot_restore_previous_rows_or_filter() {
        let mut a = fixture();
        let ctx = Context::default();
        a.profile.name = "First".into();
        a.listing.filter = "previous".into();
        a.editor_result(&ctx, Some(0));
        let data = crate::picker::Snapshot {
            name: "Second".into(),
            partial: false,
            avatar: String::new(),
            page: Page::default(),
            covers: Default::default(),
        };
        a.editor_snapshot(&data);
        a.restore_editor_backup();
        assert!(a.editor.reopen.is_none() && a.editor.backup.is_none());
        assert!(a.listing.filter.is_empty() && a.listing.view == View::Playlists);
    }

    #[test]
    fn music_window_blocks_editing_and_profile_changes() {
        let mut a = fixture();
        a.player_window_open = true;
        assert!(a.editor_target().is_none());
        a.start_service(&Context::default(), true);
        assert!(a.open && a.web_library && !a.service_active());
        a.player_window_open = false;
        assert_eq!(a.editor_target(), Some("PL_test123"));
    }

    #[test]
    fn cancellation_and_errors_do_not_replace_the_listing() {
        for code in [None, Some(1), Some(6), Some(7), Some(8), Some(9)] {
            let mut a = fixture();
            a.listing.filter = "keep".into();
            a.editor_result(&Context::default(), code);
            assert!(!a.editor.message.is_empty());
            assert_eq!(a.listing.filter, "keep");
            assert!(a.editor.reopen.is_none());
            a.reset();
            assert!(a.editor.message.is_empty());
        }
    }
}
