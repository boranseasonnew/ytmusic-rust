//! Device library is independent of public search and Google. Only explicitly
//! chosen paths are indexed. Paths are saved only if the user opted in.
use super::*;
use crate::home::browse::{glyph, icon, text};
use std::{
    path::{Path, PathBuf},
    sync::mpsc,
};
const LIMIT: usize = 500;
#[derive(Default)]
pub struct Device {
    rows: Vec<Item>,
    query: String,
    order: usize,
    pending: Vec<mpsc::Receiver<Info>>,
    pub remember: bool,
    next_key: u64,
    notice: String,
}
struct Item {
    id: u64,
    path: PathBuf,
    title: String,
    artist: String,
    thumb: Option<TextureHandle>,
    missing: bool,
}
struct Info {
    id: u64,
    title: String,
    artist: String,
    image: Option<image::RgbImage>,
    missing: bool,
}
pub enum Selection {
    Play(Vec<PathBuf>),
    Queue(PathBuf),
}
pub(crate) fn supported(path: &Path) -> bool {
    path.is_absolute()
        && !path.to_string_lossy().starts_with('\\')
        && !path.to_string_lossy().starts_with("//")
        && path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
            matches!(
                e.to_ascii_lowercase().as_str(),
                "mp3" | "flac" | "ogg" | "m4a" | "wav"
            )
        })
}
impl Device {
    pub fn paths(&self) -> Vec<&Path> {
        if !self.remember {
            return Vec::new();
        }
        self.rows.iter().map(|r| r.path.as_path()).collect()
    }
    pub fn add(&mut self, paths: &[PathBuf], ctx: &Context) {
        let mut jobs = vec![];
        self.notice.clear();
        for path in paths {
            if !supported(path) {
                self.notice = both(
                    "MP3, FLAC, OGG, M4A veya WAV dosyası seç.",
                    "Choose MP3, FLAC, OGG, M4A or WAV files.",
                )
                .into();
                continue;
            }
            if self.rows.iter().any(|r| &r.path == path) {
                continue;
            }
            if self.rows.len() >= LIMIT {
                self.notice = both(
                    "En fazla 500 dosya eklenebilir.",
                    "Up to 500 files can be added.",
                )
                .into();
                break;
            }
            self.next_key += 1;
            self.rows.push(Item {
                id: self.next_key,
                path: path.clone(),
                title: path
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
                artist: String::new(),
                thumb: None,
                missing: false,
            });
            jobs.push((self.next_key, path.clone()));
        }
        if jobs.is_empty() {
            return;
        }
        let (tx, rx) = mpsc::sync_channel(4);
        self.pending.push(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            for (id, path) in jobs {
                let missing = !path.is_file();
                let tags = if missing {
                    embedded::Tags::default()
                } else {
                    embedded::read(&path, true).unwrap_or_default()
                };
                let image = tags.picture.map(|img| img.thumbnail(84, 84).into_rgb8());
                if tx
                    .send(Info {
                        id,
                        title: tags.title,
                        artist: tags.artist,
                        image,
                        missing,
                    })
                    .is_err()
                {
                    return;
                }
                ctx.request_repaint();
            }
            ctx.request_repaint();
        });
    }
    pub fn poll(&mut self, ctx: &Context) {
        let mut count = 0;
        self.pending.retain(|rx| loop {
            if count >= 12 {
                ctx.request_repaint();
                return true;
            }
            let info = match rx.try_recv() {
                Ok(v) => v,
                Err(mpsc::TryRecvError::Disconnected) => return false,
                Err(mpsc::TryRecvError::Empty) => return true,
            };
            count += 1;
            let Some(row) = self.rows.iter_mut().find(|r| r.id == info.id) else {
                continue;
            };
            row.missing = info.missing;
            if !info.title.is_empty() {
                row.title = info.title
            }
            row.artist = info.artist;
            if let Some(img) = info.image {
                row.thumb = Some(ctx.load_texture(
                    format!("local-{}", row.id),
                    ColorImage::from_rgb(
                        [img.width() as usize, img.height() as usize],
                        img.as_raw(),
                    ),
                    TextureOptions::LINEAR,
                ));
            }
        })
    }
    fn matching(&self) -> Vec<usize> {
        let q = self.query.trim().to_lowercase();
        let mut indices: Vec<_> = self
            .rows
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                q.is_empty()
                    || format!(
                        "{} {} {}",
                        r.title,
                        r.artist,
                        r.path.file_stem().unwrap_or_default().to_string_lossy()
                    )
                    .to_lowercase()
                    .contains(&q)
            })
            .map(|(i, _)| i)
            .collect();
        match self.order {
            1 => indices.sort_by_cached_key(|&i| self.rows[i].title.to_lowercase()),
            2 => indices.sort_by_cached_key(|&i| self.rows[i].artist.to_lowercase()),
            _ => {}
        }
        indices
    }
    pub fn first(&self, continue_list: bool) -> Option<Selection> {
        let files: Vec<_> = self
            .matching()
            .into_iter()
            .map(|i| &self.rows[i])
            .filter(|r| !r.missing)
            .take(if continue_list { 101 } else { 1 })
            .map(|r| r.path.clone())
            .collect();
        (!files.is_empty()).then_some(Selection::Play(files))
    }
    pub fn show(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        music: &Player,
        continue_list: bool,
    ) -> Option<Selection> {
        let ctx = ui.ctx().clone();
        let mut action = None;
        let mut remove = None;
        ui.scope_builder(UiBuilder::new().max_rect(area), |ui| {
            ui.set_clip_rect(area);
            ui.spacing_mut().item_spacing = vec2(10., 10.);
            ui.spacing_mut().button_padding = vec2(12., 6.);
            ui.horizontal(|ui| {
                ui.label(RichText::new(t("Müziğim")).font(display(24.)).color(WHITE));
                ui.colored_label(SOFT, format!("{}", self.rows.len()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button(t("Dosya ekle")).clicked() {
                        if let Some(paths) = audio_dialog().pick_files() {
                            self.add(&paths, &ctx);
                            self.query.clear()
                        }
                    }
                });
            });
            if self.rows.is_empty() {
                let rect = Rect::from_min_size(
                    ui.cursor().min + vec2(0., 7.),
                    vec2(
                        ui.available_width(),
                        (area.height() - 116.).clamp(120., 243.),
                    ),
                );
                let target = ui
                    .allocate_rect(rect, Sense::click())
                    .on_hover_cursor(CursorIcon::PointingHand);
                let p = ui.painter();
                p.rect_filled(
                    rect,
                    16.,
                    Color32::from_white_alpha(if target.hovered() { 20 } else { 11 }),
                );
                p.circle_filled(
                    rect.center() - vec2(0., 34.),
                    21.,
                    Color32::from_rgb(59, 48, 86),
                );
                glyph(p, rect.center() - vec2(0., 34.), "plus", WHITE);
                p.text(
                    rect.center() + vec2(0., 8.),
                    Align2::CENTER_CENTER,
                    both(
                        "Dosyalarını buraya bırak veya seç",
                        "Drop or choose your audio files",
                    ),
                    display(18.),
                    WHITE,
                );
                p.text(
                    rect.center() + vec2(0., 35.),
                    Align2::CENTER_CENTER,
                    "MP3  ·  FLAC  ·  OGG  ·  M4A  ·  WAV",
                    FontId::proportional(13.),
                    SOFT,
                );
                if target.clicked() {
                    if let Some(paths) = audio_dialog().pick_files() {
                        self.add(&paths, &ctx);
                    }
                }
            } else {
                ui.horizontal_wrapped(|ui| {
                    ui.add(
                        TextEdit::singleline(&mut self.query)
                            .hint_text(t("Bu listede ara"))
                            .char_limit(80)
                            .desired_width(190.),
                    );
                    for (i, name) in ["Varsayılan", "Şarkı", "Sanatçı"].iter().enumerate() {
                        ui.selectable_value(&mut self.order, i, t(name));
                    }
                    if ui.button(t("Tümünü çal")).clicked() {
                        action = Some(Selection::Play(
                            self.matching()
                                .into_iter()
                                .map(|i| &self.rows[i])
                                .filter(|r| !r.missing)
                                .take(101)
                                .map(|r| r.path.clone())
                                .collect(),
                        ));
                    }
                });
            }
            ui.checkbox(
                &mut self.remember,
                both(
                    "Dosya yollarını bu cihazda hatırla",
                    "Remember file paths on this device",
                ),
            );
            if !self.notice.is_empty() {
                ui.colored_label(BLUE, &self.notice);
            }
            if self.rows.is_empty() {
                return;
            }
            let indices = self.matching();
            if indices.is_empty() {
                ui.label(t("Sonuç bulunamadı"));
                return;
            }
            let height = ui.available_height();
            ui.spacing_mut().item_spacing.y = 3.;
            ScrollArea::vertical()
                .max_height(height)
                .id_salt(("local-files", &self.query, self.order))
                .show_rows(ui, 53., indices.len(), |ui, range| {
                    for i in range {
                        let item = &self.rows[indices[i]];
                        let (rect, _) = ui.allocate_exact_size(
                            vec2(ui.available_width() - 10., 53.),
                            Sense::hover(),
                        );
                        let body = Rect::from_min_max(rect.min, rect.max - vec2(96., 0.));
                        let r = ui
                            .interact(body, Id::new(("local-track", item.id)), Sense::click())
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .on_hover_text(
                                item.path.file_name().unwrap_or_default().to_string_lossy(),
                            );
                        let p = ui.painter();
                        let current = music.path() == Some(item.path.as_path());
                        if r.hovered() || current {
                            p.rect_filled(
                                rect,
                                8.,
                                Color32::from_white_alpha(if current { 24 } else { 12 }),
                            );
                        }
                        let tile = Rect::from_center_size(
                            rect.left_center() + vec2(28., 0.),
                            Vec2::splat(42.),
                        );
                        if let Some(tex) = &item.thumb {
                            Image::new(tex).corner_radius(6.).paint_at(ui, tile);
                        } else {
                            p.rect_filled(tile, 6., Color32::from_rgb(46, 43, 63));
                            glyph(p, tile.center(), "file", SOFT)
                        }
                        if r.hovered() {
                            p.rect_filled(tile, 6., Color32::from_black_alpha(120));
                            glyph(p, tile.center(), "play", WHITE)
                        }
                        let left = rect.left() + 63.;
                        let y = rect.center().y;
                        text(
                            p,
                            left,
                            y - 10.,
                            rect.width() - 220.,
                            &item.title,
                            15.,
                            if current { BLUE } else { WHITE },
                        );
                        text(
                            p,
                            left,
                            y + 10.,
                            rect.width() - 220.,
                            if item.missing {
                                both("Dosya bulunamadı", "File missing")
                            } else if item.artist.is_empty() {
                                t("Yerel dosya")
                            } else {
                                &item.artist
                            },
                            13.,
                            SOFT,
                        );
                        text(
                            p,
                            rect.right() - 142.,
                            y,
                            55.,
                            &item
                                .path
                                .extension()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .to_uppercase(),
                            12.,
                            SOFT,
                        );
                        if r.clicked() && !item.missing {
                            action = Some(Selection::Play(
                                indices
                                    .iter()
                                    .skip(i)
                                    .map(|&idx| &self.rows[idx])
                                    .filter(|r| !r.missing)
                                    .take(if continue_list { 101 } else { 1 })
                                    .map(|r| r.path.clone())
                                    .collect(),
                            ));
                        }
                        if icon(
                            ui,
                            rect.right_center() - vec2(61., 0.),
                            "queue",
                            t("Sıraya ekle"),
                            false,
                        ) && !item.missing
                        {
                            action = Some(Selection::Queue(item.path.clone()));
                        }
                        if icon(
                            ui,
                            rect.right_center() - vec2(21., 0.),
                            "minus",
                            both(
                                "Listeden kaldır, dosyayı koru",
                                "Remove from list and keep file",
                            ),
                            false,
                        ) {
                            remove = Some(indices[i]);
                        }
                    }
                });
        });
        if let Some(i) = remove {
            self.rows.remove(i);
        }
        action
    }
}
impl App {
    pub fn select_local(&mut self, ctx: &Context, selection: Selection) {
        let files = match selection {
            Selection::Play(files) => files,
            Selection::Queue(path) if self.home.loading => {
                self.home.pending_file(path, ctx);
                return;
            }
            Selection::Queue(path) if !self.music.preview() => {
                if let Err(e) = self.music.enqueue(&path) {
                    self.home.status = e
                } else {
                    self.home.status = t("Sıraya eklendi").into()
                }
                return;
            }
            Selection::Queue(path) => vec![path],
        };
        let Some((first, rest)) = files.split_first() else {
            return;
        };
        if let Err(e) = self.music.load(first) {
            self.home.status = e;
            return;
        }
        self.home.cancel_play();
        self.track_changed(ctx);
        self.music.toggle();
        for path in rest {
            if let Err(e) = self.music.enqueue(path) {
                self.music.error = e;
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn load_local_art_for_selected_track_if_provided() {
        let Some(path) = std::env::var_os("PRISM_TAG_FIXTURE") else {
            return;
        };
        let path = PathBuf::from(path);
        let mut device = Device::default();
        let ctx = Context::default();
        device.add(std::slice::from_ref(&path), &ctx);
        let start = std::time::Instant::now();
        while device.rows[0].thumb.is_none() {
            device.poll(&ctx);
            assert!(start.elapsed().as_secs() < 4);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        device.query = "Prism fixture".into();
        assert!(matches!(device.first(false),Some(Selection::Play(v)) if v==[path]));
        assert_eq!(device.rows[0].title, "Studio QA");
        assert!(device.paths().is_empty());
    }
    #[test]
    fn only_selected_supported_files_are_remembered() {
        let mut device = Device::default();
        let ctx = Context::default();
        let temp = std::env::temp_dir();
        device.add(
            &[
                temp.join("prism-ex-a.MP3"),
                temp.join("prism-ex-a.MP3"),
                temp.join("prism-ex-b.flac"),
                temp.join("readme.txt"),
                "relative.wav".into(),
            ],
            &ctx,
        );
        assert_eq!(device.rows.len(), 2);
        assert!(device.paths().is_empty());
        device.remember = true;
        assert_eq!(device.paths().len(), 2);
        device.query = "ex-b".into();
        assert_eq!(device.matching(), [1]);
        device.remember = false;
        assert!(device.paths().is_empty());
    }
}
