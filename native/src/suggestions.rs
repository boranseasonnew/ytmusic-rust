#[derive(Clone)]
enum Hit {
    Query(String, bool),
    Track(Song),
    Artist(catalog::Collection),
    Album(catalog::Collection),
}
impl Home {
    fn suggest_ui(
        &mut self,
        ctx: &Context,
        search: Rect,
        bottom: f32,
        input: &Response,
        submit: bool,
        default_art: &TextureHandle,
    ) {
        let now = ctx.input(|i| i.time);
        let term = self.query.trim().to_string();
        let q = &mut self.quick;
        if q.typed != term {
            q.generation = q.generation.wrapping_add(1);
            q.offset = 0;
            q.typed = term.clone();
            q.due = now + 0.32;
            q.cursor = None;
            q.fetched = false;
            q.picks = Default::default();
            q.local.clear();
            if self.local_suggestions && !term.is_empty() && term.chars().count() <= 140 {
                for s in self
                    .library
                    .favorites
                    .iter()
                    .chain(&self.library.recent)
                    .chain(self.library.lists.iter().flat_map(|l| l.songs.iter()))
                    .chain(&self.feed)
                    .chain(&self.results)
                {
                    if local_match(s, &term) && !q.local.iter().any(|a| a.id == s.id) {
                        q.local.push(s.clone());
                    }
                    if q.local.len() >= 5 {
                        break;
                    }
                }
            }
        }
        let eligible = self.live_search
            && (2..=140).contains(&term.chars().count())
            && !term.contains("://")
            && !term.contains('@');
        if eligible && !q.fetched && !q.busy && !submit && !cfg!(test) {
            if now < q.due {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(q.due - now));
            } else {
                let tx = self.sender.clone();
                let wake = ctx.clone();
                let query = term.clone();
                let generation = q.generation;
                q.busy = true;
                std::thread::spawn(move || {
                    let picks = catalog::suggest(&query, i18n::lang());
                    let _ = tx.send(Update::Suggest(generation, query, picks));
                    wake.request_repaint()
                });
            }
        }
        let mut rows = vec![];
        let needle = term.to_lowercase();
        let compact = bottom < 550.;
        for query in q
            .recent
            .iter()
            .filter(|s| self.remember_queries && s.to_lowercase().contains(&needle))
            .take(if term.is_empty() { 5 } else { 2 })
        {
            rows.push(Hit::Query(query.clone(), true))
        }
        if !term.is_empty() {
            if eligible {
                for query in &q.picks.queries {
                    if rows.len()
                        >= if compact {
                            2
                        } else if bottom >= 765. {
                            5
                        } else {
                            4
                        }
                    {
                        break;
                    }
                    if !rows
                        .iter()
                        .any(|row| matches!(row,Hit::Query(s,_) if s==query))
                    {
                        rows.push(Hit::Query(query.clone(), false))
                    }
                }
            }
            if rows.is_empty() {
                rows.push(Hit::Query(term.clone(), false))
            }
            let mut songs = vec![];
            if eligible {
                songs.extend(q.picks.songs.iter().take(5).cloned());
            }
            for s in q.local.iter().filter(|_| self.local_suggestions) {
                if songs.len() >= 5 {
                    break;
                }
                if !songs.iter().any(|a| a.id == s.id) {
                    songs.push(s.clone())
                }
            }
            let mut artists = if eligible {
                q.picks.artists.clone()
            } else {
                vec![]
            };
            for s in &songs {
                if !s.artist_id.is_empty()
                    && s.artist.to_lowercase().contains(&needle)
                    && !artists.iter().any(|a| a.id == s.artist_id)
                {
                    artists.push(catalog::Collection {
                        id: s.artist_id.clone(),
                        title: s.artist.clone(),
                        art: String::new(),
                        subtitle: String::new(),
                    });
                }
            }
            let mut albums = if eligible {
                q.picks.albums.clone()
            } else {
                vec![]
            };
            for s in &songs {
                if s.album_id.starts_with("MPRE")
                    && !s.album.is_empty()
                    && !albums.iter().any(|a| a.id == s.album_id)
                {
                    albums.push(catalog::Collection {
                        id: s.album_id.clone(),
                        title: s.album.clone(),
                        art: s.art.clone(),
                        subtitle: s.artist.clone(),
                    });
                }
            }
            let first_tracks = if compact { 1 } else { 2 };
            rows.extend(songs.iter().take(first_tracks).cloned().map(Hit::Track));
            rows.extend(artists.iter().take(1).cloned().map(Hit::Artist));
            rows.extend(albums.iter().take(1).cloned().map(Hit::Album));
            rows.extend(artists.into_iter().skip(1).take(2).map(Hit::Artist));
            rows.extend(songs.into_iter().skip(first_tracks).map(Hit::Track));
            rows.extend(albums.into_iter().skip(1).take(2).map(Hit::Album));
        }
        let height = |r: &Hit| {
            if matches!(r, Hit::Query(..)) {
                39.
            } else {
                58.
            }
        };
        let limit = (bottom - search.bottom() - 32.).max(58.);
        if rows.is_empty() {
            if submit {
                self.search(ctx)
            } else if !input.has_focus() {
                self.quick.open = false
            }
            return;
        }
        let len = rows.len();
        q.cursor = q.cursor.filter(|&i| i < len);
        if ctx.input(|i| i.key_pressed(Key::ArrowDown)) {
            q.cursor = Some(q.cursor.map_or(0, |i| (i + 1) % len))
        }
        if ctx.input(|i| i.key_pressed(Key::ArrowUp)) {
            q.cursor = Some(q.cursor.map_or(len - 1, |i| (i + len - 1) % len))
        }
        let mut chosen = if submit {
            q.cursor.and_then(|i| rows.get(i).cloned())
        } else {
            None
        };
        if submit && chosen.is_none() {
            self.search(ctx);
            return;
        }
        let max_top = {
            let mut room = limit;
            let mut start = len;
            while start > 0 && room >= height(&rows[start - 1]) {
                start -= 1;
                room -= height(&rows[start]);
            }
            start
        };
        let popup = Rect::from_min_size(
            search.left_bottom() + vec2(0., 6.),
            vec2(
                search.width(),
                rows.iter().map(height).sum::<f32>().min(limit) + 16.,
            ),
        );
        let wheel = ctx.input(|i| {
            if i.pointer.hover_pos().is_some_and(|p| popup.contains(p)) {
                i.raw_scroll_delta.y
            } else {
                0.
            }
        });
        if wheel.abs() > 0. {
            q.cursor = None;
            q.offset = if wheel < 0. {
                q.offset + 1
            } else {
                q.offset.saturating_sub(1)
            };
        }
        q.offset = q.offset.min(max_top);
        if let Some(selected) = q.cursor {
            q.offset = q.offset.min(selected);
            while q.offset < selected
                && rows[q.offset..=selected].iter().map(height).sum::<f32>() > limit
            {
                q.offset += 1;
            }
        }
        let mut used = 0.;
        let end = q.offset
            + rows[q.offset..]
                .iter()
                .take_while(|row| {
                    used += height(row);
                    used <= limit
                })
                .count();
        let offset = q.offset;
        let rows = &rows[offset..end];
        let mut remove = None;
        let mut wanted = vec![];
        let width = search.width();
        let origin = search.left_bottom() + vec2(0., 6.);
        let area = Area::new(Id::new("prism-suggestions"))
            .order(Order::Foreground)
            .fixed_pos(origin)
            .movable(false)
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                let h = rows.iter().map(height).sum::<f32>() + 16.;
                let (r, _) = ui.allocate_exact_size(vec2(width, h), Sense::hover());
                let p = ui.painter();
                p.rect_filled(
                    r.translate(vec2(0., 6.)).expand(3.),
                    16.,
                    Color32::from_black_alpha(76),
                );
                p.rect_filled(r, 15., Color32::from_rgb(37, 35, 45));
                p.rect_stroke(
                    r,
                    15.,
                    Stroke::new(1.0_f32, Color32::from_white_alpha(18)),
                    StrokeKind::Inside,
                );
                if len > rows.len() {
                    let unit = (h - 18.) / len as f32;
                    p.rect_filled(
                        Rect::from_min_size(
                            pos2(r.right() - 5., r.top() + 9. + unit * offset as f32),
                            vec2(2.5, unit * rows.len() as f32),
                        ),
                        2.,
                        SOFT.gamma_multiply(0.65),
                    );
                }
                let mut y = r.top() + 8.;
                let mut first = true;
                for (i, row) in rows.iter().enumerate() {
                    let rr =
                        Rect::from_min_size(pos2(r.left() + 6., y), vec2(width - 12., height(row)));
                    y = rr.bottom();
                    let cy = rr.center().y;
                    let can_remove = matches!(row, Hit::Query(_, true));
                    let button = hit(
                        ui,
                        Rect::from_min_max(
                            rr.min,
                            rr.max - vec2(if can_remove { 37. } else { 0. }, 0.),
                        ),
                        ("result-tip", i),
                    );
                    let selected = q.cursor == Some(i + offset);
                    if selected {
                        p.rect_filled(rr, 9., LILAC.gamma_multiply(0.15));
                        p.rect_filled(
                            Rect::from_center_size(rr.left_center() + vec2(5., 0.), vec2(3., 20.)),
                            2.,
                            LILAC,
                        );
                    } else if button.hovered() {
                        p.rect_filled(rr, 9., Color32::from_white_alpha(19));
                    }
                    if button.clicked() {
                        chosen = Some(row.clone())
                    }
                    let l = rr.left() + 12.;
                    let tx = l + 52.;
                    if let Hit::Query(title, recent) = row {
                        let pending = i == 0 && eligible && !q.fetched;
                        glyph(
                            p,
                            pos2(l + 20., cy),
                            if *recent { "history" } else { "search" },
                            if selected { LILAC } else { MUTED },
                        );
                        let end = rr.right() - if *recent || pending { 44. } else { 12. };
                        text(
                            p,
                            tx,
                            cy,
                            end - tx,
                            title,
                            14.5,
                            if selected { WHITE } else { SOFT },
                        );
                        if *recent {
                            let close = hit(
                                ui,
                                Rect::from_center_size(
                                    pos2(rr.right() - 18., cy),
                                    Vec2::splat(32.),
                                ),
                                ("remove-term", i),
                            )
                            .on_hover_text(t("Sil"));
                            p.text(
                                close.rect.center(),
                                Align2::CENTER_CENTER,
                                "×",
                                FontId::proportional(18.),
                                if close.hovered() { WHITE } else { MUTED },
                            );
                            if close.clicked() {
                                remove = Some(title.clone())
                            }
                        } else if pending {
                            text(p, rr.right() - 42., cy, 36., "···", 16., MUTED)
                        }
                        continue;
                    }
                    if first {
                        p.line_segment(
                            [pos2(l, rr.top()), pos2(rr.right() - 12., rr.top())],
                            (1., DIV),
                        );
                        first = false;
                    }
                    let (id, art, title, by, artist) = match row {
                        Hit::Track(s) => (
                            &s.id,
                            &s.art,
                            &s.title,
                            if let Some(detail) = q.picks.details.get(&s.id).filter(|_| eligible) {
                                detail.clone()
                            } else {
                                [t("Şarkı"), &s.artist, &s.duration]
                                    .into_iter()
                                    .filter(|s| !s.is_empty())
                                    .collect::<Vec<_>>()
                                    .join("  ·  ")
                            },
                            false,
                        ),
                        Hit::Album(a) => {
                            let album = both("Albüm", "Album");
                            let by = if a.subtitle.is_empty() || a.subtitle.starts_with(album) {
                                if a.subtitle.is_empty() {
                                    album.into()
                                } else {
                                    a.subtitle.clone()
                                }
                            } else {
                                format!("{}  ·  {}", album, a.subtitle)
                            };
                            (&a.id, &a.art, &a.title, by, false)
                        }
                        Hit::Artist(a) => (
                            &a.id,
                            &a.art,
                            &a.title,
                            if a.subtitle.trim().is_empty() {
                                t("Sanatçı").to_owned()
                            } else if a.subtitle.starts_with(t("Sanatçı")) {
                                a.subtitle.clone()
                            } else {
                                format!("{}  •  {}", t("Sanatçı"), a.subtitle)
                            },
                            true,
                        ),
                        _ => unreachable!(),
                    };
                    let cover = Rect::from_center_size(pos2(l + 20., cy), Vec2::splat(40.));
                    if artist && art.is_empty() {
                        p.circle_filled(cover.center(), 20., DIV);
                        glyph(p, cover.center(), "account", LILAC)
                    } else {
                        Image::new(self.covers.get(id).unwrap_or(default_art))
                            .corner_radius(if artist { 20. } else { 6. })
                            .paint_at(ui, cover);
                        wanted.push((id.clone(), art.clone()))
                    }
                    let space = rr.right() - 42. - tx;
                    text(p, tx, cy - 9., space, title, 15., WHITE);
                    text(p, tx, cy + 10., space, &by, 12.5, MUTED);
                    if button.hovered() || selected {
                        glyph(
                            p,
                            pos2(rr.right() - 22., cy),
                            if matches!(row, Hit::Track(_)) {
                                "play"
                            } else {
                                "right"
                            },
                            LILAC,
                        )
                    }
                }
            });
        if let Some(term) = remove {
            q.recent.retain(|s| s != &term);
            q.cursor = None;
            input.request_focus()
        }
        if ctx.input(|i| {
            i.pointer.any_pressed()
                && i.pointer
                    .interact_pos()
                    .is_some_and(|p| !search.contains(p) && !area.response.rect.contains(p))
        }) {
            q.open = false
        }
        if let Some(chosen) = chosen {
            q.open = false;
            q.cursor = None;
            input.surrender_focus();
            match chosen {
                Hit::Query(query, _) => {
                    self.query = query;
                    self.search(ctx)
                }
                Hit::Artist(a) | Hit::Album(a) => {
                    self.remember_term();
                    self.collection(ctx, a.id, a.title)
                }
                Hit::Track(song) => {
                    self.remember_term();
                    self.play(ctx, song)
                }
            }
        }
        self.covers(ctx, wanted)
    }
}

pub(super) fn local_match(s: &Song, query: &str) -> bool {
    fn fold(value: &str) -> String {
        value
            .to_lowercase()
            .replace('ı', "i")
            .replace('\u{307}', "")
    }
    let q = fold(query);
    let target = fold(&format!("{} {} {}", s.title, s.artist, s.album));
    !q.trim().is_empty()
        && q.split_whitespace().all(|part| {
            target
                .split(|c: char| !c.is_alphanumeric())
                .any(|w| w.starts_with(part))
                || target.contains(part) && part.chars().count() > 3
        })
}
