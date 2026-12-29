use crate::timeline::{parse, Cue};
use std::path::{Path, PathBuf};
#[derive(Default)]
pub struct Texts {
    pub sources: Vec<PathBuf>,
    pub selected: Option<usize>,
    pub translations: Vec<Cue>,
    pub enabled: bool,
    pub prefer_words: bool,
    pub lang: usize,
}
pub fn text(c: &Cue) -> String {
    c.parts.iter().map(|p| p.1.as_str()).collect()
}
pub fn read(path: &Path) -> Result<Vec<Cue>, String> {
    if path.metadata().map_err(|e| e.to_string())?.len() > 2_000_000 {
        return Err("Söz dosyası 2 MB sınırını aşıyor".into());
    }
    let s = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let lines = if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("srt") || e.eq_ignore_ascii_case("vtt"))
    {
        subtitles(&s)
    } else {
        parse(&s)
    };
    if lines.is_empty() {
        Err("Zamanlı satır bulunamadı".into())
    } else {
        Ok(lines)
    }
}
fn parse_end(s: &str) -> Option<f32> {
    let s = s.replace(',', ".");
    let mut p = s.rsplit(':');
    let sec = p.next()?.parse::<f32>().ok()?;
    let min = p.next()?.parse::<u16>().ok()?;
    let h = p.next().unwrap_or("0").parse::<u16>().ok()?;
    if !(0.0..60.).contains(&sec) || min >= 60 || p.next().is_some() {
        return None;
    }
    Some(h as f32 * 3600. + min as f32 * 60. + sec)
}
#[test]
fn overlapping_captions() {
    let c = subtitles("00:01.000 --> 00:04.000\nA\n\n00:03.000 --> 00:05.500\nB");
    assert_eq!(crate::timeline::end(&c, 0, 8.), 4.);
    assert_eq!(crate::timeline::end(&c, 1, 8.), 5.5);
}
fn subtitles(s: &str) -> Vec<Cue> {
    let mut result = vec![];
    for block in s.replace('\r', "").split("\n\n").take(6000) {
        let mut lines = block.lines();
        let Some((start, finish)) = lines.find_map(|l| l.split_once("-->")) else {
            continue;
        };
        let times = start.trim().replace(',', ".");
        let mut fields = times.rsplit(':');
        let Some(sec) = fields.next().and_then(|s| s.parse::<f32>().ok()) else {
            continue;
        };
        let Some(min) = fields.next().and_then(|s| s.parse::<u16>().ok()) else {
            continue;
        };
        let Some(hours) = fields.next().unwrap_or("0").parse::<u16>().ok() else {
            continue;
        };
        if !(0.0..60.).contains(&sec) || min >= 60 {
            continue;
        }
        let at = hours as f32 * 3600. + min as f32 * 60. + sec;
        let Some(end) = finish.split_whitespace().next().and_then(parse_end) else {
            continue;
        };
        if end <= at {
            continue;
        }
        for line in lines.filter(|s| !s.trim().is_empty() && s.len() <= 2048) {
            let line = line.to_owned();
            result.push(Cue {
                at,
                right: false,
                parts: vec![(at, line), (end, String::new())],
            })
        }
    }
    result.sort_by(|a, b| a.at.total_cmp(&b.at));
    result
}
impl Texts {
    pub fn scan(&mut self, path: &Path) {
        self.sources.clear();
        self.selected = None;
        self.translations.clear();
        for suffix in if self.prefer_words {
            ["enhanced.lrc", "lrc", "srt", "vtt"]
        } else {
            ["lrc", "enhanced.lrc", "srt", "vtt"]
        } {
            let file = path.with_extension(suffix);
            if file.is_file() {
                self.sources.push(file)
            }
        }
        let lang = ["tr.lrc", "en.lrc", "de.lrc", "es.lrc", "fr.lrc"][self.lang.min(4)];
        self.translations = read(&path.with_extension(lang)).unwrap_or_default()
    }
    pub fn at(&self, at: f32) -> String {
        if !self.enabled {
            return String::new();
        }
        let i = self.translations.partition_point(|c| c.at < at);
        self.translations[i.saturating_sub(1)..(i + 1).min(self.translations.len())]
            .iter()
            .min_by(|a, b| (a.at - at).abs().total_cmp(&(b.at - at).abs()))
            .filter(|c| (c.at - at).abs() < 0.5)
            .map(text)
            .unwrap_or_default()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timed_subtitles() {
        let lines = subtitles(
            "WEBVTT\n\n00:01.100 --> 00:03.200\nExample\n\n2\n01:00:02,500 --> 01:00:04,000\nA\nB",
        );
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[1].at, 3602.5);
        assert_eq!(text(&lines[1]), "A");
        assert_eq!(text(&lines[2]), "B");
        assert_eq!(lines[1].at, lines[2].at)
    }
    #[test]
    fn match_close_only() {
        let t = Texts {
            enabled: true,
            translations: parse("[00:02]One\n[00:10]Two"),
            ..Default::default()
        };
        assert_eq!(t.at(2.2), "One");
        assert_eq!(t.at(9.9), "Two");
        assert_eq!(t.at(4.), "")
    }
}

pub fn timed_file(path: &Path) -> bool {
    path.is_absolute()
        && !path.to_string_lossy().starts_with('\\')
        && !path.to_string_lossy().starts_with("//")
        && path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| matches!(ext.to_ascii_lowercase().as_str(), "lrc" | "srt" | "vtt"))
}

#[test]
fn lyrics_drop_only_accepts_local_timed_files() {
    let dir = std::env::temp_dir();
    for file in ["song.enhanced.LRC", "song.vtt", "test.srt"] {
        assert!(timed_file(&dir.join(file)));
    }
    for file in ["song.mp3", "song.lrc.txt", "song.url"] {
        assert!(!timed_file(&dir.join(file)));
    }
    assert!(!timed_file(Path::new("relative.lrc")));
}
