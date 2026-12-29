//! The HTTP reader and the decoder may block. The device callback never waits
//! for either of them. Keep compressed bytes only for this track's lifetime.
use crate::media::Media;
use rodio::{source::UniformSourceIterator, Source};
use std::{
    io::{self, Read, Seek, SeekFrom},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc, Arc, Condvar, Mutex,
    },
    time::{Duration, Instant},
};
use symphonia::core::io::MediaSource;

pub(crate) const MEDIA_SIZE: std::ops::RangeInclusive<usize> = 1024..=32 * 1024 * 1024;

#[derive(Default)]
struct Bytes {
    data: Vec<u8>,
    failure: Option<String>,
}
struct Cache {
    state: Mutex<Bytes>,
    ready: Condvar,
    len: usize,
    cancel: Arc<AtomicBool>,
    indexed: AtomicBool,
    pending_seeks: AtomicUsize,
}
impl Cache {
    fn receive(&self, mut reader: impl Read) -> Result<(), String> {
        let mut block = [0u8; 16384];
        let mut count = 0;
        while count < self.len {
            if self.cancel.load(Ordering::Relaxed) {
                return Err("İptal edildi".into());
            }
            let size = block.len().min(self.len - count);
            let n = match reader.read(&mut block[..size]) {
                Ok(0) => return Err(format!("Eksik ses verisi · {count}/{}", self.len)),
                Ok(n) => n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => {
                    return Err(format!(
                        "Ses kesildi · {:?} · {count}/{}",
                        e.kind(),
                        self.len
                    ))
                }
            };
            let mut bytes = self.state.lock().unwrap();
            bytes.data.extend_from_slice(&block[..n]);
            count += n;
            if count >= 8 && &bytes.data[4..8] != b"ftyp" {
                return Err("Geçersiz M4A".into());
            }
            drop(bytes);
            self.ready.notify_all();
        }
        Ok(())
    }
    fn stop(&self) {
        self.cancel.store(true, Ordering::Relaxed);
        self.ready.notify_all();
    }
}
struct Input {
    cache: Arc<Cache>,
    pos: usize,
}
impl Read for Input {
    fn read(&mut self, dst: &mut [u8]) -> io::Result<usize> {
        self.read_with_idle_limit(dst, Duration::from_secs(15))
    }
}
impl Input {
    fn read_with_idle_limit(&mut self, dst: &mut [u8], idle: Duration) -> io::Result<usize> {
        if dst.is_empty() || self.pos >= self.cache.len {
            return Ok(0);
        }
        let mut b = self.cache.state.lock().unwrap();
        let mut progress = None;
        loop {
            if self.cache.cancel.load(Ordering::Relaxed) {
                return Err(io::ErrorKind::ConnectionAborted.into());
            }
            // A failed transfer cannot invalidate already buffered audio.
            // Reject a malformed header before opening the decoder, though.
            if b.failure.is_some()
                && (!self.cache.indexed.load(Ordering::Relaxed) || self.pos >= b.data.len())
            {
                return Err(io::ErrorKind::ConnectionAborted.into());
            }
            if self.pos < b.data.len() {
                let n = dst.len().min(b.data.len() - self.pos);
                dst[..n].copy_from_slice(&b.data[self.pos..self.pos + n]);
                self.pos += n;
                return Ok(n);
            }
            // Do not hold a newer backward seek hostage to a forward read
            // waiting on bytes that have not arrived yet.
            if self.cache.pending_seeks.load(Ordering::Acquire) != 0 {
                return Err(io::ErrorKind::ConnectionAborted.into());
            }
            // Count only time spent waiting for this read. Pausing the
            // device and lengthy transfers that keep making progress are OK.
            let (size, since) = progress.get_or_insert_with(|| (b.data.len(), Instant::now()));
            if *size != b.data.len() {
                *size = b.data.len();
                *since = Instant::now();
            }
            let remaining = idle.saturating_sub(since.elapsed());
            if remaining.is_zero() {
                b.failure = Some(
                    crate::both(
                        "Ses aktarımı durdu. Yeniden dene.",
                        "Audio transfer stalled. Try again.",
                    )
                    .into(),
                );
                self.cache.stop();
                return Err(io::ErrorKind::TimedOut.into());
            }
            b = self
                .cache
                .ready
                .wait_timeout(b, remaining.min(Duration::from_millis(200)))
                .unwrap()
                .0;
        }
    }
}
impl Seek for Input {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let offset = match to {
            SeekFrom::Start(n) => n as i128,
            SeekFrom::Current(n) => self.pos as i128 + n as i128,
            SeekFrom::End(n) => self.cache.len as i128 + n as i128,
        };
        if !(0..=self.cache.len as i128).contains(&offset) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        self.pos = offset as usize;
        Ok(offset as u64)
    }
}
impl MediaSource for Input {
    // While opening, let ISO MP4 read a fast-start header incrementally. Once
    // buffered, all earlier byte positions are available for accurate seeks.
    fn is_seekable(&self) -> bool {
        self.cache.indexed.load(Ordering::Relaxed)
            || self.cache.state.lock().unwrap().data.len() == self.cache.len
    }
    fn byte_len(&self) -> Option<u64> {
        Some(self.cache.len as u64)
    }
}
type Block = Vec<f32>;
type SeekJob = (Duration, mpsc::SyncSender<Block>);
const BLOCK: usize = 4096;
const AHEAD: usize = 48;
pub(crate) struct Network {
    cache: Arc<Cache>,
    commands: mpsc::Sender<SeekJob>,
    audio: mpsc::Receiver<Block>,
    block: Block,
    index: usize,
    pub duration: f32,
    peaks: Option<Vec<f32>>,
    pub waiting: bool,
    pub ended: bool,
}
impl Drop for Network {
    fn drop(&mut self) {
        self.cache.stop()
    }
}
impl Network {
    #[cfg(test)]
    pub(crate) fn simulated(duration: f32) -> (Self, mpsc::SyncSender<Vec<f32>>) {
        let (sender, audio) = mpsc::sync_channel(AHEAD);
        let (commands, _) = mpsc::channel();
        let source = Self {
            cache: Arc::new(Cache {
                len: 1,
                cancel: Default::default(),
                indexed: Default::default(),
                pending_seeks: Default::default(),
                state: Default::default(),
                ready: Default::default(),
            }),
            commands,
            audio,
            block: Vec::new(),
            index: 0,
            duration,
            peaks: None,
            waiting: true,
            ended: false,
        };
        (source, sender)
    }

    pub fn start(
        reader: impl Read + Send + 'static,
        len: usize,
        cancel: Arc<AtomicBool>,
    ) -> Result<Self, String> {
        if !MEDIA_SIZE.contains(&len) {
            return Err(crate::both("Geçersiz ses boyutu", "Invalid audio length").into());
        }
        if cancel.load(Ordering::Relaxed) {
            return Err("İptal edildi".into());
        }
        let cache = Arc::new(Cache {
            len,
            cancel,
            indexed: AtomicBool::new(false),
            pending_seeks: Default::default(),
            state: Default::default(),
            ready: Default::default(),
        });
        let input = Input {
            cache: cache.clone(),
            pos: 0,
        };
        let producer = cache.clone();
        std::thread::spawn(move || {
            if let Err(e) = producer.receive(reader) {
                producer.state.lock().unwrap().failure.get_or_insert(e);
                producer.ready.notify_all();
            }
        });
        let media = match Media::open(input) {
            Ok(m) => m,
            Err(e) => {
                cache.stop();
                return Err(cache.state.lock().unwrap().failure.clone().unwrap_or(e));
            }
        };
        cache.indexed.store(true, Ordering::Relaxed);
        let duration = media.total_duration().unwrap().as_secs_f32();
        let mut decoder = UniformSourceIterator::<_, f32>::new(media, 2, 48000);
        let block: Block = decoder.by_ref().take(48000).collect();
        if cache.cancel.load(Ordering::Relaxed) {
            cache.stop();
            return Err(cache
                .state
                .lock()
                .unwrap()
                .failure
                .clone()
                .unwrap_or_else(|| "İptal edildi".into()));
        }
        if block.is_empty() {
            cache.stop();
            return Err(cache
                .state
                .lock()
                .unwrap()
                .failure
                .clone()
                .unwrap_or_else(|| "Boş ses akışı".into()));
        }
        let (commands, jobs) = mpsc::channel::<SeekJob>();
        let (mut sender, audio) = mpsc::sync_channel(AHEAD);
        let worker = cache.clone();
        std::thread::spawn(move || {
            let mut done = false;
            while !worker.cancel.load(Ordering::Relaxed) {
                let job = if done {
                    match jobs.recv() {
                        Ok(job) => Some(job),
                        Err(_) => break,
                    }
                } else {
                    jobs.try_recv().ok()
                };
                if let Some(mut target) = job {
                    // Scrubbing can issue many seeks before the reader catches
                    // up. Only the most recent receiver is still attached.
                    let mut consumed = 1;
                    while let Ok(next) = jobs.try_recv() {
                        target = next;
                        consumed += 1;
                    }
                    worker.pending_seeks.fetch_sub(consumed, Ordering::AcqRel);
                    let (pos, new) = target;
                    sender = new;
                    if decoder.try_seek(pos).is_err() {
                        if worker.pending_seeks.load(Ordering::Acquire) != 0 {
                            done = true;
                            continue;
                        }
                        worker.state.lock().unwrap().failure =
                            Some("Ses konumuna gidilemedi".into());
                        break;
                    }
                }
                let data: Block = decoder.by_ref().take(BLOCK).collect();
                done = data.is_empty();
                // Replacing a receiver interrupts a blocked send on seek.
                if sender.send(data).is_err() {
                    done = true
                }
            }
        });
        Ok(Self {
            cache,
            commands,
            audio,
            block,
            index: 0,
            duration,
            peaks: None,
            waiting: false,
            ended: false,
        })
    }
    pub fn percent(&self) -> usize {
        self.cache.state.lock().unwrap().data.len() * 100 / self.cache.len
    }
    pub fn failure(&self) -> Option<String> {
        self.cache.state.lock().unwrap().failure.clone()
    }
    #[cfg(test)]
    pub fn has_signal(&self) -> bool {
        self.block.iter().any(|x| x.abs() > 0.00001)
    }
    pub fn seek(&mut self, pos: Duration) -> Result<(), String> {
        let (tx, rx) = mpsc::sync_channel(AHEAD);
        self.cache.pending_seeks.fetch_add(1, Ordering::AcqRel);
        if self.commands.send((pos, tx)).is_err() {
            self.cache.pending_seeks.fetch_sub(1, Ordering::AcqRel);
            return Err("Akış kapandı".into());
        }
        self.cache.ready.notify_all();
        self.audio = rx;
        self.block.clear();
        self.index = 0;
        self.ended = false;
        self.waiting = true;
        Ok(())
    }
    pub fn ready(&mut self) -> bool {
        if self.index < self.block.len() || self.ended {
            return true;
        }
        match self.audio.try_recv() {
            Ok(block) => {
                self.block = block;
                self.index = 0;
                self.ended = self.block.is_empty();
            }
            Err(mpsc::TryRecvError::Empty) => {
                self.waiting = true;
                return false;
            }
            Err(mpsc::TryRecvError::Disconnected) => self.ended = true,
        }
        self.waiting = false;
        true
    }
    // Reuse the actual playback samples. No second download or decoder.
    pub fn waveform(&mut self, enabled: bool, bins: &mut Vec<f32>) {
        if !enabled {
            self.peaks = None;
            return;
        }
        let peaks = self.peaks.get_or_insert_with(|| vec![0.; 1024]);
        bins.clone_from(peaks);
    }
    pub fn next(&mut self, pos: u64) -> Option<f32> {
        if !self.ready() || self.ended {
            return None;
        }
        let sample = self.block[self.index];
        self.index += 1;
        if let Some(peaks) = self.peaks.as_mut() {
            let i = (pos as f32 * 1024. / (self.duration * 96000.)) as usize;
            if let Some(peak) = peaks.get_mut(i) {
                *peak = peak.max(sample.abs().min(1.))
            }
        }
        Some(sample)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cache(len: usize) -> Cache {
        Cache {
            len,
            cancel: Default::default(),
            indexed: Default::default(),
            pending_seeks: Default::default(),
            state: Default::default(),
            ready: Default::default(),
        }
    }
    #[test]
    fn invalid_lengths_and_cancelled_starts_do_not_read_the_body() {
        struct Unread;
        impl Read for Unread {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                panic!("invalid input must be rejected before reading")
            }
        }
        for size in [0, 1023, 32 * 1024 * 1024 + 1] {
            assert!(Network::start(Unread, size, Default::default()).is_err());
        }
        assert!(Network::start(Unread, 4096, Arc::new(AtomicBool::new(true))).is_err());
    }

    #[test]
    fn rejects_short_or_unrecognized_media() {
        assert!(cache(12).receive(&b"0000ftyp"[..]).is_err());
        assert!(cache(12).receive(&b"0000html1234"[..]).is_err());
        let cancelled = cache(12);
        cancelled.stop();
        assert!(cancelled.receive(&b"0000ftyp1234"[..]).is_err());
    }
    #[test]
    fn seek_and_cancel_reader() {
        let cache = Arc::new(cache(12));
        cache.receive(&b"0000ftyp1234"[..]).unwrap();
        let mut r = Input {
            cache: cache.clone(),
            pos: 0,
        };
        assert!(r.is_seekable());
        assert!(r.seek(SeekFrom::End(1)).is_err());
        r.seek(SeekFrom::End(-4)).unwrap();
        let mut b = [0; 4];
        r.read_exact(&mut b).unwrap();
        assert_eq!(&b, b"1234");
        r.rewind().unwrap();
        cache.stop();
        assert!(r.read(&mut b).is_err());
    }
    #[test]
    fn new_seek_interrupts_only_unavailable_bytes() {
        let cache = Arc::new(cache(32));
        cache
            .state
            .lock()
            .unwrap()
            .data
            .extend_from_slice(b"0000ftyp");
        cache.pending_seeks.store(1, Ordering::Release);
        let mut input = Input { cache, pos: 28 };
        let mut data = [0; 4];
        assert_eq!(
            input.read(&mut data).unwrap_err().kind(),
            io::ErrorKind::ConnectionAborted
        );
        input.seek(SeekFrom::Start(4)).unwrap();
        input.read_exact(&mut data).unwrap();
        assert_eq!(&data, b"ftyp");
    }

    #[test]
    fn interrupted_transfer_drains_indexed_audio_before_reporting_failure() {
        let cache = Arc::new(cache(20));
        cache.indexed.store(true, Ordering::Relaxed);
        let failure = cache.receive(&b"0000ftyp1234"[..]).unwrap_err();
        cache.state.lock().unwrap().failure = Some(failure);
        let mut input = Input { cache, pos: 8 };
        let mut tail = [0u8; 4];
        input.read_exact(&mut tail).unwrap();
        assert_eq!(&tail, b"1234");
        assert_eq!(
            input.read(&mut tail).unwrap_err().kind(),
            io::ErrorKind::ConnectionAborted
        );
    }

    #[test]
    fn stalled_read_expires_only_after_available_bytes_and_preserves_the_cause() {
        let cache = Arc::new(cache(128));
        cache
            .state
            .lock()
            .unwrap()
            .data
            .extend_from_slice(b"0000ftyp");
        let mut r = Input {
            cache: cache.clone(),
            pos: 0,
        };
        let mut out = [0; 8];
        assert_eq!(r.read_with_idle_limit(&mut out, Duration::ZERO).unwrap(), 8);
        assert_eq!(&out, b"0000ftyp");
        assert_eq!(
            r.read_with_idle_limit(&mut out, Duration::ZERO)
                .unwrap_err()
                .kind(),
            io::ErrorKind::TimedOut
        );
        assert!(cache.cancel.load(Ordering::Relaxed));
        assert!(cache.state.lock().unwrap().failure.is_some());
        assert_eq!(
            r.read(&mut out).unwrap_err().kind(),
            io::ErrorKind::ConnectionAborted
        );
    }

    #[test]
    fn blocked_reader_wakes_on_cancel() {
        let cache = Arc::new(cache(128));
        let mut r = Input {
            cache: cache.clone(),
            pos: 0,
        };
        let h = std::thread::spawn(move || r.read(&mut [0u8; 16]));
        cache.stop();
        assert!(h.join().unwrap().is_err());
    }
}
