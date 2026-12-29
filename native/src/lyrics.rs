use crate::{player::Player, timeline::*};
use eframe::egui::*;
struct Word {
    g: std::sync::Arc<Galley>,
    pos: Vec2,
    start: f32,
    end: f32,
}
fn layout(p: &Painter, c: &Cue, end: f32, w: f32, size: f32, center: bool) -> (Vec<Word>, f32) {
    let mut words = Vec::new();
    let (mut x, mut y, mut first) = (0., 0., 0);
    let mut space = false;
    for (i, (start, s)) in c.parts.iter().enumerate() {
        let stop = c.parts.get(i + 1).map_or(end, |v| v.0);
        let count = s.chars().filter(|a| !a.is_whitespace()).count().max(1);
        let mut t = *start;
        space |= s.starts_with(char::is_whitespace);
        for token in s.split_whitespace() {
            let mut g = p.layout_no_wrap(token.to_owned(), crate::display(size), Color32::WHITE);
            if g.size().x > w {
                g = p.layout(token.to_owned(), crate::display(size), Color32::WHITE, w)
            }
            let gap = if space { size * 0.26 } else { 0. };
            if x > 0. && x + gap + g.size().x > w {
                if center || c.right {
                    align(
                        &mut words[first..],
                        if center { (w - x) / 2. } else { w - x },
                    )
                }
                first = words.len();
                x = 0.;
                y += size * 1.32;
            }
            if x > 0. {
                x += gap
            }
            let next = t + (stop - start).max(0.01) * token.chars().count() as f32 / count as f32;
            let pos = vec2(x, y);
            x += g.size().x;
            y += (g.size().y - size * 1.35).max(0.);
            words.push(Word {
                g,
                pos,
                start: t,
                end: next,
            });
            t = next;
            space = true;
        }
        if !s.is_empty() {
            space = s.ends_with(char::is_whitespace)
        }
    }
    if center || c.right {
        align(
            &mut words[first..],
            if center { (w - x) / 2. } else { w - x },
        )
    }
    (words, y + size * 2.1)
}
fn align(words: &mut [Word], dx: f32) {
    for word in words {
        word.pos.x += dx
    }
}
pub struct Style {
    pub texts: crate::sidecar::Texts,
    pub age: f32,
    pub browse: Option<(usize, f64)>,
    pub motion: bool,
    pub reduced: bool,
    pub glow: bool,
    pub center: bool,
    pub dim: f32,
    pub spacing: f32,
    pub anchor: f32,
    pub duet: bool,
    pub karaoke: bool,
    pub soft: bool,
    pub immersive: bool,
}
fn browse_step(cues: &[Cue], index: usize, forward: bool) -> usize {
    let at = cues[index].at;
    if forward {
        let next = cues.partition_point(|cue| cue.at <= at);
        if next < cues.len() {
            return next;
        }
        return anchor(cues, at);
    }
    let previous = anchor(cues, at).saturating_sub(1);
    anchor(cues, cues[previous].at)
}

#[test]
fn browse_visits_each_timestamp_once_in_both_directions() {
    let cues = parse("[00:01]v1:A\n[00:01]v2:B\n[00:01.10]C\n[00:01.20]D\n[00:01.20]E");
    let mut index = 0;
    for expected in [2, 3, 3] {
        index = browse_step(&cues, index, true);
        assert_eq!(index, expected);
    }
    for expected in [2, 0, 0] {
        index = browse_step(&cues, index, false);
        assert_eq!(index, expected);
    }
}

pub fn show(
    ui: &mut Ui,
    area: Rect,
    player: &mut Player,
    now: f32,
    size: f32,
    style: &mut Style,
    ab: &mut [Option<f32>; 2],
) {
    if player.cues.is_empty() {
        style.browse = None;
        return;
    }
    let p = ui.painter().with_clip_rect(area);
    let current = anchor(&player.cues, now);
    let clock = ui.input(|i| i.time);
    if style
        .browse
        .is_some_and(|(i, until)| clock >= until || i >= player.cues.len())
    {
        style.browse = None
    }
    if ui.is_enabled() && ui.rect_contains_pointer(area) {
        let d = ui.input(|i| i.raw_scroll_delta.y);
        if d.abs() > 0.1 {
            let i = style.browse.map_or(current, |b| b.0);
            let next = browse_step(&player.cues, i, d < 0.);
            style.browse = Some((next, clock + 25.));
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs(25));
        }
    }
    let a = style.browse.map_or(current, |b| b.0);

    let lo = a.saturating_sub(5);
    let hi = (a + 7).min(player.cues.len());
    let mut top = 0.;
    let mut rows = vec![];
    for i in lo..hi {
        let c = &player.cues[i];
        let (words, h) = layout(
            &p,
            c,
            end(&player.cues, i, player.duration),
            area.width(),
            size,
            style.center,
        );
        let translation = style.texts.at(c.at);
        let extra = if translation.is_empty() {
            None
        } else {
            Some(p.layout(
                translation,
                FontId::proportional(size * 0.51),
                Color32::WHITE,
                area.width(),
            ))
        };
        let h = h + size * (style.spacing - 2.1) + extra.as_ref().map_or(0., |g| g.size().y + 5.);
        rows.push((c.at, words, top, h, extra));
        top += h;
    }
    // When a second voice enters before the first has finished, keep both
    // lines inside the focus area. Ease back to the normal anchor afterwards.
    let lift = if !style.reduced && style.browse.is_none() && a > lo {
        let prev = a - 1;
        let until = end(&player.cues, prev, player.duration);
        let start = player.cues[a].at;
        if until > start && player.cues[prev].at < start {
            let height = rows[prev - lo].3;
            let room = (area.height() * (0.93 - style.anchor) - rows[a - lo].3).max(0.);
            (height * 0.43).min(room)
                * smooth((now - start + 0.30) / 0.48)
                * smooth((until + 0.35 - now) / 0.5)
        } else {
            0.
        }
    } else {
        0.
    };
    // Pin the selected stack to its measured position, even for rapid cues.
    let manual_scroll = (style.browse.is_some() || style.reduced).then(|| {
        let group = &rows[a - lo..];
        let height: f32 = group
            .iter()
            .take_while(|r| r.0 == group[0].0)
            .map(|r| r.3)
            .sum();
        let room = area.height() * (1. - style.anchor);
        let shift = (height - room).clamp(0., (area.height() * style.anchor - size * 0.6).max(0.));
        group[0].2 + shift
    });
    let mut jump = None;
    let atlas = ui.ctx().fonts(|f| f.font_image_size());
    for (j, (at, words, base, h, extra)) in rows.iter().enumerate() {
        let scroll: f32 = manual_scroll.unwrap_or_else(|| {
            rows.windows(2)
                .enumerate()
                .map(|(k, r)| {
                    r[0].3
                        * transition(
                            player
                                .cues
                                .get(player.cues.partition_point(|n| n.at <= r[0].0))
                                .map_or(f32::INFINITY, |n| n.at),
                            now,
                            (j as f32 - k as f32).clamp(-2., 3.) * 0.036,
                        )
                })
                .sum()
        });
        let (opacity, dy) = crate::desktop::arrival(style.age, (lo + j).saturating_sub(a) + 2);
        let y = area.top() + area.height() * style.anchor + base - scroll + dy + lift;
        if y + h < area.top() || y > area.bottom() {
            continue;
        }
        let fade = |y: f32| {
            opacity
                * smooth((y - area.top()) / size / 2.5)
                * smooth((area.bottom() - y) / size / 2.5)
        };
        let translation_pos = extra.as_ref().map(|g| {
            let x = if style.center {
                area.center().x - g.size().x / 2.
            } else if player.cues[lo + j].right {
                area.right() - g.size().x
            } else {
                area.left()
            };
            pos2(x, y + h - size * (style.spacing - 1.45) - g.size().y)
        });
        // Exclude line spacing and faded-out text from seek and loop gestures.
        let mut r = Rect::NOTHING;
        for word in words {
            let pos = pos2(area.left(), y) + word.pos;
            if fade(pos.y + size * 0.65) > 0. {
                r = r.union(Rect::from_min_size(pos, word.g.size()));
            }
        }
        if words.is_empty() && fade(y + size * 0.7) > 0. {
            r = r.union(Rect::from_center_size(
                pos2(area.left() + 8. + size * 0.48, y + size * 0.7),
                vec2(size * 1.22, size * 0.26),
            ));
        }
        if let (Some(g), Some(pos)) = (extra, translation_pos) {
            if fade(pos.y) > 0. {
                r = r.union(Rect::from_min_size(pos, g.size()));
            }
        }
        let r = r.intersect(area);
        if !r.is_positive() {
            continue;
        }
        let hit = ui
            .interact(r, Id::new(("line", lo + j)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        let line_start = (*at - player.offset).clamp(0., player.duration);
        if hit.secondary_clicked() {
            let line_end =
                (end(&player.cues, lo + j, player.duration) - player.offset).min(player.duration);
            *ab = choose_loop(*ab, line_start, line_end);
            if ab[1].is_some() {
                jump = ab[0]
            }
        }
        if ab[0]
            .is_some_and(|a| line_start >= a && ab[1].map_or(line_start == a, |b| line_start < b))
        {
            p.rect_filled(
                Rect::from_min_max(
                    pos2(area.left(), r.top()),
                    pos2(area.left() + 3., r.bottom()),
                ),
                1.,
                crate::BLUE,
            );
        }
        if hit.clicked() {
            if ui.input(|i| i.modifiers.shift) && player.track_key().is_some() {
                player.align(*at);
                style.browse = None
            } else {
                jump = Some(*at - player.offset)
            }
        }
        let tail = end(&player.cues, lo + j, player.duration);
        let focus = now >= *at && now < tail;
        let dim = if hit.hovered() { 0.72 } else { style.dim };
        if let (Some(g), Some(pos)) = (extra, translation_pos) {
            p.galley_with_override_text_color(
                pos,
                g.clone(),
                Color32::from_white_alpha((fade(pos.y) * (if focus { 190. } else { 85. })) as u8),
            );
        }
        if words.is_empty() {
            for k in 0..3 {
                let v = if focus {
                    (now * 4. - k as f32).sin() * 0.25 + 0.75
                } else {
                    dim
                };
                p.circle_filled(
                    pos2(area.left() + 8. + k as f32 * size * 0.48, y + size * 0.7),
                    size * 0.13,
                    Color32::from_white_alpha((255. * v * fade(y + size * 0.7)) as u8),
                );
            }
        }
        let second = style.duet && player.cues[lo + j].right;
        let ink = |a: u8| {
            if second {
                Color32::from_rgba_unmultiplied(199, 188, 255, a)
            } else {
                Color32::from_white_alpha(a)
            }
        };
        for word in words {
            let elapsed = now - word.start;
            let dur = (word.end - word.start).max(0.04);
            let pos = pos2(area.left(), y) + word.pos;
            let alpha = fade(pos.y + size * 0.65);
            let lit = smooth((tail + 0.48 - now) / 0.44);
            if alpha <= 0. {
                continue;
            }
            // Gradually bring a line into focus before its first syllable.
            if style.soft && !hit.hovered() && style.browse.is_none() && !focus {
                let soften = smooth(((*at - now).max(now - tail) - 0.42) / 0.78);
                if soften > 0.01 {
                    let radius = (size * 0.036).clamp(0.8, 2.) * soften;
                    let weight = 255. * alpha * dim;
                    for offset in [
                        vec2(-radius, 0.),
                        vec2(radius, 0.),
                        vec2(0., -radius),
                        vec2(0., radius),
                    ] {
                        p.galley_with_override_text_color(
                            pos + offset,
                            word.g.clone(),
                            ink((weight * 0.18 * soften).round() as u8),
                        );
                    }
                    p.galley_with_override_text_color(
                        pos,
                        word.g.clone(),
                        ink((weight * (1. - 0.62 * soften)) as u8),
                    );
                    continue;
                }
            }
            if !style.karaoke {
                let on = smooth((now - *at + 0.1) / 0.22) * lit;
                p.galley_with_override_text_color(
                    pos,
                    word.g.clone(),
                    ink((255. * alpha * (dim + (1. - dim) * on)) as u8),
                );
                continue;
            }
            if lit == 0. || elapsed < -0.15 {
                p.galley_with_override_text_color(
                    pos,
                    word.g.clone(),
                    ink((255. * alpha * dim) as u8),
                );
                continue;
            }

            for row in &word.g.rows {
                let mut mesh = row.visuals.mesh.clone();
                let n = mesh.vertices.len().div_ceil(4).max(1);
                for (i, quad) in mesh.vertices.chunks_mut(4).enumerate() {
                    let u = (i as f32 + 0.5) / n as f32;
                    let age = elapsed + 0.1 - u * dur.min(0.95);
                    let crest = smooth(age / 0.38) * (1. - smooth((age - 0.38) / 0.52));
                    let lift = if !style.reduced && style.motion {
                        (0.05 * crest + 0.02 * smooth(age / 0.9)) * size * lit
                    } else {
                        0.
                    };
                    let scale = if !style.reduced && style.motion && dur >= 1.5 {
                        1. + 0.11 * crest
                    } else {
                        1.
                    };
                    let center = quad.iter().map(|v| v.pos.x).sum::<f32>() / quad.len() as f32;
                    for v in quad {
                        let x = v.pos.x / word.g.size().x.max(1.);
                        let sweep = smooth(((elapsed + 0.10) / dur * 1.24 - x) / 0.24);
                        v.color = ink((255. * alpha * (dim + (1. - dim) * sweep * lit)) as u8);
                        v.uv.x /= atlas[0] as f32;
                        v.uv.y /= atlas[1] as f32;
                        v.pos.x = center + (v.pos.x - center) * scale;
                        v.pos.y = (v.pos.y - size) * scale + size - lift;
                        v.pos += pos.to_vec2() + row.pos.to_vec2();
                    }
                }
                if style.glow && elapsed > 0. && elapsed < dur && dur > 0.7 {
                    let strength = (elapsed / dur * std::f32::consts::PI).sin();
                    for k in 0..8 {
                        let mut halo = mesh.clone();
                        let offset =
                            Vec2::angled(k as f32 * std::f32::consts::TAU / 8.) * size * 0.069;
                        for v in &mut halo.vertices {
                            v.pos += offset;
                            v.color = Color32::from_white_alpha(
                                (v.color.a() as f32 * strength * 0.045) as u8,
                            )
                        }
                        p.add(halo);
                    }
                }
                p.add(mesh);
            }
        }
    }
    if let Some(t) = jump {
        style.browse = None;
        player.seek(t)
    }
}

fn choose_loop(previous: [Option<f32>; 2], start: f32, end: f32) -> [Option<f32>; 2] {
    if let [Some(a), None] = previous {
        if end > a + 0.05 {
            return [Some(a), Some(end)];
        }
    }
    [Some(start), None]
}
#[test]
fn loop_selection() {
    let first = choose_loop([None, None], 3., 6.);
    assert_eq!(choose_loop(first, 3., 6.), [Some(3.), Some(6.)]);
    assert_eq!(choose_loop(first, 10., 14.), [Some(3.), Some(14.)]);
    assert_eq!(choose_loop(first, 0., 2.), [Some(0.), None]);
}
