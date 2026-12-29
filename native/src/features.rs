use super::*;
use serde::{Deserialize, Serialize};
#[path = "discord.rs"]
mod discord;

#[derive(Default, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Launch {
    #[default]
    Home,
    Favorites,
    Playlists,
    Search,
    Device,
    Lyrics,
    Studio,
    Commands,
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq)]
pub(crate) struct LyricLook {
    scale: f32,
    spacing: f32,
    dim: f32,
    center: bool,
    soft: bool,
    motion: bool,
    glow: bool,
}
impl LyricLook {
    pub(crate) const CLASSIC: Self = Self {
        scale: 1.,
        spacing: 2.05,
        dim: 0.3,
        center: false,
        soft: true,
        motion: true,
        glow: true,
    };
    pub(crate) const CLEAR: Self = Self {
        scale: 1.22,
        spacing: 2.1,
        dim: 0.62,
        center: false,
        soft: false,
        motion: false,
        glow: false,
    };
    pub(crate) fn current(app: &App) -> Self {
        let s = &app.style;
        Self {
            scale: app.scale,
            spacing: s.spacing,
            dim: s.dim,
            center: s.center,
            soft: s.soft,
            motion: s.motion,
            glow: s.glow,
        }
    }
    pub(crate) fn apply(self, app: &mut App) {
        app.scale = self.scale.clamp(0.6, 1.8);
        let s = &mut app.style;
        s.spacing = self.spacing.clamp(1.65, 2.8);
        s.dim = self.dim.clamp(0.1, 0.7);
        s.center = self.center;
        s.soft = self.soft;
        s.motion = self.motion;
        s.glow = self.glow;
    }
}

fn default_seek() -> f32 {
    5.
}

#[derive(Default, Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub(crate) struct MenuOptions {
    pub header: String,
    pub hide_copy: bool,
    pub hide_file: bool,
    pub hide_favorite: bool,
    pub hide_album: bool,
    pub hidden_tabs: Vec<usize>,
}

impl MenuOptions {
    // Appearance must always remain available to restore hidden categories.
    pub const OPTIONAL: [usize; 6] = [5, 6, 4, 3, 7, 11];
    pub fn visible(&self, tab: usize) -> bool {
        !Self::OPTIONAL.contains(&tab) || !self.hidden_tabs.contains(&tab)
    }
    pub fn set_visible(&mut self, tab: usize, show: bool) {
        self.hidden_tabs.retain(|&i| i != tab);
        if !show && Self::OPTIONAL.contains(&tab) {
            self.hidden_tabs.push(tab);
        }
    }
    pub fn title(&self) -> &str {
        let name = self.header.trim();
        if name.is_empty() {
            "Prism"
        } else {
            name
        }
    }
    pub fn normalize(&mut self) {
        self.header = self
            .header
            .chars()
            .filter(|c| !c.is_control())
            .take(24)
            .collect();
        self.hidden_tabs = Self::OPTIONAL
            .into_iter()
            .filter(|i| self.hidden_tabs.contains(i))
            .collect();
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Debug)]
#[serde(default)]
pub(crate) struct DockOptions {
    pub mini_tint: Option<[u8; 3]>,
    pub open_mini: bool,
    pub cover_wheel: bool,
    pub middle_mute: bool,
    pub reverse_wheel: bool,
    pub volume_hud: bool,
    pub favorite: bool,
    pub repeat: bool,
    pub shuffle: bool,
    pub mini: bool,
    pub time: bool,
    pub thickness: u8,
    pub color: [u8; 3],
}
impl Default for DockOptions {
    fn default() -> Self {
        Self {
            mini_tint: None,
            open_mini: false,
            cover_wheel: true,
            middle_mute: true,
            reverse_wheel: false,
            volume_hud: true,
            favorite: true,
            repeat: true,
            shuffle: true,
            mini: true,
            time: true,
            thickness: 3,
            color: [183, 166, 255],
        }
    }
}
impl DockOptions {
    pub fn progress_color(self) -> Color32 {
        let [r, g, b] = self.color.map(f32::from);
        // Keep even a nearly black selection visible over buffered audio.
        let lift = (113. - (0.213 * r + 0.715 * g + 0.072 * b)).max(0.);
        color(self.color.map(|channel| (channel as f32 + lift) as u8))
    }
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct Theme {
    name: String,
    background: [[u8; 3]; 2],
    accent: [u8; 3],
}
fn color([r, g, b]: [u8; 3]) -> Color32 {
    Color32::from_rgb(r, g, b)
}
impl Theme {
    fn parse(bytes: &[u8]) -> Result<Self, String> {
        let t: Self = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        if t.name.trim().is_empty()
            || t.name.chars().count() > 40
            || t.name.chars().any(char::is_control)
        {
            return Err("Geçersiz tema adı".into());
        }
        Ok(t)
    }
}
#[derive(Serialize, Deserialize)]
pub struct Features {
    // Preferences are independent of the gallery import/export format.
    #[serde(skip)]
    pub(crate) launch: Launch,
    #[serde(skip)]
    pub(crate) dock: DockOptions,
    #[serde(skip)]
    pub(crate) menus: MenuOptions,
    #[serde(skip)]
    pub(crate) start_limit: Option<u8>,
    #[serde(skip, default = "default_seek")]
    pub(crate) seek_step: f32,
    #[serde(skip)]
    pub(crate) saved_look: Option<LyricLook>,
    #[serde(skip)]
    sharing: Option<discord::Sharing>,
    // The old cover setting only governed the preview. Never migrate it as consent.
    #[serde(skip)]
    share_cover: bool,
    #[serde(skip)]
    draft: Option<Theme>,
    #[serde(default = "enabled")]
    pub(crate) wave: bool,
    themes: Vec<Theme>,
    selected: Option<usize>,
    header: String,
    detail: String,
    cover: bool,
    progress: bool,
}
fn enabled() -> bool {
    true
}
const PRESETS: [(&str, [f32; 4]); 4] = [
    ("Düz", [0.; 4]),
    ("Vokal", [-2., 3., 1., -3.]),
    ("Bas", [5., 0., -1., -5.]),
    ("Canlı", [3., -1., 3., -3.]),
];

fn thumbnail(ui: &mut Ui, t: &Theme, width: f32, selected: bool) -> Response {
    let (r, h) = ui.allocate_exact_size(vec2(width, 78.), Sense::click());
    let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
    let [a, b] = t.background.map(color);
    let accent = color(t.accent);
    let border = if selected {
        BLUE
    } else if h.hovered() {
        SOFT
    } else {
        Color32::from_gray(53)
    };
    p.rect_filled(r, 10., border);
    let inner = r.shrink(2.);
    p.rect_filled(inner, 9., b);
    let corner = inner.min + vec2(9., 7.);
    p.rect_filled(Rect::from_min_size(corner, Vec2::splat(35.)), 6., a);
    p.circle_filled(corner + Vec2::splat(17.5), 10., accent);
    p.circle_filled(corner + Vec2::splat(17.5), 3., a);
    for (i, length) in [0.6, 0.9, 0.7].iter().enumerate() {
        let point = corner + vec2(45., 4. + i as f32 * 11.);
        p.rect_filled(
            Rect::from_min_size(point, vec2((width - 70.) * length, 4.)),
            2.,
            if i == 1 {
                accent
            } else {
                Color32::from_white_alpha(98)
            },
        );
    }
    let footer = Rect::from_min_max(
        pos2(inner.left() + 2., inner.bottom() - 26.),
        inner.max - vec2(2., 2.),
    );
    p.rect_filled(footer, 6., Color32::from_black_alpha(190));
    p.with_clip_rect(footer.shrink(2.).intersect(p.clip_rect()))
        .text(
            footer.left_center() + vec2(7., 0.),
            Align2::LEFT_CENTER,
            &t.name,
            FontId::proportional(13.),
            WHITE,
        );
    h.on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(&t.name)
}
fn rgb(ui: &mut Ui, name: &str, c: &mut [u8; 3]) {
    ui.horizontal(|ui| {
        ui.add_sized([80., 20.], Label::new(name));
        ui.color_edit_button_srgb(c);
        for (label, value) in ["R ", "G ", "B "].into_iter().zip(c) {
            ui.add(DragValue::new(value).prefix(label).range(0..=255));
        }
    });
}

impl Default for Features {
    fn default() -> Self {
        if let Some(f) = crate::config_dir()
            .and_then(|p| std::fs::read(p.join("gallery.json")).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
        {
            return f;
        }
        Self {
            launch: Launch::Home,
            dock: DockOptions::default(),
            menus: MenuOptions::default(),
            start_limit: None,
            seek_step: default_seek(),
            saved_look: None,
            sharing: None,
            share_cover: false,
            draft: None,
            wave: true,
            themes: vec![
                Theme {
                    name: "Kutup ışıkları".into(),
                    background: [[11, 63, 59], [21, 17, 56]],
                    accent: [112, 244, 209],
                },
                Theme {
                    name: "Gün batımı".into(),
                    background: [[84, 39, 34], [39, 16, 45]],
                    accent: [255, 181, 139],
                },
                Theme {
                    name: "Lavanta".into(),
                    background: [[59, 44, 95], [30, 14, 45]],
                    accent: [218, 183, 255],
                },
                Theme {
                    name: "Grafit".into(),
                    background: [[39, 41, 47], [4, 5, 7]],
                    accent: [224, 229, 239],
                },
            ],
            selected: None,
            header: "Prism".into(),
            detail: "{title}".into(),
            cover: true,
            progress: true,
        }
    }
}
impl Features {
    fn save(&self) -> Result<(), String> {
        crate::library::read::<Option<Self>>("gallery.json")
            .and_then(|_| crate::library::store("gallery.json", self))
            .map_err(|e| e.to_string())
    }
    fn active(&self) -> Option<&Theme> {
        self.selected.and_then(|i| self.themes.get(i))
    }
    pub fn palette(&self) -> Option<[[f32; 3]; 2]> {
        // Keep white lyrics legible when importing a bright palette.
        self.active().map(|t| {
            t.background.map(|rgb| {
                let [r, g, b] = rgb.map(f32::from);
                let brightness = 0.213 * r + 0.715 * g + 0.072 * b;
                let scale = 76. / brightness.max(76.);
                [r * scale, g * scale, b * scale]
            })
        })
    }
    pub fn accent(&self) -> Color32 {
        self.active().map_or(BLUE, |t| color(t.accent))
    }
    fn import(&mut self, path: &std::path::Path) -> Result<(), String> {
        if path.metadata().map_err(|e| e.to_string())?.len() > 4096 {
            return Err("Tema 4 KB sınırını aşıyor".into());
        }
        let theme = Theme::parse(&std::fs::read(path).map_err(|e| e.to_string())?)?;
        self.selected = Some(self.themes.len());
        self.themes.push(theme);
        Ok(())
    }
}
impl App {
    pub fn sync_presence(&mut self) {
        let f = &mut self.features;
        if let Some(sharing) = &mut f.sharing {
            if self.home.service_open() {
                sharing.clear();
                return;
            }
            sharing.update(
                &self.music,
                &f.header,
                &f.detail,
                f.progress,
                f.cover && f.share_cover,
            )
        }
    }
    pub fn theme_gallery(&mut self, ui: &mut Ui) {
        let f = &mut self.features;
        let prev = f.selected;
        ui.horizontal(|ui| {
            ui.strong(i18n::t("Tema galerisi"));
            ui.selectable_value(&mut f.selected, None, i18n::t("Kapak renkleri"));
            if ui.button(i18n::t("Yeni tema")).clicked() {
                let mut draft = f.active().cloned().unwrap_or_else(|| Theme {
                    name: String::new(),
                    background: self.colors.map(|c| c.map(|x| x as u8)),
                    accent: [BLUE.r(), BLUE.g(), BLUE.b()],
                });
                draft.name = i18n::t("Kendi temam").into();
                f.draft = Some(draft);
            }
        });
        let width = ((ui.available_width() - ui.spacing().item_spacing.x) / 2.).max(120.);
        if let Some(draft) = &mut f.draft {
            ui.horizontal(|ui| {
                let _ = thumbnail(ui, draft, width, false);
                ui.vertical(|ui| {
                    ui.label(i18n::t("Tema adı"));
                    ui.add(
                        TextEdit::singleline(&mut draft.name)
                            .char_limit(40)
                            .desired_width(width - 15.),
                    );
                });
            });
            rgb(ui, i18n::t("İlk renk"), &mut draft.background[0]);
            rgb(ui, i18n::t("İkinci renk"), &mut draft.background[1]);
            rgb(ui, i18n::t("Vurgu"), &mut draft.accent);
            let valid = !draft.name.trim().is_empty() && !draft.name.chars().any(char::is_control);
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(valid, Button::new(i18n::t("Kaydet ve uygula")))
                    .clicked()
                {
                    f.selected = Some(f.themes.len());
                    f.themes.push(f.draft.take().unwrap());
                }
                if ui.button(i18n::t("Vazgeç")).clicked() {
                    f.draft = None;
                }
            });
            ui.separator();
        }
        for (row, pair) in f.themes.chunks(2).enumerate() {
            ui.horizontal(|ui| {
                for (index, t) in pair.iter().enumerate() {
                    let i = row * 2 + index;
                    if thumbnail(ui, t, width, f.selected == Some(i)).clicked() {
                        f.selected = Some(i);
                    }
                }
            });
        }
        ui.horizontal(|ui| {
            if ui.button(i18n::t("JSON içe aktar")).clicked() {
                if let Some(path) = FileDialog::new().add_filter("Tema", &["json"]).pick_file() {
                    if let Err(e) = f.import(&path) {
                        self.music.error = e
                    }
                }
            }
            if let Some(t) = f.active() {
                if ui.button(i18n::t("Dışa aktar")).clicked() {
                    if let Some(path) = FileDialog::new().set_file_name("tema.json").save_file() {
                        if let Err(e) = std::fs::write(path, serde_json::to_vec_pretty(t).unwrap())
                        {
                            self.music.error = e.to_string()
                        }
                    }
                }
            }
            if f.selected.is_some_and(|i| i >= 4 && i < f.themes.len())
                && ui.button(i18n::t("Kaldır")).clicked()
            {
                f.themes.remove(f.selected.take().unwrap());
            }
        });
        if prev != f.selected {
            if let Err(e) = f.save() {
                self.music.error = e
            }
        }
        ui.small(i18n::t("Parlak arka planlar sözlerin okunabilmesi için otomatik koyulaştırılır. JSON dosyaları en fazla 4 KB olabilir."));
    }
    pub fn discord_card(&mut self, ui: &mut Ui) {
        let f = &mut self.features;
        let m = &self.music;
        ui.strong(both(
            "Yalnızca bu cihazdaki önizleme",
            "Preview on this device",
        ));
        ui.small(both(
            "Bu kart, Discord profilinde görünen sonucu doğrulamaz.",
            "This card does not verify what appears on your Discord profile.",
        ));
        Frame::new()
            .fill(Color32::from_rgb(34, 35, 40))
            .inner_margin(12)
            .corner_radius(12)
            .show(ui, |ui| {
                ui.set_width((ui.available_width() - 4.).clamp(260., 395.));
                ui.spacing_mut().item_spacing.y = 6.;
                ui.horizontal(|ui| {
                    if f.cover {
                        ui.add(
                            Image::new(&self.cover)
                                .fit_to_exact_size(Vec2::splat(70.))
                                .corner_radius(8.),
                        );
                    }
                    ui.vertical(|ui| {
                        ui.add(
                            Label::new(
                                RichText::new(
                                    f.header
                                        .replace(
                                            "{artist}",
                                            m.song.as_ref().map_or("", |s| s.artist.as_str()),
                                        )
                                        .replace("{title}", &m.title),
                                )
                                .size(13.)
                                .color(SOFT),
                            )
                            .truncate(),
                        );
                        ui.add(
                            Label::new(
                                RichText::new(
                                    f.detail
                                        .replace(
                                            "{artist}",
                                            m.song.as_ref().map_or("", |s| s.artist.as_str()),
                                        )
                                        .replace("{title}", &m.title),
                                )
                                .size(18.)
                                .strong()
                                .color(WHITE),
                            )
                            .truncate(),
                        );
                        ui.label(
                            RichText::new(if m.running() {
                                both("Dinliyor", "Listening")
                            } else {
                                both("Duraklatıldı", "Paused")
                            })
                            .size(12.)
                            .color(if m.running() {
                                Color32::from_rgb(132, 229, 189)
                            } else {
                                SOFT
                            }),
                        );
                    });
                });
                if f.progress {
                    let t = m.time();
                    ui.horizontal(|ui| {
                        let width = ui.available_width();
                        ui.add_sized(
                            [50., 20.],
                            Label::new(RichText::new(clock(t)).monospace().color(WHITE)),
                        );
                        ui.add(
                            ProgressBar::new(t / m.duration.max(0.01))
                                .desired_width(
                                    (width - 100. - 2. * ui.spacing().item_spacing.x).max(60.),
                                )
                                .desired_height(5.)
                                .fill(f.accent()),
                        );
                        ui.add_sized(
                            [50., 20.],
                            Label::new(RichText::new(clock(m.duration)).monospace().color(WHITE)),
                        );
                    });
                }
            });
        ui.horizontal(|ui| {
            ui.label(i18n::t("Başlık"));
            if ui
                .add(TextEdit::singleline(&mut f.header).char_limit(48))
                .changed()
            {
                f.share_cover = false;
                f.sharing = None
            }
        });
        ui.horizontal(|ui| {
            ui.label(i18n::t("Metin"));
            if ui
                .add(TextEdit::singleline(&mut f.detail).char_limit(120))
                .changed()
            {
                f.share_cover = false;
                f.sharing = None
            }
        });
        ui.horizontal(|ui| {
            if ui.checkbox(&mut f.cover, i18n::t("Kapak")).changed() && !f.cover {
                f.share_cover = false;
                if let Some(sharing) = &mut f.sharing {
                    sharing.forget_cover();
                }
            }
            ui.checkbox(&mut f.progress, i18n::t("Süre"));
            if ui.button(i18n::t("Kaydet")).clicked() {
                if let Err(e) = f.save() {
                    self.music.error = e
                }
            }
        });
        ui.small(both("{title} parça adını, {artist} sanatçıyı gösterir. Metni düzenlemek paylaşımı durdurur.", "Use {title} and {artist}. Editing the text stops sharing."));
        ui.separator();
        ui.strong(both("Oturum izinleri", "Session permissions"));
        let mut enabled = f.sharing.is_some();
        if ui
            .checkbox(&mut enabled, i18n::t("Bu oturumda Discord ile paylaş"))
            .changed()
        {
            f.sharing = enabled.then(discord::Sharing::new);
            f.share_cover = false;
        }
        ui.add_enabled_ui(enabled && f.cover, |ui| {
            if ui
                .checkbox(
                    &mut f.share_cover,
                    both(
                        "Herkese açık kapak bağlantısını da gönder",
                        "Include the public artwork URL",
                    ),
                )
                .changed()
                && !f.share_cover
            {
                if let Some(sharing) = &mut f.sharing {
                    sharing.forget_cover();
                }
            }
        });
        let m = &self.music;
        let info = if self.home.service_open() {
            both(
                "Gömülü oynatıcının etkinliği ve kapağı paylaşılmaz.",
                "Embedded player activity and artwork stay private.",
            )
        } else if m.song.as_ref().is_some_and(|song| song.from_account) {
            both(
                "Hesap kitaplığından seçilen parçanın adı ve kapağı gizli kalır.",
                "Names and artwork from your account library stay private.",
            )
        } else if m.path().is_some() {
            both(
                "Yerel dosya adları ve kapakları paylaşılmaz.",
                "Local track names and artwork stay private.",
            )
        } else if !enabled {
            both(
                "Paylaşım kapalı. Kapak seçimi yalnızca önizlemeyi etkiler.",
                "Sharing is off. Cover affects only this preview.",
            )
        } else if !f.cover {
            both(
                "Kapak göndermek için önce önizlemede Kapak’ı aç.",
                "Select Cover in the preview before enabling artwork sharing.",
            )
        } else if !f.share_cover {
            both(
                "Kapak bağlantısı gönderilmez.",
                "No artwork URL will be sent.",
            )
        } else if m
            .song
            .as_ref()
            .is_some_and(|s| discord::artwork(&s.art).is_none())
        {
            both(
                "Bu kapak güvenilir bir katalog adresi taşımıyor. Yalnızca metin gönderilir.",
                "No trusted catalog artwork URL. Only text will be sent.",
            )
        } else {
            both(
                "Yalnızca genel katalog parçaları paylaşılır. Kapak adresi parçayı tanımlayabilir.",
                "Only public catalog tracks are shared. Artwork URLs may identify a track.",
            )
        };
        ui.label(RichText::new(info).size(13.).color(SOFT));
        if let Some(sharing) = &f.sharing {
            if m.running()
                && !m.preview()
                && !self.home.service_open()
                && m.song.as_ref().is_some_and(|s| !s.from_account)
            {
                ui.small(sharing.status());
            }
        }
    }
    pub fn audio_settings(&mut self, ui: &mut Ui) {
        let m = &mut self.music;
        ui.horizontal(|ui| {
            ui.strong(i18n::t("Parça geçişi"));
            if ui
                .checkbox(&mut self.features.wave, i18n::t("Dalga biçimini göster"))
                .changed()
            {
                if let Err(e) = self.features.save() {
                    m.error = e
                }
            }
        });
        ui.add(
            Slider::new(&mut m.fade, 0.0..=12.)
                .step_by(0.5)
                .suffix(" sn")
                .text(i18n::t("Çapraz geçiş")),
        );
        ui.small(i18n::t(
            "0 sn ile kesintisiz geçiş. Tekrar ve A–B döngüsü geçişi durdurur.",
        ));
        if m.fade > 0. && !m.preview() {
            if m.repeat || self.ab.iter().all(Option::is_some) {
                ui.colored_label(SOFT, i18n::t("Geçiş için döngüyü kapat."));
            } else if !m.has_next() {
                ui.colored_label(SOFT, i18n::t("Sıra menüsünden bir parça daha ekle."));
            }
        }
        ui.separator();
        ui.strong(i18n::t("Parçaya özel EQ"));
        if m.preview() {
            ui.small(i18n::t("Ayarları kullanmak için bir ses dosyası aç."));
            return;
        }
        ui.add(Label::new(&m.title).truncate());
        let mut changed = false;
        let mut save = false;
        ui.horizontal_wrapped(|ui| {
            for (name, db) in PRESETS {
                if ui.selectable_label(m.db == db, i18n::t(name)).clicked() {
                    m.db = db;
                    save = true
                }
            }
            if !PRESETS.iter().any(|(_, db)| *db == m.db) {
                ui.colored_label(BLUE, i18n::t("Özel"));
            }
        });
        for (value, name) in m.db.iter_mut().zip(["Bas", "Orta", "Tiz", "Kazanç"]) {
            let r = ui.add(
                Slider::new(value, -12.0..=12.)
                    .step_by(0.5)
                    .suffix(" dB")
                    .text(i18n::t(name)),
            );
            changed |= r.changed();
            save |= r.drag_stopped() || r.changed() && !r.dragged();
        }
        if ui
            .add_enabled(
                m.db != [0.; 4],
                Button::new(i18n::t("Bu parçanın EQ ayarını sıfırla")),
            )
            .clicked()
        {
            m.db = [0.; 4];
            save = true
        }
        if changed || save {
            m.apply_eq(save)
        }
        if m.db[..3].iter().any(|&band| band + m.db[3] > 0.) {
            ui.small(i18n::t("Yüksek seslerde bozulma duyarsan kazancı azalt."));
        }
    }
}
pub fn waveform(ui: &mut Ui, y: f32, w: f32, m: &Player, features: &Features) -> Option<f32> {
    let accent = features.accent();
    if features.wave && m.analyzing() {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(100))
    }
    if !features.wave || m.peaks.is_empty() {
        return bar(ui, 0., y, w, m.time() / m.duration, "seek");
    }
    let r = Rect::from_center_size(pos2(w / 2., y), vec2(w, 26.));
    let h = ui
        .interact(r, Id::new("seek"), Sense::click_and_drag())
        .on_hover_cursor(CursorIcon::PointingHand);
    let x = w * m.time() / m.duration;
    let n = ((w / 4.) as usize).clamp(1, m.peaks.len());
    for i in 0..n {
        let peak = m.peaks[i * m.peaks.len() / n..(i + 1) * m.peaks.len() / n]
            .iter()
            .copied()
            .fold(0., f32::max);
        let at = (i as f32 + 0.5) * w / n as f32;
        ui.painter().rect_filled(
            Rect::from_center_size(pos2(at, y), vec2(2.5, 2. + 20. * peak.sqrt())),
            1.,
            if at <= x {
                accent
            } else {
                Color32::from_gray(115)
            },
        );
    }
    ui.painter()
        .line_segment([pos2(x, y - 13.), pos2(x, y + 13.)], (2., WHITE));
    if h.clicked() || h.dragged() {
        return h.interact_pointer_pos().map(|p| (p.x / w).clamp(0., 1.));
    }
    None
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn render_theme_editor_with_custom_palette() {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        app.features.draft = Some(Theme {
            name: "Ses".into(),
            background: [[5, 9, 18], [18, 12, 23]],
            accent: [180, 235, 255],
        });
        let output = ctx.run(RawInput::default(), |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                ui.set_width(430.);
                app.theme_gallery(ui);
            });
        });
        assert!(!output.shapes.is_empty());
        assert_eq!(app.features.draft.as_ref().unwrap().name, "Ses");
    }
    #[test]
    fn legacy_settings_enable_waveform_without_sharing() {
        let old=br#"{"themes":[],"selected":null,"header":"Music","detail":"{title}","cover":true,"progress":true}"#;
        let prefs: Features = serde_json::from_slice(old).unwrap();
        assert!(prefs.wave && prefs.sharing.is_none() && prefs.draft.is_none());
        assert!(!prefs.share_cover);
    }
    #[test]
    fn palette_roundtrip() {
        let theme = Theme {
            name: "Koro".into(),
            background: [[23, 55, 33], [4, 9, 30]],
            accent: [255, 122, 34],
        };
        let encoded = serde_json::to_vec_pretty(&theme).unwrap();
        let decoded = Theme::parse(&encoded).unwrap();
        assert_eq!(decoded.name, theme.name);
        assert_eq!(decoded.accent, theme.accent);
        assert_eq!(decoded.background, theme.background);
    }
    #[test]
    fn import_validates_colors() {
        assert!(Theme::parse(
            br#"{"name":"test","background":[[1,2,3],[2,3,4]],"accent":[300,12,4]}"#
        )
        .is_err());
        assert!(Theme::parse(
            br#"{"name":"test","background":[[1,2,3],[2,3,4]],"accent":[220,12,4]}"#
        )
        .is_ok());
    }
}
