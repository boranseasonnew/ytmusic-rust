//! Read-only clock follower. This window never opens an audio device.
use super::*;
use serde::Deserialize;
use std::{
    io::{self, BufRead, Write},
    sync::mpsc,
    time::{Duration, Instant},
};
type LyricLine = (f32, String, Vec<(f32, String)>, f32);
#[derive(Deserialize)]
struct Sample {
    id: String,
    title: String,
    artist: String,
    time: f32,
    duration: f32,
    rate: f32,
    offset: f32,
    playing: bool,
    motion: bool,
    #[serde(default)]
    lines: Option<Vec<LyricLine>>,
}
impl Sample {
    fn valid(&self) -> bool {
        self.duration > 0.
            && self.duration <= 604800.
            && self.time >= 0.
            && self.time <= self.duration + 1.
            && (0.05..=16.).contains(&self.rate)
            && self.offset.abs() <= 60.
            && self.title.len() <= 2048
            && self.artist.len() <= 2048
            && (self.id.is_empty()
                || (self.id.len() == 11
                    && self
                        .id
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')))
    }
    fn cues(&mut self) -> Option<Vec<timeline::Cue>> {
        let mut cues = Vec::new();
        for (at, text, mut parts, end) in self.lines.take()?.into_iter().take(4000) {
            if !(0.0..self.duration).contains(&at)
                || end <= at
                || text.len() > 2048
                || parts.len() > 256
            {
                continue;
            }
            if parts.is_empty() {
                parts.push((at, text))
            }
            if parts
                .iter()
                .any(|(t, s)| *t < at || *t > end || s.len() > 2048)
                || parts.windows(2).any(|p| p[1].0 < p[0].0)
            {
                continue;
            }
            if !parts.last().unwrap().1.is_empty() {
                parts.push((end.min(self.duration), String::new()))
            }
            cues.push(timeline::Cue {
                at,
                parts,
                right: false,
            });
        }
        cues.sort_by(|a, b| a.at.total_cmp(&b.at));
        Some(cues)
    }
}
struct Reader {
    inbox: mpsc::Receiver<Sample>,
    sample: Option<(Sample, Instant)>,
    music: Player,
    style: lyrics::Style,
    ab: [Option<f32>; 2],
    pinned: bool,
    full: bool,
    zoom: f32,
}
fn action(id: &str, op: &str, value: f32) {
    let _ = writeln!(io::stdout().lock(), "{id} {op} {value}");
}
impl Reader {
    fn receive(&mut self, mut s: Sample) {
        if self.sample.as_ref().map(|(x, _)| &x.id) != Some(&s.id) {
            self.style.browse = None;
            self.ab = [None, None];
            self.music.cues.clear();
        }
        if let Some(cues) = s.cues() {
            self.music.cues = cues;
            self.style.browse = None;
        }
        self.style.motion = s.motion;
        self.music.duration = s.duration;
        self.music.offset = s.offset;
        self.sample = Some((s, Instant::now()));
    }
    fn paint(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let r = ui.max_rect();
        let (w, h) = (r.width(), r.height());
        let p = ui.painter().clone();
        art::background(&p, r, 0.7, [[24., 43., 81.], [48., 18., 44.]], 255);
        label(&p, 20., 26., "Prism", 19., BLUE);
        if btn(
            ui,
            w - 148.,
            26.,
            76.,
            if self.pinned { "Sabit" } else { "Üste al" },
            self.pinned,
        ) {
            self.pinned = !self.pinned;
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(if self.pinned {
                WindowLevel::AlwaysOnTop
            } else {
                WindowLevel::Normal
            }));
        }
        if btn(ui, w - 55., 26., 92., "Tam ekran", self.full)
            || ctx.input(|i| i.key_pressed(Key::F11) || self.full && i.key_pressed(Key::Escape))
        {
            self.full = !self.full;
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(self.full));
        }
        let Some((s, stamp)) = &self.sample else {
            label(&p, 20., h / 2., "YouTube Music …", 22., WHITE);
            return;
        };
        let age = stamp.elapsed().as_secs_f32();
        if s.id.is_empty() || age > 4. {
            label(
                &p,
                20.,
                h / 2.,
                "YouTube Music · Parça bekleniyor",
                17.,
                SOFT,
            );
            return;
        }
        let now = (s.time + if s.playing { age.min(1.5) * s.rate } else { 0. }).min(s.duration);
        self.music.seek(now);
        let name = format!("{}  ·  {}", s.title, s.artist);
        let g = p.layout_no_wrap(name, FontId::proportional(15.), SOFT);
        p.with_clip_rect(Rect::from_min_size(pos2(20., 45.), vec2(w - 40., 26.)))
            .galley(pos2(20., 47.), g, SOFT);
        let area = Rect::from_min_max(pos2(20., 78.), pos2(w - 20., h - 90.));
        if self.music.cues.is_empty() {
            label(&p, 20., h / 2., "Zamanlı sözler bekleniyor", 19., SOFT);
        } else {
            let old = self.ab;
            lyrics::show(
                ui,
                area,
                &mut self.music,
                now + s.offset,
                (w * 0.054).clamp(22., 52.) * self.zoom,
                &mut self.style,
                &mut self.ab,
            );
            if old != self.ab {
                action(&s.id, "a", self.ab[0].unwrap_or(-1.));
                action(&s.id, "b", self.ab[1].unwrap_or(-1.));
            }
            if (self.music.time() - now).abs() > 0.001 {
                action(&s.id, "seek", self.music.time())
            }
        }
        if let Some(v) = bar(ui, 22., h - 72., w - 44., now / s.duration, "seek") {
            action(&s.id, "seek", v * s.duration)
        }
        label(&p, 20., h - 34., &clock(now), 14., SOFT);
        let y = h - 34.;
        if btn(ui, w / 2. - 70., y, 40., "|◀", false) {
            action(&s.id, "previous", 0.)
        }
        if btn(
            ui,
            w / 2.,
            y,
            90.,
            if s.playing { "Duraklat" } else { "Oynat" },
            true,
        ) || ctx.input(|i| i.key_pressed(Key::Space))
        {
            action(&s.id, "play", 0.)
        }
        if btn(ui, w / 2. + 70., y, 40., "▶|", false) {
            action(&s.id, "next", 0.)
        }
        if btn(ui, w - 40., y, 55., "A–B", self.ab[0].is_some()) {
            self.ab = [None, None];
            action(&s.id, "clear", 0.)
        }
        if w > 490. {
            if btn(ui, 96., y, 34., "−", false) {
                self.zoom = (self.zoom - 0.1).max(0.65)
            }
            if btn(ui, 133., y, 34., "+", false) {
                self.zoom = (self.zoom + 0.1).min(1.5)
            }
        }
        if s.playing && age < 1.5 && s.motion && !self.music.cues.is_empty() {
            ctx.request_repaint_after(Duration::from_millis(if ctx.input(|i| i.focused) {
                20
            } else {
                50
            }));
        }
    }
}
impl eframe::App for Reader {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        loop {
            match self.inbox.try_recv() {
                Ok(data) => self.receive(data),
                Err(mpsc::TryRecvError::Disconnected) => {
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                    return;
                }
                Err(_) => break,
            }
        }
        ctx.request_repaint_after(Duration::from_secs(1));
        CentralPanel::default()
            .frame(Frame::NONE)
            .show(ctx, |ui| self.paint(ui));
    }
}
pub fn run() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_icon(prism_icon())
            .with_inner_size([640., 760.])
            .with_min_inner_size([370., 360.]),
        ..Default::default()
    };
    eframe::run_native(
        "Prism  ·  Live",
        options,
        Box::new(|cc| {
            i18n::choose("auto");
            set_fonts(&cc.egui_ctx);
            let ctx = cc.egui_ctx.clone();
            let (tx, inbox) = mpsc::sync_channel(3);
            std::thread::spawn(move || {
                for line in io::stdin().lock().lines().map_while(Result::ok) {
                    if line == "null" {
                        break;
                    }
                    if line.len() > 512000 {
                        continue;
                    }
                    if let Ok(data) = serde_json::from_str::<Sample>(&line) {
                        if data.valid() {
                            if tx.send(data).is_err() {
                                break;
                            }
                            ctx.request_repaint()
                        }
                    }
                }
                drop(tx);
                ctx.request_repaint();
            });
            let mut music = Player::new();
            music.toggle();
            music.cues.clear();
            Ok(Box::new(Reader {
                inbox,
                music,
                sample: None,
                style: lyrics::Style {
                    age: 2.,
                    texts: Default::default(),
                    browse: None,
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
                    dim: 0.32,
                },
                ab: [None, None],
                pinned: false,
                full: false,
                zoom: 1.,
            }))
        }),
    )
}
#[test]
fn live_bounds_and_duet() {
    let mut s:Sample=serde_json::from_str(r#"{"id":"a123456789b","title":"a","artist":"","time":1,"duration":30,"rate":1,"offset":0,"playing":true,"motion":true,"lines":[[1,"Two",[],7],[1,"One",[],5],[2,"Bad",[],1]]}"#).unwrap();
    assert!(s.valid());
    let c = s.cues().unwrap();
    assert_eq!(c.len(), 2);
    assert_eq!(timeline::end(&c, 0, 30.), 7.);
    s.rate = 0.;
    assert!(!s.valid());
}
