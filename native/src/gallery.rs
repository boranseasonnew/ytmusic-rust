// The gallery shares navigation, playback and texture storage with list view.
#[derive(Clone, Copy, PartialEq)]
enum Rail {
    History,
    Picks,
    Albums,
    Artists,
    Saved,
    Personal,
    AccountHistory,
    Likes,
}
impl Rail {
    fn label(self) -> &'static str {
        match self {
            Self::History => both("Tekrar dinle", "Listen again"),
            Self::Picks => t("Hızlı seçimler"),
            Self::Albums => t("Albümler ve listeler"),
            Self::Artists => both("Sanatçılar", "Artists"),
            Self::Saved => t("Favoriler"),
            Self::Personal => both("Sana özel", "For you"),
            Self::AccountHistory => both("YouTube geçmişin", "Your YouTube history"),
            Self::Likes => both("Beğendiğin müzikler", "Liked music"),
        }
    }
}
// Artwork on two shelves may differ only in requested thumbnail size.
fn cover_key(song: &Song) -> &str {
    if song.art.is_empty() {
        return &song.id;
    }
    let path = song.art.split(['?', '#']).next().unwrap_or(&song.art);
    path.split_once("=w").map_or(path, |(base, _)| base)
}

// Preserve every song and the ordering of chronological/user-created lists.
// Only recommendation shelves yield their first slots to different covers.
fn varied_order<'a>(
    songs: &'a [Song],
    shown: &mut std::collections::HashSet<&'a str>,
    page: usize,
) -> Vec<usize> {
    let mut fresh = Vec::new();
    let mut later = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (i, s) in songs.iter().enumerate() {
        let key = cover_key(s);
        if !shown.contains(key) && seen.insert(key) {
            fresh.push(i);
        } else {
            later.push(i);
        }
    }
    fresh.extend(later);
    shown.extend(fresh.iter().take(page).map(|&i| cover_key(&songs[i])));
    fresh
}
#[test]
fn varied_rails_prefer_new_art_without_losing_or_mutating_songs() {
    let make = |name: &str| Song {
        id: name.into(),
        art: format!("cover/{name}"),
        ..Default::default()
    };
    let songs = ["blue=w80", "blue=w200", "red", "gold", "red"].map(make);
    let mut seen = std::collections::HashSet::from(["cover/gold"]);
    let order = varied_order(&songs, &mut seen, 2);
    assert_eq!(order, [0, 2, 1, 3, 4]);
    assert_eq!(songs[1].id, "blue=w200");
    assert_eq!(seen.len(), 3);
}
struct GalleryResult {
    action: Option<Action>,
    play: Option<Vec<Song>>,
    art: Vec<(String, String)>,
}
impl Home {
    fn gallery(
        &mut self,
        ui: &mut Ui,
        bounds: Rect,
        age: f32,
        placeholder: &TextureHandle,
        interactive: bool,
        profile: &crate::account::profile::Profile,
    ) -> GalleryResult {
        let mut result = GalleryResult {
            action: None,
            play: None,
            art: vec![],
        };
        let w = bounds.width() - 9.;
        let gap = if w >= 900. { 19. } else { 14. };
        let cols = (((w + gap) / (self.tile_size + gap)).round() as usize).clamp(3, 12);
        let cell = (w + gap) / cols as f32;
        let side = cell - gap;
        let mut seen = std::collections::HashSet::new();
        let mut people = Vec::new();
        let mut albums = Vec::new();
        let empty = String::new();
        for collection in &self.shelves {
            if collection.id.starts_with("UC") {
                if seen.insert(&collection.id) {
                    people.push((&collection.id, &collection.art, &collection.title));
                }
            } else {
                albums.push(collection);
            }
        }
        for song in &self.feed {
            if !song.artist_id.is_empty() && !song.artist.is_empty() && seen.insert(&song.artist_id)
            {
                people.push((&song.artist_id, &empty, &song.artist));
            }
        }
        let mut rails = Vec::new();
        for (kind, songs, visible) in [
            (Rail::Personal, &profile.picks, self.show_personal),
            (Rail::Likes, &profile.likes, self.show_account_likes),
            (
                Rail::AccountHistory,
                &profile.history,
                self.show_account_history,
            ),
        ] {
            if visible && !songs.is_empty() {
                rails.push((kind, songs.len()));
            }
        }
        if self.show_history && self.library.remember && !self.library.recent.is_empty() {
            rails.push((Rail::History, self.library.recent.len()))
        }
        if self.show_picks && !self.feed.is_empty() {
            rails.push((Rail::Picks, self.feed.len()))
        }
        if self.shelves_enabled && !albums.is_empty() {
            rails.push((Rail::Albums, albums.len()))
        }
        if self.show_saved && !self.library.favorites.is_empty() {
            rails.push((Rail::Saved, self.library.favorites.len()))
        }
        if self.show_artists && !people.is_empty() {
            rails.push((Rail::Artists, people.len()))
        }
        if rails.is_empty() {
            label(
                ui.painter(),
                bounds.left(),
                bounds.top() + 28.,
                both(
                    "Gösterilecek bölüm yok. Ayarlar’da Ana sayfa’yı aç.",
                    "No sections to show. Open Home in Settings.",
                ),
                15.,
                SOFT,
            );
            return result;
        }
        let rows = |kind: Rail, n: usize| {
            if kind == Rail::Picks && self.double_rows && n > cols && bounds.height() > 595. {
                2
            } else {
                1
            }
        };
        let mut shown = std::collections::HashSet::new();
        for (kind, _) in &rails {
            let list = match kind {
                Rail::History => &self.library.recent,
                Rail::AccountHistory => &profile.history,
                Rail::Saved => &self.library.favorites,
                Rail::Likes => &profile.likes,
                _ => continue,
            };
            shown.extend(list.iter().take(cols).map(cover_key));
        }
        let personal = if self.show_personal {
            varied_order(&profile.picks, &mut shown, cols)
        } else {
            vec![]
        };
        let picks = varied_order(&self.feed, &mut shown, cols * 2);
        let total = rails
            .iter()
            .map(|(kind, n)| 55. + rows(*kind, *n) as f32 * (side + 76.))
            .sum::<f32>();
        let limit = (total - bounds.height()).max(0.);
        let ctx = ui.ctx().clone();
        if interactive
            && !self.quick.open
            && self.dialog.is_none()
            && ui.rect_contains_pointer(bounds)
        {
            self.scroll -= ctx.input(|i| i.smooth_scroll_delta.y);
        }
        self.scroll = self.scroll.clamp(0., limit);
        if limit > 0. {
            let h = bounds.height();
            let thumb = (h * h / total).max(32.);
            let rail = Rect::from_min_max(
                pos2(bounds.right() - 6., bounds.top()),
                bounds.right_bottom() + vec2(8., 0.),
            );
            let drag = ui
                .interact(
                    rail,
                    Id::new("browse-gallery-scroll"),
                    Sense::click_and_drag(),
                )
                .on_hover_cursor(CursorIcon::PointingHand);
            if drag.dragged() || drag.clicked() {
                if let Some(pos) = drag.interact_pointer_pos() {
                    self.scroll =
                        limit * ((pos.y - bounds.top() - thumb / 2.) / (h - thumb)).clamp(0., 1.);
                }
            }
            ui.painter().rect_filled(
                Rect::from_min_size(
                    pos2(
                        bounds.right(),
                        bounds.top() + (h - thumb) * self.scroll / limit,
                    ),
                    vec2(4., thumb),
                ),
                3.,
                if drag.hovered() || drag.dragged() {
                    LILAC
                } else {
                    Color32::from_white_alpha(46)
                },
            );
        }
        let mut navigate = None;
        ui.scope_builder(UiBuilder::new().max_rect(bounds), |ui| {
            ui.set_clip_rect(bounds);
            let p = ui.painter().clone();
            let x = bounds.left();
            let mut y = bounds.top() - self.scroll;
            for (kind, n) in rails {
                let row_count = rows(kind, n);
                let page = cols * row_count;
                let offset = &mut self.rail_pos[kind as usize];
                *offset = (*offset / page) * page;
                if *offset >= n {
                    *offset = 0
                }
                let songs = match kind {
                    Rail::History => &self.library.recent,
                    Rail::Saved => &self.library.favorites,
                    Rail::Personal => &profile.picks,
                    Rail::AccountHistory => &profile.history,
                    Rail::Likes => &profile.likes,
                    _ => &self.feed,
                };
                let order = match kind {
                    Rail::Picks => Some(&picks),
                    Rail::Personal => Some(&personal),
                    _ => None,
                };
                let batch = |shuffle| {
                    if let Some(idx) = order {
                        Self::batch(idx.iter().map(|&i| &songs[i]), shuffle)
                    } else {
                        Self::batch(songs.iter(), shuffle)
                    }
                };
                let cy = y + 22.;
                let right = x + w;
                if cy >= bounds.top() - 16. && cy < bounds.bottom() + 12. {
                    ui.push_id(("shelf", kind as usize), |ui| {
                        let start = *offset;
                        heading(ui, pos2(x, cy), w, kind.label(), offset, page, n);
                        if start != *offset {
                            ui.ctx().request_repaint()
                        }
                        let end = if n > page { right - 94. } else { right };
                        if !matches!(kind, Rail::Artists | Rail::Albums) {
                            let tip = match kind {
                                Rail::History => t("Geçmiş"),
                                Rail::Saved => t("Favoriler"),
                                _ => t("Keşfet"),
                            };
                            if matches!(kind, Rail::History | Rail::Saved | Rail::Picks)
                                && icon(ui, pos2(end - 15., cy), "lists", tip, false)
                            {
                                navigate = Some(match kind {
                                    Rail::History => Page::History,
                                    Rail::Saved => Page::Favorites,
                                    _ => Page::Explore,
                                });
                            }
                            if icon(ui, pos2(end - 61., cy), "shuffle", t("Karıştır"), false) {
                                if self.keep_shuffle {
                                    self.shuffle_lists = true;
                                }
                                result.play = Some(batch(true))
                            }
                            let play = pos2(end - 104., cy);
                            p.circle_filled(play, 16., LILAC.gamma_multiply(0.16));
                            if icon(ui, play, "play", t("Tümünü çal"), true) {
                                if self.keep_shuffle {
                                    self.shuffle_lists = false;
                                }
                                result.play = Some(batch(false))
                            }
                        }
                    });
                }
                y += 55.;
                for j in 0..(n - *offset).min(page) {
                    let raw = *offset + j;
                    let idx = order.map_or(raw, |v| v[raw]);
                    let top = y + (j / cols) as f32 * (side + 76.);
                    if top > bounds.bottom() || top + side + 50. < bounds.top() {
                        continue;
                    }
                    let left = x + (j % cols) as f32 * cell;
                    let (fade, dy) = desktop::arrival(age, j % cols);
                    let (id, art, label, sub) = match kind {
                        Rail::Albums => {
                            let v = albums[idx];
                            (&v.id, &v.art, &v.title, v.subtitle.as_str())
                        }
                        Rail::Artists => {
                            let (id, art, title) = people[idx];
                            (id, art, title, t("Sanatçı"))
                        }
                        _ => {
                            let s = &songs[idx];
                            (&s.id, &s.art, &s.title, s.artist.as_str())
                        }
                    };
                    let artist = kind == Rail::Artists;
                    let track = !matches!(kind, Rail::Artists | Rail::Albums);
                    let card = Rect::from_min_size(pos2(left, top + dy), Vec2::splat(side));
                    let radius = if artist { side * 0.5 } else { 8. };
                    let clip = card.intersect(bounds);
                    let mut hover = false;
                    if interactive && clip.is_positive() && !self.quick.open {
                        let r = hit(ui, clip, ("cover", kind as usize, id))
                            .on_hover_text(format!("{label} · {sub}"));
                        hover = r.hovered();
                        if r.clicked() {
                            result.action = Some(match kind {
                                Rail::Artists => Action::Collection(id.clone(), label.clone()),
                                Rail::Albums => Action::Collection(id.clone(), label.clone()),
                                _ => Action::Play(songs[idx].clone()),
                            });
                        }
                        if r.secondary_clicked() && track {
                            result.action = Some(Action::Details(songs[idx].clone()))
                        }
                    }
                    if artist && !self.covers.contains_key(id) {
                        let colors = [(61, 48, 84), (42, 62, 88), (88, 49, 63), (32, 76, 76)];
                        let ordinal = id.bytes().map(usize::from).sum::<usize>();
                        let (r, g, b) = colors[ordinal % colors.len()];
                        p.circle_filled(
                            card.center(),
                            radius,
                            Color32::from_rgb(r, g, b).gamma_multiply(fade),
                        );
                        let initials = label
                            .split_whitespace()
                            .filter_map(|v| v.chars().next())
                            .take(2)
                            .collect::<String>()
                            .to_uppercase();
                        p.text(
                            card.center(),
                            Align2::CENTER_CENTER,
                            initials,
                            FontId::proportional(side * 0.29),
                            WHITE.gamma_multiply(fade),
                        );
                    } else {
                        let tex = self.covers.get(id).unwrap_or(placeholder);
                        Image::new(tex)
                            .corner_radius(radius)
                            .tint(WHITE.gamma_multiply(fade))
                            .paint_at(ui, card);
                    }
                    if !art.is_empty() && !self.covers.contains_key(id) {
                        result.art.push((id.clone(), art.clone()));
                    }
                    if hover {
                        p.rect_filled(card, radius, Color32::from_black_alpha(62));
                        let at = if artist {
                            card.center()
                        } else {
                            card.right_bottom() - vec2(29., 29.)
                        };
                        p.circle_filled(at, 19., WHITE);
                        glyph(&p, at, if track { "play" } else { "right" }, Color32::BLACK)
                    }
                    let active = track && self.current.as_ref().is_some_and(|s| s.id == *id);
                    if active {
                        p.rect_stroke(
                            card,
                            radius,
                            Stroke::new(2.0_f32, LILAC.gamma_multiply(fade)),
                            StrokeKind::Inside,
                        );
                    }
                    let ty = card.bottom() + 18.;
                    let visible =
                        |center: f32| center >= bounds.top() + 9. && center <= bounds.bottom() - 9.;
                    if visible(ty) {
                        text(
                            &p,
                            left,
                            ty,
                            side - if track { 26. } else { 0. },
                            label,
                            15.,
                            if active { LILAC } else { WHITE }.gamma_multiply(fade),
                        );
                    }
                    if visible(ty + 21.) {
                        text(
                            &p,
                            left,
                            ty + 21.,
                            side - 2.,
                            sub,
                            13.,
                            MUTED.gamma_multiply(fade),
                        );
                    }
                    if track && visible(ty) {
                        let at = pos2(card.right() - 12., ty);
                        if !interactive || self.quick.open {
                            glyph(&p, at, "more", SOFT);
                        } else if icon(ui, at, "more", t("Diğer"), false) {
                            result.action = Some(Action::Details(songs[idx].clone()))
                        }
                    }
                }
                y += row_count as f32 * (side + 76.);
            }
        });
        if let Some(page) = navigate {
            self.go(page, &ctx)
        }
        result
    }
}
