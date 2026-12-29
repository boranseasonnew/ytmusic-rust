//! A single set of controls shared by the dock and searchable settings.
use super::*;
use crate::sound::Sound;

fn heading(ui: &mut Ui, label: &str, value: String) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).strong().size(13.));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(value).size(13.).color(SOFT));
        });
    });
}
fn level(value: u8) -> String {
    if value == 0 {
        both("Kapalı", "Off").into()
    } else {
        format!("{value}%")
    }
}
fn option(ui: &mut Ui, width: f32, label: &str, on: bool) -> Response {
    ui.add_sized(
        vec2(width, 31.),
        Button::new(RichText::new(label).size(13.5).strong().color(if on {
            Color32::from_rgb(26, 21, 40)
        } else {
            WHITE
        }))
        .corner_radius(9)
        .fill(if on {
            Color32::from_rgb(216, 206, 255)
        } else {
            Color32::from_rgb(54, 52, 65)
        }),
    )
}
impl App {
    pub fn sound_controls(&mut self, ui: &mut Ui) {
        let mut s = self.music.sound;
        let mut remember = self.music.profiles.saved();
        let w = ui.available_width();
        let gap = 6.;
        ui.spacing_mut().item_spacing = vec2(gap, 4.);
        ui.spacing_mut().slider_width = w;
        ui.spacing_mut().interact_size.y = 18.;
        ui.visuals_mut().selection.bg_fill = Color32::from_rgb(172, 153, 245);
        ui.visuals_mut().slider_trailing_fill = true;
        ui.visuals_mut().widgets.inactive.fg_stroke.color = Color32::from_rgb(229, 225, 246);
        ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_gray(144));
        let names = ["Slowed", "Daycore", "Nightcore", "Sped up"];
        for row in 0..2 {
            ui.horizontal(|ui| {
                for i in [row * 2, row * 2 + 1] {
                    let preset = Sound::preset(i);
                    if option(ui, (w - gap) * 0.5, names[i], s == preset).clicked() {
                        s = preset;
                    }
                }
            });
        }
        ui.add_space(3.);
        heading(ui, both("Hız", "Speed"), format!("{:.2}×", s.rate));
        ui.add(
            Slider::new(&mut s.rate, 0.5..=2.)
                .step_by(0.05)
                .show_value(false),
        )
        .on_hover_text(both("Oynatma hızı", "Playback rate"));
        heading(
            ui,
            both("Transpoze", "Transpose"),
            if s.semitones == 0 {
                "0".into()
            } else {
                format!("{:+}", s.semitones)
            },
        );
        ui.add(Slider::new(&mut s.semitones, -12..=12).show_value(false))
            .on_hover_text(both(
                "Yarım ses adımlarıyla bir oktav aşağı veya yukarı",
                "One octave up or down in semitones",
            ));
        heading(ui, both("Bas artırma", "Bass boost"), level(s.bass));
        ui.add(Slider::new(&mut s.bass, 0..=100).show_value(false))
            .on_hover_text(both("Düşük frekansları güçlendir", "Boost low frequencies"));
        heading(ui, both("Yankı", "Reverb"), level(s.wet));
        ui.add(Slider::new(&mut s.wet, 0..=100).show_value(false))
            .on_hover_text(both("Yankı miktarı", "Reverb level"));
        ui.horizontal(|ui| {
            for (i, name) in [
                both("Oda", "Room"),
                both("Salon", "Hall"),
                both("Büyük salon", "Big hall"),
            ]
            .into_iter()
            .enumerate()
            {
                if option(
                    ui,
                    (w - 2. * gap) * [0.285, 0.30, 0.415][i],
                    name,
                    s.room == i as u8,
                )
                .clicked()
                {
                    s.room = i as u8;
                }
            }
        });
        ui.add_space(2.);
        ui.separator();
        ui.checkbox(
            &mut s.keep_pitch,
            both(
                "Hız değişirken perdeyi koru",
                "Preserve pitch at different speeds",
            ),
        );
        ui.add_enabled(
            self.music.track_key().is_some(),
            Checkbox::new(
                &mut remember,
                both("Bu şarkı için hatırla", "Remember for this song"),
            ),
        )
        .on_hover_text(both(
            "Sonraki parçada genel sese döner. Kapatmak bu kaydı siler.",
            "Restores the usual sound on other tracks. Uncheck to forget this song.",
        ))
        .on_disabled_hover_text(both(
            "Önce Prism’de bir parça aç.",
            "Open a track in Prism first.",
        ));
        if ui
            .add_enabled(
                s != Sound::default(),
                Button::new(both("Normale dön", "Reset sound")).min_size(vec2(w, 28.)),
            )
            .clicked()
        {
            s = Sound::default();
        }
        if s != self.music.sound || remember != self.music.profiles.saved() {
            self.music.apply_sound(s, remember);
            ui.ctx().request_repaint();
        }
    }

    pub fn sound_popup(&mut self, ctx: &Context, button: Pos2, top: f32) {
        let area = Area::new(Id::new("prism-sound"))
            .order(Order::Foreground)
            .pivot(Align2::RIGHT_BOTTOM)
            .fixed_pos(pos2(button.x + 87., top - 7.))
            .movable(false)
            .show(ctx, |ui| {
                Frame::popup(ui.style())
                    .inner_margin(14)
                    .corner_radius(15)
                    .fill(Color32::from_rgb(35, 33, 44))
                    .stroke(Stroke::new(1.0_f32, Color32::from_white_alpha(24)))
                    .show(ui, |ui| {
                        ui.set_width(262.);
                        self.sound_controls(ui);
                    });
            });
        if ctx.input(|i| {
            i.pointer.any_pressed()
                && i.pointer
                    .interact_pos()
                    .is_some_and(|p| !area.response.rect.contains(p) && button.distance(p) > 18.)
        }) {
            self.sound_open = false;
        }
    }
}
