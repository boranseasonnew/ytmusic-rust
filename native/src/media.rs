//! Seekable audio for MP4. Rodio 0.20's ReadSeekSource discards byte_len,
//! which Symphonia's ISO MP4 reader requires even when the input is a Cursor.
use rodio::{source::SeekError, Source};
use std::time::Duration;
use symphonia::core::{
    audio::SampleBuffer,
    codecs::{Decoder, CODEC_TYPE_NULL},
    errors::Error,
    formats::{FormatOptions, FormatReader, SeekMode, SeekTo},
    io::{MediaSource, MediaSourceStream},
    probe::Hint,
    units::TimeBase,
};

pub struct Media {
    demux: Box<dyn FormatReader>,
    codec: Box<dyn Decoder>,
    track: u32,
    base: TimeBase,
    samples: SampleBuffer<f32>,
    index: usize,
    rate: u32,
    channels: u16,
    duration: Duration,
}
impl Media {
    pub fn open(input: impl MediaSource + 'static) -> Result<Self, String> {
        let stream = MediaSourceStream::new(Box::new(input), Default::default());
        let opts = FormatOptions {
            enable_gapless: true,
            ..Default::default()
        };
        let mut demux = symphonia::default::get_probe()
            .format(&Hint::new(), stream, &opts, &Default::default())
            .map_err(|e| e.to_string())?
            .format;
        let t = demux
            .tracks()
            .iter()
            .find(|t| {
                t.codec_params.codec != CODEC_TYPE_NULL && t.codec_params.sample_rate.is_some()
            })
            .ok_or("No audio track")?;
        let track = t.id;
        let base = t.codec_params.time_base.ok_or("Missing audio time base")?;
        let mut ticks = t.codec_params.n_frames.unwrap_or_default();
        let mut codec = symphonia::default::get_codecs()
            .make(&t.codec_params, &Default::default())
            .map_err(|e| e.to_string())?;
        // Fragmented MP4 may only carry duration in its individual fragments.
        if ticks == 0 {
            while let Ok(packet) = demux.next_packet() {
                if packet.track_id() == track {
                    ticks = ticks.max(packet.ts.saturating_add(packet.dur));
                }
            }
            demux
                .seek(
                    SeekMode::Accurate,
                    SeekTo::TimeStamp {
                        ts: 0,
                        track_id: track,
                    },
                )
                .map_err(|e| e.to_string())?;
        }
        let t = base.calc_time(ticks);
        if ticks == 0 || t.seconds > 7 * 24 * 3600 {
            return Err("Invalid audio duration".into());
        }
        let duration = Duration::from_secs_f64(t.seconds as f64 + t.frac);
        let packet = loop {
            let packet = demux.next_packet().map_err(|e| e.to_string())?;
            if packet.track_id() == track {
                break packet;
            }
        };
        let first = codec.decode(&packet).map_err(|e| e.to_string())?;
        let rate = first.spec().rate;
        let channels = first.spec().channels.count() as u16;
        if !(8000..=384000).contains(&rate) || !(1..=8).contains(&channels) {
            return Err("Unsupported audio format".into());
        }
        let mut samples = SampleBuffer::new(first.capacity() as u64, *first.spec());
        samples.copy_interleaved_ref(first);
        Ok(Self {
            demux,
            codec,
            track,
            base,
            samples,
            index: 0,
            rate,
            channels,
            duration,
        })
    }
    fn refill(&mut self) -> Option<()> {
        let mut failures = 0;
        loop {
            let packet = self.demux.next_packet().ok()?;
            if packet.track_id() != self.track {
                continue;
            }
            let audio = match self.codec.decode(&packet) {
                Ok(a) => a,
                Err(Error::DecodeError(_)) if failures < 3 => {
                    failures += 1;
                    continue;
                }
                Err(_) => return None,
            };
            if audio.spec().rate != self.rate
                || audio.spec().channels.count() != self.channels as usize
            {
                return None;
            }
            if audio.frames() * self.channels as usize > self.samples.capacity() {
                self.samples = SampleBuffer::new(audio.capacity() as u64, *audio.spec());
            }
            self.samples.copy_interleaved_ref(audio);
            self.index = 0;
            if !self.samples.samples().is_empty() {
                return Some(());
            }
        }
    }
}
impl Iterator for Media {
    type Item = f32;
    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.samples.samples().len() {
            self.refill()?;
        }
        let v = self.samples.samples()[self.index];
        self.index += 1;
        Some(v)
    }
}
impl Source for Media {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn sample_rate(&self) -> u32 {
        self.rate
    }
    fn channels(&self) -> u16 {
        self.channels
    }
    fn total_duration(&self) -> Option<Duration> {
        Some(self.duration)
    }
    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        let ts = self.base.calc_timestamp(pos.as_secs_f64().into());
        let at = self
            .demux
            .seek(
                SeekMode::Accurate,
                SeekTo::TimeStamp {
                    ts,
                    track_id: self.track,
                },
            )
            .map_err(|e| SeekError::Other(Box::new(e)))?;
        self.codec.reset();
        self.index = self.samples.samples().len();
        let delta = self.base.calc_time(ts.saturating_sub(at.actual_ts));
        let frames = ((delta.seconds as f64 + delta.frac) * self.rate as f64).round() as usize;
        let skip = frames.saturating_mul(self.channels as usize);
        if skip > 0 && self.nth(skip - 1).is_none() {
            return Err(SeekError::Other(Box::new(std::io::Error::from(
                std::io::ErrorKind::UnexpectedEof,
            ))));
        }
        Ok(())
    }
}
