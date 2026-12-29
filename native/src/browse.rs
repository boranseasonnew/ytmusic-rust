use super::*;
include!("suggestions.rs");
include!("gallery.rs");
include!("inline_lyrics.rs");
const MUTED: Color32 = Color32::from_rgb(164, 166, 183);
const LILAC: Color32 = Color32::from_rgb(183, 166, 255);
const DIV: Color32 = Color32::from_rgba_premultiplied(21, 21, 21, 21);
const MOODS: [(&str, &str, &str); 8] = [
    ("Gece", "Night drive", "Night drive synthwave"),
    ("Odak", "Focus", "Focus instrumental"),
    ("Sakin", "Chill", "Lo-fi chill beats"),
    ("Enerji", "Energy", "Workout electronic"),
    ("Alternatif", "Indie", "Indie alternative"),
    ("Rock", "Rock", "Anadolu rock"),
    ("Akustik", "Acoustic", "Acoustic guitar"),
    ("Caz", "Jazz", "Jazz lounge"),
];
pub(crate) fn text(p: &Painter, x: f32, y: f32, width: f32, s: &str, size: f32, c: Color32) {
    if width < 1. {
        return;
    }
    let mut job = eframe::egui::text::LayoutJob::simple_singleline(
        s.into(),
        if size >= 18. {
            display(size)
        } else {
            FontId::proportional(size)
        },
        c,
    );
    job.wrap.max_width = width;
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let g = p.layout_job(job);
    p.galley(pos2(x, y - g.size().y / 2.), g, c);
}
fn hit(ui: &Ui, r: Rect, id: impl std::hash::Hash) -> Response {
    let response = ui
        .interact(r, Id::new(("prism", id)), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    if response.has_focus() && !response.hovered() {
        ui.painter().rect_stroke(
            r.shrink(1.),
            7.,
            Stroke::new(2.0_f32, LILAC),
            StrokeKind::Inside,
        );
    }
    response
}
pub(crate) fn glyph(p: &Painter, at: Pos2, name: &str, c: Color32) {
    let pt = |x: f32, y: f32| at + vec2(x, y);
    let line = |a: (f32, f32), b: (f32, f32)| {
        p.line_segment([pt(a.0, a.1), pt(b.0, b.1)], (1.65, c));
    };
    let path = |points: &[(f32, f32)]| {
        p.add(Shape::line(
            points.iter().map(|v| pt(v.0, v.1)).collect(),
            (1.65, c),
        ));
    };
    match name {
        "commands" => {
            p.rect_stroke(
                Rect::from_center_size(at, vec2(21., 15.)),
                4.,
                Stroke::new(1.45_f32, c),
                StrokeKind::Inside,
            );
            path(&[(-5., -3.), (-2., 0.), (-5., 3.)]);
            line((1., 3.), (6., 3.));
        }
        "home" => path(&[
            (-9., -1.),
            (0., -9.),
            (9., -1.),
            (8., -1.),
            (8., 8.),
            (2., 8.),
            (2., 2.),
            (-2., 2.),
            (-2., 8.),
            (-8., 8.),
            (-8., -1.),
            (-9., -1.),
        ]),
        "explore" => {
            p.circle_stroke(at, 9., (1.5, c));
            path(&[(-4., 4.), (-1., -1.), (4., -4.), (1., 1.), (-4., 4.)])
        }
        "heart" => path(&[
            (0., 7.),
            (-7., 0.),
            (-8., -3.),
            (-7., -6.),
            (-4., -7.),
            (-2., -6.),
            (0., -4.),
            (2., -6.),
            (4., -7.),
            (7., -6.),
            (8., -3.),
            (7., 0.),
            (0., 7.),
        ]),
        "history" => {
            p.circle_stroke(at, 8., (1.5, c));
            path(&[(0., -5.), (0., 0.), (4., 2.)]);
        }
        "lists" => {
            for x in [-7., -2., 3.] {
                line((x, -7.), (x + if x > 0. { 5. } else { 0. }, 7.));
            }
        }
        "queue" => {
            for y in [-5., 0., 5.] {
                line((-8., y), (if y > 0. { 1. } else { 8. }, y))
            }
            line((6., 3.), (6., 9.));
            line((3., 6.), (9., 6.));
        }
        "file" => path(&[
            (-9., -6.),
            (-3., -6.),
            (-1., -4.),
            (9., -4.),
            (9., 7.),
            (-9., 7.),
            (-9., -6.),
        ]),
        "search" => {
            p.circle_stroke(pt(-2., -2.), 6., (1.6, c));
            line((2., 2.), (8., 8.))
        }
        "account" => {
            p.circle_stroke(pt(0., -4.), 3.6, (1.6, c));
            path(&[
                (-7., 8.),
                (-6., 4.),
                (-3., 2.),
                (3., 2.),
                (6., 4.),
                (7., 8.),
            ])
        }
        "settings" => {
            for (x, y) in [(3., -6.), (-3., 0.), (2., 6.)] {
                line((-8., y), (x - 2., y));
                line((x + 2., y), (8., y));
                p.circle_stroke(pt(x, y), 2., (1.4, c));
            }
        }
        "lyrics" => {
            p.circle_stroke(pt(3., -3.), 5., (1.6, c));
            path(&[(-2., -3.), (-9., 7.), (-7., 9.), (3., 2.)]);
        }
        "play" => {
            p.add(Shape::convex_polygon(
                vec![pt(-5., -8.), pt(8., 0.), pt(-5., 8.)],
                c,
                Stroke::NONE,
            ));
        }
        "pause" => {
            for x in [-3.5, 3.5] {
                p.rect_filled(Rect::from_center_size(pt(x, 0.), vec2(3.5, 15.)), 1., c);
            }
        }
        "next" | "prev" => {
            let d = if name == "next" { 1. } else { -1. };
            p.add(Shape::convex_polygon(
                vec![pt(-6. * d, -7.), pt(4. * d, 0.), pt(-6. * d, 7.)],
                c,
                Stroke::NONE,
            ));
            line((6. * d, -7.), (6. * d, 7.));
        }
        "volume" => {
            path(&[
                (-8., -3.),
                (-5., -3.),
                (0., -7.),
                (0., 7.),
                (-5., 3.),
                (-8., 3.),
                (-8., -3.),
            ]);
            path(&[(4., -4.), (6., 0.), (4., 4.)])
        }
        "left" => path(&[(2., -5.), (-3., 0.), (2., 5.)]),
        "right" => path(&[(-2., -5.), (3., 0.), (-2., 5.)]),
        "more" => {
            for y in [-5., 0., 5.] {
                p.circle_filled(pt(0., y), 1.5, c);
            }
        }
        "shuffle" => {
            path(&[(-8., -5.), (-4., -5.), (4., 5.), (8., 5.)]);
            path(&[(-8., 5.), (-4., 5.), (-2., 2.)]);
            path(&[(2., -2.), (4., -5.), (8., -5.)]);
            for y in [-5., 5.] {
                path(&[(6., y - 2.), (8., y), (6., y + 2.)])
            }
        }
        "repeat" => {
            path(&[(-8., 0.), (-8., -3.), (-5., -6.), (6., -6.)]);
            path(&[(3., -9.), (6., -6.), (3., -3.)]);
            path(&[(8., 0.), (8., 3.), (5., 6.), (-6., 6.)]);
            path(&[(-3., 3.), (-6., 6.), (-3., 9.)])
        }
        "refresh" => {
            path(&[
                (7., -3.),
                (3., -7.),
                (-3., -7.),
                (-7., -3.),
                (-7., 3.),
                (-3., 7.),
                (3., 7.),
                (7., 3.),
            ]);
            path(&[(7., -8.), (7., -3.), (2., -3.)]);
        }
        "minus" => line((-5., 0.), (5., 0.)),
        "device" => {
            path(&[(-5., 4.), (-5., -6.), (6., -8.), (6., 2.)]);
            p.circle_filled(pt(-8., 5.), 3.5, c);
            p.circle_filled(pt(3., 3.), 3.5, c);
        }
        "plus" => {
            line((-6., 0.), (6., 0.));
            line((0., -6.), (0., 6.))
        }
        "mini" => {
            path(&[(-9., -6.), (9., -6.), (9., 6.), (-9., 6.), (-9., -6.)]);
            p.rect_filled(Rect::from_min_size(pt(0., 0.), vec2(7., 4.)), 1., c);
        }
        _ => {}
    }
}
// Use the more colorful half of the cover. Map dark colors to a lighter
// shade of the same hue so the playback indicator survives near-black art.
fn loop_color(colors: [[f32; 3]; 2]) -> Color32 {
    let spread = |c: [f32; 3]| {
        let lo = c[0].min(c[1]).min(c[2]);
        (lo, c[0].max(c[1]).max(c[2]) - lo)
    };
    let c = if spread(colors[1]).1 > spread(colors[0]).1 {
        colors[1]
    } else {
        colors[0]
    };
    let (lo, delta) = spread(c);
    if delta < 1. {
        return Color32::from_gray(235);
    }
    let [r, g, b] = c.map(|x| (110. + 145. * (x - lo) / delta).round() as u8);
    Color32::from_rgb(r, g, b)
}

pub(crate) fn repeat_control(
    ui: &Ui,
    at: Pos2,
    m: &mut crate::Player,
    ab: &mut [Option<f32>; 2],
    colors: [[f32; 3]; 2],
) {
    let region = ab.iter().all(Option::is_some);
    let count = m.extra_plays();
    let on = m.repeat || region || count > 0;
    let tip = if region {
        both("A–B döngüsünü kapat", "Stop A–B loop")
    } else if count > 0 {
        both("Kalan tekrarları iptal et", "Cancel remaining plays")
    } else if on {
        both("Döngü açık · Kapat", "Repeat on · Turn off")
    } else {
        both(
            "Döngü kapalı · Parçayı tekrarla",
            "Repeat off · Repeat track",
        )
    };
    let hit = hit(
        ui,
        Rect::from_center_size(at, vec2(34., 38.)),
        "repeat-toggle",
    )
    .on_hover_text(tip);
    if hit.clicked() {
        if m.set_looping(!on) && region {
            *ab = [None, None];
            m.set_region(*ab);
        }
        ui.ctx().request_repaint();
    }
    let count = m.extra_plays();
    let on = m.repeat || ab.iter().all(Option::is_some) || count > 0;
    let p = ui.painter();
    if hit.hovered() {
        p.circle_filled(at, 16., DIV);
    }
    let tint = loop_color(colors);
    glyph(
        p,
        at,
        "repeat",
        if on {
            tint
        } else if hit.hovered() {
            WHITE
        } else {
            SOFT
        },
    );
    if on {
        let dot = at + vec2(0., 15.);
        p.circle_filled(dot, 4.1, Color32::from_black_alpha(200));
        p.circle_filled(dot, 3.1, tint);
    }
    if count > 0 {
        label(p, at.x + 12., at.y - 11., &format!("+{count}"), 11., tint);
    }
}
#[test]
fn repeat_indicator_uses_cover_hue_and_stays_bright() {
    let dark = loop_color([[0.; 3], [2., 1., 0.]]);
    let blue = loop_color([[0., 8., 64.], [12., 12., 12.]]);
    assert!(dark.r() > dark.g() && dark.g() > dark.b() && dark.b() >= 110);
    assert!(blue.b() > blue.g() && blue.b() > blue.r());
    assert_eq!(loop_color([[0.; 3]; 2]), Color32::from_gray(235));
}
pub(crate) fn icon(ui: &Ui, at: Pos2, name: &str, tip: &str, active: bool) -> bool {
    let h = hit(
        ui,
        Rect::from_center_size(at, Vec2::splat(32.)),
        (name, at.y as i32, at.x as i32),
    )
    .on_hover_text(tip);
    if h.hovered() {
        ui.painter().circle_filled(at, 16., DIV);
    }
    glyph(
        ui.painter(),
        at,
        name,
        if active {
            LILAC
        } else if h.hovered() {
            WHITE
        } else {
            SOFT
        },
    );
    h.clicked()
}
fn nav(ui: &Ui, w: f32, y: f32, kind: &str, name: &str, active: bool) -> bool {
    let p = ui.painter();
    let r = Rect::from_min_size(pos2(12., y - 19.), vec2(w - 24., 38.));
    let mut h = hit(ui, r, ("side", kind));
    if w <= 100. {
        h = h.on_hover_text(t(name));
    }
    if active || h.hovered() {
        p.rect_filled(
            r,
            10.,
            if active {
                Color32::from_rgb(49, 45, 70)
            } else {
                DIV
            },
        );
    }
    let c = if active {
        Color32::from_rgb(211, 199, 255)
    } else if h.hovered() {
        WHITE
    } else {
        SOFT
    };
    glyph(p, pos2(33., y), kind, c);
    if w > 100. {
        text(p, 55., y, w - 73., t(name), 14., c)
    }
    h.clicked()
}
fn heading(
    ui: &Ui,
    origin: Pos2,
    w: f32,
    name: &str,
    index: &mut usize,
    step: usize,
    total: usize,
) {
    let Pos2 { x, y } = origin;
    let title_width = if total > step { w - 88. } else { w };
    text(ui.painter(), x, y, title_width, name, 22., WHITE);
    if total > step {
        for dx in [56., 16.] {
            ui.painter().circle_stroke(
                pos2(x + w - dx, y),
                15.,
                Stroke::new(1.0_f32, Color32::from_white_alpha(40)),
            );
        }
        if icon(ui, pos2(x + w - 56., y), "left", t("Geri"), false) {
            *index = if *index == 0 {
                (total - 1) / step * step
            } else {
                index.saturating_sub(step)
            }
        }
        if icon(ui, pos2(x + w - 16., y), "right", t("Sonraki"), false) {
            *index = if *index + step >= total {
                0
            } else {
                *index + step
            }
        }
    }
}
enum Action {
    Collection(String, String),
    Next(Song),
    Play(Song),
    Save(Song),
    Queue(Song),
    Details(Song),
    Link(Song, std::path::PathBuf),
}
fn row(
    ui: &Ui,
    home: &Home,
    song: &Song,
    r: Rect,
    clip: Rect,
    texture: TextureId,
    alpha: f32,
) -> Option<Action> {
    let p = ui.painter().with_clip_rect(clip);
    let y = r.center().y;
    let right = r.right();
    let start = r.left() + 5.;
    let compact = r.height() < 55.;
    let extra = if compact { 32. } else { 150. };
    let body = Rect::from_min_max(r.min, r.max - vec2(extra, 0.)).intersect(clip);
    let h = hit(ui, body, ("play-song", &song.id))
        .on_hover_text(format!("{}\n{}", song.title, song.artist));
    let current = home.current.as_ref().is_some_and(|s| s.id == song.id);
    if h.hovered() || current {
        p.rect_filled(
            r,
            8.,
            Color32::from_white_alpha(if current { 18 } else { 12 }),
        );
    }
    let side = if compact { 40. } else { 46. };
    let art = Rect::from_center_size(pos2(start + side / 2., y), Vec2::splat(side));
    p.add(Shape::rect_filled(art, 6., Color32::from_rgb(39, 39, 52)));
    p.add(
        eframe::egui::epaint::RectShape::filled(art, 6., WHITE.gamma_multiply(alpha))
            .with_texture(texture, Rect::from_min_max(Pos2::ZERO, pos2(1., 1.))),
    );
    if h.hovered() {
        p.rect_filled(art, 6., Color32::from_black_alpha(110));
        glyph(&p, art.center(), "play", WHITE)
    }
    let x = art.right() + 11.;
    let w = right - extra - x;
    text(
        &p,
        x,
        y - 10.,
        w,
        &song.title,
        14.,
        if current { LILAC } else { WHITE }.gamma_multiply(alpha),
    );
    text(
        &p,
        x,
        y + 10.,
        w,
        &song.artist,
        12.6,
        MUTED.gamma_multiply(alpha),
    );
    let control = |offset, name: &str, tip: &str, active: bool| {
        let at = pos2(right - offset, y);
        let rr = Rect::from_center_size(at, Vec2::splat(30.)).intersect(clip);
        if !rr.is_positive() {
            return false;
        }
        let h = hit(ui, rr, (name, &song.id)).on_hover_text(t(tip));
        if h.hovered() {
            p.circle_filled(at, 15., DIV);
        }
        glyph(
            &p,
            at,
            name,
            if active {
                LILAC
            } else if h.hovered() {
                WHITE
            } else {
                MUTED
            },
        );
        h.clicked()
    };
    if h.clicked() {
        return Some(Action::Play(song.clone()));
    }
    if h.secondary_clicked() || control(15., "more", "Diğer", false) {
        return Some(Action::Details(song.clone()));
    }
    if !compact {
        text(&p, right - 148., y, 54., &song.duration, 13., MUTED);
        if control(
            85.,
            "heart",
            "Favoriler",
            home.library.favorites.iter().any(|s| s.id == song.id),
        ) {
            return Some(Action::Save(song.clone()));
        }
        if control(50., "queue", "Sıraya ekle", false) {
            return Some(Action::Queue(song.clone()));
        }
    }
    None
}

impl App {
    pub fn browse(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        let p = ui.painter().clone();
        let screen = ui.max_rect();
        let w = screen.width();
        let h = screen.height();
        let bottom = h - 78.;
        if self.sound_open
            && (self.settings
                || self.account.open
                || self.show_queue
                || self.home.dialog_open()
                || ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)))
        {
            self.sound_open = false;
        }
        let sidebar = if !self.home.left_labels || w < 925. {
            66.
        } else {
            (w * 0.167).clamp(177., 215.)
        };
        let inset = (w * 0.026).clamp(20., 44.);
        let x = sidebar + inset;
        let right = w - inset;
        let width = right - x;
        p.rect_filled(screen, 0., Color32::from_rgb(17, 17, 24));
        let main = Rect::from_min_max(
            pos2(if self.home.inline_lyrics { 0. } else { sidebar }, 0.),
            pos2(w, bottom),
        );
        if self.home.flat_home {
            p.rect_filled(main, 0., Color32::from_rgb(12, 12, 17));
        } else {
            art::background(
                &p,
                main,
                0.,
                self.features
                    .palette()
                    .unwrap_or([[7., 6., 3.], [18., 14., 11.]]),
                255,
            );
        }
        if !self.home.inline_lyrics {
            p.line_segment([pos2(sidebar, 0.), pos2(sidebar, bottom)], (1., DIV));
        }
        crate::prism_mark(&p, pos2(33., 36.));
        if w >= 925.
            && !self.home.inline_lyrics
            && hit(
                ui,
                Rect::from_min_size(pos2(9., 13.), vec2(sidebar - 18., 46.)),
                "prism-nav",
            )
            .on_hover_text(both(
                "Menüyü genişlet veya daralt",
                "Expand or collapse navigation",
            ))
            .clicked()
        {
            self.home.left_labels = !self.home.left_labels;
        }
        if sidebar > 100. {
            let title = self.features.menus.title();
            if title == "Prism" {
                label(&p, 57., 35., title, 23., WHITE)
            } else {
                text(&p, 57., 35., sidebar - 67., title, 19., WHITE)
            }
        }
        let home = &mut self.home;
        if !home.fetched && home.auto_feed && !cfg!(test) {
            home.fetch(&ctx)
        }
        if !home.inline_lyrics {
            for (y, kind, name, page) in [
                (97., "home", "Ana sayfa", Page::Home),
                (140., "explore", "Keşfet", Page::Explore),
                (215., "heart", "Favoriler", Page::Favorites),
                (258., "history", "Geçmiş", Page::History),
                (301., "lists", "Çalma listeleri", Page::Lists),
                (344., "device", "Müziğim", Page::Device),
            ] {
                if page == Page::Device && bottom < 470. {
                    continue;
                }
                if nav(
                    ui,
                    sidebar,
                    y,
                    kind,
                    name,
                    home.page == page
                        || (page == Page::Lists && matches!(home.page, Page::List(_))),
                ) {
                    home.go(page, &ctx)
                }
            }
            if sidebar > 100. {
                text(
                    &p,
                    25.,
                    179.,
                    sidebar - 35.,
                    &t("Kitaplık").to_uppercase(),
                    11.,
                    MUTED,
                );
                let slots = ((bottom - 489.) / 32.).max(0.) as usize;
                let cloud = cloud_shortcuts(&mut self.account, ui, sidebar, slots, &ctx);
                let mut thumbs = vec![];
                for i in 0..home.library.lists.len().min(slots - cloud) {
                    let y = 385. + (cloud + i) as f32 * 32.;
                    let r = Rect::from_min_size(pos2(18., y - 15.), vec2(sidebar - 34., 30.));
                    let list = &home.library.lists[i];
                    let link = hit(ui, r, ("playlist", i)).on_hover_text(&list.name);
                    if link.hovered() || home.page == Page::List(i) {
                        p.rect_filled(r, 6., DIV);
                    }
                    let cover = Rect::from_center_size(pos2(33., y), Vec2::splat(24.));
                    if let Some(song) = list.songs.first() {
                        let tex = home.covers.get(&song.id).unwrap_or(&self.default_art);
                        Image::new(tex).corner_radius(5.).paint_at(ui, cover);
                        thumbs.push((song.id.clone(), song.art.clone()));
                    } else {
                        p.rect_filled(cover, 5., DIV);
                        glyph(&p, cover.center(), "lists", SOFT);
                    }
                    text(
                        &p,
                        54.,
                        y,
                        sidebar - 74.,
                        &list.name,
                        13.,
                        if home.page == Page::List(i) {
                            LILAC
                        } else if link.hovered() {
                            WHITE
                        } else {
                            SOFT
                        },
                    );
                    if link.clicked() {
                        home.go(Page::List(i), &ctx)
                    }
                }
                home.covers(&ctx, thumbs);
            } else {
                p.line_segment([pos2(20., 177.), pos2(46., 177.)], (1., DIV));
                let slots = ((bottom - 465.) / 48.).max(0.) as usize;
                let cloud = cloud_shortcuts(&mut self.account, ui, sidebar, slots, &ctx);
                let mut open_list = None;
                let mut thumbs = vec![];
                for (i, list) in home.library.lists.iter().take(slots - cloud).enumerate() {
                    let r = Rect::from_min_size(
                        pos2(15., 378. + (cloud + i) as f32 * 48.),
                        Vec2::splat(36.),
                    );
                    let b = hit(ui, r, ("list-link", i)).on_hover_text(&list.name);
                    if let Some(song) = list.songs.first() {
                        let tex = home.covers.get(&song.id).unwrap_or(&self.default_art);
                        Image::new(tex).corner_radius(7.).paint_at(ui, r);
                        thumbs.push((song.id.clone(), song.art.clone()));
                    } else {
                        p.rect_filled(r, 7., DIV);
                        glyph(&p, r.center(), "lists", SOFT)
                    }
                    if b.hovered() || home.page == Page::List(i) {
                        p.rect_stroke(
                            r.expand(2.),
                            8.,
                            Stroke::new(1.5_f32, LILAC),
                            StrokeKind::Inside,
                        );
                    }
                    if b.clicked() {
                        open_list = Some(i)
                    }
                }
                home.covers(&ctx, thumbs);
                if let Some(i) = open_list {
                    home.go(Page::List(i), &ctx)
                }
            }
            if bottom < 470. {
                if nav(
                    ui,
                    sidebar,
                    bottom - 76.,
                    "device",
                    "Müziğim",
                    home.page == Page::Device,
                ) {
                    home.go(Page::Device, &ctx);
                }
            } else if nav(ui, sidebar, bottom - 76., "file", "Dosya aç", false) {
                if let Some(files) = audio_dialog().pick_files() {
                    self.device.add(&files, &ctx);
                    if let Some((first, rest)) = files.split_first() {
                        match self.music.load(first) {
                            Ok(()) => {
                                home.cancel_play();
                                for f in rest {
                                    if let Err(e) = self.music.enqueue(f) {
                                        self.music.error = e;
                                        break;
                                    }
                                }
                                self.track_changed(&ctx);
                                self.music.toggle();
                                return;
                            }
                            Err(e) => home.status = e,
                        }
                    }
                }
            }
            if nav(
                ui,
                sidebar,
                bottom - 33.,
                "settings",
                "Ayarlar",
                self.settings,
            ) {
                self.settings = true
            }
        }
        let sw = (width - 284.).min(560.);
        let search = Rect::from_min_size(
            pos2((x + (width - sw) * 0.5).min(right - 158. - sw).max(x), 16.),
            vec2(sw, 41.),
        );
        p.rect_filled(
            search,
            20.,
            Color32::from_white_alpha(if home.quick.open { 36 } else { 22 }),
        );
        if home.quick.open {
            p.rect_stroke(
                search,
                20.,
                Stroke::new(1.0_f32, LILAC.gamma_multiply(0.7)),
                StrokeKind::Inside,
            );
        }
        if icon(
            ui,
            search.left_center() + vec2(22., 0.),
            "search",
            t("Ara"),
            false,
        ) {
            home.search(&ctx)
        }
        let can_nav = !self.sound_open
            && !home.commands.active
            && !self.settings
            && !self.show_queue
            && !self.account.open
            && home.dialog.is_none()
            && !ctx.wants_keyboard_input();
        if can_nav && !home.quick.open && (!self.music.preview() || home.inline_lyrics) {
            let delta = ctx.input(|i| {
                if i.modifiers.any() {
                    return 0.;
                }
                if i.key_pressed(Key::ArrowLeft) {
                    -1.
                } else if i.key_pressed(Key::ArrowRight) {
                    1.
                } else {
                    0.
                }
            });
            if delta != 0. {
                self.style.browse = None;
                self.music
                    .seek(self.music.time() + delta * self.features.seek_step);
            }
        }
        if can_nav
            && ctx.input(|i| i.modifiers.command && !i.modifiers.shift && i.key_pressed(Key::Z))
        {
            home.library.undo();
        }
        for (forward, marker, code, title, at, enabled) in [
            (
                false,
                "left",
                Key::ArrowLeft,
                t("Geri"),
                x + 14.,
                home.inline_lyrics || !home.back.is_empty(),
            ),
            (
                true,
                "right",
                Key::ArrowRight,
                both("İleri", "Forward"),
                x + 52.,
                !home.inline_lyrics && !home.forward.is_empty(),
            ),
        ] {
            let at = pos2(at, 36.);
            if enabled {
                if icon(ui, at, marker, title, false)
                    || can_nav
                        && ctx.input(|i| {
                            i.modifiers.alt && i.key_pressed(code)
                                || i.pointer.button_pressed(if forward {
                                    PointerButton::Extra2
                                } else {
                                    PointerButton::Extra1
                                })
                        })
                {
                    if home.inline_lyrics {
                        home.inline_lyrics = false;
                        self.style.browse = None;
                        ctx.request_repaint();
                    } else {
                        home.travel(&ctx, forward);
                    }
                }
            } else {
                glyph(&p, at, marker, Color32::from_gray(79))
            }
        }
        if !home.inline_lyrics
            && search.left() - x > 109.
            && matches!(home.page, Page::Home | Page::Explore)
            && icon(
                ui,
                pos2(x + 92., 36.),
                "refresh",
                both("Önerileri yenile", "Refresh picks"),
                home.fetching,
            )
            && !home.fetching
        {
            home.reset_paging();
            home.fetch(&ctx)
        }
        let input = ui.put(
            Rect::from_min_max(search.min + vec2(45., 7.), search.max - vec2(64., 7.)),
            TextEdit::singleline(&mut home.query)
                .id_salt("discover-search")
                .frame(false)
                .char_limit(500)
                .font(FontId::proportional(15.))
                .hint_text(both(
                    "Şarkı, sanatçı veya albüm ara",
                    "Search songs, artists or albums",
                )),
        );
        if home.focus {
            home.quick.open = true;
            input.request_focus();
            home.focus = false
        }
        if input.has_focus() || input.changed() || input.clicked() {
            home.quick.open = true
        }
        if self.settings || self.show_queue || self.account.open || home.dialog_open() {
            home.quick.open = false
        }
        let submit =
            !home.dialog_open() && input.lost_focus() && ctx.input(|i| i.key_pressed(Key::Enter));
        if can_nav && ctx.input(|i| i.modifiers.command && i.key_pressed(Key::L)) {
            home.inline_lyrics = !home.inline_lyrics;
            home.quick.open = false;
            self.style.browse = None;
            ctx.request_repaint();
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            if can_nav && !home.quick.open {
                home.inline_lyrics = false;
                self.style.browse = None;
            }
            home.quick.open = false;
            input.surrender_focus();
        }
        if home.quick.open {
            home.suggest_ui(&ctx, search, bottom, &input, submit, &self.default_art);
        } else if submit {
            home.search(&ctx)
        }
        if home.query.is_empty() {
            let key = search.right_center() - vec2(33., 0.);
            p.rect_filled(
                Rect::from_center_size(key, vec2(47., 23.)),
                6.,
                Color32::from_white_alpha(16),
            );
            p.text(
                key,
                Align2::CENTER_CENTER,
                if cfg!(target_os = "macos") {
                    "⌘ K"
                } else {
                    "Ctrl K"
                },
                FontId::proportional(12.),
                SOFT,
            );
        } else {
            let clear = hit(
                ui,
                Rect::from_center_size(search.right_center() - vec2(20., 0.), Vec2::splat(28.)),
                "clear",
            );
            p.text(
                clear.rect.center(),
                Align2::CENTER_CENTER,
                "×",
                FontId::proportional(20.),
                SOFT,
            );
            if clear.clicked() {
                home.query.clear();
                home.go(Page::Home, &ctx);
                home.focus = true
            }
        }
        if right - search.right() > 193.
            && icon(
                ui,
                pos2(right - 163., 36.),
                "commands",
                both(
                    "Hızlı işlemler · Ctrl+Shift+P",
                    "Quick actions · Ctrl+Shift+P",
                ),
                home.commands.active,
            )
        {
            home.open_commands();
        }
        let account = Rect::from_min_size(pos2(right - 138., 17.), vec2(138., 39.));
        let c = pos2(right - 114., 36.);
        let avatar = hit(ui, Rect::from_center_size(c, Vec2::splat(40.)), "account")
            .on_hover_text(t("Hesap"));
        let login = hit(
            ui,
            Rect::from_min_max(pos2(right - 91., account.top()), account.max),
            "login-button",
        )
        .on_hover_text(
            if self.account.library_visible() || self.account.returned_to_music {
                t("Hesap")
            } else {
                both("Google ile giriş yap", "Sign in with Google")
            },
        );
        p.circle_filled(
            c,
            17.,
            if avatar.hovered() {
                Color32::from_rgb(76, 64, 110)
            } else {
                Color32::from_rgb(58, 52, 80)
            },
        );
        self.account
            .profile
            .paint(ui, Rect::from_center_size(c, Vec2::splat(34.)));
        if login.hovered() {
            p.rect_filled(login.rect, 17., DIV);
        }
        text(
            &p,
            right - 82.,
            36.,
            82.,
            if !self.account.profile.name.is_empty() {
                &self.account.profile.name
            } else if self.account.library_visible() {
                t("Kitaplık")
            } else if self.account.service_active() {
                both("Giriş açık", "Signing in")
            } else if self.account.returned_to_music {
                t("Hesap")
            } else {
                both("Giriş yap", "Sign in")
            },
            14.,
            WHITE,
        );
        if avatar.clicked()
            || login.clicked()
                && (self.account.library_visible()
                    || self.account.service_active()
                    || self.account.returned_to_music)
        {
            self.account.open = true;
        } else if login.clicked() {
            self.account.start_service(&ctx, self.legacy);
            self.account.open = true;
        }
        let progress = if home.reduce_motion {
            if home.inline_lyrics {
                1.
            } else {
                0.
            }
        } else {
            ctx.animate_bool_with_time(Id::new("inline-lyrics"), home.inline_lyrics, 0.34)
        };
        let pane = Rect::from_min_max(pos2(0., 69.), pos2(w, bottom - 3.));
        if progress >= 1. {
            self.draw_inline_lyrics(ui, pane, 1.);
            self.dock(ui, bottom, w, now);
            self.notices(ui, x, right, bottom, now);
            return;
        }
        let mut y = 78.;
        if home.moods
            && (matches!(home.page, Page::Explore | Page::Search)
                || home.page == Page::Home && (h >= 580. || home.feed.is_empty()))
        {
            let mut left = x;
            for (i, (tr, en, term)) in MOODS.iter().enumerate() {
                let name = both(tr, en);
                let size = p
                    .layout_no_wrap(name.to_string(), FontId::proportional(13.5), WHITE)
                    .size()
                    .x
                    + 28.;
                if left + size > right {
                    break;
                }
                let r = Rect::from_min_size(pos2(left, y), vec2(size, 31.));
                let b = hit(ui, r, ("mood", i));
                let selected = home.query == *term && home.page == Page::Search;
                p.rect_filled(
                    r,
                    9.,
                    if selected {
                        LILAC
                    } else {
                        Color32::from_white_alpha(if b.hovered() { 36 } else { 18 })
                    },
                );
                p.text(
                    r.center(),
                    Align2::CENTER_CENTER,
                    name,
                    FontId::proportional(13.5),
                    if selected { Color32::BLACK } else { WHITE },
                );
                if b.clicked() {
                    home.query = term.to_string();
                    home.search(&ctx)
                }
                left += size + 9.;
            }
            y += 57.;
        } else {
            y += 12.
        }
        let mut action = None;
        let mut enqueue_all = None;
        let mut wanted = vec![];
        let age = if self.eco || home.reduce_motion {
            2.
        } else {
            (now - home.started) as f32
        };
        if age < 1.2 {
            ctx.request_repaint()
        }
        if home.page == Page::Device {
            let area = Rect::from_min_max(pos2(x, y - 16.), pos2(right, bottom - 9.));
            if let Some(sel) = self.device.show(ui, area, &self.music, home.continue_list) {
                self.select_local(&ctx, sel);
                return;
            }
            if progress > 0. {
                self.draw_inline_lyrics(ui, pane, timeline::smooth(progress));
            }
            self.dock(ui, bottom, w, now);
            self.notices(ui, x, right, bottom, now);
            return;
        }
        if home.page == Page::Home
            && home.gallery_enabled
            && (!home.feed.is_empty()
                || home.show_personal && !self.account.profile.picks.is_empty()
                || home.show_account_history && !self.account.profile.history.is_empty()
                || home.show_account_likes && !self.account.profile.likes.is_empty()
                || !home.shelves.is_empty() && home.shelves_enabled
                || home.show_saved && !home.library.favorites.is_empty()
                || home.show_history && home.library.remember && !home.library.recent.is_empty())
        {
            let area = Rect::from_min_max(pos2(x, y - 18.), pos2(right, bottom - 7.));
            let content = home.gallery(
                ui,
                area,
                age,
                &self.default_art,
                progress <= 0.,
                &self.account.profile,
            );
            action = content.action;
            enqueue_all = content.play;
            wanted = content.art;
        } else if home.page == Page::Home && (!home.feed.is_empty() || !home.shelves.is_empty()) {
            let mut count = 0;
            if home.show_picks && !home.feed.is_empty() {
                let cols = if width > 1180. {
                    4
                } else if width > 805. {
                    3
                } else {
                    2
                };
                let rows = if !home.shelves_enabled {
                    (((bottom - y - 31.) / 55.).floor() as usize).clamp(2, 12)
                } else if bottom - y > 510. {
                    4
                } else if bottom - y > 395. {
                    3
                } else {
                    2
                };
                count = cols * rows;
                let step = (width + 18.) / cols as f32;
                heading(
                    ui,
                    pos2(x, y),
                    width,
                    t("Hızlı seçimler"),
                    &mut home.picks,
                    count,
                    home.feed.len(),
                );
                y += 24.;
                for (j, song) in home.feed.iter().skip(home.picks).take(count).enumerate() {
                    let (a, dy) = desktop::arrival(age, j % rows);
                    let rect = Rect::from_min_size(
                        pos2(
                            x + (j / rows) as f32 * step - 5.,
                            y + (j % rows) as f32 * 55. + dy,
                        ),
                        vec2(step - 18., 52.),
                    );
                    let tex = home.covers.get(&song.id).unwrap_or(&self.default_art);
                    if let Some(act) = row(ui, home, song, rect, main, tex.id(), a) {
                        action = Some(act)
                    }
                    if !home.covers.contains_key(&song.id) {
                        wanted.push((song.id.clone(), song.art.clone()))
                    }
                }
                y += rows as f32 * 55. + 29.;
            }
            if !home.shelves_enabled && count == 0 {
                label(
                    &p,
                    x,
                    y + 22.,
                    both(
                        "Gösterilecek bölüm yok. Ayarlar’da Ana sayfa’yı aç.",
                        "No sections to show. Open Home in Settings.",
                    ),
                    15.,
                    SOFT,
                );
            }
            if home.shelves_enabled {
                let cols = ((width / 146.).floor() as usize).clamp(4, 9);
                let cell = (width + 16.) / cols as f32;
                let size = (cell - 16.).min(bottom - y - 81.).max(56.);
                let albums = !home.shelves.is_empty();
                let n = if albums {
                    home.shelves.len()
                } else {
                    home.feed.len()
                };
                let title = if albums {
                    both("Albümler ve listeler", "Albums and playlists")
                } else {
                    t("Günün parçaları")
                };
                heading(ui, pos2(x, y), width, title, &mut home.offset, cols, n);
                y += 29.;
                for j in 0..cols.min(n) {
                    let ix = (home.offset + j) % n;
                    let (id, title, by, art) = if albums {
                        let item = &home.shelves[ix];
                        (&item.id, &item.title, &item.subtitle, &item.art)
                    } else {
                        let song = &home.feed[(count + ix) % n];
                        (&song.id, &song.title, &song.artist, &song.art)
                    };
                    let (alpha, dy) = desktop::arrival(age, j + 2);
                    let left = x + j as f32 * cell;
                    let area = Rect::from_min_size(pos2(left, y + dy), Vec2::splat(size));
                    let hover =
                        hit(ui, area, ("tile", id)).on_hover_text(format!("{title} · {by}"));
                    let tex = home.covers.get(id).unwrap_or(&self.default_art);
                    Image::new(tex)
                        .tint(WHITE.gamma_multiply(alpha))
                        .corner_radius(10.)
                        .paint_at(ui, area);
                    if hover.hovered() {
                        p.rect_filled(area, 10., Color32::from_black_alpha(50));
                        let center = area.right_bottom() - vec2(26., 26.);
                        p.circle_filled(center, 18., WHITE);
                        glyph(
                            &p,
                            center,
                            if albums { "right" } else { "play" },
                            Color32::BLACK,
                        );
                    }
                    if albums {
                        if hover.clicked() {
                            action = Some(Action::Collection(id.clone(), title.clone()))
                        }
                    } else {
                        let song = &home.feed[(count + ix) % n];
                        if hover.clicked() {
                            action = Some(Action::Play(song.clone()))
                        }
                        if hover.secondary_clicked()
                            || icon(
                                ui,
                                pos2(left + cell - 24., area.bottom() + 19.),
                                "more",
                                t("Diğer"),
                                false,
                            )
                        {
                            action = Some(Action::Details(song.clone()))
                        }
                    }
                    text(
                        &p,
                        left,
                        area.bottom() + 19.,
                        cell - if albums { 16. } else { 39. },
                        title,
                        14.,
                        WHITE.gamma_multiply(alpha),
                    );
                    text(
                        &p,
                        left,
                        area.bottom() + 39.,
                        cell - 18.,
                        by,
                        12.5,
                        MUTED.gamma_multiply(alpha),
                    );
                    if !home.covers.contains_key(id) {
                        wanted.push((id.clone(), art.clone()))
                    }
                }
            }
        } else if home.page == Page::Lists {
            text(&p, x, y, width - 326., t("Çalma listeleri"), 23., WHITE);
            if btn(
                ui,
                right - 238.,
                y,
                154.,
                if self.account.library_visible() {
                    both("Hesaptaki listeler", "Account playlists")
                } else {
                    both("Google’a bağlan", "Connect Google")
                },
                false,
            ) {
                self.account.open = true;
                if !self.account.library_visible() {
                    self.account.start_service(&ctx, self.legacy);
                }
            }
            if btn(ui, right - 76., y, 150., t("Yeni liste"), true) {
                home.dialog = Some(Dialog::Create)
            }
            y += 28.;
            if !home.library.lists.is_empty() {
                let field = Rect::from_min_size(pos2(x, y), vec2(width, 34.));
                p.rect_filled(field, 9., DIV);
                glyph(&p, field.left_center() + vec2(19., 0.), "search", SOFT);
                let edit = ui.put(
                    Rect::from_min_max(field.min + vec2(38., 6.), field.max - vec2(38., 6.)),
                    TextEdit::singleline(&mut home.list_query)
                        .id_salt("prism-list-filter")
                        .hint_text(both(
                            "Yerel listelerde ad veya #etiket ara",
                            "Find a local playlist by name or #tag",
                        ))
                        .frame(false)
                        .char_limit(52),
                );
                if edit.changed() {
                    home.scroll = 0.;
                }
                if !home.list_query.is_empty()
                    && btn(ui, right - 19., field.center().y, 32., "×", false)
                {
                    home.list_query.clear();
                    home.scroll = 0.;
                }
                y += 44.;
            }
            let indices = home.library.matching_lists(&home.list_query);
            if !home.library.lists.is_empty() && indices.is_empty() {
                label(
                    &p,
                    x,
                    y + 23.,
                    both("Eşleşen yerel liste yok", "No matching local playlists"),
                    15.,
                    SOFT,
                );
            }
            let delta = if progress <= 0.
                && !home.quick.open
                && !self.settings
                && !self.account.open
                && !self.show_queue
                && home.dialog.is_none()
                && ui.rect_contains_pointer(pane)
            {
                ctx.input(|i| i.smooth_scroll_delta.y)
            } else {
                0.
            };
            home.scroll =
                (home.scroll - delta).clamp(0., (indices.len() as f32 * 58. - bottom + y).max(0.));
            let mut go = None;
            let clip = Rect::from_min_max(pos2(x, y), pos2(right, bottom));
            let p = p.with_clip_rect(clip);
            for (row, i) in indices.into_iter().enumerate() {
                let l = &home.library.lists[i];
                let r = Rect::from_min_size(
                    pos2(x, y + row as f32 * 58. - home.scroll),
                    vec2(width, 52.),
                );
                if !clip.intersects(r) {
                    continue;
                }
                let link = hit(ui, r.intersect(clip), ("list", i));
                p.rect_filled(
                    r,
                    9.,
                    Color32::from_white_alpha(if link.hovered() { 24 } else { 11 }),
                );
                glyph(&p, r.left_center() + vec2(24., 0.), "lists", LILAC);
                let shift = if l.tags.is_empty() { 0. } else { 9. };
                text(
                    &p,
                    x + 50.,
                    r.center().y - shift,
                    width - 132.,
                    &l.name,
                    16.,
                    WHITE,
                );
                if !l.tags.is_empty() {
                    text(
                        &p,
                        x + 50.,
                        r.center().y + 11.,
                        width - 132.,
                        &format!("#{}", l.tags.join("   #")),
                        12.5,
                        LILAC,
                    );
                }
                label(
                    &p,
                    right - 65.,
                    r.center().y,
                    &l.songs.len().to_string(),
                    14.,
                    SOFT,
                );
                glyph(&p, r.right_center() - vec2(20., 0.), "right", SOFT);
                if link.clicked() {
                    go = Some(i)
                }
            }
            if let Some(i) = go {
                home.go(Page::List(i), &ctx)
            }
            if home.library.lists.is_empty() {
                label(
                    &p,
                    x,
                    y + 30.,
                    both(
                        "İlk listeni oluştur, parçaları ⋮ menüsünden ekle.",
                        "Create a playlist, then add tracks from the ⋮ menu.",
                    ),
                    15.,
                    SOFT,
                )
            }
        } else {
            let name = match home.page {
                Page::Search if !home.heading.is_empty() => &home.heading,
                Page::Search => t("Arama sonuçları"),
                Page::Favorites => t("Favoriler"),
                Page::History => t("Geçmiş"),
                Page::List(i) => home.library.lists.get(i).map_or("", |l| l.name.as_str()),
                _ => t("Keşfet"),
            };
            text(&p, x, y, width - 358., name, 22., WHITE);
            if !home.items().is_empty()
                && (icon(
                    ui,
                    pos2(right - 329., y),
                    "search",
                    both("Listede ara ve sırala", "Find and sort in this list"),
                    home.filter.open,
                ) || (!ctx.wants_keyboard_input()
                    && !self.settings
                    && !self.account.open
                    && !self.show_queue
                    && home.dialog.is_none()
                    && ctx.input(|i| i.modifiers.command && i.key_pressed(Key::F))))
            {
                home.filter.open = !home.filter.open;
                if !home.filter.open {
                    home.filter = Filter::default();
                }
                home.scroll = 0.;
            }
            if home.page == Page::Search
                && !home.results.is_empty()
                && btn(ui, right - 216., y, 126., t("Yeni liste"), false)
            {
                home.draft = home.heading.clone();
                home.dialog = Some(Dialog::Import)
            }
            if let Page::List(i) = home.page {
                if btn(
                    ui,
                    right - 236.,
                    y,
                    119.,
                    both("Listeyi düzenle", "Edit playlist"),
                    false,
                ) {
                    if let Some(list) = home.library.lists.get(i) {
                        home.draft = list.name.clone();
                        home.tag_draft = list.tags.join(", ");
                        home.bad_name = false;
                        home.dialog = Some(Dialog::Rename(i))
                    }
                }
                if btn(ui, right - 168., y, 33., "×", false) {
                    home.dialog = Some(Dialog::Remove(i))
                }
            }
            if home.page == Page::History {
                let mut enabled = home.library.remember;
                if ui
                    .put(
                        Rect::from_min_size(pos2(right - 300., y - 13.), vec2(154., 27.)),
                        Checkbox::new(&mut enabled, both("Bu cihazda tut", "Keep on device")),
                    )
                    .changed()
                {
                    if enabled {
                        home.library.history(true)
                    } else {
                        home.dialog = Some(Dialog::Clear)
                    }
                }
            }
            let any_tracks = !home.items().is_empty()
                && (home.filter.text.trim().is_empty() || !home.filtered_items().is_empty());
            if any_tracks
                && icon(
                    ui,
                    pos2(right - 122., y),
                    "shuffle",
                    if home.shuffle_lists {
                        both("Sırayla çalmaya geç", "Switch to ordered playback")
                    } else {
                        both("Listeyi karışık çal", "Shuffle playlist playback")
                    },
                    home.shuffle_lists,
                )
            {
                home.shuffle_lists = !home.shuffle_lists;
            }
            let play_all = any_tracks
                && btn(
                    ui,
                    right - 52.,
                    y,
                    104.,
                    if home.shuffle_lists {
                        both("Karışık çal", "Shuffle play")
                    } else {
                        t("Tümünü çal")
                    },
                    true,
                );
            if home.filter.open {
                y += 43.;
                let field = Rect::from_min_size(
                    pos2(x, y - 17.),
                    vec2((width - 333.).clamp(218., 380.), 34.),
                );
                p.rect_filled(field, 10., DIV);
                glyph(&p, field.left_center() + vec2(17., 0.), "search", SOFT);
                let edit = ui.put(
                    Rect::from_min_max(field.min + vec2(34., 5.), field.max - vec2(36., 5.)),
                    TextEdit::singleline(&mut home.filter.text)
                        .hint_text(both("Bu listede ara", "Search this list"))
                        .frame(false)
                        .char_limit(80),
                );
                if edit.changed() {
                    home.scroll = 0.;
                }
                if icon(
                    ui,
                    field.right_center() - vec2(17., 0.),
                    "refresh",
                    t("Sıfırla"),
                    false,
                ) {
                    home.filter.text.clear();
                    home.filter.order = SortOrder::Original;
                    home.scroll = 0.;
                }
                for (i, (order, name)) in [
                    (SortOrder::Original, both("Varsayılan", "Default")),
                    (SortOrder::Title, both("Şarkı", "Song")),
                    (SortOrder::Artist, t("Sanatçı")),
                ]
                .into_iter()
                .enumerate()
                {
                    if btn(
                        ui,
                        right - 245. + 100. * i as f32,
                        y,
                        96.,
                        name,
                        home.filter.order == order,
                    ) {
                        home.filter.order = order;
                        home.scroll = 0.;
                    }
                }
            }
            y += 31.;
            let clip = Rect::from_min_max(pos2(x, y), pos2(right, bottom - 4.));
            let visible = home.filtered_items();
            let total = visible.len() as f32 * 62.;
            let scroll = (home.scroll
                - if !home.quick.open
                    && progress <= 0.
                    && home.dialog.is_none()
                    && !self.settings
                    && !self.account.open
                    && !self.show_queue
                    && ui.rect_contains_pointer(clip)
                {
                    ctx.input(|i| i.smooth_scroll_delta.y)
                } else {
                    0.
                })
            .clamp(0., (total - clip.height()).max(0.));
            let first = (scroll / 62.) as usize;
            if play_all {
                enqueue_all = Some(Home::batch(visible.iter().copied(), home.shuffle_lists));
            }
            for (i, song) in visible
                .into_iter()
                .enumerate()
                .skip(first)
                .take((clip.height() / 62.).ceil() as usize + 1)
            {
                let (a, dy) = desktop::arrival(age, i - first);
                let r = Rect::from_min_size(
                    pos2(x, y + 62. * i as f32 - scroll + dy),
                    vec2(width - 8., 58.),
                );
                if !r.intersects(clip) {
                    continue;
                }
                let tex = home.covers.get(&song.id).unwrap_or(&self.default_art);
                if let Some(act) = row(ui, home, song, r, clip, tex.id(), a) {
                    action = Some(act)
                }
                if !home.covers.contains_key(&song.id) {
                    wanted.push((song.id.clone(), song.art.clone()))
                }
            }
            home.scroll = scroll;
            if total > clip.height() {
                let height = clip.height();
                let thumb = (height * height / total).max(26.).min(height);
                let range = total - height;
                let travel = (height - thumb).max(1.);
                let rail = Rect::from_min_max(pos2(right - 8., y), pos2(right + 6., clip.bottom()));
                let drag = ui
                    .interact(rail, Id::new("song-scroll"), Sense::click_and_drag())
                    .on_hover_cursor(CursorIcon::PointingHand);
                if drag.clicked() || drag.dragged() {
                    if let Some(pos) = drag.interact_pointer_pos() {
                        home.scroll = ((pos.y - y - thumb * 0.5) / travel).clamp(0., 1.) * range;
                    }
                }
                let active = drag.hovered() || drag.dragged();
                let width = if active { 6. } else { 3. };
                p.rect_filled(
                    Rect::from_min_size(
                        pos2(right - width, y + travel * home.scroll / range),
                        vec2(width, thumb),
                    ),
                    3.,
                    if active {
                        LILAC
                    } else {
                        Color32::from_white_alpha(80)
                    },
                );
            }
            if total == 0. && !home.items().is_empty() {
                label(
                    &p,
                    x,
                    y + 25.,
                    both("Eşleşen parça yok", "No matching tracks"),
                    15.,
                    SOFT,
                );
            }
            if home.items().is_empty() {
                if home.page == Page::Search && home.searching
                    || home.fetching && matches!(home.page, Page::Home | Page::Explore)
                {
                    ui.put(
                        Rect::from_center_size(pos2(x + 18., y + 20.), Vec2::splat(26.)),
                        Spinner::new(),
                    );
                } else if matches!(home.page, Page::Home | Page::Explore) {
                    let name = if home.feed_error {
                        t("Yeniden dene")
                    } else {
                        both("Önerileri yükle", "Load picks")
                    };
                    if btn(ui, x + 84., y + 20., 168., name, true) {
                        home.fetch(&ctx)
                    }
                    for (i, (tr, en, term)) in MOODS
                        .iter()
                        .take(if home.moods { 6 } else { 0 })
                        .enumerate()
                    {
                        let cw = (width - 28.) / 3.;
                        let ch = ((bottom - y - 84.) / 2.).clamp(60., 130.);
                        let card = Rect::from_min_size(
                            pos2(
                                x + (i % 3) as f32 * (cw + 14.),
                                y + 60. + (i / 3) as f32 * (ch + 12.),
                            ),
                            vec2(cw, ch),
                        );
                        let h = hit(ui, card, ("genre", i));
                        let c = [
                            (48, 51, 93),
                            (71, 44, 78),
                            (23, 66, 72),
                            (79, 46, 44),
                            (56, 41, 86),
                            (32, 52, 80),
                        ][i];
                        p.rect_filled(
                            card,
                            14.,
                            Color32::from_rgb(c.0, c.1, c.2).gamma_multiply(if h.hovered() {
                                1.3
                            } else {
                                1.
                            }),
                        );
                        let cp = p.with_clip_rect(card.shrink(2.));
                        for j in 0..14 {
                            cp.circle_stroke(
                                card.right_bottom() - vec2(8., -13.),
                                20. + 6. * j as f32,
                                (1.25, Color32::from_white_alpha(38)),
                            );
                        }
                        label(
                            &cp,
                            card.left() + 18.,
                            card.center().y,
                            both(tr, en),
                            18.,
                            WHITE,
                        );
                        if h.clicked() {
                            home.query = term.to_string();
                            home.search(&ctx)
                        }
                    }
                } else {
                    label(&p,x,y+27.,match home.page {
                        Page::History if !home.library.remember=>both("Geçmiş kapalı. Açarsan son 100 parça bu cihazda tutulur.","History is off. Enable it to keep the last 100 tracks on this device."),
                        Page::Search=>both("Sonuç bulunamadı","No results"),
                        Page::Favorites=>both("Bir parçayı eklemek için kalbe dokun.","Select a heart to save a track here."),
                        _=>t("Liste boş")
                    },15.,SOFT)
                }
            }
        }
        home.covers(&ctx, wanted);
        if let Some(action) = action {
            self.perform(&ctx, action)
        }
        if let Some(mut songs) = enqueue_all {
            if !songs.is_empty() {
                let first = songs.remove(0);
                self.home.play(&ctx, first);
                self.home.after = songs
                    .into_iter()
                    .take(100)
                    .map(PendingTrack::Catalog)
                    .collect();
            }
        }
        if progress > 0. {
            self.draw_inline_lyrics(ui, pane, timeline::smooth(progress));
        }
        self.dock(ui, bottom, w, now);
        self.notices(ui, x, right, bottom, now);
    }

    fn perform(&mut self, ctx: &Context, action: Action) {
        match action {
            Action::Collection(id, name) => self.home.collection(ctx, id, name),
            Action::Link(song, path) => {
                self.home.link_file(ctx, song, path);
            }
            Action::Next(song) if self.home.loading => self.home.queue_after(song, true, ctx),
            Action::Queue(song) if self.home.loading => self.home.queue_after(song, false, ctx),
            Action::Next(song) => match self.enqueue_selection(song, true) {
                Ok(()) => {
                    self.home.queue_notice = Some((
                        both("Sıradaki parça seçildi", "Playing next").into(),
                        ctx.input(|i| i.time) + 2.,
                    ))
                }
                Err(e) => self.home.status = e,
            },
            Action::Play(song) => {
                let remainder = self.home.following(&song);
                self.home.play(ctx, song);
                self.home.after = remainder.into_iter().map(PendingTrack::Catalog).collect();
            }
            Action::Queue(song) if self.music.preview() => self.home.play(ctx, song),
            Action::Queue(song) => match self.enqueue_selection(song, false) {
                Ok(()) => {
                    self.home.queue_notice = Some((
                        both("Sıraya eklendi", "Added to queue").into(),
                        ctx.input(|i| i.time) + 2.,
                    ))
                }
                Err(e) => self.home.status = e,
            },
            Action::Save(song) => self.home.library.favorite(song),
            Action::Details(song) => self.home.dialog = Some(Dialog::Details(Box::new(song))),
        }
    }
    fn notices(&mut self, ui: &Ui, x: f32, right: f32, bottom: f32, now: f64) {
        let home = &mut self.home;
        let ctx = ui.ctx().clone();
        if home
            .queue_notice
            .as_ref()
            .is_some_and(|(_, until)| now >= *until)
        {
            home.queue_notice = None
        }
        let undo = home.library.undo_available()
            && home.status.is_empty()
            && self.music.error.is_empty()
            && !home.loading
            && home.retry.is_none();
        let can_skip = home.retry.is_some() && !home.after.is_empty() && !home.service_open();
        let status: &str = if undo {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
            both("Kitaplıktan kaldırıldı", "Removed from library")
        } else if !home.status.is_empty() {
            &home.status
        } else if !self.music.error.is_empty() {
            &self.music.error
        } else if let Some((message, until)) = &home.queue_notice {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64((*until - now).max(0.)));
            message
        } else {
            return;
        };
        let r = Rect::from_min_max(pos2(x, bottom - 62.), pos2(right, bottom - 12.));
        let p = ui.painter();
        p.rect_filled(r, 13., Color32::from_rgb(47, 43, 66));
        let y = r.center().y;
        text(
            p,
            x + 18.,
            y,
            right
                - x
                - if home.retry.is_some() {
                    if can_skip {
                        383.
                    } else {
                        300.
                    }
                } else if undo {
                    190.
                } else {
                    140.
                },
            status,
            14.,
            WHITE,
        );
        let actions = if can_skip {
            375.
        } else if home.retry.is_some() {
            296.
        } else {
            130.
        };
        if right - actions > x {
            ui.interact(
                Rect::from_min_max(r.min, pos2(right - actions, r.bottom())),
                Id::new("prism_playback_status"),
                Sense::hover(),
            )
            .on_hover_text(status);
        }
        if undo {
            if btn(
                ui,
                right - 85.,
                y,
                150.,
                both("Geri al · Ctrl+Z", "Undo · Ctrl+Z"),
                true,
            ) {
                home.library.undo();
            }
        } else if home.loading {
            if btn(ui, right - 58., y, 105., t("Vazgeç"), false) {
                home.cancel_play()
            }
        } else {
            if can_skip && btn(ui, right - 332., y, 78., both("Atla", "Skip"), false) {
                self.skip_unavailable(&ctx);
                return;
            }
            if let Some(song) = home.retry.clone() {
                if home.file_links.contains_key(&song.id) {
                    if btn(
                        ui,
                        right - 225.,
                        y,
                        126.,
                        both("Eşleşmeyi sil", "Unlink file"),
                        false,
                    ) {
                        home.file_links.remove(&song.id);
                        home.status = both(
                            "Eşleşme kaldırıldı. Çevrimiçi denemek için yeniden dene.",
                            "File unlinked. Retry to play online.",
                        )
                        .into();
                    }
                } else if home.offer_service && self.legacy && cfg!(windows) {
                    if btn(
                        ui,
                        right - 225.,
                        y,
                        126.,
                        both("İçeride çal", "Play here"),
                        false,
                    ) {
                        if self.account.service_active() || self.account.open {
                            home.status = both(
                                "Önce hesap penceresini kapat.",
                                "Close the account window first.",
                            )
                            .into();
                        } else if home.launch_service(&song.id) {
                            if self.music.running() {
                                self.music.toggle();
                            }
                            ctx.request_repaint();
                        } else {
                            home.status =
                                both("Oynatıcı kullanılamıyor", "Player unavailable").into();
                        }
                    }
                } else if btn(ui, right - 225., y, 126., t("Yeniden dene"), false) {
                    home.retry_play(&ctx, song.clone())
                }
                if btn(
                    ui,
                    right - 102.,
                    y,
                    114.,
                    both("Dosya seç", "Link file"),
                    true,
                ) {
                    if let Some(path) = audio_dialog().pick_file() {
                        home.link_file(&ctx, song, path);
                    }
                }
            }
            if btn(ui, right - 24., y, 34., "×", false) {
                home.cancel_play();
                self.music.error.clear()
            }
        }
    }
    fn dock(&mut self, ui: &mut Ui, top: f32, w: f32, now: f64) {
        let dock = self.features.dock;
        let thickness = dock.thickness as f32;
        let progress_color = dock.progress_color();
        let p = ui.painter().clone();
        let ctx = ui.ctx().clone();
        let y = top + 39.;
        let c = w / 2.;
        let m = &mut self.music;
        let demo = m.preview() && !self.home.inline_lyrics;
        p.rect_filled(
            Rect::from_min_max(pos2(0., top), ui.max_rect().max),
            0.,
            Color32::from_rgb(14, 14, 19),
        );
        p.line_segment(
            [pos2(0., top), pos2(w, top)],
            ((thickness - 1.).max(2.), DIV),
        );
        if !demo {
            if let Some(percent) = m.progress() {
                p.line_segment(
                    [pos2(0., top), pos2(w * percent as f32 / 100., top)],
                    (thickness, Color32::from_gray(65)),
                );
            }
            let at = if m.duration > 0. {
                (m.time() / m.duration).clamp(0., 1.)
            } else {
                0.
            };
            let seek = ui
                .interact(
                    Rect::from_min_size(pos2(0., top - 6.), vec2(w, 13.)),
                    Id::new("home-seek"),
                    Sense::click_and_drag(),
                )
                .on_hover_cursor(CursorIcon::PointingHand);
            p.line_segment(
                [pos2(0., top), pos2(w * at, top)],
                (thickness, progress_color),
            );
            if seek.hovered() || seek.dragged() {
                p.circle_filled(pos2(w * at, top), 5., WHITE);
                if let Some(pt) = ctx.pointer_hover_pos() {
                    let x = pt.x.clamp(0., w);
                    let t = x / w * m.duration;
                    let center = pos2(x.clamp(46., w - 46.), top - 24.);
                    p.rect_filled(
                        Rect::from_center_size(center, vec2(84., 29.)),
                        10.,
                        Color32::from_rgb(47, 44, 62),
                    );
                    p.text(center, Align2::CENTER_CENTER, clock(t), display(14.), WHITE);
                    p.circle_filled(pos2(x, top), 3., progress_color);
                }
                if !seek.dragged() && !self.account.open && !self.settings && !self.show_queue {
                    let wheel = ctx.input(|i| i.raw_scroll_delta.y);
                    if wheel != 0. {
                        self.style.browse = None;
                        m.seek(m.time() + wheel.signum() * self.features.seek_step);
                    }
                }
            }
            if seek.clicked() || seek.dragged() {
                if let Some(pos) = seek.interact_pointer_pos() {
                    self.style.browse = None;
                    m.seek((pos.x / w).clamp(0., 1.) * m.duration)
                }
            }
        }
        let art = Rect::from_center_size(pos2(47., y), Vec2::splat(51.));
        Image::new(&self.cover).corner_radius(7.).paint_at(ui, art);
        let left = (c - if w >= 1040. { 251. } else { 205. }).clamp(142., 310.);
        let title = if demo {
            both("Parça seç", "Choose a track")
        } else {
            &m.title
        };
        let by = if demo {
            "Prism"
        } else if m.preview() {
            t("Sessiz önizleme")
        } else if m.buffering() {
            both("Tamponlanıyor…", "Buffering…")
        } else {
            m.artist_label()
        };
        text(&p, 86., y - 10., left, title, 15., WHITE);
        text(&p, 86., y + 11., left, by, 13., MUTED);
        if hit(
            ui,
            Rect::from_min_size(pos2(18., top + 10.), vec2(left + 68., 58.)),
            "open-now",
        )
        .on_hover_text("Prism Studio")
        .clicked()
        {
            self.home.inline_lyrics = false;
            self.home.open = false
        }
        if let Some(song) = &self.home.current {
            let saved = self.home.library.favorites.iter().any(|s| s.id == song.id);
            if dock.favorite && icon(ui, pos2(left + 108., y), "heart", t("Favoriler"), saved) {
                self.home.library.favorite(song.clone())
            }
        }
        if icon(ui, pos2(c - 56., y), "prev", t("Geri"), false) && !demo && m.previous_track() {
            self.track_changed(&ctx);
            return;
        }
        let play = hit(
            ui,
            Rect::from_center_size(pos2(c, y), Vec2::splat(46.)),
            "transport",
        )
        .on_hover_text(if demo {
            both("İlk parçayı çal", "Play first track")
        } else if m.running() {
            t("Duraklat")
        } else {
            t("Oynat")
        });
        p.circle_filled(
            pos2(c, y),
            if play.hovered() { 22. } else { 20. },
            if play.hovered() { LILAC } else { WHITE },
        );
        glyph(
            &p,
            pos2(c, y),
            if m.running() && !demo {
                "pause"
            } else {
                "play"
            },
            Color32::BLACK,
        );
        if play.clicked() {
            if demo {
                if self.home.on_device() {
                    if let Some(sel) = self.device.first(self.home.continue_list) {
                        self.select_local(&ctx, sel);
                        return;
                    }
                } else {
                    self.home.play_first(&ctx);
                }
            } else {
                m.toggle()
            }
        }
        let next = icon(ui, pos2(c + 56., y), "next", t("Sonraki"), false);
        if dock.repeat && !demo {
            repeat_control(
                ui,
                pos2(c + if w < 866. { 96. } else { 104. }, y),
                m,
                &mut self.ab,
                self.colors,
            );
        }
        if w >= 1040.
            && !demo
            && dock.shuffle
            && icon(ui, pos2(c - 104., y), "shuffle", t("Karıştır"), false)
        {
            let msg = if m.upcoming().len() > 1 {
                m.shuffle_upcoming();
                both("Sıra karıştırıldı", "Queue shuffled")
            } else {
                both(
                    "Karıştırmak için sıraya iki parça ekle",
                    "Queue at least two tracks to shuffle",
                )
            };
            self.home.queue_notice = Some((msg.into(), now + 2.));
        }
        if dock.time && w >= 1100. && !demo {
            text(
                &p,
                w - 412.,
                y,
                113.,
                &format!("{}  /  {}", clock(m.time()), clock(m.duration)),
                12.5,
                MUTED,
            );
        }
        let free_dock = !self.settings
            && !self.show_queue
            && !self.account.open
            && self.home.dialog.is_none()
            && !self.home.commands.active;
        let on_art = free_dock && ui.rect_contains_pointer(art);
        let volume_x = w - if w < 866. { 244. } else { 278. };
        let middle_mute = on_art
            && dock.middle_mute
            && ctx.input(|i| i.pointer.button_pressed(PointerButton::Middle));
        if middle_mute
            | icon(
                ui,
                pos2(volume_x, y),
                "volume",
                &format!("{}%", (m.volume * 100.).round()),
                m.volume == 0.,
            )
        {
            if m.volume > 0. {
                self.home.last_volume = m.volume;
                m.volume(0.)
            } else {
                m.volume(self.home.last_volume)
            }
        }
        if let Some(v) = bar(
            ui,
            volume_x + 22.,
            y,
            w - 200. - volume_x,
            m.volume,
            "home-vol",
        ) {
            m.volume(v)
        }
        if (on_art && dock.cover_wheel)
            || (free_dock
                && ctx
                    .pointer_hover_pos()
                    .is_some_and(|pt| pt.y > top + 7. && pt.x > volume_x - 16. && pt.x < w - 162.))
        {
            let d = ctx.input(|i| i.raw_scroll_delta.y);
            if d != 0. {
                let direction = if dock.reverse_wheel { -1. } else { 1. };
                m.volume(m.volume + d.signum() * direction * self.step / 100.);
                if dock.volume_hud {
                    self.home.queue_notice = Some((
                        format!("{} · {}%", both("Ses", "Volume"), (m.volume * 100.).round()),
                        now + 1.2,
                    ));
                }
            }
        }
        let controls = pos2(w - 146., y);
        if m.sound.active() {
            p.circle_filled(controls + vec2(0., 18.), 2., LILAC);
        }
        if icon(
            ui,
            controls,
            "settings",
            both("Ses efektleri", "Sound effects"),
            self.sound_open || m.sound.active(),
        ) {
            self.sound_open = !self.sound_open;
            self.home.quick.open = false;
            ctx.request_repaint();
        }
        let mic = pos2(w - 106., y);
        if self.home.inline_lyrics {
            p.circle_filled(mic, 17., Color32::from_rgb(55, 47, 81));
            p.circle_filled(mic + vec2(0., 21.), 2., LILAC);
        }
        if icon(
            ui,
            mic,
            "lyrics",
            if self.home.inline_lyrics {
                both("Sözleri kapat", "Close lyrics")
            } else {
                t("Şarkı sözleri")
            },
            self.home.inline_lyrics,
        ) {
            self.home.inline_lyrics = !self.home.inline_lyrics;
            self.home.quick.open = false;
            self.style.browse = None;
            ctx.request_repaint();
        }
        if icon(ui, pos2(w - 66., y), "queue", t("Sıra"), self.show_queue) {
            self.show_queue = true;
            self.queue_at = now
        }
        let mini = dock.mini && icon(ui, pos2(w - 28., y), "mini", t("Mini oynatıcı"), false);
        if m.running() && !demo {
            ctx.request_repaint_after(std::time::Duration::from_millis(if self.eco {
                250
            } else {
                100
            }))
        }
        if next && !self.advance_queue(&ctx) && !self.music.preparing() {
            let items = self.home.filtered_items();
            let index = self
                .home
                .current
                .as_ref()
                .and_then(|s| items.iter().position(|v| v.id == s.id))
                .map_or(0, |i| i + 1);
            if let Some(song) = items.get(index).copied().cloned() {
                self.home.play(&ctx, song)
            }
        }
        if mini {
            self.toggle_mini(&ctx)
        }
        if self.sound_open && free_dock {
            self.sound_popup(&ctx, controls, top);
        }
    }
    pub fn home_dialog(&mut self, ctx: &Context) {
        if self.home.commands.active {
            self.command_dialog(ctx);
            return;
        }
        let Some(dialog) = self.home.dialog.take() else {
            return;
        };
        let mut close = false;
        let mut action = None;
        let mut navigate = None;
        let lib = &mut self.home.library;
        let modal = Modal::new(Id::new("track-actions")).show(ctx, |ui| {
            ui.set_width(355.);
            ui.spacing_mut().item_spacing = vec2(10., 9.);
            match &dialog {
                Dialog::Details(song) => {
                    let menus = &self.features.menus;
                    ui.add(Label::new(RichText::new(&song.title).strong().size(18.)).truncate());
                    if song.artist_id.is_empty() {
                        ui.colored_label(MUTED, &song.artist);
                    } else if ui.link(&song.artist).clicked() {
                        action = Some(Action::Collection(
                            song.artist_id.clone(),
                            song.artist.clone(),
                        ))
                    }
                    if !menus.hide_album
                        && !song.album_id.is_empty()
                        && ui.link(&song.album).clicked()
                    {
                        action = Some(Action::Collection(
                            song.album_id.clone(),
                            song.album.clone(),
                        ))
                    }
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        if ui.button(t("Oynat")).clicked() {
                            action = Some(Action::Play(song.as_ref().clone()))
                        }
                        if (!self.music.preview() || self.home.loading)
                            && ui.button(t("Sıraya ekle")).clicked()
                        {
                            action = Some(Action::Queue(song.as_ref().clone()))
                        }
                        if (!self.music.preview() || self.home.loading)
                            && ui.button(both("Sonra çal", "Play next")).clicked()
                        {
                            action = Some(Action::Next(song.as_ref().clone()))
                        }
                        let on = lib.favorites.iter().any(|s| s.id == song.id);
                        if !menus.hide_favorite && ui.selectable_label(on, t("Favoriler")).clicked()
                        {
                            lib.favorite(song.as_ref().clone());
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        let linked = self.home.file_links.contains_key(&song.id);
                        if !menus.hide_file
                            && ui
                                .button(if linked {
                                    both("Dosyayı değiştir", "Replace file")
                                } else {
                                    both("Dosya eşleştir ve çal", "Link file and play")
                                })
                                .clicked()
                        {
                            if let Some(path) = audio_dialog().pick_file() {
                                action = Some(Action::Link(song.as_ref().clone(), path));
                            }
                        }
                        if !menus.hide_file
                            && linked
                            && ui.button(both("Eşleşmeyi kaldır", "Unlink file")).clicked()
                        {
                            self.home.file_links.remove(&song.id);
                            close = true;
                        }
                        if !menus.hide_copy
                            && ui.button(both("Bağlantıyı kopyala", "Copy link")).clicked()
                        {
                            ctx.copy_text(format!("https://music.youtube.com/watch?v={}", song.id));
                            self.home.queue_notice = Some((
                                both("Bağlantı kopyalandı", "Link copied").into(),
                                ctx.input(|i| i.time) + 2.,
                            ));
                            close = true
                        }
                        if ui.link(both("Menüyü düzenle", "Edit menu")).clicked() {
                            self.settings = true;
                            self.tab = 1;
                            self.query = both("Parça menüsü", "Track menu").into();
                            close = true;
                        }
                    });
                    ui.separator();
                    if let Page::List(i) = self.home.page {
                        if let Some(list) = lib.lists.get(i) {
                            if let Some(index) =
                                list.songs.iter().position(|item| item.id == song.id)
                            {
                                let len = list.songs.len();
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(format!("{} / {}", index + 1, len));
                                    if ui
                                        .add_enabled(
                                            index > 0,
                                            Button::new(both("Yukarı", "Move up")),
                                        )
                                        .clicked()
                                    {
                                        lib.reorder(i, index, index - 1)
                                    }
                                    if ui
                                        .add_enabled(
                                            index + 1 < len,
                                            Button::new(both("Aşağı", "Move down")),
                                        )
                                        .clicked()
                                    {
                                        lib.reorder(i, index, index + 1)
                                    }
                                    if ui.button(both("Başa taşı", "Move to top")).clicked() {
                                        lib.reorder(i, index, 0)
                                    }
                                });
                                ui.separator();
                            }
                        }
                    }
                    ui.strong(both("Yerel çalma listeleri", "Local playlists"));
                    if song.from_account {
                        ui.small(both("Favori ve liste seçimleri yalnızca bu cihazda saklanır. Discord’da paylaşılmaz.", "Favorites and playlists are saved on this device only. They stay private on Discord."));
                    }
                    ScrollArea::vertical().max_height(145.).show(ui, |ui| {
                        for i in 0..lib.lists.len() {
                            let list = &lib.lists[i];
                            let mut checked = list.songs.iter().any(|s| s.id == song.id);
                            if ui.checkbox(&mut checked, &list.name).changed() {
                                lib.toggle(i, song.as_ref().clone())
                            }
                        }
                    });
                }
                Dialog::Create => {
                    ui.heading(t("Yeni liste"));
                }
                Dialog::Rename(_) => {
                    ui.heading(both("Yerel listeyi düzenle", "Edit local playlist"));
                    ui.label(both("Etiketler", "Tags"));
                    ui.add(TextEdit::singleline(&mut self.home.tag_draft).desired_width(346.).char_limit(154)
                        .hint_text(both("Gece, odak, yol", "Night, focus, travel")));
                    ui.small(both("Virgülle ayır. En fazla 6 etiket, her biri 24 karakter.","Separate with commas. Up to 6 tags of 24 characters each."));
                    ui.label(both("Liste adı", "Playlist name"));
                }
                Dialog::Import => {
                    ui.heading(t("Yeni liste"));
                    ui.label(format!(
                        "{}  ·  {}",
                        self.home.results.len(),
                        both("Bu sayfadaki parçalar", "Tracks on this page")
                    ));
                }
                Dialog::Remove(_) | Dialog::Clear => {
                    ui.label(if matches!(dialog, Dialog::Clear) {
                        both(
                            "Geçmiş kapatılsın ve bu cihazdaki dinleme geçmişi temizlensin mi?",
                            "Turn off and clear listening history on this device?",
                        )
                    } else {
                        both(
                            "Bu yerel çalma listesi silinsin mi?",
                            "Delete this local playlist?",
                        )
                    });
                    if ui.button(t("Sil")).clicked() {
                        match dialog {
                            Dialog::Remove(i) => {
                                lib.remove(i);
                                // Local playlist indices can change after removal.
                                self.home.back.retain(|v| !matches!(v.page, Page::List(_)));
                                self.home.forward.clear();
                                self.home.page = Page::Lists;
                                self.home.filter = Filter::default();
                            }
                            Dialog::Clear => lib.history(false),
                            _ => {}
                        }
                        close = true;
                    }
                }
            }
            if matches!(
                dialog,
                Dialog::Details(_) | Dialog::Create | Dialog::Import | Dialog::Rename(_)
            ) {
                ui.horizontal(|ui| {
                    let input = ui.add(
                        TextEdit::singleline(&mut self.home.draft)
                            .hint_text(t("Yeni liste"))
                            .char_limit(52)
                            .desired_width(217.),
                    );
                    if ui.button(t("Kaydet")).clicked()
                        || input.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
                    {
                        self.home.bad_name = false;
                        if let Dialog::Rename(i) = dialog {
                            close = lib.edit(i, &self.home.draft,&self.home.tag_draft);
                            self.home.bad_name = !close;
                        } else if let Some(i) = lib.create(&self.home.draft) {
                            if let Dialog::Details(s) = &dialog {
                                lib.toggle(i, s.as_ref().clone())
                            } else {
                                if matches!(dialog, Dialog::Import) {
                                    lib.fill(i, &self.home.results)
                                }
                                navigate = Some(Page::List(i));
                                self.home.scroll = 0.;
                                close = true
                            }
                            self.home.draft.clear()
                        } else {
                            self.home.bad_name = true
                        }
                    } else if input.changed() {
                        self.home.bad_name = false
                    }
                });
                if self.home.bad_name {
                    ui.colored_label(
                        Color32::LIGHT_RED,
                        if !matches!(dialog, Dialog::Rename(_)) && lib.lists.len() >= 40 {
                            both(
                                "En fazla 40 liste oluşturabilirsin.",
                                "Playlist limit reached (40).",
                            )
                        } else {
                            both(
                                "Boş olmayan, farklı bir ad seç.",
                                "Enter a unique, non-empty name.",
                            )
                        },
                    );
                }
            }
            if ui.button(t("Kapat")).clicked() {
                close = true
            }
        });
        if let Some(page) = navigate {
            self.home.go(page, ctx)
        }
        if action.is_none() && !close && !modal.should_close() {
            self.home.dialog = Some(dialog)
        } else {
            self.home.draft.clear();
            self.home.bad_name = false;
            if let Some(a) = action {
                self.perform(ctx, a)
            }
        }
    }
}

fn cloud_shortcuts(
    account: &mut crate::account::Account,
    ui: &Ui,
    width: f32,
    slots: usize,
    ctx: &Context,
) -> usize {
    let wide = width > 100.;
    let n = account.profile.lists.len().min(slots);
    for index in 0..n {
        let (id, name) = account.profile.lists[index].clone();
        let cy = if wide {
            385. + index as f32 * 32.
        } else {
            396. + index as f32 * 48.
        };
        let r = Rect::from_center_size(
            pos2(width * 0.5, cy),
            vec2(width - 25., if wide { 30. } else { 38. }),
        );
        let link = hit(ui, r, ("cloud", index)).on_hover_text(&name);
        let p = ui.painter();
        if link.hovered() {
            p.rect_filled(r, 7., DIV);
        }
        let icon = Rect::from_center_size(pos2(33., cy), Vec2::splat(if wide { 25. } else { 36. }));
        if let Some(tex) = account.profile.thumbs.get(&id) {
            Image::new(tex).corner_radius(6.).paint_at(ui, icon);
        } else {
            if let Some(url) = account.profile.covers.get(&id).cloned() {
                account.profile.image(ctx, &id, url);
            }
            p.rect_filled(icon, 6., Color32::from_rgb(61, 49, 89));
            glyph(
                p,
                icon.center(),
                if id == "LM" || id == "LL" {
                    "heart"
                } else {
                    "lists"
                },
                LILAC,
            );
        }
        if wide {
            text(p, 54., cy, width - 72., &name, 13., WHITE);
        }
        if link.clicked() {
            account.open_list(ctx, id, name);
        }
    }
    n
}
