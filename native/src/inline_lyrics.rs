// The navigation shell and transport remain mounted while the lyrics pane moves.
impl App {
    fn draw_inline_lyrics(&mut self, ui: &mut Ui, bounds: Rect, blend: f32) {
        let ctx = ui.ctx().clone();
        let shift = (1. - blend) * bounds.height().min(550.) * 0.43;
        let frame = bounds.translate(vec2(0., shift));
        let mut pick = false;
        let mut lookup = false;
        ui.scope_builder(UiBuilder::new().max_rect(bounds), |ui| {
            ui.set_clip_rect(bounds);
            ui.multiply_opacity(blend);
            let p = ui.painter().clone();
            let m = &mut self.music;
            let time = m.time();
            let w = frame.width();
            // Reserve the strip painted by notices() above the dock.
            let notice = !self.home.status.is_empty()
                || !m.error.is_empty()
                || self.home.queue_notice.is_some();
            let reserve = if self.home.reduce_motion {
                if notice {
                    1.
                } else {
                    0.
                }
            } else {
                ctx.animate_bool_with_time(Id::new("lyrics-notice-space"), notice, 0.18)
            };
            let bottom = frame.bottom() - reserve * 60.;
            let h = bottom - frame.top();
            let x = frame.left() + w * 0.054;
            let side = (w * 0.345).min(h - 127.).max(96.);
            let y = frame.top() + (h - side) * 0.5 - 27.;
            let cover = Rect::from_min_size(pos2(x, y), Vec2::splat(side));
            let _ = ui.interact(bounds, Id::new("lyrics-shield"), Sense::click_and_drag());
            if blend < 1. || self.home.quick.open {
                ui.disable();
            }
            if self.home.flat_player {
                p.rect_filled(frame, 0., Color32::from_rgb(16, 16, 24));
            } else {
                art::background(
                    &p,
                    frame,
                    if self.bg && !self.home.reduce_motion {
                        time * 0.18 * self.bg_speed
                    } else {
                        0.
                    },
                    self.features
                        .palette()
                        .unwrap_or(self.colors)
                        .map(|c| c.map(|v| v * self.brightness)),
                    255,
                );
            }
            for k in 1..=8 {
                let r = k as f32 * 2.;
                p.rect_filled(
                    cover.translate(vec2(0., 7.)).expand(r),
                    12. + r,
                    Color32::from_black_alpha(5),
                );
            }
            Image::new(&self.cover)
                .corner_radius(13.)
                .paint_at(ui, cover);
            text(
                &p,
                x,
                cover.bottom() + 26.,
                side,
                &m.title,
                (w * 0.022).clamp(18., 31.),
                WHITE,
            );
            text(
                &p,
                x,
                cover.bottom() + 54.,
                side,
                if m.preview() {
                    t("Sessiz önizleme")
                } else {
                    m.artist_label()
                },
                15.,
                SOFT,
            );
            // Keep the gear outside even right-aligned, clickable lyric rows.
            let lyrics_settings = self.settings && self.tab == 0 && self.query.is_empty();
            if icon(
                ui,
                pos2(frame.right() - 27., frame.top() + 27.),
                "settings",
                both("Şarkı sözü ayarları", "Lyrics settings"),
                lyrics_settings,
            ) {
                self.tab = 0;
                self.query.clear();
                self.settings = !lyrics_settings;
            }
            let area = Rect::from_min_max(
                pos2(
                    frame.left() + w * 0.46,
                    frame.top() + 24. + (1. - blend) * 36.,
                ),
                pos2(frame.right() - (w * 0.04).max(50.), bottom - 28.),
            );
            if m.cues.is_empty() {
                let can_lookup = self.home.current.is_some() && !self.home.words_loading;
                let mid = area.center().y - if can_lookup { 45. } else { 23. };
                // A playback notice takes priority over file errors in notices().
                let hidden_error = !self.home.status.is_empty() && !m.error.is_empty();
                text(
                    &p,
                    area.left(),
                    mid,
                    area.width(),
                    if hidden_error {
                        &m.error
                    } else {
                        self.home.lyrics_status()
                    },
                    18.,
                    if hidden_error {
                        Color32::LIGHT_RED
                    } else {
                        SOFT
                    },
                );
                pick = ui
                    .put(
                        Rect::from_min_size(pos2(area.left(), mid + 22.), vec2(213., 36.)),
                        Button::new(both("Söz dosyası aç…", "Open lyrics file…")).corner_radius(14),
                    )
                    .clicked();
                if can_lookup {
                    lookup = ui
                        .put(
                            Rect::from_min_size(pos2(area.left(), mid + 67.), vec2(213., 36.)),
                            Button::new(both("LRCLIB’de bir kez ara", "Search LRCLIB once"))
                                .corner_radius(14),
                        )
                        .on_hover_text(both(
                            "Şarkı ve sanatçı adını LRCLIB’e gönderir.",
                            "Sends track and artist names to LRCLIB.",
                        ))
                        .clicked();
                }
            } else {
                self.style.reduced = self.home.reduce_motion;
                lyrics::show(
                    ui,
                    area,
                    m,
                    time + m.offset,
                    (w * 0.039).min(area.height() * 0.10).clamp(24., 54.) * self.scale,
                    &mut self.style,
                    &mut self.ab,
                );
                if self.style.browse.is_some()
                    && btn(
                        ui,
                        area.center().x,
                        bottom - 27.,
                        162.,
                        t("Takibe dön"),
                        true,
                    )
                {
                    self.style.browse = None;
                }
            }
            if m.running() {
                ctx.request_repaint_after(std::time::Duration::from_millis(if self.eco {
                    33
                } else {
                    16
                }));
            }
        });
        if pick {
            if let Some(path) = FileDialog::new()
                .add_filter("Lyrics", &["lrc", "srt", "vtt"])
                .pick_file()
            {
                attach_lyrics(&mut self.music, &mut self.style, path);
            }
        } else if lookup {
            self.request_lyrics(&ctx, true);
        }
    }
}
