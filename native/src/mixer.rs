use rodio::{source::UniformSourceIterator, Decoder, Source};
use std::{
    collections::VecDeque,
    fs::File,
    io::BufReader,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

const RATE: u32 = 48000;
const SAMPLES: f32 = RATE as f32 * 2.;

// Rodio 0.20.1's Symphonia adapter converts fractional seconds incorrectly.
// Read the codec time base directly, with the same gapless flag as the decoder.
fn track_duration(path: &Path) -> Option<f32> {
    use symphonia::core::{formats::FormatOptions, io::MediaSourceStream, probe::Hint};
    let stream = MediaSourceStream::new(Box::new(File::open(path).ok()?), Default::default());
    let options = FormatOptions {
        enable_gapless: true,
        ..Default::default()
    };
    let probed = symphonia::default::get_probe()
        .format(&Hint::new(), stream, &options, &Default::default())
        .ok()?;
    let params = &probed.format.default_track()?.codec_params;
    let time = params.time_base?.calc_time(params.n_frames?);
    Some((time.seconds as f64 + time.frac) as f32)
}

pub struct Track {
    pub path: PathBuf,
    source: Option<Box<dyn Source<Item = f32> + Send>>,
    pub song: Option<crate::catalog::Song>,
    pub net: Option<crate::stream::Network>,
    pub duration: f32,
    pos: u64,
    pub db: [f32; 4],
    gains: [f32; 4],
    low: [f32; 2],
    high: [f32; 2],
}
impl Track {
    pub fn network(net: crate::stream::Network, song: crate::catalog::Song, db: [f32; 4]) -> Self {
        let mut t = Self {
            path: PathBuf::new(),
            song: Some(song),
            duration: net.duration,
            net: Some(net),
            source: None,
            pos: 0,
            db,
            gains: [1.; 4],
            low: [0.; 2],
            high: [0.; 2],
        };
        t.set(db);
        t
    }
    fn ready(&mut self) -> bool {
        self.net.as_mut().is_none_or(|n| n.ready())
    }
    fn decoded(d: crate::media::Media) -> Result<Self, String> {
        let duration = d
            .total_duration()
            .ok_or("Ses süresi bulunamadı")?
            .as_secs_f32();
        if !duration.is_finite() || duration <= 0. {
            return Err("Boş akış".into());
        }
        Ok(Self {
            path: PathBuf::new(),
            net: None,
            song: None,
            source: Some(Box::new(UniformSourceIterator::new(d, 2, RATE))),
            duration,
            pos: 0,
            db: [0.; 4],
            gains: [1.; 4],
            low: [0.; 2],
            high: [0.; 2],
        })
    }
    pub fn open(path: &Path, db: [f32; 4]) -> Result<Self, String> {
        if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("m4a") || e.eq_ignore_ascii_case("mp4"))
        {
            let mut track = Self::decoded(crate::media::Media::open(
                File::open(path).map_err(|e| e.to_string())?,
            )?)?;
            track.path = path.to_owned();
            track.set(db);
            return Ok(track);
        }
        let d = Decoder::new(BufReader::new(File::open(path).map_err(|e| e.to_string())?))
            .map_err(|e| e.to_string())?;
        let duration = track_duration(path).ok_or("Bilinmeyen süre")?;
        if !duration.is_finite() || duration <= 0. {
            return Err("Boş dosya".into());
        }
        let mut track = Self {
            path: path.into(),
            net: None,
            song: None,
            source: Some(Box::new(UniformSourceIterator::new(d, 2, RATE))),
            duration,
            pos: 0,
            db,
            gains: [1.; 4],
            low: [0.; 2],
            high: [0.; 2],
        };
        track.set(db);
        Ok(track)
    }
    pub fn set(&mut self, db: [f32; 4]) {
        self.db = db.map(|v| v.clamp(-12., 12.));
        self.gains = self.db.map(|v| 10f32.powf(v / 20.));
    }
    pub fn time(&self) -> f32 {
        self.pos as f32 / SAMPLES
    }
    pub fn seek(&mut self, t: f32) -> Result<(), String> {
        if !t.is_finite() {
            return Err("Geçersiz ses konumu".into());
        }
        let t = t.clamp(0., self.duration);
        if let Some(net) = &mut self.net {
            net.seek(Duration::from_secs_f32(
                t.min((self.duration - 0.001).max(0.)),
            ))?;
        } else {
            // The decoder clamps positions in its misreported fractional final
            // second. Seek just before that boundary and consume the remainder.
            let reported = self
                .source
                .as_ref()
                .unwrap()
                .total_duration()
                .map_or(self.duration, |d| d.as_secs_f32());
            let anchor = t.min((reported.min(self.duration) - 0.002).max(0.));
            if reported < 0.001 && !self.path.as_os_str().is_empty() {
                *self = Self::open(&self.path, self.db)?;
            } else {
                self.source
                    .as_mut()
                    .unwrap()
                    .try_seek(Duration::from_secs_f32(anchor))
                    .map_err(|e| e.to_string())?;
            }
            let skip = ((t - anchor) * RATE as f32).round() as usize * 2;
            if skip > 0 {
                let _ = self.source.as_mut().unwrap().nth(skip - 1);
            }
        }
        self.pos = (f64::from(t) * f64::from(RATE)).round() as u64 * 2;
        self.low = [0.; 2];
        self.high = [0.; 2];
        Ok(())
    }
    fn sample(&mut self) -> Option<f32> {
        let x = match &mut self.net {
            Some(net) => net.next(self.pos)?,
            None => self.source.as_mut()?.next()?,
        };
        // A non-finite floating-point sample would poison both IIR filters
        // for this channel for the entire remainder of the track.
        let x = if x.is_finite() { x } else { 0. };
        let c = self.pos as usize % 2;
        self.pos += 1;
        // Complementary one-pole bands around 220 Hz and 4 kHz at 48 kHz.
        self.low[c] += 0.02839 * (x - self.low[c]);
        self.high[c] += 0.40762 * (x - self.high[c]);
        let [bass, mid, treble, gain] = self.gains;
        Some(
            (bass * self.low[c] + mid * (self.high[c] - self.low[c]) + treble * (x - self.high[c]))
                * gain,
        )
    }
}
pub struct Mixer {
    pub current: Track,
    pub queue: VecDeque<Track>,
    pub serial: u64,
    pub fade: f32,
    pub smart_loudness: bool,
    pub sound: crate::sound::Sound,
    seeks: u64,
    pub repeat: bool,
    pub extra_plays: u8,
    pub region: Option<(f32, f32)>,
    pub ended: bool,
    overlap: Option<(u64, u64)>,
}
impl Mixer {
    pub fn new(current: Track) -> Self {
        Self {
            current,
            queue: VecDeque::new(),
            serial: 0,
            fade: 0.,
            smart_loudness: false,
            sound: Default::default(),
            seeks: 0,
            repeat: false,
            extra_plays: 0,
            region: None,
            ended: false,
            overlap: None,
        }
    }
    pub fn clear_queue(&mut self) {
        self.overlap = None;
        self.queue.clear();
    }
    pub(super) fn discard_front(&mut self) {
        self.overlap = None;
        self.queue.pop_front();
    }
    pub fn advance(&mut self) {
        if let Some(track) = self.queue.pop_front() {
            self.current = track;
            self.region = None;
            self.extra_plays = 0;
            self.serial += 1;
            self.ended = false;
            self.overlap = None;
        }
    }
    pub fn set_repeat(&mut self, enabled: bool) -> Result<(), String> {
        if enabled {
            self.cancel_overlap()?;
            self.extra_plays = 0;
        }
        self.repeat = enabled;
        Ok(())
    }
    pub fn play_count(&mut self, total: u8) -> Result<(), String> {
        if total > 1 {
            self.cancel_overlap()?;
        }
        self.repeat = false;
        self.extra_plays = total.clamp(1, 10) - 1;
        Ok(())
    }
    pub fn cancel_overlap(&mut self) -> Result<(), String> {
        if let Some(next) = self.queue.front_mut().filter(|t| t.pos != 0) {
            next.seek(0.)?;
        }
        self.overlap = None;
        Ok(())
    }
    pub fn seek(&mut self, t: f32) -> Result<(), String> {
        self.cancel_overlap()?;
        self.current.seek(t)?;
        self.seeks = self.seeks.wrapping_add(1);
        self.ended = false;
        Ok(())
    }
    fn sample(&mut self) -> f32 {
        if self.ended {
            return 0.;
        }
        if let Some((start, end)) = self.region {
            if self.current.pos & 1 == 0
                && self.current.time() >= end
                && self.current.seek(start).is_err()
            {
                self.region = None;
                self.ended = true;
                return 0.;
            }
        }
        if !self.current.ready() {
            return 0.;
        }
        if self.region.is_none()
            && self.overlap.is_none()
            && self.current.pos & 1 == 0
            && !self.repeat
            && self.extra_plays == 0
            && self.fade > 0.
        {
            if let Some(next) = self.queue.front() {
                let length = self
                    .fade
                    .min(self.current.duration * 0.5)
                    .min(next.duration * 0.5);
                let left = self.current.duration - self.current.time();
                if left <= length && left > 0. {
                    self.overlap = Some((
                        self.current.pos,
                        ((left * RATE as f32).round() as u64).max(1) * 2,
                    ));
                }
            }
        }
        if let Some((start, len)) = self.overlap {
            let i = self.current.pos - start;
            if i >= len {
                self.advance()
            } else if self.queue.front_mut().is_some_and(|track| !track.ready()) {
                // A slow incoming decoder must not starve a playable outgoing
                // track. Retry the fade over the remaining tail when ready.
                self.overlap = None;
                if let Some(a) = self.current.sample() {
                    return a;
                }
                self.advance();
                return 0.;
            } else if let Some(a) = self.current.sample() {
                // Both channels of a stereo frame use the same gain.
                let amount = (i / 2) as f32 / (len / 2) as f32;
                if let Some(b) = self.queue.front_mut().and_then(Track::sample) {
                    return a * (1. - amount) + b * amount;
                }
                self.discard_front();
                return a;
            } else {
                self.advance()
            }
        }
        // An overlap can have changed the active source since the first check.
        if !self.current.ready() {
            return 0.;
        }
        if let Some(x) = self.current.sample() {
            return x;
        }
        if (self.repeat || self.extra_plays > 0 || self.region.is_some())
            && self.current.seek(self.region.map_or(0., |r| r.0)).is_ok()
        {
            if self.region.is_none() {
                self.extra_plays = self.extra_plays.saturating_sub(1);
            }
            if !self.current.ready() {
                return 0.;
            }
            if let Some(x) = self.current.sample() {
                return x;
            }
        } else if !self.repeat && self.region.is_none() {
            // An exhausted decoder and a live decoder waiting for its first
            // block both yield None. Only discard the former. Stop here on
            // underrun so a later track cannot overtake a buffering one.
            while !self.queue.is_empty() {
                self.advance();
                if !self.current.ready() {
                    return 0.;
                }
                if let Some(sample) = self.current.sample() {
                    return sample;
                }
            }
        }
        self.ended = true;
        0.
    }
}
// Post-EQ, post-crossfade dynamics control at 48 kHz. Link the two channels
// and never boost quiet audio. This is not a track-wide LUFS measurement.
struct Loudness {
    power: f32,
    gain: f32,
}
impl Default for Loudness {
    fn default() -> Self {
        Self {
            power: 0.,
            gain: 1.,
        }
    }
}
impl Loudness {
    fn process(&mut self, block: &mut [f32; 128], enabled: bool) {
        if !enabled && self.gain == 1. {
            self.power = 0.;
            for sample in block {
                *sample = sample.clamp(-1., 1.);
            }
            return;
        }
        // Smooth short-term power over 40 ms. The louder channel sets the
        // level so a hard-panned sound gets the same treatment as a mono one.
        let mut target = 1.;
        if enabled {
            let mut sum = [0.0_f32; 2];
            for frame in block.as_chunks_mut::<2>().0 {
                // Keep malformed values from poisoning subsequent blocks.
                for sample in frame.iter_mut() {
                    *sample = if sample.is_finite() {
                        sample.clamp(-64., 64.)
                    } else {
                        0.
                    };
                }
                let [left, right] = *frame;
                sum[0] += left * left;
                sum[1] += right * right;
            }
            let power = sum[0].max(sum[1]) / 64.;
            self.power += (power - self.power) * 0.03278;
            // 2:1 compression above approximately -12 dBFS RMS.
            if self.power > 0.0625 {
                target = (0.0625 / self.power).sqrt().sqrt();
            }
        } else {
            self.power = 0.;
        }
        for frame in block.as_chunks_mut::<2>().0 {
            let peak = frame[0].abs().max(frame[1].abs());
            // 8 ms attack, 350 ms recovery. Toggling off fades back to unity.
            let rate = if !enabled || target < self.gain {
                0.0026
            } else {
                0.00005952
            };
            self.gain += (target - self.gain) * rate;
            if enabled && peak * self.gain > 0.98 {
                self.gain = 0.98 / peak;
            }
            if !enabled && self.gain > 0.99998 {
                self.gain = 1.;
            }
            for sample in frame {
                *sample = (*sample * self.gain).clamp(-1., 1.);
            }
        }
    }
}

pub struct Output {
    mix: Arc<Mutex<Mixer>>,
    loudness: Loudness,
    engine: crate::sound::Engine,
    block: [f32; 128],
    index: usize,
}
impl Output {
    pub fn new(mix: Arc<Mutex<Mixer>>) -> Self {
        Self {
            mix,
            loudness: Loudness::default(),
            engine: Default::default(),
            block: [0.; 128],
            index: 128,
        }
    }
}
impl Iterator for Output {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        // Lock on stereo frame boundaries so seeks cannot swap left and right.
        if self.index == self.block.len() {
            let mut mix = self.mix.lock().unwrap();
            for frame in self.block.as_chunks_mut::<2>().0 {
                // A producer may resume between calls. Keep an entire device
                // frame silent if the left sample could not yet be read.
                frame[0] = mix.sample();
                frame[1] = if mix.current.pos & 1 != 0 {
                    mix.sample()
                } else {
                    0.
                };
            }
            let enabled = mix.smart_loudness;
            let controls = mix.sound;
            let epoch = (mix.serial, mix.seeks);
            drop(mix);
            self.engine.render(&mut self.block, controls, epoch);
            self.loudness.process(&mut self.block, enabled);
            self.index = 0;
        }
        let x = self.block[self.index];
        self.index += 1;
        Some(x)
    }
}
impl Source for Output {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        2
    }
    fn sample_rate(&self) -> u32 {
        RATE
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn track(x: f32) -> Track {
        Track {
            path: PathBuf::new(),
            net: None,
            song: None,
            source: Some(Box::new(rodio::buffer::SamplesBuffer::new(
                2,
                RATE,
                vec![x; 960],
            ))),
            duration: 0.01,
            pos: 0,
            db: [0.; 4],
            gains: [1.; 4],
            low: [0.; 2],
            high: [0.; 2],
        }
    }
    #[test]
    fn eq_preserves_flat_signal_and_switches_gain_with_track() {
        let mut a = track(0.25);
        let b = track(0.25);
        a.set([0., 0., 0., -6.]);
        let mut m = Mixer::new(a);
        m.queue.push_back(b);
        for _ in 0..960 {
            assert!((m.sample() - 0.1253).abs() < 0.0001);
        }
        assert!((m.sample() - 0.25).abs() < 0.0001);
    }
    #[test]
    fn region_has_priority_over_crossfade() {
        let mut m = Mixer::new(track(0.2));
        m.queue.push_back(track(0.8));
        m.fade = 1.;
        m.region = Some((0., 2. / RATE as f32));
        for _ in 0..32 {
            assert!((m.sample() - 0.2).abs() < 0.0001)
        }
        assert_eq!(m.serial, 0);
        assert_eq!(m.queue[0].pos, 0);
    }
    #[test]
    fn selected_count_includes_current_pass_then_moves_to_next_song() {
        for total in [2, 3, 5, 10] {
            let mut m = Mixer::new(track(0.25));
            m.queue.push_back(track(0.75));
            m.play_count(total).unwrap();
            for _ in 0..960 * usize::from(total) {
                assert!((m.sample() - 0.25).abs() < 0.0001);
            }
            assert!((m.sample() - 0.75).abs() < 0.0001);
            assert_eq!(m.extra_plays, 0);
            assert_eq!(m.serial, 1);
        }
    }
    #[test]
    fn last_counted_pass_can_crossfade_and_skip_clears_count() {
        let mut m = Mixer::new(track(0.2));
        m.fade = 0.002;
        m.queue.push_back(track(0.8));
        m.play_count(2).unwrap();
        for _ in 0..960 {
            m.sample();
        }
        assert_eq!(m.queue[0].pos, 0);
        for _ in 0..900 {
            m.sample();
        }
        assert!(m.queue[0].pos > 0);
        m.play_count(3).unwrap();
        assert_eq!(m.queue[0].pos, 0);
        m.advance();
        assert_eq!(m.extra_plays, 0);
    }
    #[test]
    fn consecutive_samples() {
        let mut m = Mixer::new(track(0.25));
        m.queue.push_back(track(0.75));
        for _ in 0..960 {
            assert!((m.sample() - 0.25).abs() < 0.0001)
        }
        assert!((m.sample() - 0.75).abs() < 0.0001);
        assert_eq!(m.serial, 1);
    }
    #[test]
    fn seek_cancels_overlap_and_rewinds_next() {
        let mut m = Mixer::new(track(0.));
        m.fade = 0.003;
        m.queue.push_back(track(0.));
        for _ in 0..800 {
            m.sample();
        }
        assert!(m.queue[0].pos > 0);
        m.seek(0.).unwrap();
        assert_eq!(m.queue[0].pos, 0);
        assert!(m.overlap.is_none());
        for _ in 0..800 {
            m.sample();
        }
        m.set_repeat(true).unwrap();
        for _ in 0..500 {
            m.sample();
        }
        assert_eq!(m.serial, 0);
        assert_eq!(m.queue[0].pos, 0);
        assert!(!m.ended);
    }
    #[test]
    fn silent_wav_timing_and_seek() {
        // PCM16 mono, no device or network involved.
        for frames in [RATE, RATE + RATE / 2, RATE / 2] {
            let path = std::env::temp_dir()
                .join(format!("ytmr-silence-{}-{frames}.wav", std::process::id()));
            let size = frames * 2;
            let mut data = b"RIFF".to_vec();
            data.extend((36 + size).to_le_bytes());
            data.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
            data.extend(RATE.to_le_bytes());
            data.extend((RATE * 2).to_le_bytes());
            data.extend(b"\x02\0\x10\0data");
            data.extend(size.to_le_bytes());
            data.resize(44 + size as usize, 0);
            let mut file = File::create_new(&path).unwrap();
            std::io::Write::write_all(&mut file, &data).unwrap();
            drop(file);
            let mut track = Track::open(&path, [0.; 4]).unwrap();
            assert_eq!(track.duration, frames as f32 / RATE as f32);
            track.seek(track.duration - 0.25).unwrap();
            let mut count: i32 = 0;
            while let Some(x) = track.sample() {
                assert_eq!(x, 0.);
                count += 1
            }
            assert!((count - 24000).abs() <= 4, "remaining samples {count}");
            track.seek(0.).unwrap();
            assert_eq!(track.sample(), Some(0.));
            if frames == RATE {
                use crate::player::Player;
                let mut p = Player::new();
                p.mix = Some(std::sync::Arc::new(std::sync::Mutex::new(Mixer::new(
                    track,
                ))));
                p.changed();
                for _ in 0..100 {
                    p.enqueue(&path).unwrap()
                }
                assert!(p.enqueue(&path).is_err());
                assert_eq!(p.paths().len(), 101);
                assert_eq!(p.pending.len(), 98);
                assert_eq!(p.mix.as_ref().unwrap().lock().unwrap().queue.len(), 2);
                p.edit_queue(98, Some(0));
                p.edit_queue(0, None);
                p.next_track();
                assert_eq!(p.upcoming().len(), 98);
                assert_eq!(p.pending.len(), 96);
                p.play_count(4);
                assert_eq!(p.extra_plays(), 3);
                assert!(p.previous_track());
                assert_eq!(p.extra_plays(), 0);
                assert_eq!(p.upcoming().len(), 99);
                assert_eq!(p.pending.len(), 97);
                assert!(!p.previous_track());
                p.next_track();
                assert_eq!(p.upcoming().len(), 98);
                assert!(!p.analyzing());
                p.shuffle_upcoming();
                assert_eq!(p.upcoming().len(), 98);
                assert_eq!(p.pending.len(), 96);
                p.clear_upcoming();
                assert!(p.upcoming().is_empty() && !p.has_next());
                p.wave_enabled(true);
                assert!(p.analyzing());
                p.wave_enabled(false);
                assert!(!p.analyzing());
            } else {
                drop(track);
            }
            std::fs::remove_file(path).unwrap();
        }
    }
    #[test]
    fn smart_loudness_preserves_quiet_audio_and_stereo_balance() {
        let mut control = Loudness::default();
        let mut quiet = [0.1; 128];
        control.process(&mut quiet, true);
        assert_eq!(quiet, [0.1; 128]);
        for _ in 0..300 {
            let mut loud = std::array::from_fn(|i| if i % 2 == 0 { 0.81 } else { -0.27 });
            control.process(&mut loud, true);
            for &[l, r] in loud.as_chunks::<2>().0 {
                assert!((l + 3. * r).abs() < 0.00001);
                assert!(l > 0. && l <= 0.81);
            }
        }
        assert!((control.gain * 0.81 - 0.45).abs() < 0.001);
        for _ in 0..100 {
            let mut block = [0.1; 128];
            control.process(&mut block, false);
        }
        assert_eq!(control.gain, 1.);
    }

    #[test]
    fn smart_loudness_catches_peaks_without_latching_or_boosting() {
        let mut control = Loudness::default();
        let mut block = [0.; 128];
        block[0] = -4.;
        block[1] = 2.;
        block[2] = f32::NAN;
        control.process(&mut block, true);
        assert!((block[0] + 0.98).abs() < 0.00001);
        assert!((block[1] - 0.49).abs() < 0.00001);
        assert!(block.iter().all(|x| x.is_finite()));
        for _ in 0..1800 {
            let mut quiet = [0.1; 128];
            control.process(&mut quiet, true);
            assert!(quiet.iter().all(|x| (0.0..=0.1).contains(x)));
        }
        assert!(control.gain > 0.998);
    }

    #[test]
    fn smart_loudness_defaults_off_and_applies_before_output_clipping() {
        let mut player = crate::player::Player::new();
        assert!(!player.smart_loudness);
        let mix = Arc::new(Mutex::new(Mixer::new(track(2.))));
        player.mix = Some(mix.clone());
        player.changed();
        let mut output = Output::new(mix.clone());
        for _ in 0..128 {
            assert_eq!(output.next(), Some(1.));
        }
        player.smart_loudness = true;
        player.tick();
        assert!((output.next().unwrap() - 0.98).abs() < 0.00001);
        assert_eq!(mix.lock().unwrap().current.pos, 256);
    }

    #[test]
    fn malformed_pcm_does_not_poison_later_samples() {
        let mut source = track(0.);
        source.source = Some(Box::new(rodio::buffer::SamplesBuffer::new(
            2,
            RATE,
            vec![f32::NAN, f32::INFINITY, 0.25, -0.25],
        )));
        assert_eq!(source.sample(), Some(0.));
        assert_eq!(source.sample(), Some(0.));
        assert!((source.sample().unwrap() - 0.25).abs() < 0.0001);
        assert!((source.sample().unwrap() + 0.25).abs() < 0.0001);
    }

    #[test]
    fn empty_decoder_is_skipped_but_a_live_buffer_keeps_its_turn() {
        for closed in [false, true] {
            let mut m = Mixer::new(track(0.25));
            let (net, sender) = crate::stream::Network::simulated(0.01);
            m.queue
                .push_back(Track::network(net, Default::default(), [0.; 4]));
            m.queue.push_back(track(0.75));
            for _ in 0..960 {
                m.sample();
            }
            if closed {
                drop(sender);
                assert!((m.sample() - 0.75).abs() < 0.0001);
                assert_eq!(m.serial, 2);
            } else {
                assert_eq!(m.sample(), 0.);
                assert_eq!(m.serial, 1);
                assert_eq!(m.queue.len(), 1);
                sender.send(vec![0.5; 64]).unwrap();
                assert!((m.sample() - 0.5).abs() < 0.0001);
            }
            assert!(!m.ended);
        }
    }

    #[test]
    fn queue_edits_preserve_ready_decoders_and_cancel_the_old_fade() {
        let mut mix = Mixer::new(track(0.2));
        mix.queue.push_back(track(0.4));
        mix.queue.push_back(track(0.8));
        mix.fade = 0.003;
        for _ in 0..800 {
            mix.sample();
        }
        assert!(mix.overlap.is_some());
        let mut player = crate::player::Player::new();
        player.mix = Some(Arc::new(Mutex::new(mix)));
        player.changed();
        player.edit_queue(1, Some(0));
        {
            let mut m = player.mix.as_ref().unwrap().lock().unwrap();
            assert!(m.overlap.is_none());
            assert_eq!(m.queue.len(), 2);
            assert_eq!(m.queue[1].pos, 0);
            assert!((m.queue[0].sample().unwrap() - 0.8).abs() < 0.0001);
        }
        player.edit_queue(0, None);
        let mut m = player.mix.as_ref().unwrap().lock().unwrap();
        assert_eq!(m.queue.len(), 1);
        assert!((m.queue[0].sample().unwrap() - 0.4).abs() < 0.0001);
    }

    #[test]
    fn failed_incoming_stream_can_be_removed_without_a_seek() {
        let mut mix = Mixer::new(track(0.2));
        let (net, sender) = crate::stream::Network::simulated(0.01);
        sender.send(vec![0.4; 960]).unwrap();
        mix.queue
            .push_back(Track::network(net, Default::default(), [0.; 4]));
        mix.queue.push_back(track(0.8));
        mix.fade = 0.003;
        for _ in 0..800 {
            mix.sample();
        }
        assert!(mix.queue[0].pos > 0);
        drop(sender);
        let mut player = crate::player::Player::new();
        player.mix = Some(Arc::new(Mutex::new(mix)));
        player.changed();
        player.edit_queue(0, None);
        assert!(player.error.is_empty());
        let mut m = player.mix.as_ref().unwrap().lock().unwrap();
        assert!(m.overlap.is_none());
        assert_eq!(m.queue.len(), 1);
        for _ in 0..160 {
            m.sample();
        }
        assert!((m.sample() - 0.8).abs() < 0.0001);
        assert_eq!(m.serial, 1);
    }

    #[test]
    fn late_incoming_audio_never_silences_the_outgoing_track() {
        for resume_at in [720, 960] {
            let mut mix = Mixer::new(track(0.25));
            let (net, sender) = crate::stream::Network::simulated(0.01);
            mix.queue
                .push_back(Track::network(net, Default::default(), [0.; 4]));
            mix.fade = 0.005;
            for _ in 0..resume_at {
                assert!((mix.sample() - 0.25).abs() < 0.0001);
            }
            assert_eq!(mix.current.pos, resume_at);
            if resume_at == 960 {
                assert_eq!(mix.sample(), 0.);
                assert_eq!(mix.serial, 1);
                assert!(!mix.ended);
                assert_eq!(mix.current.pos, 0);
            }
            sender.send(vec![0.75; 960]).unwrap();
            for _ in 0..(960 - resume_at) / 2 {
                let left = mix.sample();
                let right = mix.sample();
                assert!((left - right).abs() < 0.0001);
                assert!((0.249..=0.751).contains(&left));
            }
            assert!((mix.sample() - 0.75).abs() < 0.0001);
            assert_eq!(mix.serial, 1);
        }
    }

    #[test]
    fn paused_transport_does_not_report_a_buffering_stall() {
        let (net, _sender) = crate::stream::Network::simulated(1.);
        let track = Track::network(net, Default::default(), [0.; 4]);
        let mut player = crate::player::Player::new();
        player.mix = Some(Arc::new(Mutex::new(Mixer::new(track))));
        player.changed();
        assert!(player.buffering());
        player.toggle();
        assert!(!player.buffering());
        player.toggle();
        assert!(player.buffering());
    }

    #[test]
    fn late_seek_from_previous_track_does_not_jump_the_new_one() {
        let mut mix = Mixer::new(track(0.25));
        mix.queue.push_back(track(0.5));
        let mut player = crate::player::Player::new();
        player.mix = Some(Arc::new(Mutex::new(mix)));
        player.changed();
        player.mix.as_ref().unwrap().lock().unwrap().advance();
        player.seek(0.005);
        assert_eq!(player.time(), 0.);
        assert!(player.tick());
        player.seek(0.005);
        assert!((player.time() - 0.005).abs() < 0.00001);
    }

    #[test]
    fn failed_restart_stays_paused_instead_of_reporting_playback() {
        let (net, sender) = crate::stream::Network::simulated(1.);
        drop(sender);
        let mut mix = Mixer::new(Track::network(net, Default::default(), [0.; 4]));
        mix.ended = true;
        let mut player = crate::player::Player::new();
        player.mix = Some(Arc::new(Mutex::new(mix)));
        player.changed();
        player.toggle();
        assert!(!player.running());
        player.toggle();
        assert!(!player.running());
        assert!(!player.error.is_empty());
    }

    #[test]
    fn next_after_an_audio_thread_transition_does_not_skip_twice() {
        let mut mix = Mixer::new(track(0.25));
        mix.queue.push_back(track(0.5));
        mix.queue.push_back(track(0.75));
        let mut player = crate::player::Player::new();
        player.mix = Some(Arc::new(Mutex::new(mix)));
        player.changed();
        player.mix.as_ref().unwrap().lock().unwrap().advance();
        player.next_track();
        assert_eq!(player.serial, 1);
        assert!(player.has_next());
        player.next_track();
        assert_eq!(player.serial, 2);
        assert!(!player.has_next());
    }

    #[test]
    fn overlap() {
        let mut m = Mixer::new(track(0.25));
        m.queue.push_back(track(0.75));
        m.fade = 0.005;
        for _ in 0..720 {
            m.sample();
        }
        assert!((m.sample() - 0.5).abs() < 0.005);
        for _ in 0..250 {
            m.sample();
        }
        assert_eq!(m.serial, 1);
        assert!(m.current.pos > 480);
    }
}
