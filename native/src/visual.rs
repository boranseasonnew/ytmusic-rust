//! Local visual checks. Captures only Prism. Optional public metadata, never account data.
use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};
static SHOT: AtomicUsize = AtomicUsize::new(0);
impl App {
    pub fn capture(&mut self, ctx: &Context, time: f64) {
        if std::env::args_os().any(|v| v == "--motion-test") {
            self.motion_frames(ctx, time);
            return;
        }
        let public = std::env::args_os().any(|v| v == "--public-covers");
        if self.start.is_none() {
            if std::env::args_os().any(|v| v == "--dpi-test") {
                ctx.set_zoom_factor(1.5);
                ctx.send_viewport_cmd(ViewportCommand::InnerSize(vec2(1140., 780.)));
            }
            if std::env::args_os().any(|v| v == "--effects-test") {
                if std::env::args_os().any(|v| v == "--effects-song-test") {
                    let path = std::env::var_os("PRISM_TEST_TRACK").expect("Local QA signal");
                    self.music
                        .load(std::path::Path::new(&path))
                        .expect("Load the QA signal");
                    self.music.title = "Prism QA".into();
                    self.music.set_looping(true);
                }
                self.sound_open = true;
                self.music.apply_sound(
                    crate::sound::Sound::preset(0),
                    self.music.track_key().is_some(),
                );
            }
            if std::env::args_os().any(|v| v == "--flat-test") {
                self.home.flat_home = true;
                self.home.flat_player = true;
                self.home.reduce_motion = true;
            }
            if std::env::args_os().any(|v| v == "--list-test") {
                self.home.demo_list();
            }
            if std::env::args_os().any(|v| v == "--tags-test") {
                self.home.demo_tags();
            }
            if std::env::args_os().any(|v| v == "--denied-test") {
                self.home.demo_denied();
            }
            if std::env::args_os().any(|v| v == "--device-test") {
                self.home.device_page(ctx);
                if let Some(path) = std::env::var_os("PRISM_TAG_FIXTURE") {
                    self.device.add(&[path.into()], ctx);
                }
            }
            if std::env::args_os().any(|v| v == "--legacy-test") {
                self.legacy = true;
            }
            if std::env::args_os().any(|v| v == "--commands-test") {
                self.home.open_commands();
            }
            if std::env::args_os().any(|v| v == "--search-test") {
                self.home.demo_search();
            }
            if std::env::args_os().any(|v| v == "--filter-test") {
                self.home.demo_filter(ctx);
            }
            if std::env::args_os().any(|v| v == "--wide-test") {
                ctx.send_viewport_cmd(ViewportCommand::InnerSize(vec2(1680., 920.)));
            }
            if std::env::args_os().any(|v| v == "--profile-test") {
                self.account.fixture_library();
                self.account.open = false;
                self.home.left_labels = true;
                self.account.profile.lists = vec![
                    ("LM".into(), "Beğendiğim müzikler".into()),
                    ("PL_fixture".into(), "Örnek liste · Gece".into()),
                ];
                let icon = prism_icon();
                self.account.profile.avatar = Some(ctx.load_texture(
                    "QA",
                    ColorImage::from_rgba_unmultiplied(
                        [icon.width as usize, icon.height as usize],
                        &icon.rgba,
                    ),
                    TextureOptions::LINEAR,
                ));
            }
            if public {
                self.home.auto_feed = true;
            }
            if std::env::args_os().any(|v| v == "--compact-test") {
                ctx.send_viewport_cmd(ViewportCommand::InnerSize(vec2(760., 520.)));
            }
            if self.music.running() {
                self.music.toggle()
            }
            self.music.seek(7.1);
        }
        if std::env::args_os().any(|v| v == "--measure-home") {
            if time >= 70. {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(70. - time));
            }
            return;
        }
        ctx.request_repaint();
        let mut index = SHOT.load(Ordering::Relaxed);
        if time > 25. || index >= 4 {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        if let Some(img) = ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        }) {
            let data: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_array()).collect();
            let name = ["home", "main", "settings", "mini"][index];
            save_frame(&format!("qa-{name}.png"), &data, img.width(), img.height());
            index += 1;
            SHOT.store(index, Ordering::Relaxed);
            if index == 1 {
                self.sound_open = false;
                self.home.reset_suggestions();
                self.home.dismiss_suggestions();
                self.home.inline_lyrics = std::env::args_os().any(|v| v == "--inline-test");
                self.home.open = self.home.inline_lyrics
                    || std::env::args_os()
                        .any(|v| v == "--account-test" || v == "--sample-library-test");

                if std::env::args_os().any(|v| v == "--empty-lyrics-test") {
                    self.music.cues.clear();
                    self.home.current = Some(catalog::Song::default());
                }
            }
            if index == 2 {
                self.tab = if std::env::args_os().any(|v| v == "--account-settings") {
                    10
                } else if std::env::args_os().any(|v| v == "--audio-settings") {
                    5
                } else if std::env::args_os().any(|v| v == "--player-settings") {
                    2
                } else if std::env::args_os().any(|v| v == "--lyrics-settings") {
                    0
                } else {
                    9
                };
                self.account.open = std::env::args_os().any(|v| v == "--account-test");
                if std::env::args_os().any(|v| v == "--sample-library-test") {
                    self.account.fixture_library();
                }
                if std::env::args_os().any(|v| v == "--dock-settings") {
                    self.tab = 1;
                    self.query = "dock".into();
                }
                if std::env::args_os().any(|v| v == "--rate-settings") {
                    self.tab = 2;
                    self.query = "tempo".into();
                }
                if std::env::args_os().any(|v| v == "--discord-settings") {
                    self.tab = 7;
                }
                if std::env::args_os().any(|v| v == "--menu-settings") {
                    self.tab = 1;
                    self.query = "başlık".into();
                }
                if std::env::args_os().any(|v| v == "--effects-test") {
                    self.tab = 2;
                    self.query = "transpoze".into();
                }
                if std::env::args_os().any(|v| v == "--shuffle-settings") {
                    self.tab = 2;
                    self.query = "karıştırma".into();
                }
                self.settings = !self.account.open
            }
            if index == 3 {
                self.account.open = false;
                self.toggle_mini(ctx)
            }
            if index == 4 {
                ctx.send_viewport_cmd(ViewportCommand::Close);
                return;
            }
        }
        static REQUESTED: AtomicUsize = AtomicUsize::new(0);
        if time > (if public { 6. } else { 1.8 }) + index as f64 * 1.4
            && REQUESTED.load(Ordering::Relaxed) == index
        {
            REQUESTED.store(index + 1, Ordering::Relaxed);
            ctx.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()));
        }
    }
}

// Deterministic silent sequence from the native renderer. Never captures the desktop.
impl App {
    fn motion_frames(&mut self, ctx: &Context, time: f64) {
        static WAITING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        let inline = std::env::args_os().any(|v| v == "--inline-test");
        self.home.open = inline;
        self.home.auto_feed = inline && std::env::args_os().any(|v| v == "--public-covers");
        if self.music.running() {
            self.music.toggle()
        }
        let mut index = SHOT.load(Ordering::Relaxed);
        if let Some(img) = ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        }) {
            let bytes: Vec<u8> = img.pixels.iter().flat_map(|p| p.to_array()).collect();
            save_frame(
                &format!("frame-{index:04}.png"),
                &bytes,
                img.width(),
                img.height(),
            );
            index += 1;
            SHOT.store(index, Ordering::Relaxed);
            WAITING.store(false, Ordering::Relaxed);
        }
        if inline {
            self.home.inline_lyrics = (21..122).contains(&index);
        }
        if index >= if inline { 156 } else { 420 } || time > 140. {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        let stamp = index as f32 / 30.;
        self.music.seek(if inline { stamp + 4. } else { stamp });
        self.start = Some(time - stamp as f64);
        if time > if inline { 4.0 } else { 0.65 } && !WAITING.swap(true, Ordering::Relaxed) {
            ctx.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()));
        }
        ctx.request_repaint();
    }
}

fn save_frame(name: &str, rgba: &[u8], width: usize, height: usize) {
    for attempt in 0..3 {
        match image::save_buffer(
            name,
            rgba,
            width as u32,
            height as u32,
            image::ColorType::Rgba8,
        ) {
            Ok(()) => return,
            Err(err) if attempt == 2 => {
                let _ = std::fs::write("qa-capture-error.log", format!("{name}: {err}"));
                std::process::exit(6);
            }
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
        }
    }
}
