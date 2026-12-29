//! Sound controls for Prism's 48 kHz stereo mixer. No effects are sent to WebView2.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Sound {
    pub rate: f32,
    pub semitones: i8,
    pub bass: u8,
    pub wet: u8,
    pub room: u8,
    pub keep_pitch: bool,
}
impl Default for Sound {
    fn default() -> Self {
        Self {
            rate: 1.,
            semitones: 0,
            bass: 0,
            wet: 0,
            room: 0,
            keep_pitch: true,
        }
    }
}
impl Sound {
    pub fn checked(mut self) -> Self {
        self.rate = if self.rate.is_finite() {
            self.rate.clamp(0.5, 2.)
        } else {
            1.
        };
        self.semitones = self.semitones.clamp(-12, 12);
        self.bass = self.bass.min(100);
        self.wet = self.wet.min(100);
        self.room = self.room.min(2);
        self
    }
    pub fn preset(i: usize) -> Self {
        let (rate, bass, wet, room, keep_pitch) = match i {
            0 => (0.85, 30, 55, 1, false),
            1 => (0.75, 20, 65, 2, false),
            2 => (1.25, 10, 0, 0, false),
            3 => (1.15, 15, 10, 0, true),
            _ => return Self::default(),
        };
        Self {
            rate,
            bass,
            wet,
            room,
            keep_pitch,
            semitones: 0,
        }
    }
    pub fn active(self) -> bool {
        self.rate != 1. || self.semitones != 0 || self.bass != 0 || self.wet != 0
    }
    fn pitch_step(self) -> f32 {
        2.0_f32.powf(self.semitones as f32 / 12.) / if self.keep_pitch { self.rate } else { 1. }
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Profiles {
    pub general: Sound,
    songs: HashMap<u64, Sound>,
    #[serde(skip)]
    key: Option<u64>,
    #[serde(skip)]
    initial: Sound,
}
impl Profiles {
    pub fn enter(&mut self, key: Option<u64>) -> Sound {
        self.key = key;
        self.general = self.general.checked();
        self.initial = self.general;
        key.and_then(|k| self.songs.get(&k))
            .copied()
            .unwrap_or(self.general)
            .checked()
    }
    pub fn saved(&self) -> bool {
        self.key.is_some_and(|k| self.songs.contains_key(&k))
    }
    pub fn apply(&mut self, value: Sound, save: bool) -> Sound {
        let value = value.checked();
        if let Some(k) = self.key {
            if save {
                // If the user dialled a sound in before choosing "remember",
                // those edits also belong to this song alone.
                self.general = self.initial;
                self.songs.insert(k, value);
                return value;
            }
            if self.songs.remove(&k).is_some() {
                return self.general;
            }
        }
        self.general = value;
        value
    }
}

// Short stereo grains are aligned to a common waveform landmark. The device
// changes the tempo, this delay line corrects (or deliberately shifts) pitch.
// The playback clock stays on the input timeline, even at fractional ratios.
const N: usize = 8192;
const HOP: usize = 960;
const CROSS: usize = 320;
const SEARCH: usize = 384;
const TAPS: usize = 16;
const PHASES: usize = 64;
type Stereo = [f32; 2];
struct Pitch {
    ring: Vec<Stereo>,
    filter: Vec<[f32; TAPS]>,
    step: f32,
    write: usize,
    read: f32,
    old: f32,
    index: usize,
    valid: bool,
}
impl Default for Pitch {
    fn default() -> Self {
        Self {
            ring: vec![[0.; 2]; N],
            filter: vec![[0.; TAPS]; PHASES],
            step: 1.,
            write: 0,
            read: 0.,
            old: 0.,
            index: HOP,
            valid: false,
        }
    }
}
impl Pitch {
    fn reset(&mut self) {
        self.ring.fill([0.; 2]);
        self.index = HOP;
        self.valid = false;
    }
    fn tune(&mut self, step: f32) {
        if (self.step - step).abs() < 0.00001 {
            return;
        }
        self.step = step;
        self.index = HOP;
        if step == 1. {
            self.valid = false;
            return;
        }
        // A normalized windowed sinc avoids folding high frequencies down
        // when reading faster than the input. No allocation on the device.
        let cutoff = 0.94 / step.max(1.);
        for (phase, coeff) in self.filter.iter_mut().enumerate() {
            let mut sum = 0.;
            for (k, v) in coeff.iter_mut().enumerate() {
                let x = k as f32 - 7. - phase as f32 / PHASES as f32;
                let a = x * std::f32::consts::PI;
                *v = if x == 0. {
                    cutoff
                } else {
                    (a * cutoff).sin() / a
                } * (0.5 + 0.5 * (a / 8.).cos());
                sum += *v;
            }
            for v in coeff {
                *v /= sum;
            }
        }
    }
    fn align(&mut self) {
        let lag =
            (self.step - 1.).max(0.) * ((HOP + CROSS) as f32) + ((SEARCH + CROSS + 32) as f32);
        let center = (self.write as f32 + N as f32 - lag).round() as usize;
        let mut best = center;
        if self.valid {
            self.old = self.read;
            let a = self.old as usize;
            // Compare both channels together. Never shift the stereo image.
            let mut best_score = f32::NEG_INFINITY;
            for trial in (center - SEARCH..=center + SEARCH).step_by(2) {
                let (mut dot, mut energy) = (0., 1e-12);
                for i in (0..160).step_by(4) {
                    let x = self.ring[(a + i) & (N - 1)];
                    let y = self.ring[(trial + i) & (N - 1)];
                    dot += x[0] * y[0] + x[1] * y[1];
                    energy += y[0] * y[0] + y[1] * y[1];
                }
                let score = dot / energy.sqrt();
                if score > best_score {
                    best_score = score;
                    best = trial;
                }
            }
        } else {
            self.old = best as f32;
            self.valid = true;
        }
        self.read = (best & (N - 1)) as f32;
        self.index = 0;
    }
    #[inline]
    fn sample(&self, at: f32) -> Stereo {
        let phase = (at.fract() * PHASES as f32) as usize;
        let base = at as usize + N - 7;
        let mut out = [0.; 2];
        for (i, k) in self.filter[phase].iter().enumerate() {
            let frame = self.ring[(base + i) & (N - 1)];
            out[0] += k * frame[0];
            out[1] += k * frame[1];
        }
        out
    }
    fn next(&mut self, frame: Stereo) -> Stereo {
        self.ring[self.write] = frame;
        self.write = (self.write + 1) & (N - 1);
        if self.step == 1. {
            return frame;
        }
        if self.index >= HOP {
            self.align();
        }
        let mut output = self.sample(self.read);
        if self.index < CROSS {
            let previous = self.sample(self.old);
            let x = self.index as f32 / CROSS as f32;
            let blend = x * x * (3. - 2. * x);
            for c in 0..2 {
                output[c] = previous[c] + blend * (output[c] - previous[c]);
            }
            self.old = (self.old + self.step) % (N as f32);
        }
        self.index += 1;
        self.read = (self.read + self.step) % (N as f32);
        output
    }
}

// Four damped delay lines connected by an orthogonal mixing matrix. Small
// distinct prime delays avoid a single periodic echo in either channel.
struct Space {
    lines: [Vec<f32>; 4],
    write: usize,
    damp: [f32; 4],
}
impl Default for Space {
    fn default() -> Self {
        Self {
            lines: std::array::from_fn(|_| vec![0.; 4096]),
            write: 0,
            damp: [0.; 4],
        }
    }
}
impl Space {
    fn reset(&mut self) {
        for line in &mut self.lines {
            line.fill(0.);
        }
        self.damp = [0.; 4];
    }
    fn process(&mut self, [l, r]: Stereo, room: u8) -> Stereo {
        let (taps, feedback) = match room {
            0 => ([677, 881, 1031, 1229], 0.60),
            1 => ([1367, 1699, 1999, 2333], 0.74),
            _ => ([2347, 2801, 3217, 3761], 0.82),
        };
        for (i, n) in taps.into_iter().enumerate() {
            let delayed = self.lines[i][(4096 + self.write - n) & 4095];
            self.damp[i] += 0.56 * (delayed - self.damp[i]);
        }
        let [a, b, c, d] = self.damp;
        let sum = (a + b + c + d) * 0.5;
        for (i, input) in [l, r, -r, -l].into_iter().enumerate() {
            let v = input * 0.45 + feedback * (sum - self.damp[i]);
            self.lines[i][self.write] = if v.abs() < 1e-16 { 0. } else { v };
        }
        self.write = (self.write + 1) & 4095;
        [(a - c) * 0.5, (b - d) * 0.5]
    }
}

#[derive(Default)]
pub(crate) struct Engine {
    pitch: Pitch,
    room: Space,
    low: Stereo,
    gain: f32,
    mix: f32,
    epoch: (u64, u64),
    controls: Sound,
}
impl Engine {
    pub fn render(&mut self, block: &mut [f32; 128], s: Sound, epoch: (u64, u64)) {
        let reset = epoch != self.epoch;
        if reset {
            self.pitch.reset();
            self.room.reset();
            self.low = [0.; 2];
            self.epoch = epoch;
        }
        if self.controls != s || reset {
            if !self.controls.active() && s.active() {
                self.pitch.reset();
                self.low = [0.; 2];
            }
            if s.room != self.controls.room || s.wet == 0 {
                self.room.reset();
            }
            self.controls = s;
            self.pitch.tune(s.pitch_step());
            // Up to +10 dB in the low band. The final output limiter follows.
            self.gain = 10f32.powf(s.bass as f32 * 0.005) - 1.;
            self.mix = s.wet as f32 * 0.006;
        }
        if !s.active() {
            return;
        }
        for frame in block.as_chunks_mut::<2>().0 {
            let mut pair =
                self.pitch
                    .next(frame.map(|x| if x.is_finite() { x.clamp(-8., 8.) } else { 0. }));
            for (sample, low) in pair.iter_mut().zip(&mut self.low) {
                *low += 0.01816 * (*sample - *low);
                *sample += *low * self.gain;
            }
            if self.mix > 0. {
                let wet = self.room.process(pair, s.room);
                for i in 0..2 {
                    pair[i] += self.mix * (wet[i] - pair[i] * 0.35);
                }
            }
            *frame = pair;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(s: Sound, hz: f32) -> Vec<f32> {
        let mut engine = Engine::default();
        let mut output = Vec::new();
        let mut n = 0;
        for _ in 0..900 {
            let mut block = [0.; 128];
            for frame in block.as_chunks_mut::<2>().0 {
                let x = if hz == 0. {
                    if n == 0 {
                        0.2
                    } else {
                        0.
                    }
                } else {
                    0.1 * (n as f32 * std::f32::consts::TAU * hz / 48000.).sin()
                };
                *frame = [x, x];
                n += 1;
            }
            engine.render(&mut block, s, (0, 0));
            for [l, r] in block.as_chunks::<2>().0 {
                assert!(l.is_finite() && r.is_finite());
                if s.wet == 0 {
                    assert_eq!(l, r);
                }
                output.push(*l);
            }
        }
        output
    }
    #[test]
    fn pitch_and_speed_are_independent_across_presets() {
        for (rate, semi, keep) in [
            (1., 12, true),
            (1., -12, true),
            (1., 3, true),
            (1., -5, true),
            (1.5, 0, true),
            (0.75, 0, true),
            (0.5, 12, true),
            (2., -12, true),
            (1.25, 0, false),
            (0.85, 0, false),
            (1.15, 0, true),
            (2., 0, true),
        ] {
            let s = Sound {
                rate,
                semitones: semi,
                keep_pitch: keep,
                ..Sound::default()
            };
            let values = run(s, 440.);
            let crossings = values[9600..]
                .windows(2)
                .filter(|pair| pair[0] <= 0. && pair[1] > 0.)
                .count();
            let expected = 440. * 2f32.powf(semi as f32 / 12.) * if keep { 1. } else { rate };
            let measured = crossings as f32 * rate;
            println!("rate={rate}, semitones={semi}, lock={keep} measured={measured:.1} Hz, target={expected:.1} Hz");
            assert!((measured - expected).abs() <= 3.0);
        }
    }
    #[test]
    fn bass_favors_lows_and_rooms_have_distinct_tails() {
        let rms = |samples: Vec<f32>| {
            (samples[9600..].iter().map(|v| v * v).sum::<f32>() / 48000.).sqrt()
        };
        let low = rms(run(
            Sound {
                bass: 100,
                ..Default::default()
            },
            60.,
        ));
        let high = rms(run(
            Sound {
                bass: 100,
                ..Default::default()
            },
            5000.,
        ));
        println!("Bass +100: 60 Hz rms={low:.4}, 5000 Hz rms={high:.4}");
        assert!(low > high * 2.5 && high < 0.075);
        let mut prev = 0;
        for room in 0..=2 {
            let out = run(
                Sound {
                    wet: 80,
                    room,
                    ..Default::default()
                },
                0.,
            );
            let first = out.iter().skip(1).position(|v| v.abs() > 0.001).unwrap() + 1;
            println!("Room {room}, first reflection {first} samples");
            assert!(first > prev && out[first + 100..].iter().any(|x| x.abs() > 0.001));
            prev = first;
        }
        assert!(run(Sound::default(), 0.)[1..].iter().all(|x| *x == 0.));
    }
    #[test]
    fn changing_tracks_and_seeking_clear_echo_and_pitch_history() {
        for epoch in [(1, 0), (0, 1)] {
            let mut engine = Engine::default();
            let s = Sound {
                semitones: 2,
                wet: 90,
                bass: 50,
                ..Default::default()
            };
            for _ in 0..60 {
                engine.render(&mut [0.1; 128], s, (0, 0));
            }
            for _ in 0..110 {
                let mut silent = [0.; 128];
                engine.render(&mut silent, s, epoch);
                assert_eq!(silent, [0.; 128]);
            }
        }
    }
    #[test]
    fn a_remembered_sound_round_trips_without_altering_the_default() {
        let mut profiles = Profiles::default();
        profiles.enter(Some(1234));
        let day = Sound::preset(1);
        profiles.apply(day, false);
        profiles.apply(day, true);
        assert!(profiles.saved());
        let mut read: Profiles =
            serde_json::from_str(&serde_json::to_string(&profiles).unwrap()).unwrap();
        assert_eq!(read.enter(Some(2)), Sound::default());
        assert_eq!(read.enter(Some(1234)), day);
        assert_eq!(read.apply(day, false), Sound::default());
        assert!(!read.saved());
        assert_eq!(read.enter(Some(1234)), Sound::default());
        assert_eq!(
            Sound {
                semitones: -80,
                rate: f32::NAN,
                wet: 150,
                room: 255,
                bass: 200,
                keep_pitch: true
            }
            .checked(),
            Sound {
                semitones: -12,
                rate: 1.,
                wet: 100,
                room: 2,
                bass: 100,
                keep_pitch: true
            }
        );
    }
}
