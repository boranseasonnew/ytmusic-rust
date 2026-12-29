use super::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Serialize, Deserialize)]
struct Mark {
    file: u64,
    at: f32,
    end: Option<f32>,
}
#[derive(Default, Serialize, Deserialize)]
pub struct Moments(Vec<Mark>);
impl Moments {
    pub fn clean(&mut self) {
        self.0.retain(|m| {
            m.at.is_finite() && m.at >= 0. && m.end.is_none_or(|end| end.is_finite() && end > m.at)
        });
        self.0.truncate(300);
    }
    fn toggle(&mut self, file: u64, at: f32, end: Option<f32>) -> bool {
        if let Some(i) = self
            .0
            .iter()
            .position(|m| m.file == file && (m.at - at).abs() < 0.4 && m.end == end)
        {
            self.0.remove(i);
        } else {
            if self.0.len() >= 300 || self.0.iter().filter(|m| m.file == file).count() >= 24 {
                return false;
            }
            self.0.push(Mark { file, at, end });
            self.0.sort_by(|a, b| a.at.total_cmp(&b.at));
        }
        true
    }
    pub fn draw(
        &mut self,
        ui: &mut Ui,
        player: &mut Player,
        ab: &mut [Option<f32>; 2],
        w: f32,
        y: f32,
        free: bool,
    ) {
        let Some(file) = player.track_key() else {
            return;
        };
        let now = player.time();
        let at = if ab[1].is_some() {
            ab[0].unwrap_or(now)
        } else {
            now
        };
        let selected = self
            .0
            .iter()
            .any(|m| m.file == file && (m.at - at).abs() < 0.4 && m.end == ab[1]);
        if free
            && (btn(
                ui,
                if w >= 1050. {
                    (w * 0.5 - 205.).min(473.)
                } else {
                    202.
                },
                y + 39.,
                112.,
                if selected {
                    "İşareti sil"
                } else {
                    "İşaretle  B"
                },
                selected,
            ) || ui.input(|i| i.key_pressed(Key::B) && i.modifiers == Modifiers::NONE))
            && !self.toggle(file, at, ab[1])
        {
            player.error = "İşaret sınırına ulaştın".into()
        }
        let duration = player.duration;
        let mut remove = None;
        for (index, m) in self
            .0
            .iter()
            .enumerate()
            .filter(|(_, m)| m.file == file && m.at < duration)
        {
            let x = (w * m.at / player.duration).clamp(8., w - 8.);
            let pos = pos2(x, y - 16.);
            let hit = ui
                .interact(
                    Rect::from_center_size(pos, vec2(15., 13.)),
                    Id::new(("mark", index)),
                    Sense::click(),
                )
                .on_hover_cursor(CursorIcon::PointingHand);
            let color = if hit.hovered() {
                WHITE
            } else {
                Color32::from_rgb(255, 203, 137)
            };
            ui.painter().add(Shape::convex_polygon(
                vec![
                    pos + vec2(-5., -4.),
                    pos + vec2(5., -4.),
                    pos + vec2(0., 4.),
                ],
                color,
                Stroke::NONE,
            ));
            if free && hit.clicked() {
                *ab = if let Some(end) = m.end.filter(|e| *e <= player.duration) {
                    [Some(m.at), Some(end)]
                } else {
                    [None, None]
                };
                player.seek(m.at);
            }
            if free && hit.secondary_clicked() {
                remove = Some(index)
            }
            let text = if let Some(b) = m.end {
                format!("{} – {}", clock(m.at), clock(b))
            } else {
                clock(m.at)
            };
            hit.on_hover_text(format!("{text}   ·   Sağ tıkla sil"));
        }
        if let Some(i) = remove {
            self.0.remove(i);
        }
    }
}
#[test]
fn isolation_and_duplicates() {
    let mut marks = Moments::default();
    marks.toggle(1, 7., None);
    marks.toggle(2, 7., None);
    marks.toggle(1, 7., Some(10.));
    marks.toggle(1, 7.1, None);
    assert_eq!(marks.0.len(), 2);
    let mut loaded: Moments =
        serde_json::from_str(&serde_json::to_string(&marks).unwrap()).unwrap();
    loaded.clean();
    assert_eq!(loaded.0.iter().filter(|x| x.file == 1).count(), 1);
}
