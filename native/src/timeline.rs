#[derive(Debug)]
pub struct Cue {
    pub at: f32,
    pub right: bool,
    pub parts: Vec<(f32, String)>,
}
fn stamp(s: &str) -> Option<f32> {
    let (m, s) = s.split_once(':')?;
    let sec = s.parse::<f32>().ok()?;
    if !(0.0..60.0).contains(&sec) {
        return None;
    }
    Some(m.parse::<u16>().ok()? as f32 * 60.0 + sec)
}
pub fn parse(input: &str) -> Vec<Cue> {
    let mut lines = Vec::new();
    let offset = input
        .lines()
        .find_map(|l| {
            l.trim()
                .strip_prefix("[offset:")?
                .strip_suffix(']')?
                .trim()
                .parse::<i32>()
                .ok()
        })
        .unwrap_or(0) as f32
        / 1000.0;
    for raw in input.trim_start_matches('\u{feff}').lines().take(6000) {
        let mut rest = raw.trim();
        let mut starts = Vec::new();
        while let Some((time, tail)) = rest.strip_prefix('[').and_then(|s| s.split_once(']')) {
            let Some(t) = stamp(time) else {
                break;
            };
            starts.push(t);
            rest = tail.trim_start();
            if starts.len() == 16 {
                break;
            }
        }
        if starts.is_empty() || rest.len() > 2048 {
            continue;
        }
        let right = rest.starts_with("v2:");
        rest = rest
            .strip_prefix("v2:")
            .or_else(|| rest.strip_prefix("v1:"))
            .unwrap_or(rest)
            .trim_start();
        let mut parts = Vec::new();
        let mut t = starts[0];
        while let Some((left, tail)) = rest.split_once('<') {
            let Some((next, rem)) = tail.split_once('>') else {
                break;
            };
            let Some(n) = stamp(next) else {
                break;
            };
            if !left.is_empty() {
                parts.push((t, left));
            }
            t = n.max(t);
            rest = rem;
        }
        parts.push((t, rest));
        for &start in &starts {
            let at = (start + offset).max(0.);
            lines.push(Cue {
                at,
                right,
                parts: parts
                    .iter()
                    .map(|(time, s)| ((time - starts[0] + at).max(at), s.to_string()))
                    .collect(),
            });
            if lines.len() >= 6000 {
                break;
            }
        }
        if lines.len() >= 6000 {
            break;
        }
    }
    lines.sort_by(|a, b| a.at.total_cmp(&b.at));
    lines
}
/// Equal starts form a stack. A terminal timestamp overrides the next line.
pub fn end(lines: &[Cue], i: usize, duration: f32) -> f32 {
    let c = &lines[i];
    let next = lines.partition_point(|n| n.at <= c.at);
    let fallback = lines.get(next).map_or(duration, |n| n.at);
    match c.parts.last() {
        Some((time, s)) if s.trim().is_empty() && *time > c.at => time.min(duration),
        Some((time, _)) if *time >= fallback => (*time + 0.6).min(duration),
        _ => fallback.min(duration),
    }
}
pub fn anchor(lines: &[Cue], now: f32) -> usize {
    let Some(i) = active(lines, now) else {
        return 0;
    };
    lines.partition_point(|n| n.at < lines[i].at)
}
#[test]
fn simultaneous_lines_keep_their_end() {
    let c = parse("[00:01]v1:One<00:05>\n[00:01]v2:Two\n[00:03]Three");
    assert_eq!(anchor(&c, 2.), 0);
    assert_eq!(end(&c, 0, 20.), 5.);
    assert_eq!(end(&c, 1, 20.), 3.);
    assert_eq!(anchor(&c, 3.), 2);
}
pub fn smooth(v: f32) -> f32 {
    let v = v.clamp(0., 1.);
    v * v * (3. - 2. * v)
}
pub fn transition(at: f32, now: f32, delay: f32) -> f32 {
    smooth((now - at + 0.47 - delay) / 0.76)
}
pub fn active(lines: &[Cue], now: f32) -> Option<usize> {
    lines.partition_point(|c| c.at <= now).checked_sub(1)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parts_and_repeats() {
        let c = parse("[offset:100]\n[00:02][00:09]v2:<00:02>A <00:03>B<00:04>");
        assert!(c[0].right);
        assert_eq!(c[1].parts[1], (10.1, "B".into()));
        assert_eq!(c[1].parts[2].0, 11.1);
    }
    #[test]
    fn seek_and_pause() {
        let c = parse("[00:00]a\n[00:03]\n[00:05]b");
        assert_eq!(active(&c, 6.), Some(2));
        assert_eq!(active(&c, 3.), Some(1));
        assert_eq!(active(&c, -1.), None);
    }
    #[test]
    fn invalid() {
        assert!(parse("[00:NaN]a\n[00:60]b\n[ti:track]").is_empty())
    }
    #[test]
    fn lead() {
        assert_eq!(transition(2., 1., 0.), 0.);
        assert!(transition(2., 1.9, 0.) > transition(2., 1.9, 0.1));
        assert_eq!(transition(2., 3., 0.), 1.);
    }
}
