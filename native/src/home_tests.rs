//! Headless input and layout tests. No network jobs or user profile.
use super::*;
fn demo() -> Vec<Song> {
    (0..24)
        .map(|i| Song {
            id: format!("fixture_{i:03}"),
            title: format!("Track {i} — a long title for checking the narrow view"),
            artist: "Prism QA".into(),
            duration: "3:18".into(),
            ..Default::default()
        })
        .collect()
}
struct Rig {
    app: App,
    ctx: Context,
    clock: f64,
    size: Vec2,
}
impl Rig {
    fn new() -> Self {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        app.home.feed = demo();
        app.home.left_labels = true;
        app.home.open = true;
        app.home.fetched = true;
        app.music.toggle();
        Self {
            app,
            ctx,
            clock: 3.,
            size: vec2(1160., 740.),
        }
    }
    fn frame(&mut self, events: Vec<Event>) {
        self.clock += 0.04;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
            time: Some(self.clock),
            events,
            ..Default::default()
        };
        let output = self.ctx.run(input, |ctx| {
            CentralPanel::default()
                .frame(Frame::NONE)
                .show(ctx, |ui| self.app.browse(ui));
            if self.app.account.open {
                self.app.account.show(ctx, false)
            } else if self.app.home.dialog_open() {
                self.app.home_dialog(ctx)
            } else if self.app.settings {
                self.app.panel(ctx)
            } else if self.app.show_queue {
                self.app.queue(ctx)
            }
        });
        let prim = self.ctx.tessellate(output.shapes, output.pixels_per_point);
        assert!(!prim.is_empty());
        for item in prim {
            if let epaint::Primitive::Mesh(mesh) = item.primitive {
                assert!(mesh
                    .vertices
                    .iter()
                    .all(|v| v.pos.is_finite() && v.uv.is_finite()))
            }
        }
    }
    fn click(&mut self, pos: Pos2) {
        self.frame(vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            self.frame(vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }])
        }
    }
}
#[test]
fn browse_clicks_update_the_library() {
    let mut rig = Rig::new();
    rig.frame(vec![]);
    rig.click(pos2(50., 140.));
    assert_eq!(rig.app.home.page, Page::Explore);
    rig.clock += 2.;
    let x = 1160. - 1160. * 0.026 - 8. - 85.;
    rig.click(pos2(x, 195.));
    assert_eq!(rig.app.home.library.favorites.len(), 1);
    assert_eq!(rig.app.home.library.favorites[0].id, "fixture_000");
    rig.click(pos2(50., 215.));
    assert_eq!(rig.app.home.page, Page::Favorites);
    rig.clock += 2.;
    rig.click(pos2(x + 70., 150.));
    assert!(rig.app.home.dialog_open());
    assert!(!rig.app.home.loading);
}
#[test]
fn home_account_queue_and_privacy_controls() {
    let mut rig = Rig::new();
    rig.frame(vec![]);
    rig.click(pos2(1035., 36.));
    assert!(rig.app.account.open);
    rig.app.account.open = false;
    rig.frame(vec![]);
    rig.frame(vec![]);
    rig.click(pos2(1094., 701.));
    assert!(rig.app.show_queue);
    rig.app.show_queue = false;
    rig.frame(vec![]);
    rig.frame(vec![]);
    rig.click(pos2(43., 629.));
    assert!(rig.app.settings);
    rig.app.tab = 8;
    rig.frame(vec![]);
}
#[test]
fn layouts_at_minimum_and_wide_sizes() {
    let mut rig = Rig::new();
    rig.app.home.results = demo();
    rig.app.home.library.create("QA");
    rig.app.home.library.fill(0, &demo());
    for size in [
        vec2(760., 520.),
        vec2(940., 600.),
        vec2(1160., 740.),
        vec2(1920., 1080.),
    ] {
        rig.size = size;
        for page in [
            Page::Home,
            Page::Search,
            Page::Favorites,
            Page::Device,
            Page::History,
            Page::List(0),
            Page::Lists,
            Page::Explore,
        ] {
            rig.app.home.page = page;
            rig.frame(vec![]);
        }
    }
}
#[test]
fn late_workers_cannot_replace_current_track_or_search() {
    let mut r = Rig::new();
    let h = &mut r.app.home;
    h.search_id = 2;
    h.current = Some(demo().remove(0));
    h.cancel_play();
    h.sender.send(Update::Hits(1, Ok(demo()))).unwrap();
    h.sender
        .send(Update::Audio(
            0,
            Song::default(),
            Box::new(Err("stale".into())),
        ))
        .unwrap();
    h.sender
        .send(Update::Words(
            "other".into(),
            Some("[00:00]old".into()),
            false,
        ))
        .unwrap();
    r.app.home_updates(&r.ctx);
    assert!(r.app.home.results.is_empty());
    assert!(r.app.home.status.is_empty());
    assert!(r.app.home.retry.is_none());
}

#[test]
fn queued_clicks_while_preparing_are_bound_to_the_new_track() {
    let mut r = Rig::new();
    let h = &mut r.app.home;
    h.loading = true;
    for track in demo() {
        h.queue_after(track, false, &r.ctx)
    }
    h.queue_after(demo().remove(3), true, &r.ctx);
    assert!(matches!(&h.after[0],PendingTrack::Catalog(s) if s.id=="fixture_003"));
    assert!(matches!(&h.after[1],PendingTrack::Catalog(s) if s.id=="fixture_000"));
    for _ in 0..4 {
        for track in demo() {
            h.queue_after(track, false, &r.ctx)
        }
    }
    assert_eq!(h.after.len(), 100);
    h.cancel_play();
    assert!(h.after.is_empty() && !h.loading && h.queue_notice.is_none());
}
#[test]
fn scrollbar_reaches_last_item() {
    let mut rig = Rig::new();
    rig.app.home.page = Page::Explore;
    rig.frame(vec![]);
    rig.click(pos2(1129., 653.));
    assert!(rig.app.home.scroll > 950.);
    rig.click(pos2(1129., 167.));
    assert!(rig.app.home.scroll < 5.);
}

#[test]
fn typeahead_filters_late_responses_and_keeps_searches_in_memory() {
    let mut rig = Rig::new();
    let home = &mut rig.app.home;
    home.live_search = false;
    home.query = "se".into();
    home.remember_term();
    home.remember_term();
    home.query = "https://music.youtube.com/playlist?list=PL12345678".into();
    home.remember_term();
    assert_eq!(home.quick.recent, ["se"]);
    home.query = "sen".into();
    home.focus_search();
    home.quick.open = true;
    home.sender
        .send(Update::Suggest(
            0,
            "se".into(),
            catalog::Suggestions {
                songs: demo(),
                ..Default::default()
            },
        ))
        .unwrap();
    rig.frame(vec![]);
    rig.app.home_updates(&rig.ctx);
    assert!(rig.app.home.quick.picks.songs.is_empty());
    assert!(!rig.app.home.quick.busy);
    rig.frame(vec![Event::Key {
        key: Key::ArrowDown,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]);
    assert_eq!(rig.app.home.quick.cursor, Some(0));
    rig.frame(vec![Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]);
    assert!(!rig.app.home.quick.open);
}

#[test]
fn session_search_controls_clear_queries_without_touching_listening_history() {
    let mut rig = Rig::new();
    let h = &mut rig.app.home;
    h.live_search = false;
    h.library.recent.push(demo().remove(0));
    h.query = "test@example.com".into();
    h.remember_term();
    assert!(!h.has_recent_queries());
    h.query = "Track".into();
    h.remember_term();
    assert!(h.has_recent_queries());
    h.clear_recent_queries();
    h.remember_queries = false;
    h.remember_term();
    assert!(!h.has_recent_queries());
    assert_eq!(h.library.recent.len(), 1);
    h.focus_search();
    rig.frame(vec![]);
    assert!(!rig.app.home.quick.local.is_empty());
    rig.app.home.local_suggestions = false;
    rig.app.home.reset_suggestions();
    rig.frame(vec![]);
    assert!(rig.app.home.quick.local.is_empty());
    assert_eq!(rig.app.home.query, "Track");
}

#[test]
fn home_section_switches_hide_cards_but_leave_explore_and_history_intact() {
    let mut rig = Rig::new();
    let first = rig.app.home.feed[0].id.clone();
    let picks = Id::new(("prism", ("cover", 1usize, &first)));
    let history = Id::new(("prism", ("cover", 0usize, &first)));
    rig.frame(vec![]);
    assert!(rig.ctx.read_response(picks).is_some());
    rig.app.home.library.remember = true;
    rig.app
        .home
        .library
        .recent
        .push(rig.app.home.feed[0].clone());
    rig.app.home.show_picks = false;
    rig.frame(vec![]);
    rig.frame(vec![]);
    assert!(rig.ctx.read_response(picks).is_none());
    assert!(rig.ctx.read_response(history).is_some());
    rig.app.home.show_history = false;
    rig.frame(vec![]);
    rig.frame(vec![]);
    assert!(rig.ctx.read_response(history).is_none());
    rig.click(pos2(33., 140.));
    assert_eq!(rig.app.home.page, Page::Explore);
    assert_eq!(rig.app.home.items().len(), 24);
    assert_eq!(rig.app.home.library.recent.len(), 1);
}
#[test]
fn settings_nav_survives_resize() {
    let mut rig = Rig::new();
    rig.app.settings = true;
    for size in [vec2(760., 520.), vec2(1160., 740.), vec2(1680., 920.)] {
        rig.size = size;
        for tab in 0..12 {
            rig.app.tab = tab;
            rig.frame(vec![])
        }
    }
}

#[test]
fn navigation_keeps_results_position_and_discards_late_hits() {
    let mut r = Rig::new();
    let h = &mut r.app.home;
    h.scroll = 77.;
    h.rail_pos[1] = 8;
    h.go(Page::Search, &r.ctx);
    h.submitted = "old".into();
    h.results = demo();
    h.heading = "QA".into();
    h.scroll = 91.;
    h.go(Page::Search, &r.ctx);
    h.searching = true;
    let id = h.search_id;
    h.travel(&r.ctx, false);
    h.sender.send(Update::Hits(id, Ok(vec![]))).unwrap();
    r.app.home_updates(&r.ctx);
    let h = &mut r.app.home;
    assert_eq!(h.results.len(), 24);
    assert_eq!(h.query, "old");
    assert_eq!(h.heading, "QA");
    assert_eq!(h.scroll, 91.);
    h.travel(&r.ctx, false);
    assert_eq!(h.page, Page::Home);
    assert_eq!(h.rail_pos[1], 8);
    assert_eq!(h.scroll, 77.);
    h.travel(&r.ctx, true);
    assert_eq!(h.results.len(), 24);
    h.travel(&r.ctx, false);
    h.go(Page::History, &r.ctx);
    assert!(h.forward.is_empty());
    for _ in 0..28 {
        h.go(Page::Home, &r.ctx);
        h.go(Page::History, &r.ctx)
    }
    assert_eq!(h.back.len(), 16);
}
#[test]
fn manual_lookup_only_changes_matching_empty_track_and_preserves_opt_out() {
    let mut r = Rig::new();
    r.app.music.cues.clear();
    r.app.home.current = Some(demo().remove(0));
    let tx = r.app.home.sender.clone();
    for (manual, title) in [(false, "disabled"), (true, "first"), (true, "second")] {
        tx.send(Update::Words(
            "fixture_000".into(),
            Some(format!("[00:01]{title}")),
            manual,
        ))
        .unwrap();
        r.app.home_updates(&r.ctx);
        assert!(!r.app.home.request_words);
        if !manual {
            assert!(r.app.music.cues.is_empty());
        } else {
            assert_eq!(sidecar::text(&r.app.music.cues[0]), "first");
        }
    }
}
#[test]
fn cached_art_is_reused_for_studio_background() {
    let mut r = Rig::new();
    let song = demo().remove(0);
    let cover = image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(
        8,
        8,
        image::Rgb([200, 30, 90]),
    ));
    let colors = App::cover_colors(&cover);
    r.app
        .home
        .sender
        .send(Update::Cover(song.id.clone(), Some(cover)))
        .unwrap();
    r.app.home_updates(&r.ctx);
    r.app.online_changed(&r.ctx, song);
    assert_eq!(r.app.colors, colors);
}

#[test]
fn mixed_artist_and_song_prefixes_support_turkish_capitals() {
    let s = Song {
        title: "Işık Yolu".into(),
        artist: "İdil".into(),
        ..Default::default()
    };
    assert!(browse::local_match(&s, "idil ış"));
    assert!(browse::local_match(&s, "yol İd"));
    assert!(!browse::local_match(&s, "another"));
}

#[test]
fn sign_in_and_account_buttons_are_separate_from_catalog() {
    for classic in [true, false] {
        for x in [1016., 1088.] {
            let mut rig = Rig::new();
            rig.app.legacy = classic;
            rig.frame(vec![]);
            rig.click(pos2(x, 36.));
            assert!(rig.app.account.open);
            assert!(!rig.app.account.connected());
            assert!(!rig.app.home.loading);
            assert!(rig.app.home.open);
        }
    }
}

#[test]
fn filtering_and_sorting_controls_play_all_without_reordering_storage() {
    let mut rig = Rig::new();
    let h = &mut rig.app.home;
    h.page = Page::Favorites;
    h.library.favorites = demo();
    h.library.favorites[0].title = "Zeta".into();
    h.library.favorites[1].title = "Alpha".into();
    h.library.favorites[1].artist = "Test Trio".into();
    h.filter = Filter {
        open: true,
        text: "prism".into(),
        order: SortOrder::Title,
    };
    h.continue_list = true;
    let list = h.filtered_items();
    assert_eq!(list.len(), 23);
    assert_eq!(list.last().unwrap().title, "Zeta");
    assert_eq!(h.following(list[0]).len(), 22);
    assert_eq!(h.library.favorites[0].title, "Zeta");
    h.go(Page::Home, &rig.ctx);
    assert!(!h.filter.open);
    h.travel(&rig.ctx, false);
    assert_eq!(h.filter.text, "prism");
    rig.size = vec2(760., 520.);
    rig.frame(vec![]);
}

#[test]
fn failed_track_keeps_pending_songs_until_dismissed() {
    let mut r = Rig::new();
    let h = &mut r.app.home;
    h.loading = true;
    let mut batch = demo();
    let first = batch.remove(0);
    h.after = batch.into_iter().map(PendingTrack::Catalog).collect();
    h.sender
        .send(Update::Audio(
            h.play_id,
            first.clone(),
            Box::new(Err("offline".into())),
        ))
        .unwrap();
    r.app.home_updates(&r.ctx);
    assert_eq!(r.app.home.retry.as_ref().unwrap().id, first.id);
    assert_eq!(r.app.home.after.len(), 23);
    r.app.home.cancel_play();
    assert!(r.app.home.retry.is_none() && r.app.home.after.is_empty());
}

#[test]
fn microphone_toggles_in_place_without_losing_page_or_position() {
    for size in [vec2(760., 520.), vec2(1160., 740.), vec2(1680., 920.)] {
        let mut r = Rig::new();
        r.size = size;
        r.app.home.page = Page::Explore;
        r.app.music.seek(7.);
        r.frame(vec![]);
        let mic = pos2(size.x - 106., size.y - 39.);
        r.click(mic);
        assert!(r.app.home.open && r.app.home.inline_lyrics);
        for _ in 0..12 {
            r.frame(vec![]);
        }
        r.click(mic);
        assert!(r.app.home.open && !r.app.home.inline_lyrics);
        assert_eq!(r.app.home.page, Page::Explore);
        assert!((r.app.music.time() - 7.).abs() < 0.1);
    }
}

#[test]
fn inline_lyrics_hides_navigation_and_restores_the_expanded_menu() {
    let explore = Id::new(("prism", ("side", "explore")));
    for size in [vec2(760., 520.), vec2(1680., 920.)] {
        let mut r = Rig::new();
        r.size = size;
        r.frame(vec![]);
        let before = r.ctx.read_response(explore).unwrap().rect;
        assert_eq!(before.width() > 100., size.x > 925.);
        let mic = pos2(size.x - 106., size.y - 39.);
        r.click(mic);
        for _ in 0..12 {
            r.frame(vec![]);
        }
        assert!(r.ctx.read_response(explore).is_none());
        r.click(before.center());
        r.click(pos2(33., 36.)); // The logo normally collapses the wide menu.
        assert!(r.app.home.inline_lyrics && r.app.home.left_labels);
        assert_eq!(r.app.home.page, Page::Home);

        r.click(mic);
        for _ in 0..12 {
            r.frame(vec![]);
        }
        assert!(!r.app.home.inline_lyrics && r.app.home.left_labels);
        assert_eq!(r.ctx.read_response(explore).unwrap().rect, before);
        r.click(before.center());
        assert_eq!(r.app.home.page, Page::Explore);
    }
}

#[test]
fn inline_lyrics_reduced_motion_opens_immediately_and_escape_returns_to_browse() {
    let pane = Id::new("lyrics-shield");
    for size in [vec2(760., 520.), vec2(1680., 920.)] {
        let mut r = Rig::new();
        r.size = size;
        r.app.home.reduce_motion = true;
        r.frame(vec![]);
        r.click(pos2(33., 140.));
        assert_eq!(r.app.home.page, Page::Explore);
        r.click(pos2(size.x - 106., size.y - 39.));
        // The dock processes the click after painting the current page.
        r.frame(vec![]);
        let first = r.ctx.read_response(pane).unwrap().rect;
        assert!(r.app.home.inline_lyrics);
        assert!(first.contains(pos2(33., 97.)));
        for _ in 0..3 {
            r.frame(vec![]);
            assert_eq!(r.ctx.read_response(pane).unwrap().rect, first);
        }

        for pressed in [true, false] {
            r.frame(vec![Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            }]);
        }
        assert!(r.app.home.open && !r.app.home.inline_lyrics);
        assert_eq!(r.app.home.page, Page::Explore);
        assert!(r.ctx.read_response(pane).is_none());
        r.click(pos2(33., 97.));
        assert_eq!(r.app.home.page, Page::Home);
    }
}

#[test]
fn inline_lyrics_gear_opens_clean_lyrics_settings_and_returns_to_the_pane() {
    for size in [vec2(760., 520.), vec2(1680., 920.)] {
        let mut r = Rig::new();
        r.size = size;
        r.app.home.reduce_motion = true;
        r.app.tab = 8;
        r.app.query = "LRCLIB".into();
        r.frame(vec![]);
        r.click(pos2(size.x - 106., size.y - 39.));
        r.frame(vec![]);
        let pane = Id::new("lyrics-shield");
        let bounds = r.ctx.read_response(pane).unwrap().rect;
        // browse::icon keys the response by glyph and integer center coordinates.
        let at = bounds.right_top() + vec2(-27., 27.);
        let gear = Id::new(("prism", ("settings", at.y as i32, at.x as i32)));
        let button = r.ctx.read_response(gear).unwrap().rect;
        r.click(button.center());
        assert!(r.app.settings && r.app.home.inline_lyrics);
        assert_eq!(r.app.tab, 0);
        assert!(r.app.query.is_empty());

        // Let the modal finish measuring before locating its close button.
        r.frame(vec![]);
        r.frame(vec![]);
        let close = r.ctx.read_response(Id::new("close-settings")).unwrap();
        r.click(close.rect.center());
        r.frame(vec![]);
        assert!(!r.app.settings);
        assert!(r.app.home.open && r.app.home.inline_lyrics);
        assert_eq!(r.ctx.read_response(pane).unwrap().rect, bounds);
        assert_eq!(r.ctx.read_response(gear).unwrap().rect, button);
    }
}

#[test]
fn inline_lyrics_notice_keeps_navigation_hidden_and_microphone_usable() {
    let sidebar = Id::new(("prism", ("side", "settings")));
    for size in [vec2(760., 520.), vec2(1680., 920.)] {
        let mut r = Rig::new();
        r.size = size;
        r.app.home.reduce_motion = true;
        r.app.home.queue_notice = Some(("Queued".into(), r.clock + 5.));
        r.frame(vec![]);
        let nav = r.ctx.read_response(sidebar).unwrap().rect;
        let mic = pos2(size.x - 106., size.y - 39.);
        r.click(mic);
        r.app.style.browse = Some((0, r.clock + 5.));
        r.frame(vec![]);
        r.frame(vec![]);
        assert!(r.app.home.inline_lyrics);
        assert!(r.ctx.read_response(sidebar).is_none());
        let follow = r.ctx.read_response(Id::new(t("Takibe dön"))).unwrap();
        let dismiss = r.ctx.read_response(Id::new("×")).unwrap();
        assert!(follow.rect.bottom() < dismiss.rect.top());
        r.click(nav.center());
        assert!(!r.app.settings && r.app.home.inline_lyrics);
        r.click(mic);
        r.frame(vec![]);
        assert!(!r.app.home.inline_lyrics);
        assert!(r.app.home.queue_notice.is_some());
        assert_eq!(r.ctx.read_response(sidebar).unwrap().rect, nav);
    }
}

#[test]
fn inline_lyrics_reverses_in_motion_and_does_not_change_the_browse_stack() {
    let mut rig = Rig::new();
    rig.app.home.go(Page::Explore, &rig.ctx);
    let entries = rig.app.home.back.len();
    let mic = pos2(rig.size.x - 106., rig.size.y - 39.);
    let id = Id::new("lyrics-shield");
    rig.frame(vec![]);
    rig.click(mic);
    rig.frame(vec![]);
    assert!(rig.app.home.inline_lyrics && rig.ctx.read_response(id).is_some());
    rig.click(mic);
    for _ in 0..15 {
        rig.frame(vec![]);
    }
    assert!(!rig.app.home.inline_lyrics && rig.ctx.read_response(id).is_none());
    rig.click(mic);
    for _ in 0..15 {
        rig.frame(vec![]);
    }
    let back_x =
        (rig.size.x * 0.167).clamp(177., 215.) + (rig.size.x * 0.026).clamp(20., 44.) + 14.;
    rig.click(pos2(back_x, 36.));
    assert!(!rig.app.home.inline_lyrics && rig.app.home.open);
    assert_eq!(rig.app.home.back.len(), entries);
    assert_eq!(rig.app.home.page, Page::Explore);
}

#[test]
fn private_account_tracks_do_not_enter_history_or_automatic_lyrics() {
    let mut r = Rig::new();
    r.app.home.library.remember = true;
    r.app.home.request_words = true;
    let song = Song {
        from_account: true,
        ..demo().remove(0)
    };
    r.app.music.cues.clear();
    r.app.online_changed(&r.ctx, song);
    assert!(r.app.home.library.recent.is_empty());
    assert!(!r.app.home.words_loading);
}
#[test]
fn account_selection_uses_selected_local_file_and_preserves_batch_order() {
    let mut r = Rig::new();
    let mut songs = demo();
    let path = std::env::temp_dir().join("prism-missing-track-test.mp3");
    r.app
        .home
        .file_links
        .insert(songs[0].id.clone(), path.clone());
    let first = songs[0].id.clone();
    songs[0].from_account = true;
    r.app.account.open = true;
    r.app
        .account_selection(&r.ctx, account::Action::PlayMany(songs));
    assert!(r.app.home.open && !r.app.account.open);
    let Update::Local(id, song, file) = r.app.home.rx.try_recv().unwrap() else {
        panic!("network path taken")
    };
    assert_eq!(id, r.app.home.play_id);
    assert_eq!(song.id, first);
    assert_eq!(file, path);
    assert_eq!(r.app.home.after.len(), 23);
    assert!(matches!(&r.app.home.after[0],PendingTrack::Catalog(s) if s.id=="fixture_001"));
}

#[test]
fn command_modal_takes_input_and_enters_settings_locally() {
    let mut r = Rig::new();
    r.app.home.focus_search();
    r.frame(vec![]);
    r.app.home.open_commands();
    r.frame(vec![]);
    r.frame(vec![Event::Text("EQ".into())]);
    r.frame(vec![Event::Key {
        key: Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]);
    assert!(r.app.settings && !r.app.home.dialog_open());
    assert_eq!(r.app.tab, 5);
    assert!(!r.app.home.quick.open && !r.app.home.searching && r.app.home.query.is_empty());
}

#[test]
fn mixed_queue_is_preserved_on_missing_file_retry_until_cancel() {
    let mut r = Rig::new();
    let song = demo().remove(0);
    let path = std::env::temp_dir().join("prism-missing-track-test.mp3");
    r.app.home.file_links.insert(song.id.clone(), path.clone());
    r.app.home.play(&r.ctx, song.clone());
    r.app
        .select_local(&r.ctx, device::Selection::Queue(path.clone()));
    r.app.home.queue_after(demo().remove(1), true, &r.ctx);
    r.app.home_updates(&r.ctx);
    assert!(r.app.home.retry.is_some() && !r.app.home.loading);
    r.app.home.retry_play(&r.ctx, song);
    assert!(matches!(&r.app.home.after[0],PendingTrack::Catalog(s) if s.id=="fixture_001"));
    assert!(matches!(&r.app.home.after[1],PendingTrack::Local(p) if *p==path));
    r.app.home.cancel_play();
    r.app.home_updates(&r.ctx);
    assert!(r.app.home.retry.is_none() && r.app.home.after.is_empty());
}

#[test]
#[ignore = "Public music playback through Home, muted, no account or local music"]
fn public_music_from_search() {
    use std::time::{Duration, Instant};
    let mut r = Rig::new();
    r.app.music.volume(0.);
    r.app.home.request_words = false;
    let hits = catalog::search_for("Kevin MacLeod Carefree", "en").expect("catalog search");
    let picked = hits
        .iter()
        .find(|s| {
            s.title.eq_ignore_ascii_case("Carefree")
                && s.artist.to_lowercase().contains("kevin macleod")
        })
        .expect("original artist match")
        .clone();
    println!(
        "Public catalog match: {} / {} ({}) id={}",
        picked.title, picked.artist, picked.duration, picked.id
    );
    let start = Instant::now();
    r.app.home.play(&r.ctx, picked.clone());
    while r.app.home.loading {
        r.app.home_updates(&r.ctx);
        assert!(start.elapsed().as_secs() < 40);
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(r.app.home.retry.is_none(), "{}", r.app.home.status);
    assert_eq!(r.app.home.current.as_ref().unwrap().id, picked.id);
    assert!(!r.app.music.preview() && r.app.music.duration > 45.);
    println!(
        "Home start {:.2}s, duration {:.2}s",
        start.elapsed().as_secs_f32(),
        r.app.music.duration
    );
    r.app.music.wave_enabled(true);
    let mut last = 0.;
    let mut moved = Instant::now();
    let mut mark = 10.;
    let full = std::env::var_os("PRISM_QA_FULL").is_some();
    loop {
        let p = &mut r.app.music;
        let _ = p.tick();
        let t = p.time();
        if t > last {
            last = t;
            moved = Instant::now();
        }
        assert!(
            p.error.is_empty() && moved.elapsed().as_secs() < 14,
            "{} at {t}",
            p.error
        );
        if t >= mark {
            let bins = p.peaks.iter().filter(|&&v| v > 0.001).count();
            println!("Sound check at {t:.2}s, bins with signal: {bins}");
            assert!(bins > 0);
            if !full && mark == 10. {
                p.seek(p.duration - 12.);
            }
            mark = t + 30.;
        }
        if t >= p.duration - 0.35 {
            println!(
                "Reached last segment at {t:.2}s in {:.2}s",
                start.elapsed().as_secs_f32()
            );
            if full {
                assert!(start.elapsed().as_secs_f32() > p.duration - 2.);
            }
            break;
        }
        assert!(start.elapsed().as_secs_f32() < p.duration + 65.);
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn dock_seeks_by_preference_and_ignores_modal_input() {
    let mut rig = Rig::new();
    rig.app.home.inline_lyrics = true;
    rig.app.home.reduce_motion = true;
    rig.app.features.seek_step = 2.;
    rig.app.music.seek(1.);
    rig.frame(vec![]);
    let key = |pressed| Event::Key {
        key: Key::ArrowRight,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    rig.frame(vec![key(true)]);
    rig.frame(vec![key(false)]);
    assert!((rig.app.music.time() - 3.).abs() < 0.01);
    rig.frame(vec![Event::PointerMoved(pos2(918., 662.))]);
    let volume = rig.app.music.volume;
    rig.frame(vec![Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0., 16.),
        modifiers: Modifiers::NONE,
    }]);
    assert!((rig.app.music.time() - 5.).abs() < 0.01);
    assert_eq!(rig.app.music.volume, volume);
    rig.app.settings = true;
    rig.frame(vec![key(true)]);
    assert!((rig.app.music.time() - 5.).abs() < 0.01);
}
#[test]
fn personal_home_sections_render_and_survive_account_reset() {
    let mut rig = Rig::new();
    let mut sample = demo();
    for song in &mut sample {
        song.from_account = true;
    }
    rig.app.account.profile.picks = sample.clone();
    rig.app.account.profile.likes = sample.clone();
    rig.app.account.profile.history = sample;
    rig.app.account.profile.lists = vec![("PL_fixture".into(), "Example".into())];
    rig.app.home.library.remember = true;
    rig.app.home.library.recent.push(demo().remove(0));
    rig.app.home.library.favorites.push(demo().remove(1));
    for size in [vec2(760., 520.), vec2(1160., 740.), vec2(1680., 920.)] {
        rig.size = size;
        rig.frame(vec![]);
        rig.app.home.scroll = 500.;
        rig.frame(vec![]);
    }
    rig.app.account = Default::default();
    rig.frame(vec![]);
    assert_eq!(rig.app.home.library.favorites.len(), 1);
    assert_eq!(rig.app.home.library.recent.len(), 1);
}

#[test]
fn denied_audio_offers_service_and_can_skip_without_dropping_queue() {
    let mut rig = Rig::new();
    let songs = demo();
    let h = &mut rig.app.home;
    h.after = vec![
        PendingTrack::Local("no-file-here.wav".into()),
        PendingTrack::Catalog(songs[1].clone()),
        PendingTrack::Catalog(songs[2].clone()),
    ];
    h.file_links
        .insert(songs[1].id.clone(), "missing-file.wav".into());
    h.sender
        .send(Update::Audio(
            h.play_id,
            songs[0].clone(),
            Box::new(Err(catalog::Failure::Service("HTTP 403".into()))),
        ))
        .unwrap();
    rig.app.home_updates(&rig.ctx);
    assert!(rig.app.home.offer_service && !rig.app.home.service_open());
    rig.app.skip_unavailable(&rig.ctx);
    assert!(!rig.app.home.offer_service);
    rig.app.home_updates(&rig.ctx);
    assert_eq!(rig.app.home.retry.as_ref().unwrap().id, songs[1].id);
    assert_eq!(rig.app.home.after.len(), 1);
}

#[test]
fn cover_volume_gestures_are_reversible_and_optional() {
    let mut r = Rig::new();
    r.app.music.volume(0.4);
    r.frame(vec![]);
    let pos = pos2(47., 701.);
    r.frame(vec![Event::PointerMoved(pos)]);
    let wheel = || Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0., 20.),
        modifiers: Modifiers::NONE,
    };
    r.frame(vec![wheel()]);
    assert!(r.app.music.volume > 0.4);
    r.app.features.dock.reverse_wheel = true;
    r.frame(vec![wheel()]);
    assert!((r.app.music.volume - 0.4).abs() < 0.001);
    r.app.features.dock.cover_wheel = false;
    r.frame(vec![wheel()]);
    assert!((r.app.music.volume - 0.4).abs() < 0.001);
    r.frame(vec![Event::PointerButton {
        pos,
        button: PointerButton::Middle,
        pressed: true,
        modifiers: Modifiers::NONE,
    }]);
    assert_eq!(r.app.music.volume, 0.);
    assert!(r.app.home.open);
}

#[test]
fn compact_controls_keep_position_when_next_is_empty() {
    let mut r = Rig::new();
    r.app.music.seek(10.);
    r.app.features.dock.mini_tint = Some([250, 100, 180]);
    let mut frame = |events| {
        let _ = r.ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(440., 148.))),
                events,
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default()
                    .frame(Frame::NONE)
                    .show(ctx, |ui| r.app.compact(ui));
            },
        );
        r.app.music.time()
    };
    frame(vec![]);
    for (x, t) in [(274., 10.), (166., 0.)] {
        let pos = pos2(x, 126.);
        frame(vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            let current = frame(vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }]);
            if !pressed {
                assert!((current - t).abs() < 0.01);
            }
        }
    }
}

#[test]
fn mini_queue_scroll_does_not_change_volume() {
    let mut r = Rig::new();
    r.app.mini_queue = true;
    let at = pos2(150., 55.);
    let volume = r.app.music.volume;
    for events in [
        vec![Event::PointerMoved(at)],
        vec![Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0., -23.),
            modifiers: Modifiers::NONE,
        }],
        vec![Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    ] {
        let _ = r.ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(440., 148.))),
                events,
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default()
                    .frame(Frame::NONE)
                    .show(ctx, |ui| r.app.compact(ui));
            },
        );
    }
    assert_eq!(r.app.music.volume, volume);
    assert!(!r.app.mini_queue);
}

fn key_press(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}
#[test]
fn compact_search_arrows_scroll_and_enter_selects_the_local_track() {
    let mut r = Rig::new();
    r.size = vec2(760., 520.);
    r.app.home.live_search = false;
    r.app.home.local_suggestions = true;
    r.app.home.query = "Track".into();
    for song in &r.app.home.feed {
        r.app
            .home
            .file_links
            .insert(song.id.clone(), "mock-local.wav".into());
    }
    r.app.home.focus_search();
    r.frame(vec![]);
    r.frame(vec![key_press(Key::ArrowUp)]);
    assert_eq!(r.app.home.quick.cursor, Some(5));
    r.frame(vec![key_press(Key::ArrowDown)]);
    assert_eq!(r.app.home.quick.cursor, Some(0));
    r.frame(vec![key_press(Key::ArrowDown)]);
    assert_eq!(r.app.home.quick.cursor, Some(1));
    r.frame(vec![key_press(Key::Enter)]);
    assert!(!r.app.home.quick.open && r.app.home.loading);
    assert!(
        matches!(r.app.home.rx.try_recv(),Ok(Update::Local(_,song,_)) if song.id=="fixture_000")
    );
}

#[test]
fn inline_scroll_return_and_click_seek_across_window_sizes() {
    for size in [vec2(760., 520.), vec2(1680., 920.)] {
        let mut r = Rig::new();
        r.size = size;
        r.app.home.reduce_motion = true;
        r.app.home.inline_lyrics = true;
        r.app.style.age = 2.;
        r.app.music.seek(0.);
        r.frame(vec![]);
        let pos = pos2(size.x * 0.7, size.y * 0.45);
        let wheel = || {
            vec![
                Event::PointerMoved(pos),
                Event::MouseWheel {
                    unit: MouseWheelUnit::Point,
                    delta: vec2(0., -52.),
                    modifiers: Modifiers::NONE,
                },
            ]
        };
        r.frame(wheel());
        let index = r.app.style.browse.unwrap().0;
        let time = r.app.music.cues[index].at;
        assert!(time > 0. && r.app.music.time() < 0.05);
        r.frame(vec![]); // read_response returns the previous frame geometry.
        let line = r.ctx.read_response(Id::new(("line", index))).unwrap().rect;
        r.click(line.center());
        assert!(r.app.style.browse.is_none());
        assert!(
            (r.app.music.time() - time).abs() < 0.05,
            "expected {index}@{time}, actual {}, duration {} running {} at {size:?} line {line:?}",
            r.app.music.time(),
            r.app.music.duration,
            r.app.music.running()
        );
        r.frame(wheel());
        assert!(r.app.style.browse.is_some());
        r.click(pos2(
            (size.x * 0.46 + size.x - (size.x * 0.04).max(50.)) * 0.5,
            size.y - 78. - 27.,
        ));
        assert!(r.app.style.browse.is_none());
        assert!(
            (r.app.music.time() - time).abs() < 0.05,
            "expected {index}@{time}, actual {}, duration {} running {} at {size:?} line {line:?}",
            r.app.music.time(),
            r.app.music.duration,
            r.app.music.running()
        );
        r.frame(wheel());
        r.clock += 26.;
        r.frame(vec![]);
        assert!(r.app.style.browse.is_none());
    }
}

#[test]
fn sound_card_keeps_the_dock_and_lyrics_accessible() {
    for size in [vec2(760., 520.), vec2(1680., 920.)] {
        let mut r = Rig::new();
        r.size = size;
        r.app.home.reduce_motion = true;
        r.app.home.inline_lyrics = true;
        r.frame(vec![]);
        let fx = pos2(size.x - 146., size.y - 39.);
        r.click(fx);
        r.frame(vec![]);
        r.frame(vec![]);
        assert!(r.app.sound_open && r.app.home.inline_lyrics);
        let rect = r
            .ctx
            .memory(|m| m.area_rect(Id::new("prism-sound")))
            .unwrap();
        assert!(rect.top() > 0. && rect.bottom() < size.y - 78.);
        for (i, point) in [
            vec2(70., 28.),
            vec2(210., 28.),
            vec2(70., 64.),
            vec2(210., 64.),
        ]
        .into_iter()
        .enumerate()
        {
            r.click(rect.min + point);
            assert_eq!(r.app.music.sound, crate::sound::Sound::preset(i));
        }
        r.click(rect.min + vec2(200., 165.));
        assert!(r.app.music.sound.semitones > 0);
        r.click(rect.min + vec2(216., 281.));
        assert_eq!(r.app.music.sound.room, 2);
        r.click(rect.center_bottom() - vec2(0., 30.));
        assert_eq!(r.app.music.sound, crate::sound::Sound::default());
        r.frame(vec![key_press(Key::Escape)]);
        assert!(!r.app.sound_open && r.app.home.inline_lyrics);
        r.click(pos2(size.x - 106., size.y - 39.));
        assert!(!r.app.home.inline_lyrics);
    }
}

#[test]
fn loop_click_is_immediate_quiet_and_does_not_hit_volume() {
    for size in [
        vec2(760., 520.),
        vec2(864., 520.),
        vec2(1160., 740.),
        vec2(1680., 920.),
    ] {
        let mut r = Rig::new();
        r.size = size;
        r.app.home.reduce_motion = true;
        r.app.home.inline_lyrics = true;
        r.app.music.repeat = false;
        let volume = r.app.music.volume;
        r.frame(vec![]);
        let at = pos2(
            size.x / 2. + if size.x < 866. { 96. } else { 104. },
            size.y - 39.,
        );
        r.click(at);
        assert!(r.app.music.repeat);
        assert!(r.app.home.queue_notice.is_none());
        assert_eq!(r.app.music.volume, volume);
        r.click(at);
        assert!(!r.app.music.repeat);
        assert!(r.app.home.queue_notice.is_none());
        r.app.ab = [Some(2.), Some(3.)];
        r.click(at);
        assert_eq!(r.app.ab, [None, None]);
        assert!(!r.app.music.repeat);
        assert!(r.app.home.inline_lyrics && !r.app.sound_open);
    }
}
