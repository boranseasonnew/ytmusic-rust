//! Commands never leave the process, even if online search suggestions are enabled.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Command {
    Navigate(Page),
    Settings(usize),
    Account,
    Lyrics,
    Search,
    Queue,
    Mini,
    NewList,
    Shuffle,
}
#[derive(Default)]
pub(super) struct Palette {
    pub(super) active: bool,
    focus: bool,
    input: String,
    cursor: usize,
    recent: Vec<Command>,
}
struct Choice {
    id: Command,
    title: String,
    hint: &'static str,
    mark: &'static str,
}
fn fold(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .replace('ı', "i")
        .replace('\u{307}', "")
}
impl Home {
    pub fn open_commands(&mut self) {
        self.quick.open = false;
        self.commands.active = true;
        self.commands.focus = true;
        self.commands.input.clear();
        self.commands.cursor = 0;
    }
    fn choices(&self) -> Vec<Choice> {
        let mut all = Vec::new();
        let mut push = |id, title: &str, hint, mark| {
            all.push(Choice {
                id,
                title: title.to_owned(),
                hint,
                mark,
            })
        };
        push(
            Command::Search,
            t("Şarkı veya sanatçı ara"),
            "Ctrl K",
            "search",
        );
        push(
            Command::Account,
            both("Hesaptaki çalma listeleri", "Account playlists"),
            "Google",
            "account",
        );
        push(Command::Lyrics, t("Şarkı sözleri"), "Ctrl L", "lyrics");
        push(Command::Queue, t("Sıra"), "Q", "queue");
        push(Command::Mini, t("Mini oynatıcı"), "Ctrl M", "mini");
        push(Command::NewList, t("Yeni liste"), t("Kitaplık"), "lists");
        push(Command::Shuffle, t("Karıştır"), t("Sıra"), "shuffle");
        for (page, title, mark) in [
            (Page::Home, "Ana sayfa", "home"),
            (Page::Explore, "Keşfet", "explore"),
            (Page::Favorites, "Favoriler", "heart"),
            (Page::History, "Geçmiş", "history"),
            (Page::Lists, "Çalma listeleri", "lists"),
            (Page::Device, "Müziğim", "device"),
        ] {
            push(Command::Navigate(page), t(title), "Prism", mark);
        }
        for (i, name) in crate::panel::settings_groups().into_iter().enumerate() {
            push(Command::Settings(i), name, t("Ayarlar"), "settings");
        }
        for (i, list) in self.library.lists.iter().enumerate() {
            push(
                Command::Navigate(Page::List(i)),
                &list.name,
                t("Çalma listeleri"),
                "lists",
            );
        }
        let filter = fold(&self.commands.input);
        all.retain(|entry| {
            let words = fold(&format!("{} {}", entry.title, entry.hint));
            filter.split_whitespace().all(|term| words.contains(term))
        });
        all.sort_by_key(|entry| {
            let recency = self
                .commands
                .recent
                .iter()
                .position(|id| *id == entry.id)
                .unwrap_or(10);
            (!fold(&entry.title).starts_with(&filter), recency)
        });
        all
    }
}
impl App {
    pub fn command_dialog(&mut self, ctx: &Context) {
        let mut selected = None;
        let response = Modal::new(Id::new("prism-actions"))
            .frame(
                Frame::new()
                    .inner_margin(16)
                    .fill(Color32::from_rgb(30, 29, 40))
                    .corner_radius(18)
                    .stroke(Stroke::new(1_f32, Color32::from_white_alpha(28))),
            )
            .show(ctx, |ui| {
                ui.set_width(506.);
                ui.spacing_mut().item_spacing = vec2(8., 5.);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(both("Hızlı işlemler", "Quick actions"))
                            .font(display(19.))
                            .color(WHITE),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.small("Ctrl + Shift + P");
                    });
                });
                ui.add_space(6.);
                let field = ui.add_sized(
                    [506., 36.],
                    TextEdit::singleline(&mut self.home.commands.input)
                        .hint_text(both(
                            "Sayfa, ayar veya çalma listesi ara",
                            "Search pages, settings or playlists",
                        ))
                        .char_limit(90),
                );
                if std::mem::take(&mut self.home.commands.focus) {
                    field.request_focus();
                }
                if field.changed() {
                    self.home.commands.cursor = 0;
                }
                let options = self.home.choices();
                let n = options.len();
                let index = &mut self.home.commands.cursor;
                if n == 0 {
                    ui.label(t("Sonuç bulunamadı"));
                    return;
                }
                *index = (*index).min(n - 1);
                let keyboard =
                    ctx.input(|i| i.key_pressed(Key::ArrowDown) || i.key_pressed(Key::ArrowUp));
                if ctx.input(|i| i.key_pressed(Key::ArrowDown)) {
                    *index = (*index + 1) % n;
                }
                if ctx.input(|i| i.key_pressed(Key::ArrowUp)) {
                    *index = (*index + n - 1) % n;
                }
                if ctx.input(|i| i.key_pressed(Key::Enter)) {
                    selected = Some(options[*index].id);
                }
                ui.add_space(3.);
                ScrollArea::vertical()
                    .max_height((ctx.screen_rect().height() - 205.).clamp(140., 354.))
                    .id_salt(("actions", &self.home.commands.input))
                    .show(ui, |ui| {
                        for (i, item) in options.iter().enumerate() {
                            let (rect, h) = ui.allocate_exact_size(vec2(488., 37.), Sense::click());
                            if *index == i && keyboard {
                                h.scroll_to_me(Some(Align::Center));
                            }
                            let p = ui.painter();
                            if h.hovered() || *index == i {
                                p.rect_filled(
                                    rect,
                                    9.,
                                    if *index == i {
                                        Color32::from_rgb(62, 53, 86)
                                    } else {
                                        Color32::from_rgb(43, 41, 55)
                                    },
                                );
                            }
                            let cy = rect.center().y;
                            browse::glyph(
                                p,
                                pos2(rect.left() + 21., cy),
                                item.mark,
                                Color32::from_rgb(203, 189, 255),
                            );
                            browse::text(p, rect.left() + 44., cy, 295., &item.title, 15., WHITE);
                            browse::text(p, rect.right() - 137., cy, 131., item.hint, 12.5, SOFT);
                            if h.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                                selected = Some(item.id);
                            }
                        }
                    });
                ui.separator();
                ui.small(both(
                    "↑ ↓   Seç      Enter   Aç      Esc   Kapat",
                    "↑ ↓   Select      Enter   Open      Esc   Close",
                ));
            });
        if response.should_close() || ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.home.commands.active = false;
        }
        if let Some(cmd) = selected {
            let home = &mut self.home;
            home.commands.active = false;
            if !matches!(cmd, Command::Navigate(Page::List(_))) {
                home.commands.recent.retain(|a| *a != cmd);
                home.commands.recent.insert(0, cmd);
                home.commands.recent.truncate(8);
            }
            match cmd {
                Command::Navigate(page) => home.go(page, ctx),
                Command::Account => self.account.open = true,
                Command::Lyrics => {
                    home.inline_lyrics = !home.inline_lyrics;
                    self.style.browse = None;
                }
                Command::Queue => {
                    self.show_queue = true;
                    self.queue_at = ctx.input(|i| i.time);
                }
                Command::Mini => self.toggle_mini(ctx),
                Command::Search => home.focus_search(),
                Command::Settings(i) => {
                    self.tab = i;
                    self.query.clear();
                    self.settings = true;
                }
                Command::NewList => {
                    home.draft.clear();
                    home.dialog = Some(Dialog::Create);
                }
                Command::Shuffle => {
                    if self.music.upcoming().len() > 1 {
                        self.music.shuffle_upcoming();
                    } else {
                        home.queue_notice = Some((
                            both(
                                "Karıştırmak için en az iki parça ekle",
                                "Queue at least two tracks to shuffle",
                            )
                            .into(),
                            ctx.input(|i| i.time) + 2.,
                        ));
                    }
                }
            }
            ctx.request_repaint();
        }
    }
}
#[test]
fn palette_finds_local_titles_and_settings_without_a_network_query() {
    let mut h = Home::default();
    h.library.create("İstanbul Kıyısı");
    h.open_commands();
    h.commands.input = "istanbul kiyisi".into();
    assert!(matches!(
        h.choices()[0].id,
        Command::Navigate(Page::List(0))
    ));
    h.commands.input = "EQ".into();
    assert!(h.choices().iter().any(|c| c.id == Command::Settings(5)));
    assert!(!h.searching && !h.quick.open && h.query.is_empty());
}
