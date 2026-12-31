//! The rest of the core: with nothing to draw it goes through the scene no
//! more than a few times a second.
//!
//! One rule for all backends. A wake of the event loop that is not the
//! clock of the frames may have changed something, so it asks each screen
//! for a round: a look for damage, and a frame when there is some. After
//! [`ROUNDS`] rounds without damage in a row a screen rests until the next
//! wake. An animation that changes something, a frame that failed and
//! `CHORA_SLEEP=0` keep the rounds going. The loop wakes once a second for
//! the hang watchdog, which gives rounds too: the frame callbacks of hidden
//! windows and the textures that nothing uses need them, and a change that
//! no wake told shows a second late at most.
//!
//! The rounds that a timer asked for run after all events of their turn of
//! the loop, so that a change that comes with the timer is in the round.

use std::time::{Duration, Instant};

use crate::{
    backend::{Backend, headless, tty, winit},
    hang::BEAT_EVERY,
    output::frame_duration,
    record::SceneClock,
    state::State,
};

use smithay::{
    backend::drm::DrmNode,
    output::Output,
    reexports::{
        calloop::{
            RegistrationToken,
            timer::{TimeoutAction, Timer},
        },
        drm::control::crtc,
    },
};

/// The rounds without damage before a screen rests: two outputs that read
/// a virtual one take turns with it, so one round is not enough.
const ROUNDS: u8 = 3;
/// How old the clock of the animations may be when a transaction starts
/// one: with rounds it is never older.
const STALE: Duration = Duration::from_millis(20);

/// What the rounds of all screens share.
pub struct Rest {
    /// `CHORA_SLEEP=0`: every screen has rounds all the time.
    never: bool,
    /// This turn of the event loop ran a clock of the frames.
    clocked: bool,
    /// The screens whose clock ran in this turn.
    due: Vec<Screen>,
    /// When a wake or a beat gave all screens rounds last.
    woken_at: Instant,
    /// The timer of the end of an animation that changes nothing.
    alarm: Option<RegistrationToken>,
}

impl Rest {
    /// The rest as `CHORA_SLEEP` asks for it.
    pub fn from_env() -> Self {
        Self {
            never: std::env::var("CHORA_SLEEP").is_ok_and(|v| v == "0"),
            clocked: false,
            due: Vec::new(),
            woken_at: Instant::now(),
            alarm: None,
        }
    }
}

/// What a backend renders at once: all outputs of the headless one, the
/// window of winit, or a CRTC.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// All virtual outputs.
    Headless,
    /// The window of winit.
    Winit,
    /// One output of a GPU.
    Tty(DrmNode, crtc::Handle),
}

/// The rounds of one screen.
#[derive(Default)]
pub struct Pace {
    /// The rounds without damage since the last wake or damage.
    quiet: u8,
    /// When the next round may run.
    next: Option<Instant>,
    /// The timer of the next round.
    timer: Option<RegistrationToken>,
    /// Whether a frame is on its way, whose end brings the next round.
    waits: bool,
}

/// How a round of a screen ended.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Round {
    /// A frame is on its way to the screen: its end brings the next round.
    Sent,
    /// It drew, and the next round comes with the clock.
    Drew,
    /// There was no damage.
    Quiet,
    /// It failed, for example while a GPU resets.
    Failed,
}

impl Pace {
    /// Notes the end of a round. Returns whether the clock brings another.
    fn ends(&mut self, round: Round, moves: bool, next: Instant) -> bool {
        self.next = Some(next);
        self.waits = round == Round::Sent;
        self.quiet = if round == Round::Quiet && !moves {
            self.quiet.saturating_add(1)
        } else {
            0
        };
        !self.waits && self.quiet < ROUNDS
    }

    /// Whether no clock and no frame brings a round.
    fn rests(&self) -> bool {
        self.timer.is_none() && !self.waits
    }

    /// The timer of the next round, for its removal with the screen.
    pub fn take_timer(&mut self) -> Option<RegistrationToken> {
        self.timer.take()
    }

    /// Whether a frame is on its way.
    pub fn waits(&self) -> bool {
        self.waits
    }

    /// Notes a frame on its way, or a redraw that the host brings.
    pub fn wait(&mut self) {
        self.waits = true;
    }

    /// Forgets a frame on its way, after a pause of the session took it.
    pub fn forget_frame(&mut self) {
        self.waits = false;
    }
}

impl Screen {
    fn pace(self, state: &mut State) -> Option<&mut Pace> {
        match (self, &mut state.backend) {
            (Self::Headless, Some(Backend::Headless(headless))) => headless.pace(),
            (Self::Winit, Some(Backend::Winit(winit))) => Some(winit.pace()),
            (Self::Tty(node, crtc), Some(Backend::Tty(tty))) => tty.pace(node, crtc),
            _ => None,
        }
    }

    fn round(self, state: &mut State) {
        match self {
            Self::Headless => headless::round(state),
            Self::Winit => winit::round(state),
            Self::Tty(node, crtc) => tty::render(state, node, crtc),
        }
    }
}

/// The screens that can have rounds now.
fn screens(state: &State) -> Vec<Screen> {
    match &state.backend {
        Some(Backend::Headless(headless)) if headless.runs() => vec![Screen::Headless],
        Some(Backend::Winit(_)) => vec![Screen::Winit],
        Some(Backend::Tty(tty)) => tty.screens(),
        _ => Vec::new(),
    }
}

impl State {
    /// Notes that a clock of the frames ran in this turn of the loop, and
    /// asks for a round of its screen at the end of the turn.
    pub fn clocked(&mut self, screen: Screen) {
        self.rest.clocked = true;
        if !self.rest.due.contains(&screen) {
            self.rest.due.push(screen);
        }
    }

    /// Runs the rounds of this turn of the event loop. A turn without a
    /// clock of the frames wakes the screens instead. Before the last
    /// screen rests, all others look once more: a change that came with its
    /// clock woke none of them. While something moves no screen rests, and
    /// the clock of one screen never keeps the others from the beat.
    pub fn run_rounds(&mut self) {
        if !std::mem::take(&mut self.rest.clocked) {
            self.wake_screens();
            return;
        }
        let due = std::mem::take(&mut self.rest.due);
        for screen in &due {
            screen.round(self);
        }
        if self.scene.moves() || self.rest.woken_at.elapsed() >= BEAT_EVERY {
            self.wake_screens();
        }
        let mut others = screens(self);
        let rest = |screen: &Screen, state: &mut Self| screen.pace(state).is_none_or(|p| p.rests());
        if !others.iter().all(|screen| rest(screen, self)) {
            return;
        }
        others.retain(|screen| !due.contains(screen));
        for screen in others {
            screen.round(self);
        }
        self.set_alarm();
    }

    /// Something may have changed: each screen gets its rounds.
    pub fn wake_screens(&mut self) {
        self.rest.woken_at = Instant::now();
        for screen in screens(self) {
            let Some(pace) = screen.pace(self) else {
                continue;
            };
            pace.quiet = 0;
            if pace.rests() {
                self.start_clock(screen);
            }
        }
    }

    /// Notes the end of a round of a screen, and starts the clock of the
    /// next one unless the screen rests.
    pub fn round_ended(&mut self, screen: Screen, output: &Output, round: Round) {
        let moves = self.rest.never || self.scene.moves();
        let next = Instant::now() + frame_duration(output);
        let goes_on = screen
            .pace(self)
            .is_some_and(|pace| pace.ends(round, moves, next));
        if goes_on {
            self.start_clock(screen);
        } else if round == Round::Quiet {
            self.watchdog.rested(&output.name(), self.time.now());
        }
    }

    /// Starts the clock of the next round of a screen, in place of an
    /// earlier one.
    fn start_clock(&mut self, screen: Screen) {
        let now = Instant::now();
        let next = screen.pace(self).and_then(|p| p.next).unwrap_or(now);
        let timer = Timer::from_deadline(next.max(now));
        let started = self.loop_handle.insert_source(timer, move |_, (), state| {
            if let Some(pace) = screen.pace(state) {
                pace.timer = None;
            }
            if screen == Screen::Winit {
                winit::ask(state);
                state.rest.clocked = true;
            } else {
                state.clocked(screen);
            }
            TimeoutAction::Drop
        });
        let token = started
            .inspect_err(|err| tracing::warn!(?err, "no timer for the next frame"))
            .ok();
        let old = screen
            .pace(self)
            .and_then(|pace| std::mem::replace(&mut pace.timer, token));
        if let Some(old) = old {
            self.loop_handle.remove(old);
        }
    }

    /// Wakes the loop at the end of the first animation that changes
    /// nothing: plugins wait with them. It counts as a clock with no screen
    /// of its own, so each screen looks once. A clock of the scene that
    /// stands still never comes to the end.
    fn set_alarm(&mut self) {
        if let Some(old) = self.rest.alarm.take() {
            self.loop_handle.remove(old);
        }
        let runs = self.recording.is_none() && self.scene_clock == SceneClock::Running;
        let Some(ms) = self.scene.next_end().filter(|_| runs) else {
            return;
        };
        let end = self.animated_at + Duration::from_secs_f64(ms.max(0.0) / 1000.0);
        let timer = Timer::from_deadline(end);
        let started = self.loop_handle.insert_source(timer, |_, (), state| {
            state.rest.alarm = None;
            state.rest.clocked = true;
            TimeoutAction::Drop
        });
        self.rest.alarm = started.ok();
    }

    /// Brings the clock of the animations to now, before a transaction
    /// starts one and before the clock of the scene stops or runs again:
    /// after a rest they would lose or gain the time since the last wake.
    pub fn catch_up_animations(&mut self) {
        if self.animated_at.elapsed() >= STALE {
            self.advance_animations();
        }
    }
}

#[cfg(test)]
mod tests;
