use super::*;
use std::path::PathBuf;
fn queue_matches(list: &[String], query: &str) -> Vec<usize> {
    let fold = |s: &str| s.to_lowercase().replace('ı', "i").replace('\u{307}', "");
    let query = fold(query);
    list.iter()
        .enumerate()
        .filter_map(|(i, label)| {
            let name = fold(label);
            query
                .split_whitespace()
                .all(|part| name.contains(part))
                .then_some(i)
        })
        .collect()
}

#[test]
fn queue_filter_preserves_absolute_indices_and_duplicates() {
    let list = ["Giriş", "Işık · İzmir", "Başka", "Işık · İzmir"].map(String::from);
    assert_eq!(queue_matches(&list, " izm  işık "), [1, 3]);
    assert_eq!(queue_matches(&list, "  "), [0, 1, 2, 3]);
    assert!(queue_matches(&list, "istanbul").is_empty());
}

pub fn config_dir() -> Option<PathBuf> {
    if cfg!(any(test, feature = "visual-test")) || *crate::SMOKE {
        return None;
    }
    let path = directories::ProjectDirs::from("dev", "boranseason", "ytmusic-rust-native")?
        .config_dir()
        .to_owned();
    std::fs::create_dir_all(&path).ok()?;
    Some(path)
}
impl App {
    pub fn track_changed(&mut self, ctx: &Context) {
        self.ab = [None, None];
        self.style.browse = None;
        self.start = Some(ctx.input(|i| i.time));
        self.style.age = 0.;
        if let Some(song) = self.music.song.clone() {
            self.online_changed(ctx, song);
            return;
        }
        if let Some(path) = self.music.path().map(|p| p.to_path_buf()) {
            self.home.current = None;
            self.home.words_loading = false;
            self.home.words_failed = false;
            // Automatic advances must preserve any pending replacement queue.
            self.style.texts.scan(&path);
            for (i, f) in self.style.texts.sources.iter().enumerate() {
                if let Ok(lines) = sidecar::read(f) {
                    self.music.cues = lines;
                    self.style.texts.selected = Some(i);
                    break;
                }
            }
            let art = ["jpg", "png", "jpeg"]
                .map(|s| path.with_extension(s))
                .into_iter()
                .find(|f| f.is_file());
            self.previous = Some((self.cover.clone(), ctx.input(|i| i.time)));
            self.cover = self.default_art.clone();
            self.colors = [[34., 36., 70.], [25., 8., 32.]];
            let cover = art.and_then(|p| image::open(p).ok());
            let tags = crate::embedded::read(&path, cover.is_none()).unwrap_or_default();
            self.music.local_artist = tags.artist;
            if !tags.title.is_empty() {
                self.music.title = tags.title;
            }
            if self.music.cues.is_empty() {
                self.music.cues = tags.lyrics;
            }
            if let Some(img) = cover.or(tags.picture) {
                self.set_cover(ctx, img)
            }
        }
    }
    pub fn set_cover(&mut self, ctx: &Context, img: image::DynamicImage) {
        let b = img.thumbnail(900, 900).into_rgb8();
        self.colors = Self::cover_colors(&img);
        self.cover = ctx.load_texture(
            "art",
            ColorImage::from_rgb([b.width() as usize, b.height() as usize], b.as_raw()),
            TextureOptions::LINEAR,
        );
    }
    pub fn cover_colors(img: &image::DynamicImage) -> [[f32; 3]; 2] {
        let mut colors = [[0.; 3]; 2];
        let tint = img
            .resize_exact(2, 1, image::imageops::FilterType::Triangle)
            .into_rgb8();
        for (color, sample) in colors.iter_mut().zip(tint.pixels()) {
            *color = sample.0.map(|v| v as f32 * 0.29)
        }
        colors
    }
    pub fn toggle_mini(&mut self, ctx: &Context) {
        self.sound_open = false;
        self.mini_queue = false;
        self.mini = !self.mini;
        self.show_queue = false;
        self.settings = false;
        if self.mini {
            self.normal_size = ctx.screen_rect().size();
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
            ctx.send_viewport_cmd(ViewportCommand::Maximized(false));
        }
        ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(if self.mini {
            vec2(440., 148.)
        } else {
            vec2(760., 520.)
        }));
        ctx.send_viewport_cmd(ViewportCommand::InnerSize(if self.mini {
            vec2(510., 160.)
        } else {
            self.normal_size
        }));
        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(if self.mini && self.pin {
            WindowLevel::AlwaysOnTop
        } else {
            WindowLevel::Normal
        }));
        ctx.request_repaint()
    }
    pub fn compact(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        let w = r.width();
        let y = r.bottom() - 46.;
        let m = &mut self.music;
        let ctx = ui.ctx().clone();
        art::background(
            ui.painter(),
            r,
            if self.home.reduce_motion {
                0.
            } else {
                m.time() * 0.09
            },
            self.features
                .dock
                .mini_tint
                .map(|rgb| {
                    let tint = rgb.map(|x| x as f32 * 0.32);
                    [tint, tint.map(|x| x * 0.3)]
                })
                .unwrap_or_else(|| self.features.palette().unwrap_or(self.colors)),
            255,
        );
        let queue_rect = Rect::from_min_max(pos2(12., 9.), pos2(w - 78., y - 13.));
        let toggle_queue = home::browse::icon(
            ui,
            pos2(w - 39., 70.),
            "queue",
            both("Sıradaki · Q", "Up next · Q"),
            self.mini_queue,
        );
        if toggle_queue || ctx.input(|i| i.key_pressed(Key::Q) && !i.modifiers.any()) {
            self.mini_queue = !self.mini_queue;
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.mini_queue = false;
        }
        if self.mini_queue {
            let upcoming = m.upcoming();
            let mut move_first = None;
            ui.scope_builder(UiBuilder::new().max_rect(queue_rect), |ui| {
                ui.set_clip_rect(queue_rect);
                ui.spacing_mut().item_spacing.y = 3.;
                ui.strong(format!(
                    "{}  ·  {}",
                    both("Sıradaki", "Up next"),
                    upcoming.len()
                ));
                if upcoming.is_empty() {
                    ui.weak(i18n::t("Sıra boş"));
                }
                ScrollArea::vertical()
                    .id_salt("mini-upcoming")
                    .max_height((queue_rect.height() - 24.).max(30.))
                    .show(ui, |ui| {
                        for (n, name) in upcoming.iter().enumerate() {
                            if ui
                                .add_sized(
                                    [queue_rect.width() - 18., 24.],
                                    Button::new(format!("{:02}    {name}", n + 1))
                                        .truncate()
                                        .frame(false),
                                )
                                .on_hover_text(both("Sıranın başına al", "Move to front"))
                                .clicked()
                                && n > 0
                            {
                                move_first = Some(n);
                            }
                        }
                    });
            });
            if let Some(index) = move_first {
                m.edit_queue(index, Some(0));
                ctx.request_repaint();
            }
        } else {
            let art = Rect::from_min_size(pos2(16., 14.), Vec2::splat(72.));
            ui.put(
                art,
                Image::new(&self.cover)
                    .fit_to_exact_size(art.size())
                    .corner_radius(9.),
            );
            let p = ui
                .painter()
                .with_clip_rect(Rect::from_min_max(pos2(100., 0.), pos2(w - 66., y)));
            label(&p, 106., 28., &m.title, 18., WHITE);
            let i = timeline::active(&m.cues, m.time() + m.offset);
            if let Some(i) = i {
                label(&p, 106., 55., &sidecar::text(&m.cues[i]), 15., SOFT);
                if self.next_line {
                    if let Some(c) = m.cues.get(i + 1) {
                        label(
                            &p,
                            106.,
                            77.,
                            &sidecar::text(c),
                            13.,
                            Color32::from_white_alpha(130),
                        )
                    }
                }
            }
            if i.is_none() {
                label(&p, 106., 55., m.artist_label(), 15., SOFT);
            }
        }
        let progress = if m.duration > 0. {
            m.time() / m.duration
        } else {
            0.
        };
        if let Some(v) = bar(ui, 15., y, w - 30., progress, "mini-seek") {
            m.seek(v * m.duration)
        }
        let dy = ctx.input(|i| i.raw_scroll_delta.y);
        if dy != 0. && !(self.mini_queue && ui.rect_contains_pointer(queue_rect)) {
            m.volume(
                m.volume
                    + dy.signum() * self.step / 100.
                        * if self.features.dock.reverse_wheel {
                            -1.
                        } else {
                            1.
                        },
            )
        }
        label(ui.painter(), 16., y + 24., &clock(m.time()), 14., SOFT);
        let row = y + 24.;
        let center = w / 2.;
        use home::browse::icon;
        let prev = icon(ui, pos2(center - 54., row), "prev", i18n::t("Geri"), false);
        let next = if m.has_next() {
            icon(
                ui,
                pos2(center + 54., row),
                "next",
                i18n::t("Sonraki"),
                false,
            )
        } else {
            let pt = pos2(center + 54., row);
            home::browse::glyph(ui.painter(), pt, "next", Color32::from_white_alpha(65));
            ui.interact(
                Rect::from_center_size(pt, Vec2::splat(32.)),
                Id::new("mini-no-next"),
                Sense::hover(),
            )
            .on_hover_text(if m.preparing() {
                i18n::t("Hazırlanıyor")
            } else {
                i18n::t("Sıra boş")
            });
            false
        };
        home::browse::repeat_control(ui, pos2(center + 104., row), m, &mut self.ab, self.colors);
        if icon(
            ui,
            pos2(center - 104., row),
            "volume",
            both("Sesi aç veya kapat", "Toggle mute"),
            m.volume == 0.,
        ) {
            if m.volume > 0. {
                self.home.last_volume = m.volume;
                m.volume(0.);
            } else {
                m.volume(self.home.last_volume);
            }
        }
        let pos = pos2(center, row);
        let toggle = ui
            .interact(
                Rect::from_center_size(pos, Vec2::splat(34.)),
                Id::new("mini-toggle"),
                Sense::click(),
            )
            .on_hover_cursor(CursorIcon::PointingHand);
        ui.painter()
            .circle_filled(pos, if toggle.hovered() { 17. } else { 16. }, WHITE);
        home::browse::glyph(
            ui.painter(),
            pos,
            if m.running() { "pause" } else { "play" },
            Color32::from_rgb(24, 22, 32),
        );
        if toggle.clicked() {
            m.toggle();
        }
        label(
            ui.painter(),
            w - 56.,
            y + 24.,
            &format!("%{:.0}", m.volume * 100.),
            14.,
            SOFT,
        );
        if m.running() {
            ctx.request_repaint_after(std::time::Duration::from_millis(40))
        }
        let changed = if prev {
            m.previous_track()
        } else if next && m.has_next() {
            m.next_track();
            true
        } else {
            false
        };
        if changed {
            self.track_changed(&ctx)
        }
        if btn(ui, w - 38., 27., 62., i18n::t("Büyüt"), false) {
            self.toggle_mini(&ctx)
        }
    }
    pub fn queue(&mut self, ctx: &Context) {
        let mut close = false;
        let modal = Modal::new(Id::new("queue")).show(ctx, |ui| {
            ui.set_width(440.);
            ui.horizontal(|ui| {
                ui.heading(i18n::t("Sıradaki"));
                if ui.button(i18n::t("Dosya ekle")).clicked() {
                    if let Some(files) = audio_dialog().pick_files() {
                        self.device.add(&files, ctx);
                        let was_demo = self.music.preview();
                        let mut issue = None;
                        for path in files {
                            if self.home.loading {
                                self.home.pending_file(path, ctx);
                                continue;
                            }
                            if let Err(e) = self.music.enqueue(&path) {
                                issue = Some(e);
                                if self.music.upcoming().len() >= 100 {
                                    break;
                                }
                            }
                        }
                        if was_demo && !self.music.preview() {
                            self.track_changed(ctx);
                            self.music.toggle();
                        }
                        if let Some(e) = issue {
                            self.music.error = e;
                        }
                    }
                }
                if ui
                    .add_enabled(self.music.has_next(), Button::new(i18n::t("Sonraki")))
                    .clicked()
                {
                    self.music.next_track();
                    self.track_changed(ctx)
                }
                if ui.button(i18n::t("Kapat")).clicked() {
                    close = true
                }
            });
            ui.separator();
            ui.add(Label::new(RichText::new(&self.music.title).color(BLUE)).truncate());
            let mut list = self.music.upcoming();
            if list.is_empty() {
                self.music.queue_query.clear();
                self.music.queue_favorites = false;
                ui.label(i18n::t("Sıra boş"));
            } else {
                ui.horizontal_wrapped(|ui| {
                    ui.add(
                        TextEdit::singleline(&mut self.music.queue_query)
                            .hint_text(both("Sırada ara", "Search queue"))
                            .desired_width(134.)
                            .char_limit(120),
                    );
                    if !self.music.queue_query.is_empty()
                        && ui.button("×").on_hover_text(i18n::t("Temizle")).clicked()
                    {
                        self.music.queue_query.clear();
                    }
                    ui.toggle_value(&mut self.music.queue_favorites, "♥")
                        .on_hover_text(both("Yalnızca yerel favoriler", "Local favorites only"));
                    ui.label(format!("{} / 100", list.len()));
                    if self.music.preparing() {
                        ui.spinner();
                    }
                    if ui
                        .add_enabled(
                            list.len() > 1
                                && self.music.queue_query.trim().is_empty()
                                && !self.music.queue_favorites,
                            Button::new(both("Karıştır", "Shuffle")),
                        )
                        .clicked()
                    {
                        self.music.shuffle_upcoming();
                        list = self.music.upcoming();
                    }
                    if ui
                        .add_enabled(
                            self.music.queue_query.trim().is_empty() && !self.music.queue_favorites,
                            Button::new(i18n::t("Temizle")),
                        )
                        .on_hover_text(both("Tüm sırayı temizle", "Clear the entire queue"))
                        .clicked()
                    {
                        self.music.clear_upcoming();
                        list.clear();
                    }
                });
            }
            let mut visible = queue_matches(&list, &self.music.queue_query);
            if self.music.queue_favorites {
                let ids = self.music.upcoming_ids();
                visible.retain(|i| {
                    ids.get(*i)
                        .and_then(|id| id.as_deref())
                        .is_some_and(|id| self.home.is_favorite_id(id))
                });
            }
            if visible.is_empty() && !list.is_empty() {
                ui.label(i18n::t("Sonuç bulunamadı"));
            }
            let filtered = self.music.queue_favorites || !self.music.queue_query.trim().is_empty();
            let height = (ctx.screen_rect().height() - 170.).clamp(72., 290.);
            ScrollArea::vertical()
                .id_salt(("queue-rows", &self.music.queue_query))
                .max_height(height)
                .show(ui, |ui| {
                    for (row, i) in visible.into_iter().enumerate() {
                        let title = &list[i];
                        let (a, dy) = if self.home.reduce_motion || filtered {
                            (1., 0.)
                        } else {
                            desktop::arrival((ctx.input(|s| s.time) - self.queue_at) as f32, row)
                        };
                        let (rect, _) = ui.allocate_exact_size(vec2(420., 36.), Sense::hover());
                        let body = Rect::from_min_max(rect.min, rect.max - vec2(95., 0.));
                        if i > 0 && a > 0.2 {
                            let hit = ui
                                .interact(body, Id::new(("queue-next", i, title)), Sense::click())
                                .on_hover_cursor(CursorIcon::PointingHand)
                                .on_hover_text(format!(
                                    "{} · {}",
                                    both("Sonra çal", "Play next"),
                                    title
                                ));
                            if hit.hovered() {
                                ui.painter()
                                    .rect_filled(body, 8., Color32::from_white_alpha(16));
                            }
                            if hit.clicked() {
                                self.music.edit_queue(i, Some(0));
                                self.music.queue_query.clear();
                                ctx.request_repaint();
                                return;
                            }
                        }
                        label(
                            &ui.painter().with_clip_rect(body),
                            rect.left() + 8.,
                            rect.center().y + dy,
                            &format!("{:02}    {}", i + 1, title),
                            15.,
                            WHITE.gamma_multiply(a),
                        );
                        for (k, icon) in ["↑", "↓", "×"].iter().enumerate() {
                            if a <= 0.2 || (k == 0 && i == 0) || (k == 1 && i + 1 == list.len()) {
                                continue;
                            }
                            let at = rect.right_center() - vec2(76. - k as f32 * 30., 0.);
                            let hit = ui
                                .interact(
                                    Rect::from_center_size(at, Vec2::splat(28.)),
                                    Id::new(("edit", i, k, title)),
                                    Sense::click(),
                                )
                                .on_hover_cursor(CursorIcon::PointingHand)
                                .on_hover_text(match k {
                                    0 => both("Bir sıra yukarı", "Move up one place"),
                                    1 => both("Bir sıra aşağı", "Move down one place"),
                                    _ => both("Sıradan kaldır", "Remove from queue"),
                                });
                            ui.painter().text(
                                at,
                                Align2::CENTER_CENTER,
                                icon,
                                FontId::proportional(17.),
                                if hit.hovered() {
                                    WHITE
                                } else {
                                    SOFT.gamma_multiply(a)
                                },
                            );
                            if hit.clicked() {
                                self.music.edit_queue(
                                    i,
                                    match k {
                                        0 => Some(i - 1),
                                        1 => Some(i + 1),
                                        _ => None,
                                    },
                                );
                            }
                        }
                        if a < 1. {
                            ctx.request_repaint()
                        }
                    }
                });
        });
        if modal.should_close() || close {
            self.music.queue_query.clear();
            self.show_queue = false
        }
    }
}
pub fn audio_dialog() -> FileDialog {
    FileDialog::new().add_filter("Audio", &["mp3", "wav", "ogg", "flac", "m4a"])
}
