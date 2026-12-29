use super::*;
use crate::features::{Launch, LyricLook, MenuOptions};
use crate::home::browse::{glyph, text};
const INK: Color32 = Color32::from_rgb(171, 171, 191);
const ACCENT: Color32 = Color32::from_rgb(196, 181, 255);
fn search_key(value: &str) -> String {
    value
        .trim()
        .to_lowercase()
        .replace('ı', "i")
        .replace('\u{307}', "")
}

fn switch(ui: &mut Ui, value: &mut bool) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(40., 23.), Sense::click());
    response = response.on_hover_cursor(CursorIcon::PointingHand);
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    let mix = if ui.style().animation_time == 0. {
        if *value {
            1.
        } else {
            0.
        }
    } else {
        ui.ctx().animate_bool_with_time(response.id, *value, 0.12)
    };
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(2.),
            14.,
            Stroke::new(1.5_f32, WHITE),
            StrokeKind::Outside,
        );
    }
    ui.painter().rect_filled(
        rect,
        12.,
        if *value {
            ACCENT
        } else if response.hovered() {
            Color32::from_gray(93)
        } else {
            Color32::from_rgb(65, 65, 78)
        },
    );
    ui.painter().circle_filled(
        rect.left_center() + vec2(11.5 + 17. * mix, 0.),
        8.,
        if *value {
            Color32::from_rgb(29, 24, 46)
        } else {
            WHITE
        },
    );
    response
}
fn section(ui: &mut Ui, name: &str, contents: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(Color32::from_white_alpha(9))
        .corner_radius(13)
        .inner_margin(16)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(name).font(display(16.)).color(ACCENT));
            contents(ui);
        });
}
fn setting(ui: &mut Ui, value: &mut bool, name: &str) -> Response {
    ui.horizontal(|ui| {
        // Reserve the whole switch before wrapping long translated labels.
        let width = (ui.available_width() - 40. - ui.spacing().item_spacing.x).max(1.);
        ui.vertical(|ui| {
            ui.set_width(width);
            ui.label(name);
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| switch(ui, value))
            .inner
    })
    .inner
}
pub(crate) fn settings_groups() -> [&'static str; 12] {
    let mut groups = [
        "Şarkı sözleri",
        "Görünüm",
        "Oynatma",
        "Kısayollar",
        "Mini oynatıcı",
        "Ses ve EQ",
        "Temalar",
        "Discord",
        "Gizlilik",
        "Ana sayfa",
        "Hesap",
        "Prism",
    ]
    .map(i18n::t);
    groups[11] = both("Hakkında", "About");
    groups
}
impl App {
    fn lyric_looks(&mut self, ui: &mut Ui) {
        let current = LyricLook::current(self);
        ui.horizontal_wrapped(|ui| {
            for (label, look) in [
                (both("Klasik", "Classic"), LyricLook::CLASSIC),
                (both("Büyük ve net", "Large and clear"), LyricLook::CLEAR),
            ] {
                if ui.selectable_label(current == look, label).clicked() {
                    look.apply(self);
                }
            }
            if let Some(saved) = self.features.saved_look {
                if ui
                    .selectable_label(current == saved, both("Kişisel", "Personal"))
                    .clicked()
                {
                    saved.apply(self);
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            let save = if self.features.saved_look.is_some() {
                both("Kişisel görünümü güncelle", "Update personal look")
            } else {
                both("Kişisel görünümü kaydet", "Save personal look")
            };
            if ui
                .add_enabled(self.features.saved_look != Some(current), Button::new(save))
                .clicked()
            {
                self.features.saved_look = Some(current);
            }
            ui.small(format!(
                "{}%  ·  {:.2}×  ·  {}%",
                (self.scale * 100.).round(),
                self.style.spacing,
                (self.style.dim * 100.).round()
            ))
            .on_hover_text(both(
                "Yazı boyutu, satır aralığı ve pasif satır parlaklığı",
                "Text size, line spacing and inactive line brightness",
            ));
        });
    }
    fn startup_volume(&mut self, ui: &mut Ui, label: &str) {
        let mut limit = self.features.start_limit.is_some();
        if setting(ui, &mut limit, label).changed() {
            self.features.start_limit = limit.then_some(35);
        }
        if let Some(value) = &mut self.features.start_limit {
            ui.horizontal_wrapped(|ui| {
                ui.label(both("En yüksek açılış sesi", "Maximum startup volume"));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add(Slider::new(value, 0..=100).suffix("%"));
                });
            });
            ui.small(both(
                "Yalnızca açılışta uygulanır. Daha düşük bir ses düzeyi korunur.",
                "Applies only on launch. A quieter volume stays unchanged.",
            ));
        }
    }
    pub fn panel(&mut self, ctx: &Context) {
        let groups = settings_groups();
        let room = ctx.screen_rect().size();
        let w = (room.x - 64.)
            .clamp(665., 994.)
            .min((room.x - 18.).max(200.));
        let h = (room.y - 72.)
            .clamp(401., 708.)
            .min((room.y - 18.).max(200.));
        let nav = if w < 650. {
            152.
        } else if w < 800. {
            179.
        } else {
            222.
        };
        let modal=Modal::new(Id::new("settings"))
            .frame(Frame::new().fill(Color32::from_rgb(26,26,34)).inner_margin(0).corner_radius(21)
                .stroke(Stroke::new(1.0_f32,Color32::from_white_alpha(27))))
            .show(ctx,|ui|{
                if self.home.reduce_motion {ui.style_mut().animation_time=0.;}
                ui.set_width(w);ui.set_height(h);
                let origin=ui.min_rect().min;
                let p=ui.painter().clone();
                let head=if h<500.{62.}else{79.};
                let x=origin.x;
                let y=origin.y;
                let right=x+w;
                let left=x+nav+27.;
                let content_w=right-left-26.;
                let sep=Color32::from_white_alpha(19);
                p.rect_filled(Rect::from_min_size(origin,vec2(nav,h)),CornerRadius{nw:20,sw:20,ne:0,se:0},Color32::from_rgb(19,19,26));
                p.line_segment([pos2(x+nav,y),pos2(x+nav,y+h)],(1.,sep));
                prism_mark(&p,pos2(x+32.,y+head*0.5));
                text(&p,x+56.,y+head*0.5,nav-58.,t("Ayarlar"),21.,WHITE);
                let qrect=Rect::from_min_size(pos2(right-if w>800.{330.}else{258.},y+head*0.5-18.),vec2(if w>800.{255.}else{188.},36.));
                p.rect_filled(qrect,11.,Color32::from_white_alpha(17));
                glyph(&p,qrect.left_center()+vec2(19.,0.),"search",INK);
                ui.put(Rect::from_min_max(qrect.min+vec2(36.,6.),qrect.max-vec2(6.,6.)),TextEdit::singleline(&mut self.query).frame(false).hint_text(t("Ayarlarda ara")).char_limit(80));
                let close=ui.interact(Rect::from_center_size(pos2(right-36.,y+head*0.5),Vec2::splat(34.)),Id::new("close-settings"),Sense::click()).on_hover_cursor(CursorIcon::PointingHand).on_hover_text(t("Kapat"));
                p.circle_filled(close.rect.center(),16.,Color32::from_white_alpha(if close.hovered(){40}else{16}));
                p.text(close.rect.center(),Align2::CENTER_CENTER,"×",FontId::proportional(21.),WHITE);
                if close.clicked(){self.settings=false}
                let query=search_key(&self.query);
                let tabs = [(9,"home"),(1,"explore"),(2,"play"),(5,"settings"),(0,"lyrics"),(6,"heart"),(4,"mini"),(3,"lists"),(7,"queue"),(10,"account"),(8,"history"),(11,"file")];
                let visible = tabs.into_iter().filter(|(i,_)| self.features.menus.visible(*i));
                let stride=((h-head-15.)/visible.clone().count() as f32).clamp(23.,43.);
                for (row,(i,kind)) in visible.enumerate(){
                    let r=Rect::from_min_size(pos2(x+12.,y+head+stride*row as f32),vec2(nav-24.,stride-3.));
                    let b=ui.interact(r,Id::new(("prefs",i)),Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                    let active=query.is_empty()&&self.tab==i;
                    if b.has_focus(){p.rect_stroke(r,10.,Stroke::new(1.5_f32,ACCENT),StrokeKind::Outside);}
                    if active||b.hovered(){p.rect_filled(r,10.,if active{Color32::from_rgb(53,47,74)}else{Color32::from_white_alpha(14)});}
                    let c=if active{ACCENT}else if b.hovered(){WHITE}else{INK};
                    glyph(&p,r.left_center()+vec2(21.,0.),kind,c);
                    text(&p,r.left()+43.,r.center().y,r.width()-49.,groups[i],14.,c);
                    if b.clicked(){self.tab=i;self.query.clear()}
                }
                if h>650.{text(&p,x+27.,y+h-32.,nav-34.,"Prism  ·  2.0 alpha",12.5,INK);}
                text(&p,left,y+head*0.5,qrect.left()-left-12.,if query.is_empty(){groups[self.tab]}else{t("Arama sonuçları")},22.,WHITE);
                p.line_segment([pos2(left,y+head),pos2(right-24.,y+head)],(1.,sep));
                let region=Rect::from_min_size(pos2(left,y+head+18.),vec2(content_w,h-head-35.));
                ui.scope_builder(UiBuilder::new().max_rect(region),|ui|{
                    ui.spacing_mut().item_spacing=vec2(12.,if h>520.{14.}else{10.});
                    ui.spacing_mut().button_padding=vec2(11.,6.);
                    ui.spacing_mut().interact_size.y=27.;
                    ui.spacing_mut().slider_width=(content_w*0.28).clamp(95.,174.);
                    ui.visuals_mut().selection.bg_fill=Color32::from_rgb(72,59,103);
                    ui.visuals_mut().widgets.inactive.bg_fill=Color32::from_rgb(54,53,67);
                    ui.visuals_mut().widgets.inactive.weak_bg_fill=Color32::from_rgb(43,43,55);
                    ScrollArea::vertical().id_salt((self.tab,&query)).max_height(region.height()).auto_shrink([false,false]).show(ui,|ui|{
                        ui.set_width(content_w-15.);
                                let tab = self.tab;
                                let matches = |i: usize, aliases: &str, labels: &[&str]| {
                                    if query.is_empty() {
                                        return tab == i;
                                    }
                                    let group = search_key(groups[i]);
                                    let term = query.strip_prefix(group.as_str())
                                        .and_then(|rest| rest.strip_prefix(' '))
                                        .unwrap_or(&query);
                                    group.contains(&query)
                                        || search_key(aliases).contains(term)
                                        || labels.iter().any(|label| search_key(label).contains(term))
                                };
                                let mut found=false;
                                let start = both("Açılış ekranı", "Start page");
                                let launch_choices = [
                                    (Launch::Home, t("Ana sayfa")),
                                    (Launch::Device, t("Müziğim")),
                                    (Launch::Lyrics, t("Şarkı sözleri")),
                                    (Launch::Studio, "Studio"),
                                    (Launch::Commands, both("Hızlı işlemler", "Quick actions")),
                                    (Launch::Favorites, t("Favoriler")),
                                    (Launch::Playlists, t("Çalma listeleri")),
                                    (Launch::Search, t("Ara")),
                                ];
                                if matches(1,"başlangıç startup launch studio müziğim hızlı işlemler quick actions", &[start])
                                    || matches(1, "", &launch_choices.map(|(_, label)| label)) {
                                    found=true;
                                    ui.horizontal(|ui| {
                                        ui.label(start);
                                        let current = launch_choices.iter().find(|(v, _)| *v == self.features.launch).unwrap().1;
                                        ComboBox::from_id_salt("launch-view").selected_text(current).show_ui(ui, |ui| {
                                            for (view,label) in launch_choices {
                                                ui.selectable_value(&mut self.features.launch,view,label);
                                            }
                                        });
                                    });
                                }
                                if matches(1, "dil language region görünüm appearance", &[t("Dil"), t("Cihaz dili")]) {
                                    found=true;
                                    let old=self.language.clone();
                                    ui.horizontal(|ui|{
                                        ui.label(i18n::t("Dil"));
                                        let cur=i18n::LANGS.iter().find(|v|v[0]==self.language).map_or(i18n::t("Cihaz dili"),|v|v[1]);
                                        ComboBox::from_id_salt("app_locale").selected_text(cur).show_ui(ui,|ui|{
                                            ui.selectable_value(&mut self.language,"auto".into(),i18n::t("Cihaz dili"));
                                            for row in i18n::LANGS.iter(){
                                                ui.selectable_value(&mut self.language,row[0].into(),format!("{}  ·  {}",row[0].to_uppercase(),row[1]));
                                            }
                                        });
                                    });
                                    if old!=self.language{i18n::choose(&self.language);crate::set_fonts(ctx);ctx.request_repaint()}
                                }
                                let sign_in=both("Google ile giriş yap ↗","Sign in with Google ↗");
                                let library_title=both("Prism kitaplığı","Prism library");
                                let connected=self.account.library_visible();
                                let device_title=both("Bu cihazda","On this device");
                                let manage=both("Hesabı yönet","Manage account");
                                if matches(10, "login google youtube oturum hesap bağlantı account sign in likes beğeniler playlist liste",
                                    &[sign_in, library_title, manage, device_title, "YouTube Data API"]) {
                                    found=true;
                                    section(ui,library_title,|ui|{
                                        ui.label(if connected{both("YouTube kitaplığı  ·  Salt okunur","YouTube library  ·  Read only")}else{both("Çalma listelerini ve beğenilerini Prism içinde gör.","See playlists and likes in Prism.")});
                                        ui.small(both("Google penceresinden sonra listelerini Prism’de açabilirsin.","Open your playlists in Prism after Google sign-in."));
                                        ui.horizontal_wrapped(|ui|{
                                            if ui.button(if connected{t("Kitaplık")}else{sign_in}).clicked(){
                                                self.settings=false;self.account.open=true;
                                                if !connected{self.account.start_service(ctx,self.legacy);}
                                            }
                                            if !connected && ui.button(both("Hesabı yönet","Manage account")).clicked(){
                                                self.settings=false;self.account.open=true;self.account.setup_library();
                                            }
                                        });
                                    });
                                    section(ui,device_title,|ui|{
                                        ui.label(both("Favoriler, listeler ve geçmiş bu cihazda kalır. Hesap değiştirsen de yerel kitaplığın korunur.","Your favorites, playlists and history stay on this device when you switch accounts."));
                                    });
                                }
                                let shortcuts = both("Kısayolları göster","View shortcuts");
                                if matches(11, "about sürüm version prism yardım", &[shortcuts, "boranseason"]){
                                    found=true;
                                    section(ui,"Prism",|ui|{
                                        ui.label(format!("{}   ·   {}   ·   {}",env!("CARGO_PKG_VERSION"),std::env::consts::OS,std::env::consts::ARCH));
                                        ui.label(both("Geliştiren  ·  boranseason","Created by boranseason"));
                                        ui.small(both("Önizleme sürümü. Kullanılabilir ses akışı bulunmayan parçalara kendi dosyanı eşleştirebilirsin.","Preview release. Link your own file when a stream is unavailable."));
                                        if ui.button(shortcuts).clicked(){self.query.clear();self.tab=3}
                                    });
                                }
                                let layout = both("Yerleşim","Layout");
                                let view = both("Görünüm","View");
                                let artwork = both("Kapaklar","Artwork");
                                let compact = both("Kompakt","Compact");
                                let size = both("Kapak boyutu","Artwork size");
                                let rows = both("Hızlı seçimleri iki satırda göster","Two rows of quick picks");
                                let sidebar = both("Sol menüde adları göster","Show sidebar labels");
                                let animations = both("Ana sayfa animasyonlarını kapat","Disable home animations");
                                let sections = both("Gösterilecek bölümler","Visible sections");
                                let history = both("Tekrar dinle", "Listen again");
                                let artists = both("Sanatçılar","Artists");
                                let moods = both("Tür ve ruh hâli filtrelerini göster","Show genre and mood filters");
                                if matches(9, "ana sayfa home sidebar kapak yerleşim boyut sol menü motion animasyon hareket artwork",
                                    &[layout, view, artwork, compact, size, rows, sidebar, animations]) {
                                    found=true;
                                    section(ui,layout,|ui|{
                                    ui.horizontal(|ui|{
                                        ui.label(view);
                                        if ui.selectable_value(&mut self.home.gallery_enabled,true,artwork).changed()|ui.selectable_value(&mut self.home.gallery_enabled,false,compact).changed(){self.home.reset_paging()}
                                    });
                                    if self.home.gallery_enabled{
                                        ui.horizontal(|ui|{
                                            ui.label(size);
                                            ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                                                ui.add(Slider::new(&mut self.home.tile_size,124.0..=224.0).step_by(1.).fixed_decimals(0).suffix(" px"));
                                            });
                                        });
                                        setting(ui,&mut self.home.double_rows,rows);
                                    }
                                    setting(ui,&mut self.home.left_labels,sidebar);
                                    setting(ui,&mut self.home.reduce_motion,animations);
                                    });
                                }
                                if matches(9, "ana sayfa home türler kategoriler albums listeler mood sanatçılar favoriler artist",
                                    &[sections, artists, moods, history, t("Hızlı seçimler"), t("Favoriler"), t("Albümler ve listeler")]) {
                                    found=true;
                                    section(ui,sections,|ui|{
                                    if setting(ui,&mut self.home.show_picks,t("Hızlı seçimler")).changed(){self.home.reset_paging()}
                                    if self.home.gallery_enabled{
                                        if setting(ui,&mut self.home.show_history,history).changed(){self.home.reset_paging()}
                                        if setting(ui,&mut self.home.show_saved,t("Favoriler")).changed(){self.home.reset_paging()}
                                        if setting(ui,&mut self.home.show_artists,artists).changed(){self.home.reset_paging()}
                                    }
                                    setting(ui,&mut self.home.moods,moods);
                                    if setting(ui,&mut self.home.shelves_enabled,t("Albümler ve listeler")).changed(){self.home.reset_paging()}
                                    });
                                }
                                let personal=both("Sana özel","For you");
                                let liked=both("Beğendiğin müzikler","Liked music");
                                let viewed=both("YouTube geçmişin","Your YouTube history");
                                let account_rows=both("Hesap rafları","Account shelves");
                                if matches(9,"kişisel öneriler geçmiş beğeniler account shelves", &[personal,liked,viewed,account_rows]){
                                    found=true;
                                    section(ui,account_rows,|ui|{
                                        ui.small(both("Kapak görünümünde, hesabından yüklenen bölümleri seç.","Choose which loaded account sections appear in the artwork view."));
                                        if setting(ui,&mut self.home.show_personal,personal).changed(){self.home.reset_paging()}
                                        if setting(ui,&mut self.home.show_account_likes,liked).changed(){self.home.reset_paging()}
                                        if setting(ui,&mut self.home.show_account_history,viewed).changed(){self.home.reset_paging()}
                                    });
                                }
                                let flat_home=both("Ana sayfada düz arka plan","Solid background on Home");
                                let flat_player=both("Sözler ve Studio’da düz arka plan","Solid background in Lyrics and Studio");
                                if matches(1,"gradyan gradient renk geçişleri background", &[flat_home,flat_player]){
                                    found=true;
                                    section(ui,both("Arka plan","Background"),|ui|{
                                        setting(ui,&mut self.home.flat_home,flat_home);
                                        setting(ui,&mut self.home.flat_player,flat_player);
                                    });
                                }
                                let continue_list = both("Seçtiğim parçadan sonra listeye devam et","Continue the list after the selected track");
                                let dock_title = both("Alt oynatıcı", "Bottom player");
                                let header_title = both("Sol menü başlığı", "Sidebar title");
                                let track_menu = both("Parça menüsü", "Track menu");
                                let tabs_title = both("Ayarlar menüsü", "Settings menu");
                                let copy_link = both("Bağlantıyı kopyala", "Copy link");
                                let file_link = both("Dosya eşleştirme", "File linking");
                                let album_link = both("Albüm bağlantısı", "Album link");
                                if matches(1,"header başlık logo prism branding", &[header_title]) {
                                    found = true;
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(header_title);
                                        let header = &mut self.features.menus.header;
                                        ui.add(TextEdit::singleline(header).hint_text("Prism").char_limit(24).desired_width(155.));
                                        if ui.add_enabled(!header.is_empty(), Button::new(t("Sıfırla"))).clicked() {
                                            header.clear();
                                        }
                                    });
                                    ui.small(both("Geniş sol menüde görünür.", "Shown when the sidebar is expanded."));
                                }
                                if matches(1,"üç nokta flyout hide gizle", &[track_menu,copy_link,file_link,album_link,t("Favoriler")]) {
                                    found=true;
                                    section(ui,track_menu, |ui| {
                                        let menus = &mut self.features.menus;
                                        for (name,hidden) in [
                                            (t("Favoriler"),&mut menus.hide_favorite),
                                            (album_link,&mut menus.hide_album),
                                            (file_link,&mut menus.hide_file),
                                            (copy_link,&mut menus.hide_copy),
                                        ] {
                                            let mut visible = !*hidden;
                                            if setting(ui,&mut visible,name).changed() { *hidden = !visible; }
                                        }
                                    });
                                }
                                if matches(1,"kategori category categories sidebar sekme gizle", &[tabs_title]) {
                                    found=true;
                                    section(ui,tabs_title,|ui|{
                                        ui.small(both("Gizlediğin bölümlere aramadan ulaşabilirsin.",
                                            "Hidden sections are still available through search."));
                                        let menus = &mut self.features.menus;
                                        ui.horizontal_wrapped(|ui| {
                                            for i in MenuOptions::OPTIONAL {
                                                let mut visible = menus.visible(i);
                                                if ui.checkbox(&mut visible,groups[i]).changed() {
                                                    menus.set_visible(i,visible);
                                                }
                                            }
                                        });
                                        if !menus.hidden_tabs.is_empty() && ui.button(both("Tümünü göster","Show all")).clicked() {
                                            menus.hidden_tabs.clear();
                                        }
                                    });
                                }
                                let dock_color = both("Zaman çubuğu rengi", "Seek bar color");
                                let dock_width = both("Çubuk kalınlığı", "Bar thickness");
                                let dock_time = both("Geçen ve toplam süre", "Elapsed and total time");
                                let dock_fav = both("Favori düğmesi", "Favorite button");
                                let dock_repeat = both("Tekrar düğmesi", "Repeat button");
                                let dock_shuffle = both("Karıştır düğmesi", "Shuffle button");
                                let dock_mini = both("Mini oynatıcı düğmesi", "Mini player button");
                                if matches(1,"dock oynatma ilerleme progress seekbar player controls kapak tekerlek ses ters yön fare orta mute wheel volume cover hud",
                                    &[dock_title,dock_color,dock_width,dock_time,dock_fav,dock_repeat,dock_shuffle,dock_mini]) {
                                    found=true;
                                    section(ui,dock_title,|ui| {
                                        let dock = &mut self.features.dock;
                                        ui.horizontal(|ui| {
                                            ui.label(dock_color);
                                            ui.color_edit_button_srgb(&mut dock.color);
                                            ui.with_layout(Layout::right_to_left(Align::Center),|ui| {
                                                if ui.button(both("Çubuğu sıfırla", "Reset player bar")).clicked() {
                                                    *dock = Default::default();
                                                }
                                            });
                                        });
                                        ui.horizontal(|ui| {
                                            ui.label(dock_width);
                                            ui.with_layout(Layout::right_to_left(Align::Center),|ui| {
                                                ui.add(Slider::new(&mut dock.thickness,2..=8).suffix(" px"));
                                            });
                                        });
                                        let (r,_) = ui.allocate_exact_size(vec2(ui.available_width(),12.),Sense::hover());
                                        let h = dock.thickness as f32;
                                        let point = r.left_center()+vec2(r.width()*0.58,0.);
                                        ui.painter().line_segment([r.left_center(),r.right_center()], (h,Color32::from_gray(65)));
                                        ui.painter().line_segment([r.left_center(),point], (h,dock.progress_color()));
                                        ui.painter().circle_filled(point,5.,WHITE);
                                        setting(ui,&mut dock.favorite,dock_fav);
                                        setting(ui,&mut dock.mini,dock_mini);
                                        setting(ui,&mut dock.time,dock_time);
                                        setting(ui,&mut dock.repeat,dock_repeat);
                                        setting(ui,&mut dock.shuffle,dock_shuffle);
                                        setting(ui,&mut dock.cover_wheel,both("Kapakta tekerlekle sesi ayarla","Scroll on artwork to change volume"));
                                        setting(ui,&mut dock.middle_mute,both("Kapağa orta tıkla sesi kapat","Middle-click artwork to mute"));
                                        setting(ui,&mut dock.reverse_wheel,both("Ses tekerleğinin yönünü ters çevir","Reverse volume scrolling"));
                                        setting(ui,&mut dock.volume_hud,both("Ses yüzdesini göster","Show volume feedback"));
                                        ui.small(both("Süre ve karıştırma geniş pencerelerde görünür.",
                                            "Time and shuffle appear when the window is wide enough."));
                                    });
                                }
                                if matches(2,"autoplay otomatik sıra liste playback youtube music yerel dosya eşleştir link file", &[continue_list]){
                                    found=true;
                                    section(ui,both("Sıra ve kaynak","Queue and source"),|ui|{
                                        setting(ui,&mut self.home.continue_list,continue_list);
                                        ui.small(both("Listede seçtiğin parçanın ardından 100 parçaya kadar ekler.","Adds up to 100 following tracks from the current list."));
                                        ui.small(both("Parçanın üç nokta menüsünden ses dosyanı eşleştir. Prism bu parçayı önce dosyadan çalmayı dener.","Link your own audio file from the three-dot menu on a track. Prism will play that file first."));
                                    });
                                }
                                let live_search = both("Yazarken çevrimiçi önerileri göster","Show online suggestions while typing");
                                let cap = both("Açılışta sesi sınırla", "Limit volume on startup");
                                let seek = both("Sarma adımı", "Seek step");
                                let playback_controls = both("Ses ve sarma", "Volume and seeking");
                                if matches(2,"ses sınırı açılış sesi startup volume cap seek ileri geri saniye", &[cap,seek,playback_controls,both("En yüksek açılış sesi","Maximum startup volume")]) {
                                    found=true;
                                    section(ui,playback_controls,|ui| {
                                        self.startup_volume(ui,cap);
                                        ui.horizontal(|ui| {
                                            ui.label(seek);
                                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                ui.add(Slider::new(&mut self.features.seek_step,1.0..=60.).step_by(1.).fixed_decimals(0).suffix(both(" sn"," s")));
                                            });
                                        });
                                        ui.small(both("Sol ve sağ ok tuşları ile zaman çubuğundaki fare tekerleği için geçerlidir.",
                                                      "Applies to the arrow keys and the mouse wheel over the timeline."));
                                    });
                                }
                                let level=both("Yüksek sesleri dengele","Balance loud passages");
                                if matches(5,"smart loudness kompresör dengele", &[level]){
                                    found=true;
                                    section(ui,level,|ui|{
                                        setting(ui,&mut self.music.smart_loudness,level);
                                        ui.small(both("Sessiz bölümleri yükseltmeden güçlü sesleri yumuşatır.","Softens loud passages without boosting quiet ones."));
                                    });
                                }
                                let rate_label=both("Ses efektleri","Sound effects");
                                if matches(2,"ses efektleri hız tempo perde transpoze bas artırma yankı oda salon slowed daycore nightcore sped up speed rate pitch transpose bass boost reverb room hall", &[rate_label]){
                                    found=true;
                                    section(ui,rate_label,|ui|{
                                        ui.small(both("Prism’de çalan dosya ve akışlara uygulanır. Gömülü Music kendi sesini yönetir.","Applies to files and streams in Prism. Embedded Music controls its own audio."));
                                        ui.add_space(6.);
                                        ui.vertical(|ui| {
                                            ui.set_width(ui.available_width().min(360.));
                                            self.sound_controls(ui);
                                        });
                                    });
                                }
                                let auto_feed = both("Açılışta önerileri yükle","Load picks on startup");
                                let remember_queries = both("Son aramaları bu oturumda hatırla", "Remember searches for this session");
                                let clear_queries = both("Son aramaları temizle", "Clear recent searches");
                                let local_suggestions = both("Yazarken yerel eşleşmeleri göster", "Show local matches while typing");
                                if matches(8,"arama geçmişi search history local suggestions", &[remember_queries,clear_queries,local_suggestions,t("Ara")]) {
                                    found = true;
                                    section(ui,both("Arama","Search"), |ui| {
                                        if setting(ui,&mut self.home.local_suggestions,local_suggestions).changed() {
                                            self.home.reset_suggestions();
                                        }
                                        if setting(ui,&mut self.home.remember_queries,remember_queries).changed() && !self.home.remember_queries {
                                            self.home.clear_recent_queries();
                                        }
                                        if ui.add_enabled(self.home.has_recent_queries(),Button::new(clear_queries)).clicked() {
                                            self.home.clear_recent_queries();
                                        }
                                        ui.small(both("Yalnızca arama önerilerini etkiler. Dinleme geçmişin korunur.",
                                                      "Only affects search suggestions. Your listening history stays intact."));
                                    });
                                }
                                let remember_paths = both("Müziğim dosya yollarını hatırla","Remember My music file paths");
                                if matches(8, "gizlilik privacy history geçmiş youtube lrclib otomatik arama öneri suggestions search dosya yol paths local",
                                    &[live_search, auto_feed, remember_paths, device_title, "YouTube Music", t("Yeni parçalarda sözleri ara")]) {
                                    found=true;
                                    section(ui,"YouTube Music",|ui|{
                                    if setting(ui,&mut self.home.live_search,live_search).changed(){self.home.reset_suggestions()}
                                    ui.small(both("Açıkken iki karakterden sonra arama metni YouTube Music’e gönderilir.","When enabled, search text goes to YouTube Music after two characters."));
                                    setting(ui,&mut self.home.auto_feed,auto_feed);
                                    ui.small(both("Genel öneriler ve kapaklar için YouTube Music’e bağlanır. Google hesap oturumunu kullanmaz.","Requests public picks and artwork without your Google session."));
                                    });
                                    section(ui,"LRCLIB",|ui|{
                                    if setting(ui,&mut self.home.request_words,i18n::t("Yeni parçalarda sözleri ara")).changed() && self.home.request_words {self.lookup(ctx)}
                                    ui.small(both("Etkinleştirince çevrimiçi parça ve sanatçı adı LRCLIB’e iletilir.","When enabled, online track titles and artists are sent to LRCLIB."));
                                    });
                                    section(ui,device_title,|ui|{
                                    setting(ui,&mut self.device.remember,remember_paths);
                                    ui.small(both("Ayarı kapatıp çıkınca yerel dosya yolları ve eşleşmeler silinir. Sırayı hatırlama ayarı ayrıdır.","Disable and exit to clear local paths and linked files. Queue restoration is a separate option."));
                                    ui.small(both("Dinleme geçmişini Geçmiş sayfasından yönetebilirsin. Yerel listeler ve favoriler hesabına yüklenmez.","Manage listening history on the History page. Local playlists and favorites are never uploaded."));
                                    ui.small(both("Discord paylaşımı yalnızca açık oturum için etkinleştirilebilir.","Discord sharing is opt-in per session."));
                                    });
                                }
                                if matches(5, "çapraz geçiş crossfade ekolayzer bas tiz kazanç",
                                    &[t("Parça geçişi"), t("Dalga biçimini göster"), t("Çapraz geçiş"), t("Parçaya özel EQ"), t("Bas"), t("Orta"), t("Tiz"), t("Kazanç"), t("Bu parçanın EQ ayarını sıfırla")]) {
                                    self.audio_settings(ui);found=true;
                                }
                                if matches(6, "galeri içe aktar renk",
                                    &[t("Tema galerisi"), t("Kapak renkleri"), t("Yeni tema"), t("Tema adı"), t("İlk renk"), t("İkinci renk"), t("Vurgu"), t("JSON içe aktar"), t("Dışa aktar"), t("Kaldır")]) {
                                    self.theme_gallery(ui);found=true;
                                }
                                if matches(7, "kart önizleme süre kapak oturum izinleri bağlantı discord artwork privacy paylaşım",
                                    &[t("Discord • Canlı önizleme"), t("Başlık"), t("Metin"), t("Kapak"), t("Süre"), t("Bu oturumda Discord ile paylaş")]) {
                                    self.discord_card(ui);found=true;
                                }
                                let flow = both("Vurgu ve akış","Highlight and flow");
                                let looks = both("Söz görünümü", "Lyrics appearance");
                                if matches(0,"kişisel görünümü kaydet güncelle klasik büyük ve net personal look classic large and clear preset", &[looks]) {
                                    found=true;
                                    section(ui,looks,|ui| self.lyric_looks(ui));
                                }
                                let highlight = both("Vurgu","Highlight");
                                let word = both("Kelime","Word");
                                let line = both("Satır","Line");
                                let soft = both("Pasif satırları yumuşat","Soften inactive lines");
                                let duet = both("İkinci vokali renklendir","Tint the second voice");
                                let immersive = both("Çalarken üst menüyü gizle","Hide toolbar during playback");
                                let spacing = both("Satır aralığı","Line spacing");
                                let position = both("Aktif satır konumu","Active line position");
                                if matches(0, "vurgu karaoke duet düet renk vokal dalga kelime satır boşluk aralık konum gizle lyrics highlight spacing position",
                                    &[flow, highlight, word, line, soft, duet, immersive, spacing, position]) {
                                    found=true;
                                    section(ui,flow,|ui|{
                                        ui.horizontal(|ui|{
                                            ui.label(highlight);
                                            ui.selectable_value(&mut self.style.karaoke,true,word);
                                            ui.selectable_value(&mut self.style.karaoke,false,line);
                                        });
                                        setting(ui,&mut self.style.soft,soft);
                                        setting(ui,&mut self.style.duet,duet);
                                        setting(ui,&mut self.style.immersive,immersive).on_hover_text(both("Göstermek için imleci üst kenara götür.","Move the pointer to the top edge to reveal it."));
                                        ui.horizontal(|ui|{ui.label(spacing);ui.with_layout(Layout::right_to_left(Align::Center),|ui|{ui.add(Slider::new(&mut self.style.spacing,1.65..=2.8).step_by(0.05).fixed_decimals(2).suffix("×"));});});
                                        ui.horizontal(|ui|{ui.label(position);ui.with_layout(Layout::right_to_left(Align::Center),|ui|{let mut percent=self.style.anchor*100.; if ui.add(Slider::new(&mut percent,23.0..=54.0).fixed_decimals(0).suffix("%")).changed(){self.style.anchor=percent/100.}});});
                                    });
                                }
                                let translation = both("Sözler ve çeviri","Lyrics and translation");
                                if matches(0, "dil kaynak çeviri altyazı otomatik lrclib söz translation",
                                    &[translation, t("Yeni parçalarda sözleri ara"), t("Çeviri"), t("Çeviri aç"), t("Yeni parçalarda kelime zamanlı LRC öncelikli")]) {

                                    found=true;
                                    section(ui,translation,|ui|{
                                    if setting(ui,&mut self.home.request_words,i18n::t("Yeni parçalarda sözleri ara")).changed() && self.home.request_words {self.lookup(ctx)}
                                    ui.small(both("Çevrimiçi şarkının adı ve sanatçısı LRCLIB’e gönderilir.","Sends the online track and artist name to LRCLIB."));
                                    let t=&mut self.style.texts;
                                    ui.horizontal(|ui|{
                                        ui.checkbox(&mut t.enabled,i18n::t("Çeviri"));
                                        ComboBox::from_id_salt("lang").selected_text(["Türkçe","English","Deutsch","Español","Français"][t.lang]).show_ui(ui,|ui|{
                                            for (i,l) in ["Türkçe","English","Deutsch","Español","Français"].iter().enumerate(){
                                                if ui.selectable_value(&mut t.lang,i,*l).changed(){
                                                    if let Some(path)=self.music.path(){t.scan(path)}
                                                }
                                            }
                                        });
                                        if ui.button(i18n::t("Çeviri aç")).clicked(){if let Some(file)=FileDialog::new().add_filter("Lyrics",&["lrc","srt","vtt"]).pick_file(){
                                            match sidecar::read(&file){Ok(lines)=>{t.translations=lines;t.enabled=true},Err(e)=>self.music.error=e}
                                        }}
                                    });
                                    if t.enabled&&t.translations.is_empty(){ui.small(i18n::t("Çeviri için zamanlı bir dosya seç veya parçanın yanına ad.tr.lrc ekle."));}
                                    ui.checkbox(&mut t.prefer_words,i18n::t("Yeni parçalarda kelime zamanlı LRC öncelikli"));
                                    for (i,path) in t.sources.iter().enumerate(){
                                        if ui.selectable_label(t.selected==Some(i),path.file_name().unwrap_or_default().to_string_lossy()).clicked(){
                                            match sidecar::read(path){Ok(lines)=>{self.music.cues=lines;t.selected=Some(i);self.style.browse=None},Err(e)=>self.music.error=e}
                                        }
                                    }
                                    });
                                }
                                if cfg!(windows)&&matches(1, "mica akrilik acrylic pencere", &[t("Pencere"), t("Düz"), t("Akrilik"), "Mica Alt"]){
                                    found=true;
                                    ui.horizontal(|ui|{ui.label(i18n::t("Pencere"));for (i,name) in ["Düz","Mica","Akrilik","Mica Alt"].iter().enumerate(){ui.selectable_value(&mut self.desktop.material,i,i18n::t(name));}});
                                }
                                if cfg!(windows)&&matches(3, "sistem genelinde kısayol", &[t("Sistem genelinde kısayollar")]){
                                    found=true;setting(ui,&mut self.desktop.global,i18n::t("Sistem genelinde kısayollar"));
                                    ui.small(i18n::t("Ctrl + Alt + P oynatır, N ilerletir, M mini pencereye geçer."));
                                }
                                if !self.desktop.error.is_empty(){ui.colored_label(Color32::LIGHT_RED,&self.desktop.error);}

                                let mut group = usize::MAX;
                                macro_rules! option {
                                    ($ui:ident,$i:expr,$title:expr,$control:expr) => {
                                        if matches($i, "", &[i18n::t($title)]) {
                                            if group != $i && !query.is_empty() {
                                                ui.colored_label(ACCENT, groups[$i]);
                                                group = $i;
                                            }
                                            found = true;
                                            ui.horizontal(|ui| {
                                                ui.label(i18n::t($title));
                                                ui.with_layout(
                                                    Layout::right_to_left(Align::Center),
                                                    |$ui| {
                                                        $control;
                                                    },
                                                );
                                            });
                                        }
                                    };
                                }
                                option!(
                                    ui,
                                    0,
                                    i18n::t("Zaman farkı"),
                                    {
                                        let slider=ui.add(Slider::new(&mut self.music.offset,-5.0..=5.0).step_by(0.01).suffix(" s"));
                                        if slider.drag_stopped() || slider.changed() && !slider.dragged(){self.music.save_offset()}
                                    }
                                );
                                option!(
                                    ui,
                                    0,
                                    i18n::t("Yazı boyutu"),
                                    ui.add(Slider::new(&mut self.scale, 0.6..=1.8))
                                );
                                option!(
                                    ui,
                                    0,
                                    i18n::t("Pasif satır parlaklığı"),
                                    ui.add(Slider::new(&mut self.style.dim, 0.1..=0.7))
                                );
                                option!(
                                    ui,
                                    0,
                                    i18n::t("Satırları ortala"),
                                    switch(ui,&mut self.style.center)
                                );
                                option!(
                                    ui,
                                    0,
                                    i18n::t("Harf dalgası"),
                                    switch(ui,&mut self.style.motion)
                                );
                                option!(
                                    ui,
                                    0,
                                    i18n::t("Uzun vurgularda parıltı"),
                                    switch(ui,&mut self.style.glow)
                                );
                                option!(
                                    ui,
                                    0,
                                    i18n::t("Ekranın yenileme hızını kullan"),
                                    ui.add_enabled(!self.eco, Checkbox::new(&mut self.high, ""))
                                );
                                option!(ui, 1, i18n::t("Arka plan hareketi"), switch(ui,&mut self.bg));
                                option!(
                                    ui,
                                    1,
                                    i18n::t("Arka plan hızı"),
                                    ui.add_enabled(
                                        self.bg,
                                        Slider::new(&mut self.bg_speed, 0.2..=3.).suffix("x")
                                    )
                                );
                                option!(
                                    ui,
                                    1,
                                    i18n::t("Arka plan parlaklığı"),
                                    ui.add(Slider::new(&mut self.brightness, 0.0..=1.7))
                                );
                                option!(ui, 1, i18n::t("Yalnızca sözler"), switch(ui,&mut self.only));
                                option!(ui,2,i18n::t("Sırayı ve konumu hatırla"),switch(ui,&mut self.remember).on_hover_text(i18n::t("Dosya yollarını bu cihazda saklar. Açılışta müzik duraklatılır.")));
                                option!(ui,2,i18n::t("Uyku zamanlayıcısı"),{
                                    if let Some(until)=self.sleep_at{
                                        if ui.button(format!("{}   ×",clock((until-ui.input(|i|i.time)).max(0.) as f32))).clicked(){self.sleep_at=None}
                                    }else{
                                        for n in [60,30,15]{if ui.button(format!("{n} {}",both("dk","min"))).clicked(){self.sleep_at=Some(ui.input(|i|i.time)+n as f64*60.);}}
                                    }
                                });
                                option!(ui, 1, i18n::t("Performans modu"), switch(ui,&mut self.eco));
                                option!(
                                    ui,
                                    2,
                                    i18n::t("Tekerlek ses adımı"),
                                    ui.add(
                                        Slider::new(&mut self.step, 1.0..=15.)
                                            .step_by(1.)
                                            .suffix("%")
                                    )
                                );
                                option!(
                                    ui,
                                    2,
                                    i18n::t("Parçayı tekrarla"),
                                    {
                                        let mut enabled=self.music.repeat;
                                        if switch(ui,&mut enabled).changed() {
                                            self.music.set_looping(enabled);
                                        }
                                    }
                                );
                                let mute_pause=both("Sesi kapatınca duraklat","Pause when muted");
                                let keep_repeat=both("Parça değişince tekrarı koru","Keep repeat across tracks");
                                if matches(2,"pause mute sessiz duraklat tekrar remember repeat", &[mute_pause,keep_repeat]){
                                    found=true;
                                    setting(ui,&mut self.music.pause_on_mute,mute_pause);
                                    setting(ui,&mut self.music.keep_repeat,keep_repeat);
                                }
                                let shuffle=both("Listeleri karışık çal","Shuffle playlists");
                                let keep=both("Karıştırma tercihini yeniden açılışta koru","Remember shuffle on restart");
                                if matches(2,"album albüm sıra shuffle remember karıştırma", &[shuffle,keep]){
                                    found=true;
                                    section(ui,both("Liste sırası","Playlist order"),|ui|{
                                        setting(ui,&mut self.home.shuffle_lists,shuffle);
                                        setting(ui,&mut self.home.keep_shuffle,keep);
                                        ui.small(both("Albüm ve liste ekranlarında uygulanır. Listeye devam açıksa yalnızca seçimin ardından gelen parçalar karışır.","Applies on album and playlist pages. With continue enabled, only tracks after your pick are shuffled."));
                                    });
                                }
                                let play_count = both("Çalma sayısı","Play count");
                                let replays = both("Kalan tekrar","Replays left");
                                if matches(2, "tekrar repeat sayı count listen", &[play_count, replays]){
                                    found=true;
                                    section(ui,play_count,|ui|{
                                        if self.music.preview(){ui.label(both("Bir parça açınca çalma sayısını seçebilirsin.","Open a track to choose its play count."));}
                                        else{
                                            ui.horizontal_wrapped(|ui|{
                                                for n in [2,3,5,10] {if ui.button(format!("{n}×")).clicked(){self.music.play_count(n)}}
                                                if ui.button(i18n::t("Sıfırla")).clicked(){self.music.play_count(1)}
                                            });
                                            let extra=self.music.extra_plays();
                                            ui.small(if extra>0{format!("{}  ·  {}",replays,extra)}else{both("Şu anki çalma da sayılır. A–B döngüsü önceliklidir.","Includes the current pass. A–B looping takes priority.").to_owned()});
                                        }
                                    });
                                }
                                option!(ui, 2, i18n::t("A–B aralığını tekrarla"), {
                                    let t = self.music.time();
                                    if ui.button(i18n::t("Sıfırla")).clicked() {
                                        self.ab = [None, None]
                                    }
                                    if ui
                                        .add_enabled(
                                            self.ab[0].is_some_and(|a| t > a + 0.25),
                                            Button::new(self.ab[1].map_or(i18n::t("B seç").into(), clock)),
                                        )
                                        .clicked()
                                    {
                                        self.ab[1] = Some(t)
                                    }
                                    if ui
                                        .button(self.ab[0].map_or(i18n::t("A seç").into(), clock))
                                        .clicked()
                                    {
                                        self.ab = [Some(t), None]
                                    }
                                });
                                let mini_tint=both("Mini oynatıcı rengi","Mini player color");
                                let start_mini=both("Mini oynatıcıda başlat","Start in mini player");
                                if matches(4,"mini renk color başlat startup", &[mini_tint,start_mini]){
                                    found=true;
                                    section(ui,mini_tint,|ui|{
                                        let dock=&mut self.features.dock;
                                        setting(ui,&mut dock.open_mini,start_mini);
                                        let mut custom=dock.mini_tint.is_some();
                                        if setting(ui,&mut custom,both("Özel arka plan rengi","Custom background color")).changed(){
                                            dock.mini_tint=custom.then_some([144,98,230]);
                                        }
                                        if let Some(rgb)=&mut dock.mini_tint {ui.color_edit_button_srgb(rgb);}
                                    });
                                }
                                option!(ui,4,i18n::t("Her zaman üstte"),ui.checkbox(&mut self.pin,""));
                                option!(ui,4,i18n::t("Sonraki satırı göster"),ui.checkbox(&mut self.next_line,""));
                                let seek_hint = format!("{} {}",self.features.seek_step,both("saniye geri / ileri", "s back / forward"));
                                for (label, key) in [
                                    (both("Satır zamanını düzelt","Align current line"),both("Shift + tıkla","Shift + click")),
                                    (both("Hızlı işlemler","Quick actions"),"Ctrl + Shift + P"),
                                    (both("Kitaplıktan kaldırmayı geri al","Undo library removal"),"Ctrl + Z"),
                                    (i18n::t("Ara"),"Ctrl + K"),(both("Listede ara ve sırala","Find and sort in this list"),"Ctrl + F"),
                                    (both("Önceki / sonraki sayfa","Back / forward"),"Alt + ← / →"),
                                    ("Mini oynatıcı","Ctrl + M"),(i18n::t("Sıradaki"),"Q"),("Ayarlar","Ctrl + ,"),(i18n::t("Satır aralığını tekrarla"),i18n::t("İki satıra sağ tık")),
                                    (i18n::t("Oynat / duraklat"), i18n::t("Boşluk")),
                                    (seek_hint.as_str(), "← / →"),
                                    (i18n::t("Tam ekran"), "F11"),
                                    (t("Şarkı sözleri"), if cfg!(target_os="macos") {"⌘ L"}else{"Ctrl + L"}),
                                    (both("Sözleri veya odağı kapat","Dismiss lyrics or focus"), "Esc"),
                                    (i18n::t("Sesi ayarla"), i18n::t("Kapakta tekerlek")),
                                    (i18n::t("Satıra git"), i18n::t("Satıra tıkla")),
                                ] {
                                    option!(ui, 3, label, ui.strong(i18n::t(key)));
                                }
                                if !found {
                                    ui.label(i18n::t("Eşleşen ayar yok"));
                                }
                    });
                });
            });
        if modal.should_close() {
            self.settings = false
        }
    }
}

#[test]
fn hidden_settings_rows_can_be_restored_at_minimum_size() {
    let ctx = Context::default();
    let mut app = App::new(&ctx);
    app.settings = true;
    app.tab = 1;
    for i in MenuOptions::OPTIONAL {
        app.features.menus.set_visible(i, false);
    }
    let draw = |app: &mut App| {
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(760., 520.))),
                ..Default::default()
            },
            |ctx| app.panel(ctx),
        );
    };
    draw(&mut app);
    draw(&mut app);
    let row = |i: usize| ctx.read_response(Id::new(("prefs", i)));
    assert!(row(7).is_none());
    assert!(row(1).is_some() && row(8).is_some());
    app.features.menus.hidden_tabs.clear();
    draw(&mut app);
    assert!(row(7).is_some());
    assert!(row(11).unwrap().rect.bottom() <= 520.);
}

#[test]
fn settings_query_normalizes_turkish_i() {
    assert_eq!(search_key("  İKİNCİ VOKAL "), search_key("ikinci vokal"));
    assert_eq!(search_key("Satır aralığı"), search_key("SATIR ARALIĞI"));
}

#[test]
fn narrow_settings_keep_long_label_switches_inside_the_card() {
    let ctx = Context::default();
    let mut value = false;
    let _ = ctx.run(RawInput::default(), |ctx| {
        CentralPanel::default().show(ctx, |ui| {
            ui.set_width(417.);
            ui.spacing_mut().item_spacing.x = 12.;
            let right = ui.max_rect().right();
            let label = "Çalınamayan bir parçadan sonra sıradaki parçaya otomatik olarak devam etmeyi etkinleştir";
            let switch = setting(ui, &mut value, label);
            assert!(switch.rect.right() <= right + 1.);
            assert!(switch.rect.width() >= 39.);
        });
    });
}
