//! Read only the local metadata revisions, never send tags to a lyrics service.
use std::{fs::File, path::Path};
use symphonia::core::{
    io::MediaSourceStream,
    meta::{MetadataRevision, StandardTagKey, StandardVisualKey, Value},
    probe::Hint,
};
#[derive(Default)]
pub struct Tags {
    pub title: String,
    pub artist: String,
    pub lyrics: Vec<crate::timeline::Cue>,
    pub picture: Option<image::DynamicImage>,
}
fn image_data(bytes: &[u8]) -> Option<image::DynamicImage> {
    if bytes.len() > 8 * 1024 * 1024 {
        return None;
    }
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    reader.decode().ok()
}
impl Tags {
    fn merge(&mut self, revision: &MetadataRevision, need_image: bool) {
        for t in revision.tags() {
            let Value::String(s) = &t.value else { continue };
            let text = || {
                s.trim()
                    .chars()
                    .filter(|c| !c.is_control())
                    .take(192)
                    .collect()
            };
            match t.std_key {
                Some(StandardTagKey::TrackTitle) if self.title.is_empty() => self.title = text(),
                Some(StandardTagKey::Artist) if self.artist.is_empty() => self.artist = text(),
                Some(StandardTagKey::Lyrics) if self.lyrics.is_empty() && s.len() <= 250_000 => {
                    self.lyrics = crate::timeline::parse(s)
                }
                _ => {}
            }
        }
        if need_image && self.picture.is_none() {
            if let Some(v) = revision
                .visuals()
                .iter()
                .find(|v| v.usage == Some(StandardVisualKey::FrontCover))
                .or_else(|| revision.visuals().first())
            {
                self.picture = image_data(&v.data);
            }
        }
    }
}
pub fn read(path: &Path, need_image: bool) -> Option<Tags> {
    let stream = MediaSourceStream::new(Box::new(File::open(path).ok()?), Default::default());
    let mut source = symphonia::default::get_probe()
        .format(
            &Hint::new(),
            stream,
            &Default::default(),
            &Default::default(),
        )
        .ok()?;
    let mut tags = Tags::default();
    if let Some(meta) = source.metadata.get() {
        if let Some(rev) = meta.current() {
            tags.merge(rev, need_image)
        }
    }
    if let Some(rev) = source.format.metadata().current() {
        tags.merge(rev, need_image)
    }
    Some(tags)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tags_filter_controls_and_require_timed_lyrics() {
        use symphonia::core::meta::{MetadataBuilder, Tag};
        let mut b = MetadataBuilder::new();
        for (kind, s) in [
            (StandardTagKey::TrackTitle, "  Title\n "),
            (StandardTagKey::Artist, "Singer"),
            (StandardTagKey::Lyrics, "unsynced"),
            (StandardTagKey::Lyrics, "[00:01]one\n[00:02]two"),
        ] {
            b.add_tag(Tag::new(Some(kind), "", Value::String(s.into())));
        }
        let mut tags = Tags::default();
        tags.merge(&b.metadata(), false);
        assert_eq!(tags.title, "Title");
        assert_eq!(tags.artist, "Singer");
        assert_eq!(tags.lyrics.len(), 2);
        assert!(image_data(b"invalid").is_none());
        assert!(image_data(include_bytes!("../../icons/128x128.png")).is_some());
    }
    #[test]
    fn tagged_mp3_if_provided() {
        let Some(path) = std::env::var_os("PRISM_TAG_FIXTURE") else {
            return;
        };
        let tags = read(Path::new(&path), true).unwrap();
        assert_eq!(tags.title, "Studio QA");
        assert_eq!(tags.artist, "Prism fixture");
        assert_eq!(tags.picture.unwrap().width(), 128);
        assert!(read(Path::new(&path), false).unwrap().picture.is_none());
        println!("Verified ID3v2 artwork and tags");
    }
}
