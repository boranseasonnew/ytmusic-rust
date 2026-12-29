mod desktop;
mod device;
mod embedded;
mod features;
#[cfg(windows)]
mod inline_player;
pub mod live;
mod shell;
mod sidecar;
use shell::{audio_dialog, config_dir};
mod account;
mod picker;
pub use picker::{check_picker, check_public_library};
mod art;
mod catalog;
mod google;
mod home;
mod i18n;
mod library;
use i18n::{both, t};
mod lyrics;
mod media;
mod moments;
mod player;
mod prefs;
mod sound;
mod sound_panel;
mod stream;
mod timeline;
#[cfg(feature = "visual-test")]
mod visual;
use eframe::egui::*;
use player::Player;
use rfd::FileDialog;
const WHITE: Color32 = Color32::WHITE;
const SOFT: Color32 = Color32::from_rgb(182, 187, 210);
const BLUE: Color32 = Color32::from_rgb(136, 192, 255);
// Used by offline startup checks on packaged and standalone binaries.
// Never read or write the user's application profile in this mode.
static SMOKE: std::sync::LazyLock<bool> =
    std::sync::LazyLock::new(|| std::env::args_os().any(|a| a == "--native-smoke-test"));
struct App {
    home: home::Home,
    sound_open: bool,
    #[cfg(windows)]
    web_player: Option<inline_player::Pane>,
    #[cfg(windows)]
    embedded_verified: bool,
    device: device::Device,
    account: account::Account,
    language: String,
    legacy: bool,
    moments: moments::Moments,
    online_available: bool,
    features: features::Features,
    desktop: desktop::Desktop,
    mini: bool,
    pin: bool,
    next_line: bool,
    normal_size: Vec2,
    launch_mini: bool,
    mini_queue: bool,
    remember: bool,
    sleep_at: Option<f64>,
    show_queue: bool,
    queue_at: f64,
    start: Option<f64>,
    previous: Option<(TextureHandle, f64)>,
    default_art: TextureHandle,
    music: Player,
    cover: TextureHandle,
    colors: [[f32; 3]; 2],
    style: lyrics::Style,
    settings: bool,
    tab: usize,
    query: String,
    step: f32,
    bg_speed: f32,
    brightness: f32,
    high: bool,
    ab: [Option<f32>; 2],
    scale: f32,
    bg: bool,
    eco: bool,
    only: bool,
}
fn label(p: &Painter, x: f32, y: f32, t: &str, size: f32, c: Color32) {
    p.text(
        pos2(x, y),
        Align2::LEFT_CENTER,
        t,
        FontId::proportional(size),
        c,
    );
}
fn prism_mark(p: &Painter, at: Pos2) {
    for (coords, c) in [
        (
            [(-15., 12.), (0., -15.), (-3., 12.)],
            Color32::from_rgb(100, 216, 255),
        ),
        (
            [(-3., 12.), (0., -15.), (8., -1.)],
            Color32::from_rgb(183, 166, 255),
        ),
        (
            [(-3., 12.), (8., -1.), (15., 12.)],
            Color32::from_rgb(246, 142, 195),
        ),
    ] {
        p.add(Shape::convex_polygon(
            coords.map(|(a, b)| at + vec2(a, b)).to_vec(),
            c,
            Stroke::NONE,
        ));
    }
}
fn btn(ui: &Ui, x: f32, y: f32, w: f32, t: &str, on: bool) -> bool {
    let r = Rect::from_center_size(pos2(x, y), vec2(w, 34.));
    let h = ui
        .interact(r, Id::new(t), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    if h.hovered() || on {
        ui.painter()
            .rect_filled(r, 10., Color32::from_white_alpha(24));
    }
    let text = i18n::t(t);
    let color = if on { BLUE } else { WHITE };
    let mut job = eframe::egui::text::LayoutJob::simple_singleline(
        text.to_owned(),
        FontId::proportional(15.),
        color,
    );
    job.wrap.max_width = (w - 6.).max(1.);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = ui.painter().layout_job(job);
    let clipped = galley.elided;
    ui.painter()
        .galley(r.center() - galley.size() * 0.5, galley, color);
    if clipped {
        h.on_hover_text(text).clicked()
    } else {
        h.clicked()
    }
}
fn bar(ui: &mut Ui, x: f32, y: f32, w: f32, v: f32, id: &str) -> Option<f32> {
    let r = Rect::from_center_size(pos2(x + w / 2., y), vec2(w, 18.));
    let h = ui
        .interact(r, Id::new(id), Sense::click_and_drag())
        .on_hover_cursor(CursorIcon::PointingHand);
    let p = ui.painter();
    let tip = x + v * w;
    p.line_segment([pos2(x, y), pos2(x + w, y)], (4., Color32::from_gray(64)));
    p.line_segment([pos2(x, y), pos2(tip, y)], (4., BLUE));
    p.circle_filled(pos2(tip, y), if h.hovered() { 6. } else { 4. }, BLUE);
    if h.clicked() || h.dragged() {
        return h
            .interact_pointer_pos()
            .map(|v| ((v.x - x) / w).clamp(0., 1.));
    }
    None
}
fn clock(t: f32) -> String {
    format!("{}:{:02}", t as u32 / 60, t as u32 % 60)
}
fn set_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let mut add = |name: &str, paths: &[&str], front: bool| {
        let Some(b) = paths.iter().find_map(|p| std::fs::read(p).ok()) else {
            return;
        };
        fonts
            .font_data
            .insert(name.into(), FontData::from_owned(b).into());
        let list = fonts.families.get_mut(&FontFamily::Proportional).unwrap();
        if front {
            list.insert(0, name.into())
        } else {
            list.push(name.into())
        }
    };
    add(
        "ui",
        &[
            "C:/Windows/Fonts/seguisb.ttf",
            "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        ],
        true,
    );
    match i18n::lang() {
        "ja" => add(
            "ja",
            &[
                "C:/Windows/Fonts/YuGothM.ttc",
                "/System/Library/Fonts/ヒラギノ角ゴシック W4.ttc",
                "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            ],
            false,
        ),
        "ko" => add(
            "ko",
            &[
                "C:/Windows/Fonts/malgun.ttf",
                "/System/Library/Fonts/AppleSDGothicNeo.ttc",
                "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            ],
            false,
        ),
        "zh" => add(
            "zh",
            &[
                "C:/Windows/Fonts/msyh.ttc",
                "/System/Library/Fonts/PingFang.ttc",
                "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            ],
            false,
        ),
        "hi" | "th" => add(
            "extra",
            &[
                "C:/Windows/Fonts/Nirmala.ttc",
                "/usr/share/fonts/truetype/noto/NotoSansDevanagari-Regular.ttf",
            ],
            false,
        ),
        _ => {}
    }
    if i18n::lang() == "th" {
        add(
            "thai",
            &[
                "C:/Windows/Fonts/LeelawUI.ttf",
                "/usr/share/fonts/truetype/noto/NotoSansThai-Regular.ttf",
            ],
            false,
        )
    }
    if let Ok(b) = std::fs::read("C:/Windows/Fonts/segoeuib.ttf") {
        fonts
            .font_data
            .insert("bold".into(), FontData::from_owned(b).into());
        let mut names = fonts.families[&FontFamily::Proportional].clone();
        names.insert(0, "bold".into());
        fonts
            .families
            .insert(FontFamily::Name("display".into()), names);
    }
    ctx.set_fonts(fonts);
}
fn display(size: f32) -> FontId {
    static HAS_BOLD: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
        cfg!(windows) && std::path::Path::new("C:/Windows/Fonts/segoeuib.ttf").is_file()
    });
    if *HAS_BOLD {
        FontId::new(size, FontFamily::Name("display".into()))
    } else {
        FontId::proportional(size)
    }
}
fn attach_lyrics(m: &mut Player, style: &mut lyrics::Style, path: std::path::PathBuf) {
    match sidecar::read(&path) {
        Ok(lines) => {
            style.browse = None;
            if m.preview() {
                m.duration = lines.last().unwrap().at + 5.;
                m.seek(0.);
            }
            m.cues = lines;
            m.error.clear();
            let sources = &mut style.texts.sources;
            let index = sources.iter().position(|s| *s == path).unwrap_or_else(|| {
                sources.push(path);
                sources.len() - 1
            });
            style.texts.selected = Some(index);
        }
        Err(e) => m.error = e,
    }
}

impl App {
    fn new(ctx: &Context) -> Self {
        set_fonts(ctx);
        ctx.style_mut(|style| {
            style
                .text_styles
                .insert(TextStyle::Body, FontId::proportional(14.));
            style
                .text_styles
                .insert(TextStyle::Button, FontId::proportional(14.));
            style
                .text_styles
                .insert(TextStyle::Small, FontId::proportional(12.));
            style.visuals.override_text_color = Some(Color32::from_gray(222));
            style.visuals.selection.bg_fill = Color32::from_rgb(46, 67, 100);
            style.visuals.widgets.inactive.corner_radius = CornerRadius::same(7);
            style.visuals.widgets.hovered.corner_radius = CornerRadius::same(7);
        });
        let default_art = art::cover(ctx);
        Self {
            home: Default::default(),
            sound_open: false,
            #[cfg(windows)]
            web_player: None,
            #[cfg(windows)]
            embedded_verified: false,
            device: Default::default(),
            account: Default::default(),
            language: "auto".into(),
            legacy: false,
            moments: Default::default(),
            features: Default::default(),
            desktop: Default::default(),
            mini: false,
            pin: true,
            next_line: true,
            normal_size: vec2(1160., 740.),
            launch_mini: false,
            mini_queue: false,
            remember: false,
            sleep_at: None,
            show_queue: false,
            queue_at: 0.,
            start: None,
            previous: None,
            online_available: false,
            default_art: default_art.clone(),
            music: Player::new(),
            cover: default_art,
            colors: [[34., 36., 70.], [25., 8., 32.]],
            style: lyrics::Style {
                browse: None,
                age: 0.,
                texts: sidecar::Texts {
                    enabled: true,
                    prefer_words: true,
                    ..Default::default()
                },
                motion: true,
                reduced: false,
                glow: true,
                center: false,
                spacing: 2.05,
                anchor: 0.37,
                duet: true,
                karaoke: true,
                soft: true,
                immersive: true,
                dim: 0.3,
            },
            settings: false,
            tab: 9,
            query: String::new(),
            step: 5.,
            bg_speed: 1.,
            brightness: 1.,
            high: false,
            ab: [None, None],
            scale: 1.,
            bg: true,
            eco: false,
            only: false,
        }
    }
    fn canvas(&mut self, ui: &mut Ui) {
        use home::browse::{icon, text};
        let ctx = ui.ctx().clone();
        let p = ui.painter().clone();
        let r = ui.max_rect();
        let w = r.width();
        let h = r.height();
        let m = &mut self.music;
        if !self.settings && !self.show_queue && !ctx.wants_keyboard_input() {
            for (k, v) in [
                (Key::ArrowLeft, -self.features.seek_step),
                (Key::ArrowRight, self.features.seek_step),
            ] {
                if ctx.input(|i| i.key_pressed(k)) {
                    m.seek(m.time() + v)
                }
            }
            if ctx.input(|i| i.key_pressed(Key::F11)) {
                ctx.send_viewport_cmd(ViewportCommand::Fullscreen(
                    !ctx.input(|i| i.viewport().fullscreen.unwrap_or(false)),
                ))
            }
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.settings = false;
                self.only = false;
                ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false))
            }
        }
        let t = m.time();
        if self.home.flat_player {
            p.rect_filled(r, 0., Color32::from_rgb(16, 16, 24));
        } else {
            art::background(
                &p,
                r,
                if self.bg && !self.home.reduce_motion {
                    t * 0.18 * self.bg_speed
                } else {
                    0.
                },
                self.features
                    .palette()
                    .unwrap_or(self.colors)
                    .map(|c| c.map(|v| v * self.brightness)),
                if self.desktop.material == 0 { 255 } else { 152 },
            );
        }
        let hide = self.style.immersive
            && (m.running() || m.preview())
            && !self.settings
            && !m.cues.is_empty()
            && !ctx.pointer_hover_pos().is_some_and(|pt| pt.y < 70.);
        if !hide {
            if self.online_available
                && icon(ui, pos2(36., 31.), "left", i18n::t("Ana sayfa"), false)
            {
                self.home.open = true;
                return;
            }
            if !self.online_available {
                prism_mark(&p, pos2(36., 31.));
            }
            label(&p, 61., 30., "Prism", 19., WHITE);
            if !self.online_available && w > 835. {
                label(&p, 177., 31., "2.0 ALPHA", 11., self.features.accent());
            }
            if btn(ui, w - 530., 31., 70., "Mini", false) {
                self.toggle_mini(&ctx);
                return;
            }
            if btn(ui, w - 458., 31., 68., "Sıra", false) {
                self.show_queue = true;
                self.queue_at = ctx.input(|i| i.time)
            }
            if btn(ui, w - 380., 31., 83., "Dosya aç", false) {
                if let Some(files) = audio_dialog().pick_files() {
                    self.device.add(&files, &ctx);
                    if let Some((first, rest)) = files.split_first() {
                        if let Err(e) = m.load(first) {
                            m.error = e
                        } else {
                            for path in rest {
                                if let Err(e) = m.enqueue(path) {
                                    m.error = e;
                                    break;
                                }
                            }
                            self.track_changed(&ctx);
                        }
                        return;
                    }
                }
            }
            if btn(ui, w - 305., 31., 60., "LRC", false) {
                if let Some(path) = FileDialog::new()
                    .add_filter("Lyrics", &["lrc", "srt", "vtt"])
                    .pick_file()
                {
                    attach_lyrics(m, &mut self.style, path);
                }
            }
            if btn(ui, w - 230., 31., 76., "Kapak", false) {
                if let Some(path) = FileDialog::new()
                    .add_filter("Cover", &["png", "jpg", "jpeg"])
                    .pick_file()
                {
                    match image::open(path) {
                        Ok(img) => {
                            m.error.clear();
                            self.previous = Some((self.cover.clone(), ctx.input(|i| i.time)));
                            self.set_cover(&ctx, img);
                            return;
                        }
                        Err(e) => m.error = e.to_string(),
                    }
                }
            }
            if btn(ui, w - 149., 31., 72., "Odak", self.only) {
                self.only = !self.only
            }
            if btn(ui, w - 62., 31., 87., "Ayarlar", self.settings) {
                self.settings = !self.settings
            }
        } else if self.online_available
            && icon(ui, pos2(36., 31.), "left", i18n::t("Ana sayfa"), false)
        {
            self.home.open = true;
            return;
        }
        let y = h - 78.;
        let mid = (y + 60.) / 2.;
        let size = (w * 0.335).min(y - 178.);
        let focus = ctx.animate_bool_with_time(Id::new("focus"), self.only, 0.36);
        let (mut opacity, dy) = desktop::arrival(self.style.age, 0);
        opacity *= 1. - focus;
        let (title_alpha, title_dy) = desktop::arrival(self.style.age, 1);
        let title_alpha = title_alpha * (1. - focus);
        let cover = Rect::from_center_size(pos2(w * 0.23, mid - 42. + dy), Vec2::splat(size));
        if opacity > 0. {
            for i in 1..=10 {
                let radius = i as f32 * 2.;
                p.rect_filled(
                    cover.translate(vec2(0., 9.)).expand(radius),
                    11. + radius,
                    Color32::from_black_alpha((opacity * 6.) as u8),
                );
            }
        }
        let mut mix = 1.;
        if let Some((prev, time)) = &self.previous {
            mix = timeline::smooth(((ctx.input(|i| i.time) - time) * 2.) as f32);
            if mix < 1. && !self.only {
                Image::new(prev)
                    .fit_to_exact_size(cover.size())
                    .corner_radius(10.)
                    .paint_at(ui, cover);
                ctx.request_repaint()
            } else {
                self.previous = None
            }
        }
        if focus < 1. {
            ui.put(
                cover,
                Image::new(&self.cover)
                    .tint(WHITE.gamma_multiply(opacity * mix))
                    .fit_to_exact_size(cover.size())
                    .corner_radius(10.),
            );
            let title_size = (w * 0.023).clamp(20., 31.);
            text(
                &p,
                cover.left(),
                cover.bottom() + 18. + title_size * 0.55 + title_dy - dy,
                size,
                &m.title,
                title_size,
                WHITE.gamma_multiply(title_alpha),
            );
            text(
                &p,
                cover.left(),
                cover.bottom() + 33. + title_size,
                size,
                if m.preview() {
                    i18n::t("Sessiz önizleme")
                } else {
                    m.artist_label()
                },
                16.,
                SOFT.gamma_multiply(title_alpha),
            );
        }
        let area = Rect::from_min_max(
            pos2(w * (0.465 - focus * 0.315), 62.),
            pos2(w * (0.964 - focus * 0.114), y - 8.),
        );
        if m.cues.is_empty() {
            let msg = p.layout(
                self.home.lyrics_status().to_owned(),
                FontId::proportional(19.),
                SOFT,
                area.width(),
            );
            let bottom = mid + msg.size().y * 0.5;
            p.galley(pos2(area.left(), mid - msg.size().y * 0.5), msg, SOFT);
            let load_button = Rect::from_min_size(pos2(area.left(), bottom + 16.), vec2(220., 36.));
            if ui
                .put(
                    load_button,
                    Button::new(both("Söz dosyası aç…", "Open lyrics file…")),
                )
                .on_hover_text(both(
                    "LRC, SRT veya VTT dosyasını buraya bırakabilirsin.",
                    "Drop an LRC, SRT or VTT file here.",
                ))
                .clicked()
            {
                if let Some(path) = FileDialog::new()
                    .add_filter("Lyrics", &["lrc", "srt", "vtt"])
                    .pick_file()
                {
                    attach_lyrics(m, &mut self.style, path);
                    return;
                }
            }
            if self.home.current.is_some() && !self.home.words_loading {
                let title = both("LRCLIB’de bir kez ara", "Search LRCLIB once");
                let button = ui
                    .put(load_button.translate(vec2(0., 44.)), Button::new(title))
                    .on_hover_text(both(
                        "Şarkı ve sanatçı adını LRCLIB’e gönderir.",
                        "Sends track and artist names to LRCLIB.",
                    ));
                if button.clicked() {
                    self.request_lyrics(&ctx, true);
                    return;
                }
            }
        } else {
            lyrics::show(
                ui,
                area,
                m,
                t + m.offset,
                (w * 0.037).clamp(25., 54.) * self.scale,
                &mut self.style,
                &mut self.ab,
            )
        }
        p.rect_filled(
            Rect::from_min_max(pos2(0., y), r.max),
            0.,
            Color32::from_rgb(13, 14, 22),
        );
        if !self.settings && !self.show_queue {
            if let Some(pos) = ctx.pointer_hover_pos().filter(|v| (v.y - y).abs() < 14.) {
                let at = (pos.x / w).clamp(0., 1.) * m.duration;
                let phrase = timeline::active(&m.cues, at + m.offset)
                    .map(|i| sidecar::text(&m.cues[i]))
                    .unwrap_or_default();
                let text = format!("{}   {}", clock(at), phrase);
                let g = p.layout(text, FontId::proportional(14.), WHITE, 330.);
                let size = g.size() + vec2(26., 16.);
                let mid = pos.x.clamp(size.x / 2. + 5., w - size.x / 2. - 5.);
                let bubble = Rect::from_center_size(pos2(mid, y - 24. - size.y / 2.), size);
                p.rect_filled(bubble, 11., Color32::from_rgb(35, 38, 55));
                p.galley(bubble.min + vec2(13., 8.), g, WHITE);
                p.line_segment([pos2(pos.x, y - 17.), pos2(pos.x, y + 12.)], (1.5, WHITE));
                let wheel = ctx.input(|i| i.raw_scroll_delta.y);
                if wheel != 0. {
                    m.seek(t + wheel.signum() * self.features.seek_step)
                }
            }
        }
        if let Some(v) = features::waveform(ui, y, w, m, &self.features) {
            self.style.browse = None;
            m.seek(v * m.duration)
        }
        if self.style.browse.is_some()
            && btn(ui, area.center().x, y - 31., 162., "Takibe dön", true)
        {
            self.style.browse = None
        }
        if let Some(a) = self.ab[0] {
            let end = self.ab[1].unwrap_or(a);
            let l = w * a / m.duration;
            let r = w * end / m.duration;
            p.line_segment(
                [pos2(l, y - 15.), pos2(r, y - 15.)],
                (3., self.features.accent()),
            );
            p.circle_filled(pos2(l, y - 15.), 4., WHITE);
            let name = if self.ab[1].is_some() {
                format!("{} – {}    ×", clock(a), clock(end))
            } else {
                "Son satıra sağ tıkla   ×".to_owned()
            };
            if btn(ui, 130., y - 44., 205., &name, true) {
                self.ab = [None, None]
            }
        }
        self.moments.draw(
            ui,
            m,
            &mut self.ab,
            w,
            y,
            !self.settings && !self.show_queue && !ctx.wants_keyboard_input(),
        );
        let cy = y + 39.;
        let cx = w / 2.;
        let stamp = format!("{}  /  {}", clock(t), clock(m.duration));
        if w >= 1050. {
            let small = Rect::from_center_size(pos2(46., cy), Vec2::splat(50.));
            Image::new(&self.cover)
                .corner_radius(7.)
                .paint_at(ui, small);
            let span = (cx - 365.).clamp(150., 300.);
            text(&p, 85., cy - 10., span, &m.title, 15., WHITE);
            text(
                &p,
                85.,
                cy + 11.,
                span,
                if m.preview() {
                    i18n::t("Sessiz önizleme")
                } else {
                    m.artist_label()
                },
                13.,
                SOFT,
            );
            text(&p, w - 380., cy, 104., &stamp, 13., SOFT);
            if icon(
                ui,
                pos2(cx - 106., cy),
                "shuffle",
                i18n::t("Karıştır"),
                false,
            ) && m.upcoming().len() > 1
            {
                m.shuffle_upcoming();
            }
        } else {
            label(&p, 25., cy, &stamp, 14., SOFT);
        }
        for dir in [-1., 1.] {
            let c = pos2(cx + dir * 58., cy);
            let hit = ui
                .interact(
                    Rect::from_center_size(c, Vec2::splat(39.)),
                    Id::new(dir > 0.),
                    Sense::click(),
                )
                .on_hover_cursor(CursorIcon::PointingHand);
            let color = if hit.hovered() { BLUE } else { WHITE };
            p.add(Shape::convex_polygon(
                vec![
                    c + vec2(-dir * 7., -8.),
                    c + vec2(dir * 6., 0.),
                    c + vec2(-dir * 7., 8.),
                ],
                color,
                Stroke::NONE,
            ));
            p.line_segment(
                [c + vec2(dir * 8., -8.), c + vec2(dir * 8., 8.)],
                (2., color),
            );
            if hit.clicked() {
                if dir < 0. && !m.preview() {
                    if m.previous_track() {
                        self.track_changed(&ctx);
                        return;
                    }
                    self.style.browse = None;
                    continue;
                }
                if dir > 0. && m.has_next() {
                    m.next_track();
                    self.track_changed(&ctx);
                    return;
                }
                let at = if dir > 0. {
                    m.cues.iter().find(|c| c.at > t + m.offset + 0.1)
                } else {
                    m.cues.iter().rev().find(|c| c.at < t + m.offset - 0.4)
                };
                m.seek(at.map_or(if dir > 0. { m.duration } else { 0. }, |c| c.at - m.offset))
            }
        }
        let c = pos2(cx, cy);
        let play = ui
            .interact(
                Rect::from_center_size(c, Vec2::splat(48.)),
                Id::new("play"),
                Sense::click(),
            )
            .on_hover_cursor(CursorIcon::PointingHand);
        if play.clicked() {
            m.toggle()
        }
        p.circle_filled(c, 23., if play.hovered() { BLUE } else { WHITE });
        if m.running() {
            for dx in [-4., 4.] {
                p.rect_filled(
                    Rect::from_center_size(c + vec2(dx, 0.), vec2(4., 16.)),
                    1.,
                    Color32::BLACK,
                );
            }
        } else {
            p.add(Shape::convex_polygon(
                vec![c + vec2(-6., -10.), c + vec2(10., 0.), c + vec2(-6., 10.)],
                Color32::BLACK,
                Stroke::NONE,
            ));
        }
        home::browse::repeat_control(ui, pos2(cx + 106., cy), m, &mut self.ab, self.colors);
        let vol = if w >= 1050. { w - 249. } else { w - 168. };
        if icon(
            ui,
            pos2(vol, cy),
            "volume",
            &format!("{}%", (m.volume * 100.).round()),
            m.volume == 0.,
        ) {
            if m.volume > 0. {
                self.home.last_volume = m.volume;
                m.volume(0.)
            } else {
                m.volume(self.home.last_volume)
            }
        }
        if let Some(v) = bar(ui, vol + 22., cy, 77., m.volume, "vol") {
            m.volume(v)
        }
        if !self.settings
            && !self.show_queue
            && ctx.pointer_hover_pos().is_some_and(|v| {
                (!self.only && cover.contains(v))
                    || (v.x > vol - 18. && v.x < vol + 106. && v.y > y)
            })
        {
            let d = ctx.input(|i| i.raw_scroll_delta.y);
            if d != 0. {
                m.volume(m.volume + d.signum() * self.step / 100.)
            }
        }
        if w >= 1050. {
            if icon(
                ui,
                pos2(w - 112., cy),
                "settings",
                i18n::t("Şarkı sözleri"),
                self.settings,
            ) {
                self.tab = 0;
                self.query.clear();
                self.settings = true;
            }
            if icon(
                ui,
                pos2(w - 71., cy),
                "queue",
                i18n::t("Sıra"),
                self.show_queue,
            ) {
                self.show_queue = true;
                self.queue_at = ctx.input(|i| i.time);
            }
        }
        if icon(ui, pos2(w - 30., cy), "mini", i18n::t("Mini"), false) {
            self.toggle_mini(&ctx);
            return;
        }
        if !m.error.is_empty() {
            label(&p, 18., y - 24., &m.error, 15., Color32::LIGHT_RED)
        }
        if ctx.input(|i| i.viewport().minimized.unwrap_or(false)) {
            if m.running() {
                ctx.request_repaint_after(std::time::Duration::from_millis(400))
            }
        } else if !ctx.input(|i| i.focused) && m.running() {
            ctx.request_repaint_after(std::time::Duration::from_millis(if self.eco {
                200
            } else if m.preview() {
                125
            } else {
                66
            }));
        } else if self.high && !self.eco && m.running() {
            ctx.request_repaint()
        } else if m.running() {
            ctx.request_repaint_after(std::time::Duration::from_millis(if self.eco {
                50
            } else if m.preview() {
                30
            } else {
                15
            }))
        }
    }
}
impl eframe::App for App {
    fn clear_color(&self, _: &Visuals) -> [f32; 4] {
        [0.; 4]
    }
    fn update(&mut self, ctx: &Context, frame: &mut eframe::Frame) {
        let time = ctx.input(|i| i.time);
        // The embedded check owns its load deadline, HWND assertions and
        // completion. A slow first WebView2 startup must not pass at 1.65 s.
        let embedded_check = *SMOKE && std::env::args_os().any(|a| a == "--verify-embedded");
        if embedded_check && !cfg!(windows) {
            std::process::exit(41);
        }
        if *SMOKE && !embedded_check {
            let elapsed = time - self.start.unwrap_or(time);
            let verify = self.legacy && std::env::args_os().any(|v| v == "--verify-login");
            if verify && self.start.is_none() {
                self.account.open = true;
                self.account.start_service(ctx, true);
            }
            if verify && !self.account.smoke_complete() {
                if elapsed > 29. || (!self.account.service_active() && !self.account.popup_returned)
                {
                    std::process::exit(self.account.login_check_error());
                }

                ctx.request_repaint_after(std::time::Duration::from_millis(50));
            }
            self.home.open = elapsed < 0.65;
            self.settings = (1.15..1.65).contains(&elapsed);
            if elapsed >= 1.65 && (!verify || self.account.smoke_complete()) {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(40));
            }
        }
        #[cfg(feature = "visual-test")]
        self.capture(ctx, time);
        if let Some(until) = self.sleep_at {
            if time >= until {
                if self.music.running() {
                    self.music.toggle()
                }
                if self.home.loading || self.home.service_open() {
                    #[cfg(windows)]
                    {
                        self.web_player = None;
                    }
                    self.home.cancel_play();
                    self.home.status = both("Uyku süresi doldu.", "Sleep timer ended.").into();
                }
                self.sleep_at = None
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(until - time))
            }
        }
        if std::mem::take(&mut self.launch_mini) && !self.mini {
            self.toggle_mini(ctx);
        }
        self.style.age = (time - *self.start.get_or_insert(time)) as f32;
        self.style.reduced = self.home.reduce_motion;
        if self.style.reduced {
            self.style.age = 2.;
        }
        if self.style.age < 1.2 {
            ctx.request_repaint()
        }
        self.music.wave_enabled(self.features.wave);
        self.music.set_region(self.ab);
        if self.music.tick() {
            self.track_changed(ctx)
        }
        if let [Some(a), Some(b)] = self.ab {
            if self.music.preview() && self.music.running() && self.music.time() >= b {
                self.music.seek(a)
            }
        }
        if self.music.preparing() || self.music.buffering() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        #[cfg(windows)]
        if embedded_check && !self.embedded_verified && self.web_player.is_none() {
            if std::env::args_os().any(|a| a == "--verify-switch") {
                // A known local test signal in the isolated working directory.
                // Do not start the fixture until the native device has advanced.
                if self.music.preview() {
                    self.music.volume(0.015);
                    if self
                        .music
                        .load(std::path::Path::new("qa-track.m4a"))
                        .is_err()
                    {
                        std::process::exit(53);
                    }
                    self.music.toggle();
                }
                if self.music.time() < 0.35 {
                    if time - self.start.unwrap_or(time) > 6. {
                        std::process::exit(54);
                    }
                    ctx.request_repaint_after(std::time::Duration::from_millis(20));
                    return;
                }
                if !self.music.running() {
                    std::process::exit(55);
                }
            }
            self.home.demo_denied();
        }
        self.home_updates(ctx);
        let keys = self.desktop.poll(ctx, frame);
        #[cfg(windows)]
        if self.inline_service(ctx, frame, &keys, embedded_check) {
            self.sound_open = false;
            self.sync_presence();
            return;
        }
        self.account.player_window_open = self.home.service_open();
        self.account.startup(ctx, self.legacy);
        self.account.poll(ctx);
        self.device.poll(ctx);
        if !self.settings
            && !self.show_queue
            && !self.account.open
            && !self.home.dialog_open()
            && !self.mini
            && !cfg!(any(test, feature = "visual-test"))
            && !*SMOKE
        {
            let paths = ctx.input(|i| {
                i.raw
                    .dropped_files
                    .iter()
                    .filter_map(|f| f.path.clone())
                    .take(500)
                    .collect::<Vec<_>>()
            });
            if paths.len() == 1 && sidecar::timed_file(&paths[0]) {
                self.home.inline_lyrics = self.home.open;
                attach_lyrics(&mut self.music, &mut self.style, paths[0].clone());
            } else if !paths.is_empty() {
                self.device.add(&paths, ctx);
                self.home.open = true;
                self.home.device_page(ctx);
            }
        }
        if !self.mini
            && !self.settings
            && !self.show_queue
            && !self.account.open
            && !self.home.dialog_open()
            && ctx.input(|i| i.modifiers.command && i.modifiers.shift && i.key_pressed(Key::P))
        {
            self.home.open = true;
            self.home.open_commands();
        }
        if self.online_available
            && !self.mini
            && !self.home.dialog_open()
            && !self.account.open
            && !self.settings
            && !self.show_queue
            && ctx.input(|i| i.modifiers.command && i.key_pressed(Key::K))
        {
            self.home.open = true;
            self.home.focus_search()
        }
        let free = !self.sound_open
            && !self.account.open
            && !self.home.dialog_open()
            && !self.settings
            && !self.show_queue
            && !ctx.wants_keyboard_input();
        if keys.contains(&1) || (free && ctx.input(|i| i.key_pressed(Key::Space))) {
            if self.music.preview() && self.home.open && !self.home.inline_lyrics && !self.mini {
                if self.home.on_device() {
                    if let Some(sel) = self.device.first(self.home.continue_list) {
                        self.select_local(ctx, sel)
                    }
                } else {
                    self.home.play_first(ctx)
                }
            } else {
                self.music.toggle()
            }
        }
        if keys.contains(&2) {
            self.advance_queue(ctx);
        }
        if keys.contains(&3)
            || (free
                && ctx.input(|i| {
                    i.modifiers.command && i.key_pressed(Key::M)
                        || self.mini && !self.mini_queue && i.key_pressed(Key::Escape)
                }))
        {
            self.toggle_mini(ctx)
        }
        if self.mini {
            CentralPanel::default()
                .frame(Frame::NONE)
                .show(ctx, |ui| self.compact(ui));
            self.sync_presence();
            return;
        }
        if free && ctx.input(|i| i.key_pressed(Key::Q)) {
            self.show_queue = true;
            self.queue_at = time
        }
        if free && ctx.input(|i| i.modifiers.command && i.key_pressed(Key::Comma)) {
            self.settings = true
        }

        CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
            if self.home.open {
                self.browse(ui)
            } else {
                self.canvas(ui)
            }
        });
        if self.account.open {
            self.account.show(ctx, self.legacy);
            if let Some(action) = self.account.take_action() {
                self.account_selection(ctx, action);
            }
        } else if self.home.dialog_open() {
            self.home_dialog(ctx)
        } else if self.show_queue {
            self.queue(ctx)
        } else if self.settings {
            self.panel(ctx)
        }
        self.sync_presence();
    }
}
mod panel;
fn prism_icon() -> IconData {
    let pixels = image::load_from_memory(include_bytes!("../../icons/128x128.png"))
        .expect("Bundled icon")
        .into_rgba8();
    IconData {
        width: pixels.width(),
        height: pixels.height(),
        rgba: pixels.into_raw(),
    }
}
pub fn run(online_available: bool) -> eframe::Result {
    #[cfg(feature = "visual-test")]
    i18n::choose(
        &std::env::args()
            .find_map(|a| a.strip_prefix("--language=").map(str::to_owned))
            .unwrap_or_else(|| "tr".into()),
    );
    #[cfg(not(feature = "visual-test"))]
    i18n::choose("auto");
    let opts = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_transparent(cfg!(windows))
            .with_drag_and_drop(true)
            .with_icon(prism_icon())
            .with_inner_size([1160., 740.])
            .with_min_inner_size([760., 520.]),
        ..Default::default()
    };
    eframe::run_native(
        "Prism  ·  2.0 alpha",
        opts,
        Box::new(move |cc| {
            let mut app = App::new(&cc.egui_ctx);
            app.legacy = online_available;
            app.music.service_fallback = cfg!(windows) && online_available;
            app.online_available = true;
            app.home.open = !std::env::args_os().any(|a| a == "--studio");
            if app.home.open && app.music.running() {
                app.music.toggle()
            }
            let mut app = app.restore(&cc.egui_ctx);
            app.launch_mini |= std::env::args_os().any(|arg| arg == "--mini");
            Ok(Box::new(app))
        }),
    )
}
#[cfg(test)]
mod rendering {
    use super::*;
    #[test]
    fn lyrics_import_reuses_the_source_and_preserves_it_on_failure() {
        use std::io::Write;
        let mut app = App::new(&Context::default());
        let path = std::env::temp_dir().join(format!(
            "prism-lyrics-{}-{}.vtt",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut file = std::fs::File::create_new(&path).unwrap();
        writeln!(file, "WEBVTT\n\n00:01.000 --> 00:04.000\nPrism QA").unwrap();
        drop(file);
        for _ in 0..2 {
            attach_lyrics(&mut app.music, &mut app.style, path.clone());
        }
        std::fs::remove_file(&path).unwrap();
        assert!(app.music.error.is_empty());
        assert_eq!(app.style.texts.sources.len(), 1);
        assert_eq!(app.style.texts.selected, Some(0));
        attach_lyrics(&mut app.music, &mut app.style, path);
        assert!(!app.music.error.is_empty());
        assert_eq!(sidecar::text(&app.music.cues[0]), "Prism QA");
    }
    #[test]
    fn all_views_produce_finite_geometry() {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        app.style.age = 2.;
        app.music.toggle();
        app.music.seek(7.7);
        for i in 0..12 {
            let size = if i == 9 {
                vec2(440., 148.)
            } else {
                vec2(760., 520.)
            };
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                ..Default::default()
            };
            let output = ctx.run(input, |ctx| {
                CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
                    if i == 9 {
                        app.compact(ui)
                    } else {
                        app.canvas(ui)
                    }
                });
                if i < 8 {
                    app.tab = i;
                    app.panel(ctx)
                }
                if i == 8 {
                    app.queue(ctx)
                }
                if i == 10 {
                    app.only = true;
                    app.scale = 1.8;
                }
            });
            let primitives = ctx.tessellate(output.shapes, output.pixels_per_point);
            assert!(!primitives.is_empty());
            for item in primitives {
                if let epaint::Primitive::Mesh(mesh) = item.primitive {
                    assert!(mesh
                        .vertices
                        .iter()
                        .all(|v| v.pos.is_finite() && v.uv.is_finite()));
                }
            }
        }
    }
}
