use super::*;
use crate::features::Launch;
use serde_json::{json, Value};
impl App {
    fn restore_controls(&mut self, data: &Value, ctx: &Context) {
        self.music.restore_sound(data);
        self.music.smart_loudness = data["smart_loudness"].as_bool().unwrap_or(false);
        self.music.pause_on_mute = data["pause_on_mute"].as_bool().unwrap_or(false);
        self.home.keep_shuffle = data["keep_shuffle"].as_bool().unwrap_or(false);
        self.home.shuffle_lists =
            self.home.keep_shuffle && data["shuffle_lists"].as_bool().unwrap_or(false);
        self.home.flat_home = data["flat_home"].as_bool().unwrap_or(false);
        self.home.flat_player = data["flat_player"].as_bool().unwrap_or(false);
        self.home.show_personal = data["show_personal"].as_bool().unwrap_or(true);
        self.home.show_account_likes = data["show_account_likes"].as_bool().unwrap_or(true);
        self.home.show_account_history = data["show_account_history"].as_bool().unwrap_or(true);
        self.music.keep_repeat = data["keep_repeat"].as_bool().unwrap_or(false);
        if self.music.keep_repeat {
            self.music.repeat = data["retained_repeat"].as_bool().unwrap_or(false);
        }
        self.features.dock = serde_json::from_value(data["dock"].clone()).unwrap_or_default();
        self.features.menus = serde_json::from_value(data["menus"].clone()).unwrap_or_default();
        self.features.menus.normalize();
        self.features.dock.thickness = self.features.dock.thickness.clamp(2, 8);
        self.features.launch =
            serde_json::from_value(data["launch_view"].clone()).unwrap_or_default();
        self.features.saved_look = serde_json::from_value(data["saved_lyric_look"].clone()).ok();
        self.features.seek_step = data["seek_seconds"].as_u64().unwrap_or(5).clamp(1, 60) as f32;
        self.features.start_limit = data["start_volume_limit"]
            .as_u64()
            .map(|n| n.min(100) as u8);
        if let Some(limit) = self.features.start_limit {
            let ceiling = limit as f32 / 100.;
            self.music.volume(self.music.volume.min(ceiling));
            // A restored mute has no in-session volume to return to. Do not
            // jump straight to 50% on the first unmute with a lower ceiling.
            if ceiling > 0. {
                self.home.last_volume = self.home.last_volume.min(ceiling);
            }
        }
        self.desktop.global = cfg!(windows) && data["global_shortcuts"].as_bool().unwrap_or(false);
        // --studio explicitly sets home.open to false before restore.
        if self.home.open {
            match self.features.launch {
                Launch::Home => {}
                Launch::Favorites => self.home.library_start(false),
                Launch::Playlists => self.home.library_start(true),
                Launch::Search => self.home.focus_search(),
                Launch::Device => self.home.device_page(ctx),
                Launch::Lyrics => self.home.inline_lyrics = true,
                Launch::Studio => self.home.open = false,
                Launch::Commands => self.home.open_commands(),
            }
        }
    }
    fn control_values(&self) -> Value {
        json!({
            "launch_view": self.features.launch,
            "playback_rate":self.music.profiles.general.rate,
            "sound_profiles":self.music.profiles,
            "smart_loudness":self.music.smart_loudness,
            "pause_on_mute": self.music.pause_on_mute,
            "keep_repeat":self.music.keep_repeat,
            "keep_shuffle":self.home.keep_shuffle,
            "shuffle_lists":self.home.keep_shuffle && self.home.shuffle_lists,
            "flat_home":self.home.flat_home,
            "flat_player":self.home.flat_player,
            "show_personal":self.home.show_personal,
            "show_account_likes":self.home.show_account_likes,
            "show_account_history":self.home.show_account_history,
            "retained_repeat":self.music.keep_repeat && self.music.repeat,
            "dock": self.features.dock,
            "menus": self.features.menus,
            "saved_lyric_look": self.features.saved_look,
            "seek_seconds": self.features.seek_step as u32,
            "start_volume_limit": self.features.start_limit,
            "global_shortcuts": self.desktop.global,
        })
    }
    pub fn restore(mut self, ctx: &Context) -> Self {
        let data = match library::read::<serde_json::Map<String, Value>>("preferences.json") {
            Ok(fields) => Value::Object(fields),
            Err(_) => {
                self.home.auto_feed = false;
                self.home.status = both(
                    "Ayarlar okunamadı. Kayıtlı dosya korunuyor.",
                    "Could not read preferences. Existing file preserved.",
                )
                .into();
                return self;
            }
        };
        macro_rules! flag {
            ($k:literal,$v:expr) => {
                if let Some(x) = data[$k].as_bool() {
                    $v = x
                }
            };
        }
        macro_rules! num {
            ($k:literal,$v:expr,$min:expr,$max:expr) => {
                if let Some(x) = data[$k].as_f64() {
                    $v = (x as f32).clamp($min, $max)
                }
            };
        }
        self.moments = serde_json::from_value(data["moments"].clone()).unwrap_or_default();
        self.moments.clean();
        self.language = data["ui_language"]
            .as_str()
            .filter(|s| crate::i18n::LANGS.iter().any(|row| row[0] == *s))
            .unwrap_or("auto")
            .to_string();
        if self.language != "auto" {
            i18n::choose(&self.language);
            set_fonts(ctx)
        }
        flag!("lookup", self.home.request_words);
        flag!("start_feed", self.home.auto_feed);
        flag!("moods", self.home.moods);
        flag!("gallery_home", self.home.gallery_enabled);
        flag!("home_double", self.home.double_rows);
        flag!("home_artists", self.home.show_artists);
        flag!("home_saved", self.home.show_saved);
        flag!("home_history", self.home.show_history);
        flag!("home_picks", self.home.show_picks);
        flag!("remember_queries", self.home.remember_queries);
        flag!("local_suggestions", self.home.local_suggestions);
        num!("home_size", self.home.tile_size, 124., 224.);
        flag!("live_search", self.home.live_search);
        flag!("shelves", self.home.shelves_enabled);
        flag!("nav_labels", self.home.left_labels);
        flag!("continue_list", self.home.continue_list);

        flag!("reduce_motion", self.home.reduce_motion);
        flag!("remember", self.remember);
        flag!("remember_library", self.device.remember);
        if self.device.remember {
            if let Some(bindings) = data["file_links"].as_object() {
                for (id, raw) in bindings.iter().take(500) {
                    if let Some(path) = raw.as_str().map(std::path::PathBuf::from) {
                        if catalog::valid(id) && device::supported(&path) {
                            self.home.file_links.insert(id.clone(), path);
                        }
                    }
                }
            }
            if let Some(files) = data["local_paths"].as_array() {
                let paths = files
                    .iter()
                    .take(500)
                    .filter_map(Value::as_str)
                    .map(std::path::PathBuf::from)
                    .collect::<Vec<_>>();
                self.device.add(&paths, ctx);
            }
        }
        flag!("center", self.style.center);
        flag!("karaoke", self.style.karaoke);
        flag!("soft_lines", self.style.soft);
        flag!("duet_color", self.style.duet);
        flag!("immersive", self.style.immersive);
        num!("line_spacing", self.style.spacing, 1.65, 2.8);
        num!("line_anchor", self.style.anchor, 0.23, 0.54);
        flag!("motion", self.style.motion);
        flag!("glow", self.style.glow);
        flag!("translate", self.style.texts.enabled);
        flag!("words", self.style.texts.prefer_words);
        flag!("pin", self.pin);
        flag!("next", self.next_line);
        flag!("bg", self.bg);
        flag!("eco", self.eco);
        flag!("high", self.high);
        num!("brightness", self.brightness, 0., 1.7);
        num!("speed", self.bg_speed, 0.2, 3.);
        num!("step", self.step, 1., 15.);
        num!("volume", self.music.volume, 0., 1.);
        let standard_launch = self.home.open;
        self.restore_controls(&data, ctx);
        if standard_launch
            && self.features.dock.open_mini
            && !*crate::SMOKE
            && !cfg!(any(test, feature = "visual-test"))
        {
            self.launch_mini = true;
        }
        num!("fade", self.music.fade, 0., 12.);
        num!("scale", self.scale, 0.6, 1.8);
        num!("dim", self.style.dim, 0.1, 0.7);
        self.style.texts.lang = data["lang"].as_u64().unwrap_or(0).min(4) as usize;
        self.desktop.material = data["material"].as_u64().unwrap_or(0).min(3) as usize;
        if self.remember {
            if let Some(files) = data["queue"].as_array() {
                for file in files.iter().take(101).filter_map(|p| p.as_str()) {
                    let p = std::path::Path::new(file);
                    if !p.is_absolute() || file.starts_with(r"\\") || !p.is_file() {
                        continue;
                    }
                    if self.music.enqueue(p).is_err() {
                        continue;
                    }
                }
                if !self.music.preview() {
                    self.track_changed(ctx);
                    if files
                        .first()
                        .and_then(|x| x.as_str())
                        .map(std::path::Path::new)
                        == self.music.path()
                    {
                        self.music
                            .seek(data["position"].as_f64().unwrap_or(0.) as f32);
                        num!("offset", self.music.offset, -5., 5.);
                    }
                    flag!("repeat", self.music.repeat);
                }
            }
        }
        self
    }
    fn store(&self) -> std::io::Result<()> {
        if config_dir().is_some() {
            let paths = if self.remember {
                self.music.paths()
            } else {
                vec![]
            };
            // Preserve fields written by other compatible builds. A truncated
            // or unreadable file must not be replaced by the defaults on exit.
            let mut fields = library::read::<serde_json::Map<String, Value>>("preferences.json")?;
            fields.remove("official_fallback");
            if let Value::Object(controls) = self.control_values() {
                fields.extend(controls);
            }
            let home = json!({
                "file_links": self.device.remember.then_some(&self.home.file_links),
                "remember_library":self.device.remember,"local_paths":self.device.paths(),
                "live_search":self.home.live_search,"gallery_home":self.home.gallery_enabled, "home_double":self.home.double_rows,
                "home_size":self.home.tile_size,"home_saved":self.home.show_saved,"home_artists":self.home.show_artists,
                "home_history":self.home.show_history, "home_picks":self.home.show_picks,
                "remember_queries":self.home.remember_queries,"local_suggestions":self.home.local_suggestions,
                "moods":self.home.moods, "shelves":self.home.shelves_enabled,
                "continue_list":self.home.continue_list, "reduce_motion":self.home.reduce_motion,
                "nav_labels":self.home.left_labels, "ui_language":self.language,
                "lookup":self.home.request_words, "start_feed":self.home.auto_feed
            });
            if let Value::Object(items) = home {
                fields.extend(items);
            }
            let known = json!({
                "moments":self.moments, "queue":paths, "remember":self.remember,
                "repeat":self.music.repeat,
                "position":if self.remember && self.music.path().is_some(){self.music.time()}else{0.},
                "offset":self.music.offset, "center":self.style.center,
                "karaoke":self.style.karaoke,"soft_lines":self.style.soft,"duet_color":self.style.duet,"immersive":self.style.immersive,
                "line_spacing":self.style.spacing,"line_anchor":self.style.anchor,
                "motion":self.style.motion, "glow":self.style.glow,
                "translate":self.style.texts.enabled, "words":self.style.texts.prefer_words,
                "lang":self.style.texts.lang, "pin":self.pin, "next":self.next_line,
                "bg":self.bg, "eco":self.eco, "high":self.high, "brightness":self.brightness,
                "speed":self.bg_speed, "step":self.step, "volume":self.music.volume,
                "fade":self.music.fade, "scale":self.scale, "dim":self.style.dim,
                "material":self.desktop.material
            });
            if let Value::Object(items) = known {
                fields.extend(items);
            }
            library::store("preferences.json", &fields)?
        }
        Ok(())
    }
}
impl Drop for App {
    fn drop(&mut self) {
        if !cfg!(any(test, feature = "visual-test")) {
            if let Err(e) = self.store() {
                eprintln!("{e}")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::LyricLook;

    #[test]
    fn playlist_mode_and_appearance_round_trip_without_account_data() {
        let ctx = Context::default();
        let mut a = App::new(&ctx);
        a.home.shuffle_lists = true;
        assert_eq!(a.control_values()["shuffle_lists"], false);
        a.home.keep_shuffle = true;
        a.home.flat_home = true;
        a.home.flat_player = true;
        a.home.show_personal = false;
        a.home.show_account_likes = false;
        a.home.show_account_history = false;
        let data = a.control_values();
        let mut next = App::new(&ctx);
        next.restore_controls(&data, &ctx);
        let h = &next.home;
        assert!(h.keep_shuffle && h.shuffle_lists && h.flat_home && h.flat_player);
        assert!(!h.show_personal && !h.show_account_history && !h.show_account_likes);
        next.restore_controls(&json!({"shuffle_lists":true}), &ctx);
        let h = &next.home;
        assert!(!h.keep_shuffle && !h.shuffle_lists && !h.flat_home && !h.flat_player);
        assert!(h.show_personal && h.show_account_history && h.show_account_likes);
    }
    #[test]
    fn menu_options_keep_appearance_visible_and_recover_old_defaults() {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        app.features.menus.header = "  Night\nMix ".into();
        app.features.menus.hidden_tabs = vec![1, 7, 7, 8, 100];
        app.features.menus.hide_copy = true;
        let saved = app.control_values();
        app.restore_controls(&saved, &ctx);
        let menus = &mut app.features.menus;
        assert_eq!(menus.title(), "NightMix");
        assert!(menus.hide_copy && !menus.hide_file);
        assert_eq!(menus.hidden_tabs, [7]);
        assert!(menus.visible(1) && menus.visible(8));
        menus.set_visible(7, true);
        menus.set_visible(1, false);
        assert!(menus.visible(1) && menus.visible(7));
        app.restore_controls(&json!({}), &ctx);
        assert_eq!(app.features.menus.title(), "Prism");
        assert_eq!(app.features.menus, Default::default());
    }
    #[test]
    fn dock_options_round_trip_and_keep_legacy_controls() {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        let original = app.features.dock;
        app.features.dock.mini_tint = Some([50, 20, 90]);
        app.features.dock.open_mini = true;
        app.features.dock.color = [87, 215, 176];
        app.features.dock.thickness = 7;
        app.features.dock.reverse_wheel = true;
        app.features.dock.cover_wheel = false;
        app.features.dock.mini = false;
        app.features.dock.shuffle = false;
        app.music.set_rate(1.25);
        app.music.keep_repeat = true;
        app.music.pause_on_mute = true;
        app.music.repeat = true;
        let custom = app.features.dock;
        let saved = app.control_values();
        app.restore_controls(&json!({}), &ctx);
        assert_eq!(app.features.dock, original);
        app.restore_controls(&saved, &ctx);
        assert_eq!(app.features.dock, custom);
        assert_eq!(app.music.rate(), 1.25);
        assert!(app.music.keep_repeat && app.music.repeat && app.music.pause_on_mute);
        app.restore_controls(&json!({"dock":{"thickness":100,"color":[0,0,0]}}), &ctx);
        assert_eq!(app.features.dock.thickness, 8);
        assert!(app.features.dock.mini && app.features.dock.repeat && app.features.dock.favorite);
        assert_ne!(app.features.dock.progress_color(), Color32::BLACK);
    }

    #[test]
    fn control_preferences_round_trip_without_gallery_or_profile() {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        app.features.launch = Launch::Lyrics;
        app.features.start_limit = Some(25);
        app.features.seek_step = 12.;
        app.features.saved_look = Some(LyricLook::CLEAR);
        let data = app.control_values();
        assert!(serde_json::to_value(&app.features)
            .unwrap()
            .get("launch_view")
            .is_none());
        let mut next = App::new(&ctx);
        next.home.open = true;
        next.restore_controls(&data, &ctx);
        assert!(next.home.inline_lyrics);
        assert_eq!(next.music.volume, 0.25);
        assert_eq!(next.features.seek_step, 12.);
        next.features.saved_look.unwrap().apply(&mut next);
        assert!(LyricLook::current(&next) == LyricLook::CLEAR);
        assert!(next.style.karaoke && next.style.duet);
    }
    #[test]
    fn startup_never_raises_quiet_audio_or_overrides_studio() {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        app.music.volume(0.05);
        app.restore_controls(
            &json!({"launch_view":"lyrics","start_volume_limit":85,"seek_seconds":999}),
            &ctx,
        );
        assert_eq!(app.music.volume, 0.05);
        assert!(!app.home.inline_lyrics && !app.home.open);
        assert_eq!(app.features.seek_step, 60.);
        app.restore_controls(&json!({"launch_view":"unknown"}), &ctx);
        assert!(app.features.launch == Launch::Home);
        assert_eq!(app.features.seek_step, 5.);
        assert!(app.features.start_limit.is_none());
    }

    #[test]
    fn unmuting_a_restored_session_respects_the_startup_limit() {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        app.music.volume(0.);
        app.restore_controls(&json!({"start_volume_limit":12}), &ctx);
        assert_eq!(app.music.volume, 0.);
        app.music.volume(app.home.last_volume);
        assert_eq!(app.music.volume, 0.12);
    }
    #[test]
    fn new_start_pages_round_trip_without_storing_a_query() {
        let ctx = Context::default();
        for launch in [Launch::Favorites, Launch::Playlists, Launch::Search] {
            let mut app = App::new(&ctx);
            app.home.open = true;
            app.features.launch = launch;
            let data = app.control_values();
            app.features.launch = Launch::Home;
            app.restore_controls(&data, &ctx);
            assert!(app.features.launch == launch);
            assert!(app.home.open && !app.home.inline_lyrics);
            assert!(!app.home.has_recent_queries());
        }
    }
}
