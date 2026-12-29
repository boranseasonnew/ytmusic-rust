//! Isolated child-window tests. No requests to YouTube, account data or media.
use super::*;

const PAGE: &str = "<!doctype html><title>Prism child check</title><body style='background:#141420;color:white'>Prism QA</body>";
// A single low-level tone. It stops on its own even if the harness fails.
const TONE: &str = r#"<!doctype html><title>Prism child check</title>
<body style="background:#141420;color:white">Prism QA
<script>
const ctx = new AudioContext(), signal = ctx.createOscillator(), level = ctx.createGain();
signal.frequency.value = 373;
level.gain.value = 0.004;
signal.connect(level).connect(ctx.destination);
signal.onended = () => ctx.close();
ctx.resume().then(() => {
    signal.start();
    signal.stop(ctx.currentTime + 1.8);
});
</script></body>"#;
#[derive(Clone, Copy, PartialEq)]
enum Step {
    Resize,
    Restore,
    Listen,
    Muted,
    Unmuted,
    Ended,
}
pub(super) struct Check {
    pub(super) title: Rc<Cell<bool>>,
    started: Instant,
    tone: bool,
    step: Step,
}
impl Check {
    pub(super) fn new() -> Self {
        Self {
            title: Rc::new(Cell::new(false)),
            started: Instant::now(),
            tone: std::env::args_os().any(|v| v == "--verify-embedded-audio"),
            step: Step::Resize,
        }
    }
    pub(super) fn html(&self) -> &'static str {
        if self.tone {
            TONE
        } else {
            PAGE
        }
    }
}

impl Pane {
    pub(super) fn verify(
        &mut self,
        ctx: &Context,
        audio: Option<Audio>,
        failed: bool,
    ) -> Result<bool, i32> {
        if failed {
            return Err(42);
        }
        let check = self.test.as_ref().ok_or(41)?;
        if ctx.input(|i| i.viewport().close_requested()) {
            return Err(46);
        }
        match self.state.get() {
            Load::Failed => return Err(47),
            Load::SignIn | Load::Back => return Err(48),
            _ => {}
        }
        if check.started.elapsed() >= CHECK_TIMEOUT {
            return Err(match check.step {
                Step::Resize if self.visible && !check.title.get() => 49,
                Step::Resize | Step::Restore => 43,
                Step::Listen => 44,
                Step::Muted => 50,
                Step::Unmuted => 51,
                Step::Ended => 52,
            });
        }
        if !self.visible || !check.title.get() {
            return Ok(false);
        }
        if self.view.bounds().ok() != Some(bounds(self.size)) {
            return Err(42);
        }
        let step = match check.step {
            Step::Resize => {
                let [w, h, y] = self.size;
                if !self.resize([w.saturating_sub(32).max(1), h.saturating_sub(24).max(1), y])
                    || self.view.bounds().ok() != Some(bounds(self.size))
                {
                    return Err(42);
                }
                Step::Restore
            }
            Step::Restore if !check.tone => return Ok(true),
            Step::Restore => Step::Listen,
            Step::Listen
                if audio
                    == Some(Audio {
                        playing: true,
                        muted: false,
                    }) =>
            {
                if !self.set_mute(true) {
                    return Err(44);
                }
                Step::Muted
            }
            Step::Muted if audio.is_some_and(|a| a.muted) => {
                if !self.set_mute(false) {
                    return Err(44);
                }
                Step::Unmuted
            }
            Step::Unmuted
                if audio
                    == Some(Audio {
                        playing: true,
                        muted: false,
                    }) =>
            {
                Step::Ended
            }
            Step::Ended
                if audio
                    == Some(Audio {
                        playing: false,
                        muted: false,
                    }) =>
            {
                return Ok(true)
            }
            _ => return Ok(false),
        };
        self.test.as_mut().ok_or(41)?.step = step;
        Ok(false)
    }
}
