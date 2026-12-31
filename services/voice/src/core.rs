//! The core: one thread reads all inputs from one channel and answers
//! with effects (docs/voice.md sections 2 to 4). `Core::handle` does no
//! IO, so the tests drive it directly.

use std::{
    collections::{BTreeMap, VecDeque},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::Sender,
    },
    time::{Duration, Instant},
};

use crate::{
    agents,
    asr::Transcript,
    chat, coder,
    config::{Config, Listen},
    earcon::Earcon,
    gate::{self, BargeIn, ECHO_WINDOW, FRAME_MS, Frame, Gate},
    scene_clock::Step,
    speech::Control,
    words::{self, Word},
};
use chora_kit::ask::show_key;

use serde::Serialize;
use serde_json::{Value, json};
use tokio::sync::oneshot;

mod confirm;
mod frames;
mod lock;

/// The states of docs/voice.md section 3.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Sleeping,
    Listening,
    Recording,
    Transcribing,
    Thinking,
    Tool,
    Confirming,
    Speaking,
    /// Listening while a coding task runs.
    Working,
}

impl State {
    /// The state of an agent in `mc agent.set`.
    pub fn agent(self) -> &'static str {
        match self {
            Self::Sleeping => "asleep",
            Self::Listening | Self::Recording | Self::Working => "listening",
            Self::Transcribing | Self::Thinking => "thinking",
            Self::Tool => "working",
            Self::Confirming => "question",
            Self::Speaking => "speaking",
        }
    }
}

/// A method call of another client.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Call {
    State,
    Cancel,
    Sleep,
    Wake,
    Mute {
        mic: Option<bool>,
        speaker: Option<bool>,
    },
    /// The answer to a confirmation: yes or no.
    Confirm(bool),
    /// The push-to-talk key of another client: down or up.
    Talk(bool),
}

/// What the reply of a turn tells the core.
#[derive(Debug)]
pub enum Reply {
    Chat(chat::Event),
    /// Sound went to the player: it plays from `at`.
    Played {
        at: Instant,
        pcm: Vec<i16>,
    },
    /// A sentence plays from `at` for `len`.
    Said {
        text: String,
        at: Instant,
        len: Duration,
    },
    /// A sentence without sound, for the screen from `at` on.
    Unsaid {
        text: String,
        at: Instant,
    },
    /// The reply ended, also its sound.
    Done(String),
    /// The TTS failed for a sentence.
    Failed,
}

/// An input of the core.
pub enum Input {
    Frame(Frame),
    /// The capture command ended or failed.
    MicDown,
    PttDown,
    PttUp,
    /// A method call; the core sends the state record to the channel.
    Call(Call, Sender<Value>),
    Settings(Box<Config>),
    /// The runtime gave up on chora.
    ChoraGone,
    /// The ASR answered for an utterance: the final text of a finished
    /// one, or an interim text of the one in progress.
    Transcript {
        turn: u64,
        interim: bool,
        result: Result<Transcript, String>,
    },
    /// The reply with this number.
    Reply(u64, Reply),
    /// The coding task.
    Code(coder::Event),
    /// An ACP agent.
    Agent(agents::Event),
    /// The LLM read the prompt after the start: the agent says
    /// `phrases.ready`.
    Ready,
    /// A signal: the agent stops its sub-agents and exits.
    Quit,
    /// The method `agent`: a tool of the ACP agents and its arguments;
    /// the text of its answer goes to the channel.
    AgentCall(String, Value, Sender<Value>),
    /// Whether a plugin that shows the state claimed the indicator.
    Claimed(bool),
    /// A step of a recording: an open question waits as much longer as it
    /// held the scene, and while the scene stands (`scene_clock`).
    Step(Step),
    /// A key of `confirm_keys`: yes or no.
    ConfirmKey(bool),
    /// A button of a HUD that claimed the indicator (`confirm.answer`):
    /// yes or no to the question `id`. Whether `id` was the open question
    /// goes to the channel.
    ConfirmButton {
        id: u64,
        yes: bool,
        open: Sender<bool>,
    },
    /// The only screen of the question `id`, the own HUD, cannot show
    /// it whole: a no (review secfix c r1, 2).
    Unshowable(u64),
    /// Whether the session is locked: the agent is deaf and idle then.
    Locked(bool),
}

/// What the core asks the other actors to do.
#[derive(Debug, PartialEq)]
pub enum Effect {
    Earcon(Earcon),
    /// A gate event for the recording, such as `onset`.
    Mark(&'static str),
    /// The utterance so far, every `asr_interim_ms`, for an interim
    /// transcript.
    Interim {
        turn: u64,
        pcm: Vec<i16>,
    },
    /// A finished utterance for the ASR.
    Utterance {
        turn: u64,
        pcm: Vec<i16>,
        speech_ms: u32,
        end_wait_ms: u32,
        awake: bool,
    },
    /// Starts reply `reply` to a text; `ended` is the end of the speech.
    /// With `say`, the reply is the text itself, without the LLM: the
    /// result of a coding task.
    Ask {
        reply: u64,
        text: String,
        speak: bool,
        ended: Instant,
        say: bool,
        /// The voice of a sub-agent, else that of the settings.
        voice: Option<String>,
    },
    /// Stops the reply in progress and its sound; the words that played
    /// go into its note in the history.
    Stop(String),
    /// A text of the user for the next LLM round of the reply in
    /// progress.
    Inject(String),
    /// Pauses or resumes the speech of the reply: a barge-in.
    Speech(Control),
    /// Stops the coding task.
    StopCode,
    /// A prompt for a sub-agent, said to it by name.
    AgentPrompt {
        name: String,
        text: String,
    },
    /// Cancels the request of a sub-agent.
    AgentCancel(String),
    /// A sentence for the HUD: it plays from `at` for `len`.
    Say {
        text: String,
        at: Instant,
        len: Duration,
    },
    /// A sentence for the HUD that nobody hears: it stands from `at` for
    /// `len`, to be read.
    Read {
        text: String,
        at: Instant,
        len: Duration,
    },
    /// A question waits: its spoken prompt and the full command or
    /// value, for the screen (`voice.confirm`); `physical` when only a
    /// key of `confirm_keys` answers it.
    Confirm {
        id: u64,
        prompt: String,
        detail: String,
        physical: bool,
        /// The helper that asks, for the title of the card.
        name: Option<String>,
    },
    /// The question `id` got its answer or timed out.
    ConfirmDone(u64),
    Exit,
}

/// The mute switches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Muted {
    pub mic: bool,
    pub speaker: bool,
}

/// An utterance whose final text waits.
struct Pending {
    turn: u64,
    speech_ms: u32,
    /// Awake or by the key: the text is a request, not only a wake word.
    heard: bool,
    /// When the speech started.
    onset: Instant,
}

/// The push-to-talk key.
#[derive(Default)]
struct Key {
    down: bool,
    /// Down during the utterance in progress.
    used: bool,
}

/// A pause of the reply's sound up to this long, while the TTS catches
/// up between sentences, still counts as speaking.
const SOUND_GAP: Duration = Duration::from_millis(1500);

/// After the question of a confirmation, only the echo of its end: then
/// the speech gate hears a short yes (live 2026-10-31: a quick "Ja" fell
/// into `SOUND_GAP`, where only the barge-in gate listens, and was lost).
const ECHO_TAIL: Duration = Duration::from_millis(250);

/// A question of the reply that is not yet said waits at most this long
/// besides `confirm_timeout_ms`, for example when its TTS fails.
const UNSPOKEN: Duration = Duration::from_secs(30);

/// A key of `confirm_keys` answers a question only after it showed
/// this long: an earlier press was meant for the question before, which
/// a sub-agent can replace at any time.
const KEY_DELAY: Duration = Duration::from_secs(1);
/// How long a question shows before a button answers it: a click
/// sooner was meant for what showed before (sh-26).
const BUTTON_DELAY: Duration = Duration::from_millis(400);

/// How long the HUD shows a heard text.
const HEARD_LEN: Duration = Duration::from_secs(3);
/// The time to read a sentence that has no sound: at least `READ_LEN`, and
/// `READ_CHAR` for each character, about the pace of speech.
const READ_LEN: Duration = Duration::from_millis(1500);
const READ_CHAR: Duration = Duration::from_millis(60);

fn reading(text: &str) -> Duration {
    let chars = u32::try_from(text.chars().count()).unwrap_or(u32::MAX);
    READ_CHAR.saturating_mul(chars).max(READ_LEN)
}

/// Words that played within this time count for the echo filter.
const ECHO_MEMORY: Duration = Duration::from_secs(3);
/// The most texts that wait to be said: a flood of a looping sub-agent
/// drops the oldest.
const NOTES: usize = 8;

/// ponytail: the flags of the state machine; one state enum if they grow.
#[expect(
    clippy::struct_excessive_bools,
    reason = "the core keeps several independent flags"
)]
pub struct Core {
    config: Config,
    gate: Gate,
    barge: BargeIn,
    state: State,
    since: Instant,
    seq: u64,
    awake: bool,
    /// The session is locked: nobody who speaks is the person.
    locked: bool,
    /// The last utterance before the lock: its text counts no more.
    dropped: Option<u64>,
    muted: Muted,
    key: Key,
    /// The number of the last utterance.
    turn: u64,
    last_transcript: String,
    last_reply: String,
    /// The number of the last reply.
    replies: u64,
    /// The reply that runs.
    asking: Option<u64>,
    /// The text of the reply that runs or ran last.
    request: String,
    /// What the reply does when it neither speaks nor asks: thinking or
    /// a tool.
    doing: State,
    /// The answer of the confirmation that waits, and the unclear
    /// answers so far.
    confirm: Option<oneshot::Sender<Option<bool>>>,
    /// Set before a yes with an always word to the confirmation.
    confirm_always: Arc<AtomicBool>,
    /// Only a key of `confirm_keys` answers the confirmation of the
    /// reply: a voice, a client and an injected text cannot.
    physical: bool,
    unclear: u32,
    /// The question of the confirmation, and until when it waits:
    /// `confirm_timeout_ms` from the end of its sound.
    confirm_prompt: String,
    /// The prompt of a question that ended: its speech stops.
    cancel_prompt: Option<String>,
    confirm_until: Instant,
    /// The last step of a recording.
    scene: Step,
    /// When the question of the confirmation that waits started to play:
    /// only speech from then on answers it.
    confirm_from: Option<Instant>,
    /// When the speech of the utterance in progress started.
    onset: Instant,
    /// The utterances whose final text waits.
    pending: Vec<Pending>,
    /// A barge-in paused the speech.
    paused: bool,
    /// The level of each played frame, by its time.
    levels: VecDeque<(Instant, f64)>,
    /// When the played sound of the reply ends; none before its first
    /// sound.
    sound_end: Option<Instant>,
    /// When the person has read the sentences without sound.
    read_until: Option<Instant>,
    /// The sentences that played, with the end of their sound.
    said: VecDeque<(Instant, String)>,
    /// The words of the reply that played.
    played: String,
    /// Texts that came while a reply ran; they start the next one.
    queue: Vec<String>,
    /// The end of the last utterance.
    ended: Instant,
    /// Frames since the onset of the utterance in progress.
    recorded: u32,
    /// The mic failed; the error earcon sounds once until it works again.
    mic_down: bool,
    /// The coding task: its text, its state for chora-mc (`working`,
    /// `done` or `blocked`; empty before the first task) and its last
    /// step or result.
    code: (String, &'static str, String),
    /// Texts to say when the agent listens: the coding results, the
    /// spoken errors, and the words and questions of the sub-agents.
    notes: VecDeque<Note>,
    /// The reply in which the TTS failed; the error earcon sounded.
    tts_failed: Option<u64>,
    /// The ACP agents by name: the parameters of `mc agent.set`.
    subs: BTreeMap<String, Value>,
    /// The names of `subs` in the order of their latest reports, the
    /// latest last.
    reported: Vec<String>,
    /// The question of a sub-agent that waits for yes or no, and until
    /// when: `agent_permission_s` from when it is spoken.
    sub_confirm: Option<(String, oneshot::Sender<bool>)>,
    sub_until: Instant,
    /// Only a key answers the question of the sub-agent. A question of
    /// the reply does not change it.
    sub_physical: bool,
    /// The id of the card of the sub-agent question that waits, which a
    /// newer card may have replaced on the screen.
    sub_shown: Option<u64>,
    /// The questions so far, the one on the screen, and since when it
    /// shows.
    confirms: u64,
    shown: Option<u64>,
    shown_at: Instant,
}

/// A text to say when the agent listens.
struct Note {
    text: String,
    /// The voice of a sub-agent.
    voice: Option<String>,
    /// A question of a sub-agent: its name and the answer.
    ask: Option<(String, oneshot::Sender<bool>)>,
    /// What the screen shows of a question of a sub-agent.
    detail: String,
    /// The question takes only a key or a button, as a security question.
    physical: bool,
}

impl From<String> for Note {
    fn from(text: String) -> Self {
        Self {
            text,
            voice: None,
            ask: None,
            detail: String::new(),
            physical: false,
        }
    }
}

impl Core {
    /// The agent starts awake.
    pub fn new(config: Config) -> Self {
        let now = Instant::now();
        Self {
            gate: Gate::new(&config),
            barge: BargeIn::new(&config),
            config,
            state: State::Listening,
            since: now,
            seq: 0,
            awake: true,
            locked: false,
            dropped: None,
            muted: Muted::default(),
            key: Key::default(),
            turn: 0,
            last_transcript: String::new(),
            last_reply: String::new(),
            replies: 0,
            asking: None,
            request: String::new(),
            doing: State::Thinking,
            confirm: None,
            confirm_always: Arc::default(),
            physical: false,
            unclear: 0,
            confirm_prompt: String::new(),
            cancel_prompt: None,
            confirm_until: now,
            scene: Step::default(),
            confirm_from: None,
            onset: now,
            pending: Vec::new(),
            paused: false,
            levels: VecDeque::new(),
            sound_end: None,
            read_until: None,
            said: VecDeque::new(),
            played: String::new(),
            queue: Vec::new(),
            ended: now,
            recorded: 0,
            mic_down: false,
            code: (String::new(), "", String::new()),
            notes: VecDeque::new(),
            tts_failed: None,
            subs: BTreeMap::new(),
            reported: Vec::new(),
            sub_confirm: None,
            sub_until: now,
            sub_physical: false,
            sub_shown: None,
            confirms: 0,
            shown: None,
            shown_at: now,
        }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn state(&self) -> State {
        self.state
    }

    /// Whether the mic is muted, by the person or by the lock.
    pub fn mic_off(&self) -> bool {
        self.muted.mic || self.locked
    }

    /// The state for the indicator: with a muted mic an agent that would
    /// listen rests as one that sleeps.
    pub fn indicated(&self) -> State {
        if self.muted.mic && self.state == State::Listening {
            State::Sleeping
        } else {
            self.state
        }
    }

    /// The data of `voice.state`: the state, the request, the last reply
    /// and the mute switches.
    pub fn agent(&self) -> Value {
        json!({
            "state": self.state.agent(),
            "task": self.request,
            "said": self.last_reply,
            "muted": self.muted,
        })
    }

    /// The parameters of `mc agent.set` for the coding task as the
    /// sub-agent `coder`; none before the first task.
    pub fn coder(&self) -> Option<Value> {
        let (task, state, said) = &self.code;
        (!state.is_empty())
            .then(|| json!({"name": "coder", "state": state, "task": task, "said": said}))
    }

    /// The state record of `voice.state` (docs/voice.md section 10).
    pub fn record(&self) -> Value {
        json!({
            "state": self.state,
            "since_ms": u64::try_from(self.since.elapsed().as_millis()).unwrap_or(u64::MAX),
            "seq": self.seq,
            "awake": self.awake,
            "listen": self.config.listen,
            "locked": self.locked,
            "muted": self.muted,
            "turn": self.turn,
            "last_transcript": self.last_transcript,
            "last_reply": self.last_reply,
            "queued": self.queue.len(),
            "coder": self.coder(),
            "agents": self.reported.iter().filter_map(|name| self.subs.get(name)).collect::<Vec<_>>(),
            "health": crate::health::record(),
        })
    }

    fn set(&mut self, state: State) {
        if state != self.state {
            self.state = state;
            self.since = Instant::now();
            self.seq += 1;
        }
    }

    /// The state from what goes on: an utterance first, then its text,
    /// then the reply.
    fn refresh(&mut self) {
        self.expire();
        let working =
            self.code.1 == "working" || self.subs.values().any(|s| s["state"] == "working");
        let state = if self.locked {
            State::Sleeping
        } else if self.gate.pcm().is_some() {
            State::Recording
        } else if self.pending.iter().any(|p| p.heard) {
            State::Transcribing
        } else if self.asking.is_some() {
            if self.confirm.is_some() {
                State::Confirming
            } else if self.paused || self.sounding(Instant::now()) {
                State::Speaking
            } else {
                self.doing
            }
        } else if self.sub_confirm.is_some() {
            State::Confirming
        } else if self.awake && working {
            State::Working
        } else if self.awake {
            State::Listening
        } else {
            State::Sleeping
        };
        self.set(state);
    }

    /// Drops the questions that waited too long: a no.
    /// A question of a sub-agent that timed out is gone: a no. While the
    /// agent sleeps, it waits for its person without an end.
    /// A question of the reply without an answer in time: the dropped
    /// answer tells the LLM so. Speech that started in time still
    /// answers while it records or waits for its text.
    /// It also started after the question did: an older text, still
    /// in the ASR, answers nothing and keeps nothing open.
    /// No time goes by for a question while a recording holds the scene.
    fn expire(&mut self) {
        let now = self.scene.scene(Instant::now());
        let late = self.awake && !self.locked && now >= self.sub_until;
        if (self.sub_confirm.as_ref()).is_some_and(|(_, a)| late || a.is_closed()) {
            self.sub_confirm = None;
        }
        let until = self.confirm_until;
        let from = self.confirm_from;
        let in_time = |onset: Instant| from.is_some_and(|f| onset >= f) && onset <= until;
        let in_time = (self.gate.pcm().is_some() && in_time(self.onset))
            || self.pending.iter().any(|p| in_time(p.onset));
        if self.confirm.is_some() && now >= until && !in_time {
            crate::log::info("confirm: no answer in time");
            self.confirm = None;
            self.cancel_prompt = Some(self.confirm_prompt.clone());
            self.doing = State::Thinking;
        }
    }

    fn earcon(&self, kind: Earcon) -> Option<Effect> {
        (self.config.earcons && !self.muted.speaker).then_some(Effect::Earcon(kind))
    }

    /// The cut utterance is gone with the mic.
    /// The caller may have gone after its timeout.
    /// The loop of the agent takes them before.
    /// A barge-in that came to nothing: the speech goes on.
    /// The question that ended is not read on: not its sound, not
    /// its sentence in the queue.
    /// A muted speaker never queued the sentence; a Cancel would wait
    /// in the player and skip the same question later (review rc3
    /// round 4, 2.6).
    pub fn handle(&mut self, input: Input) -> Vec<Effect> {
        let mut effects = match input {
            Input::Locked(locked) => self.lock(locked),
            input if self.locked && Self::wants_person(&input) => Vec::new(),
            Input::Frame(frame) => {
                self.mic_down = false;
                self.frame(&frame)
            }
            Input::MicDown if self.mic_down => Vec::new(),
            Input::MicDown => {
                self.mic_down = true;
                self.gate.reset();
                self.earcon(Earcon::Error).into_iter().collect()
            }
            Input::PttDown => self.key(true),
            Input::ConfirmKey(yes) => self.confirm_key(yes),
            Input::ConfirmButton { id, yes, open } => self.confirm_button(id, yes, &open),
            Input::Unshowable(id) => self.unshowable(id),
            Input::PttUp => self.key(false),
            Input::Call(call, reply) => {
                let effects = self.call(call);
                self.refresh();
                let _ = reply.send(self.record());
                effects
            }
            Input::Settings(config) => {
                self.gate.configure(&config);
                self.barge.configure(&config);
                self.config = *config;
                Vec::new()
            }
            Input::ChoraGone => vec![Effect::Exit],
            Input::Transcript {
                turn,
                interim,
                result,
            } => self.transcript(turn, interim, result),
            Input::Reply(reply, event) => self.reply(reply, event),
            Input::Code(event) => self.code(event),
            Input::Agent(event) => self.sub(event),
            Input::Ready => self.ready(),
            Input::Step(step) => self.step(step),
            Input::Quit | Input::AgentCall(..) | Input::Claimed(_) => Vec::new(),
        };
        if self.paused && self.gate.pcm().is_none() && self.pending.is_empty() {
            self.paused = false;
            effects.push(Effect::Speech(Control::Resume { skip: false }));
        }
        self.refresh();
        if let Some(prompt) = self.cancel_prompt.take().filter(|_| !self.muted.speaker) {
            effects.insert(0, Effect::Speech(Control::Cancel(prompt)));
        }
        effects.extend(self.say_note());
        if let Some(id) = self.shown.filter(|_| !self.confirming()) {
            self.shown = None;
            effects.push(Effect::ConfirmDone(id));
        }
        effects
    }

    /// Says the next note when the agent listens: a coding result waits,
    /// so it cuts no speech of the user.
    /// The question waits from when it is spoken. While the agent sleeps, a
    /// question shows without a word: the screen names its keys.
    fn say_note(&mut self) -> Vec<Effect> {
        let mut effects = Vec::new();
        if self.locked {
            return effects;
        }
        let asleep = self.state == State::Sleeping;
        if (asleep || matches!(self.state, State::Listening | State::Working))
            && let Some(note) = self.next_note(asleep)
        {
            let keys = &self.config.confirm_keys;
            let spoken = if note.physical {
                let line = (self.config.phrases.agent_keys)
                    .replace("{yes}", &show_key(&keys.yes))
                    .replace("{no}", &show_key(&keys.no));
                format!("{} {line}", note.text)
            } else {
                note.text.clone()
            };
            if !asleep {
                let mut ask = self.ask(spoken, true);
                if let Some(Effect::Ask { voice, .. }) = ask.first_mut() {
                    *voice = note.voice;
                }
                effects.extend(ask);
            }
            if note.ask.is_some() {
                self.confirm_from = Some(Instant::now());
                let name = note.ask.as_ref().map(|(name, _)| agents::title(name));
                effects.extend(self.show((note.text, note.detail), note.physical, name));
                self.sub_shown = self.shown;
            }
            self.sub_physical = note.physical;
            self.sub_confirm = note.ask;
            self.sub_until = self.permission_until();
            self.unclear = 0;
            self.refresh();
        }
        effects
    }

    /// When a question of a sub-agent that waits from now on ends.
    fn permission_until(&self) -> Instant {
        Instant::now() + Duration::from_secs(self.config.agent_permission_s.into())
    }

    /// Shows a new question on the screen, after the end of the one
    /// before.
    fn show(
        &mut self,
        (prompt, detail): (String, String),
        physical: bool,
        name: Option<String>,
    ) -> Vec<Effect> {
        let mut effects: Vec<Effect> = self
            .shown
            .take()
            .map(Effect::ConfirmDone)
            .into_iter()
            .collect();
        self.confirms += 1;
        self.shown = Some(self.confirms);
        self.shown_at = Instant::now();
        effects.push(Effect::Confirm {
            id: self.confirms,
            prompt,
            detail,
            physical,
            name,
        });
        effects
    }

    /// A text to say when the agent listens. A question replaces the
    /// questions of the same sub-agent that wait, which are a no.
    fn note(&mut self, note: Note) {
        if let Some((name, _)) = &note.ask {
            (self.notes).retain(|n| n.ask.as_ref().is_none_or(|(other, _)| other != name));
        }
        self.notes.push_back(note);
        while self.notes.len() > NOTES {
            self.notes.pop_front();
        }
    }

    /// Says `phrases.ready` when the agent listens.
    fn ready(&mut self) -> Vec<Effect> {
        if !self.config.phrases.ready.is_empty() {
            self.note(self.config.phrases.ready.clone().into());
        }
        Vec::new()
    }

    /// The next text to say, or the next question alone; a question that
    /// its agent dropped, for example after a cancel, is gone.
    fn next_note(&mut self, question: bool) -> Option<Note> {
        let closed = |n: &Note| n.ask.as_ref().is_some_and(|(_, a)| a.is_closed());
        self.notes.retain(|note| !closed(note));
        let wanted = |n: &Note| !question || n.ask.is_some();
        let at = self.notes.iter().position(wanted)?;
        self.notes.remove(at)
    }

    /// The sub-agents by name, for the HUD.
    pub fn subs(&self) -> &BTreeMap<String, Value> {
        &self.subs
    }

    fn sub(&mut self, event: agents::Event) -> Vec<Effect> {
        match event {
            agents::Event::State(record) => {
                let name = record["name"].as_str().unwrap_or_default().to_owned();
                self.reported.retain(|kept| *kept != name);
                self.reported.push(name.clone());
                self.subs.insert(name, record);
            }
            agents::Event::Gone(name) => {
                self.subs.remove(&name);
                self.reported.retain(|kept| *kept != name);
                if self.sub_confirm.as_ref().is_some_and(|(n, _)| *n == name) {
                    self.sub_confirm = None;
                }
            }
            agents::Event::Said { voice, text } => self.note(Note {
                text,
                voice: Some(voice),
                ask: None,
                detail: String::new(),
                physical: false,
            }),
            agents::Event::Ask {
                name,
                voice,
                prompt,
                detail,
                physical,
                answer,
            } => self.note(Note {
                text: prompt,
                detail,
                voice: Some(voice),
                ask: Some((name, answer)),
                physical,
            }),
        }
        self.seq += 1;
        Vec::new()
    }

    /// An utterance that starts with the name of a sub-agent goes to it
    /// without the LLM: a cancel word cancels its request, yes or no
    /// answers its question, else the rest is its prompt.
    fn address(&mut self, name: String, rest: String) -> Vec<Effect> {
        let asks = self.sub_confirm.as_ref().is_some_and(|(n, _)| *n == name);
        crate::log::debug(&format!("to {name}: chars={}", rest.chars().count()));
        match words::matches(&self.config, &rest, 0, asks) {
            Some(Word::Cancel | Word::CodeCancel) => std::iter::once(Effect::AgentCancel(name))
                .chain(self.earcon(Earcon::Cancel))
                .collect(),
            Some(Word::Always) => self.always(),
            Some(yes @ (Word::Yes | Word::No)) => self.yes_no(yes == Word::Yes),
            _ if rest.is_empty() => Vec::new(),
            _ => vec![Effect::AgentPrompt { name, text: rest }],
        }
    }

    fn code(&mut self, event: coder::Event) -> Vec<Effect> {
        match event {
            coder::Event::Started(task) => self.code = (task, "working", String::new()),
            coder::Event::Step(step) => self.code.2 = step,
            coder::Event::Done { ok, said } => {
                self.code.1 = if ok { "done" } else { "blocked" };
                self.code.2.clone_from(&said);
                self.note(said.into());
            }
        }
        self.seq += 1;
        Vec::new()
    }

    /// The push-to-talk key: down stops a reply and records.
    fn key(&mut self, down: bool) -> Vec<Effect> {
        crate::log::debug(if down { "ptt down" } else { "ptt up" });
        self.key.down = down;
        if down && self.muted.mic {
            self.gate.forget();
        }
        if down && self.asking.is_some() {
            crate::log::info("ptt down: the reply stops");
            return self.stop(Some(Earcon::Cancel));
        }
        Vec::new()
    }

    /// Stops the reply in progress; its played words wait for the note
    /// in the history.
    fn stop(&mut self, earcon: Option<Earcon>) -> Vec<Effect> {
        if let Some(reply) = self.asking.take() {
            crate::log::info(&format!("reply={reply} stopped"));
        }
        self.confirm = None;
        self.paused = false;
        self.queue.clear();
        self.sound_end = None;
        self.read_until = None;
        std::iter::once(Effect::Stop(std::mem::take(&mut self.played)))
            .chain(earcon.and_then(|e| self.earcon(e)))
            .collect()
    }

    fn sleep(&mut self) -> Vec<Effect> {
        self.gate.reset();
        self.awake = false;
        let mut effects = if self.asking.is_some() {
            self.stop(None)
        } else {
            Vec::new()
        };
        self.queue.clear();
        effects.extend(self.earcon(Earcon::Sleep));
        effects
    }

    /// The time of a question that waited during the sleep starts now.
    fn wake(&mut self) -> Vec<Effect> {
        if !self.awake {
            self.sub_until = self.permission_until();
        }
        self.awake = true;
        self.earcon(Earcon::Wake).into_iter().collect()
    }

    /// The reply asks for a confirmation; the screen shows the full
    /// command or value (`detail`) while it waits.
    /// The wait starts when the question is said; until then, or
    /// without its sound, at most `UNSPOKEN` longer.
    /// Only speech after the question started answers it: a queued
    /// text never does (review 0.9.0-rc.3). Without its sound, the
    /// question shows now.
    fn asked(
        &mut self,
        prompt: String,
        detail: String,
        physical: bool,
        answer: oneshot::Sender<Option<bool>>,
    ) -> Vec<Effect> {
        self.confirm = Some(answer);
        self.physical = physical;
        self.unclear = 0;
        let wait = Duration::from_millis(self.config.confirm_timeout_ms.into());
        let unspoken = if self.muted.speaker {
            Duration::ZERO
        } else {
            UNSPOKEN
        };
        self.confirm_until = Instant::now() + wait + unspoken;
        self.confirm_prompt.clone_from(&prompt);
        self.confirm_from = self.muted.speaker.then(Instant::now);
        self.show((prompt, detail), physical, None)
    }

    /// Whether speech that started at `onset` answers the confirmation
    /// that waits.
    fn answers(&self, onset: Option<Instant>) -> bool {
        self.confirming()
            && (self.confirm_from)
                .zip(onset)
                .is_some_and(|(from, onset)| onset >= from)
    }

    /// A sentence without sound stands after the one before it was read.
    fn unsaid(&mut self, text: String, at: Instant) -> Effect {
        let at = self.read_until.map_or(at, |until| until.max(at));
        let len = reading(&text);
        self.read_until = Some(at + len);
        Effect::Read { text, at, len }
    }

    /// A late event of a stopped reply; a dropped confirmation is a no.
    fn reply(&mut self, reply: u64, event: Reply) -> Vec<Effect> {
        if self.asking != Some(reply) {
            return Vec::new();
        }
        match event {
            Reply::Chat(chat::Event::Thinking) => self.doing = State::Thinking,
            Reply::Chat(chat::Event::Tool(_)) => self.doing = State::Tool,
            Reply::Chat(chat::Event::Confirm {
                prompt,
                detail,
                always,
                physical,
                answer,
            }) => {
                self.confirm_always = always;
                return self.asked(prompt, detail, physical, answer);
            }
            Reply::Failed if self.tts_failed != Some(reply) => {
                self.tts_failed = Some(reply);
                return self.earcon(Earcon::Error).into_iter().collect();
            }
            Reply::Chat(chat::Event::Heard(text)) => {
                if let Some(at) = self.queue.iter().position(|t| *t == text) {
                    self.queue.remove(at);
                }
            }
            Reply::Chat(chat::Event::Sentence(_)) | Reply::Failed => {}
            Reply::Played { at, pcm } => {
                let frame = Duration::from_millis(FRAME_MS.into());
                let levels = pcm.chunks(crate::audio::FRAME).map(crate::pcm::rms);
                for (k, level) in (0u32..).zip(levels) {
                    self.levels.push_back((at + frame * k, level));
                    let end = at + frame * (k + 1);
                    self.sound_end = Some(self.sound_end.map_or(end, |e| e.max(end)));
                }
            }
            Reply::Said { text, at, len } => {
                if self.confirm.is_some() && text == self.confirm_prompt {
                    let wait = Duration::from_millis(self.config.confirm_timeout_ms.into());
                    self.confirm_until = at + len + wait;
                    self.confirm_from.get_or_insert(at);
                }
                self.said.push_back((at + len, text.clone()));
                self.played.push_str(&text);
                self.played.push(' ');
                return vec![Effect::Say { text, at, len }];
            }
            Reply::Unsaid { text, at } => return vec![self.unsaid(text, at)],
            Reply::Done(text) => {
                self.last_reply = text;
                self.asking = None;
                self.confirm = None;
                self.paused = false;
                self.played.clear();
                self.seq += 1;
                if !self.queue.is_empty() {
                    return self.ask(String::new(), false);
                }
            }
        }
        Vec::new()
    }

    /// Whether a text is the agent's own voice from the speaker.
    fn echo(&mut self, text: &str) -> bool {
        let now = Instant::now();
        while self
            .said
            .front()
            .is_some_and(|(end, _)| *end + ECHO_MEMORY < now)
        {
            self.said.pop_front();
        }
        let said: Vec<&str> = self.said.iter().map(|(_, t)| t.as_str()).collect();
        words::is_echo(text, &said.join(" "))
    }

    /// An interim text of the utterance in progress.
    /// A late interim text drops.
    fn interim_text(&mut self, turn: u64, result: Result<Transcript, String>) {
        if self.gate.pcm().is_none() || turn != self.turn + 1 {
            return;
        }
        match result {
            Ok(t) => {
                crate::log::info(&format!(
                    "turn={turn} interim={}ms",
                    t.after_commit.as_millis()
                ));
                crate::log::debug(&format!("turn={turn} chars={}", t.text.chars().count()));
                self.last_transcript = t.text;
                self.seq += 1;
            }
            Err(e) => crate::log::warn(&format!("turn={turn} interim: {e}")),
        }
    }

    /// The final text of an older utterance still counts: no speech is
    /// dropped.
    /// A request says so when the agent listens again.
    fn transcript(
        &mut self,
        turn: u64,
        interim: bool,
        result: Result<Transcript, String>,
    ) -> Vec<Effect> {
        if interim {
            self.interim_text(turn, result);
            return Vec::new();
        }
        if self.dropped.is_some_and(|last| turn <= last) {
            return Vec::new();
        }
        let at = self.pending.iter().position(|p| p.turn == turn);
        let (speech_ms, heard, onset) = at.map_or((u32::MAX, self.awake, None), |at| {
            let p = self.pending.remove(at);
            (p.speech_ms, p.heard, Some(p.onset))
        });
        let text = match result {
            Ok(t) => {
                crate::log::info(&format!("turn={turn} asr={}ms", t.after_commit.as_millis()));
                crate::log::debug(&format!("turn={turn} chars={}", t.text.chars().count()));
                self.last_transcript = t.text;
                self.seq += 1;
                self.last_transcript.trim().to_owned()
            }
            Err(e) => {
                crate::log::error(&format!("turn={turn} asr: {e}"));
                let phrase = &self.config.phrases.asr_failed;
                if heard && !self.notes.iter().any(|n| n.text == *phrase) {
                    self.note(phrase.clone().into());
                }
                return self.earcon(Earcon::Error).into_iter().collect();
            }
        };
        let answers = self.answers(onset);
        let word = words::matches(&self.config, &text, speech_ms, answers);
        if let Some(word) = word {
            crate::log::info(&format!("turn={turn} word={word:?}"));
        }
        if !heard {
            return if word == Some(Word::Wake) {
                self.wake()
            } else {
                Vec::new()
            };
        }
        match word {
            Some(Word::CodeCancel) => std::iter::once(Effect::StopCode)
                .chain(self.earcon(Earcon::Cancel))
                .collect(),
            Some(Word::Cancel) if self.asking.is_some() => self.stop(Some(Earcon::Cancel)),
            Some(Word::Cancel) => {
                self.queue.clear();
                self.earcon(Earcon::Cancel).into_iter().collect()
            }
            Some(Word::Sleep) => self.sleep(),
            Some(Word::Wake) => Vec::new(),
            Some(Word::Always | Word::Yes | Word::No) if self.echo(&text) => {
                crate::log::info("confirm: the echo of the question is no answer");
                Vec::new()
            }
            Some(Word::Always) => self.always(),
            Some(yes @ (Word::Yes | Word::No)) => self.yes_no(yes == Word::Yes),
            None => self.text(text, answers),
        }
    }

    /// A text without a command word.
    /// A new request: a no, and the text starts the next turn.
    /// The HUD shows the text before the agent acts on it.
    /// New words over the agent's speech, with or without a
    /// barge-in: the reply ends, the words and those that wait
    /// start the next one.
    /// While the reply thinks or runs tools, any text but a pure yes
    /// or no goes into its next round ("Und größer.", "Nein, rot.").
    fn text(&mut self, text: String, answers: bool) -> Vec<Effect> {
        if text.is_empty() || self.echo(&text) {
            crate::log::info("empty or echo");
            return Vec::new();
        }
        if let Some((name, rest)) = words::addressed(&text, self.subs.keys()) {
            return self.address(name, rest);
        }
        if answers {
            if words::answer(&self.config, &text) == words::Answer::Request {
                crate::log::info("confirm: a new request");
                self.answer(Some(false));
            } else {
                self.unclear += 1;
                crate::log::info(&format!("confirm: unclear answer {}", self.unclear));
                if self.unclear >= 2 {
                    self.answer(None);
                }
                return Vec::new();
            }
        }
        let mut effects = vec![Effect::Say {
            text: self.config.phrases.heard.replace("{text}", &text),
            at: Instant::now(),
            len: HEARD_LEN,
        }];
        if self.asking.is_none() {
            effects.extend(self.ask(text, false));
            return effects;
        }
        if self.paused || self.sounding(Instant::now()) {
            crate::log::debug(&format!("over the reply: chars={}", text.chars().count()));
            let queued = std::mem::take(&mut self.queue);
            effects.extend(self.stop(None));
            self.queue = queued;
            effects.extend(self.ask(text, false));
            return effects;
        }
        crate::log::debug(&format!("queued: chars={}", text.chars().count()));
        if !words::answer(&self.config, &text).pure() {
            effects.push(Effect::Inject(text.clone()));
        }
        self.queue.push(text);
        effects
    }

    fn call(&mut self, call: Call) -> Vec<Effect> {
        let call = if self.locked { call.locked() } else { call };
        match call {
            Call::Confirm(yes) => self.yes_no(yes),
            Call::Cancel if self.asking.is_some() => self.stop(Some(Earcon::Cancel)),
            Call::Cancel if self.gate.pcm().is_some() => {
                self.gate.reset();
                self.earcon(Earcon::Cancel).into_iter().collect()
            }
            Call::State | Call::Cancel => Vec::new(),
            Call::Sleep => self.sleep(),
            Call::Wake => self.wake(),
            Call::Talk(down) => self.key(down),
            Call::Mute { mic, speaker } => {
                let before = self.muted;
                self.muted.mic = mic.unwrap_or(before.mic);
                self.muted.speaker = speaker.unwrap_or(before.speaker);
                if self.muted != before {
                    self.seq += 1;
                }
                if self.muted.mic && !before.mic && !self.key.down && !self.gate.by_key() {
                    self.gate.reset();
                    self.barge.reset();
                }
                if before.mic && !self.muted.mic {
                    self.gate.forget();
                }
                Vec::new()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;

    fn frame(prob: f32) -> Input {
        Input::Frame(Frame {
            samples: vec![0; 768],
            prob,
        })
    }

    /// A frame of loud speech, as over the agent's sound.
    fn loud() -> Input {
        Input::Frame(Frame {
            samples: vec![3000; 768],
            prob: 0.95,
        })
    }

    fn call(core: &mut Core, call: Call) -> (Vec<Effect>, Value) {
        let (tx, rx) = mpsc::channel();
        let effects = core.handle(Input::Call(call, tx));
        (effects, rx.recv().unwrap())
    }

    fn speak(core: &mut Core, frames: usize) -> Vec<Effect> {
        (0..frames).flat_map(|_| core.handle(frame(0.9))).collect()
    }

    fn quiet(core: &mut Core, frames: usize) -> Vec<Effect> {
        (0..frames).flat_map(|_| core.handle(frame(0.0))).collect()
    }

    fn text(turn: u64, interim: bool, result: Result<&str, &str>) -> Input {
        Input::Transcript {
            turn,
            interim,
            result: result
                .map(|text| Transcript {
                    text: text.into(),
                    after_commit: Duration::ZERO,
                })
                .map_err(Into::into),
        }
    }

    /// One short utterance (about 1.2 s) with its final text.
    fn say(core: &mut Core, words: &str) -> Vec<Effect> {
        let mut effects = speak(core, 10);
        effects.extend(quiet(core, 26));
        let turn = effects
            .iter()
            .find_map(|e| match e {
                Effect::Utterance { turn, .. } => Some(*turn),
                _ => None,
            })
            .expect("an utterance");
        effects.extend(core.handle(text(turn, false, Ok(words))));
        effects
    }

    fn reply(id: u64, event: chat::Event) -> Input {
        Input::Reply(id, Reply::Chat(event))
    }

    /// Sound of the reply for `ms` from now, at the level 1000.
    fn sound(id: u64, ms: u32) -> Input {
        Input::Reply(
            id,
            Reply::Played {
                at: Instant::now(),
                pcm: vec![1000; (ms * 24) as usize],
            },
        )
    }

    fn asks(effects: &[Effect]) -> Vec<(u64, &str)> {
        effects
            .iter()
            .filter_map(|e| match e {
                Effect::Ask { reply, text, .. } => Some((*reply, text.as_str())),
                _ => None,
            })
            .collect()
    }

    fn no_ask(effects: &[Effect]) -> bool {
        !effects.iter().any(|e| matches!(e, Effect::Ask { .. }))
    }

    fn stop() -> Effect {
        Effect::Stop(String::new())
    }

    /// A core whose reply 1 runs.
    fn asking() -> Core {
        let mut core = Core::new(Config::default());
        let effects = say(&mut core, "hallo");
        assert_eq!(asks(&effects), [(1, "hallo")]);
        core
    }

    /// docs/voice.md section 3: `working` while a coding task runs.
    #[test]
    fn a_coding_task_shows_as_working_and_as_the_agent_coder() {
        let mut core = Core::new(Config::default());
        assert_eq!(core.coder(), None);
        core.handle(Input::Code(coder::Event::Started("Baue es.".into())));
        assert_eq!(core.state(), State::Working);
        core.handle(Input::Code(coder::Event::Step("Edit a.rs".into())));
        assert_eq!(
            core.record()["coder"],
            json!({"name": "coder", "state": "working", "task": "Baue es.", "said": "Edit a.rs"})
        );
    }

    /// The sentences without sound stand one after the other, each as long
    /// as it takes to read, and new words of the person end them.
    #[test]
    fn sentences_without_sound_are_shown_one_after_the_other() {
        let mut core = asking();
        let at = Instant::now();
        let mut shown = |text: &str| {
            let text = text.to_owned();
            let effects = core.handle(Input::Reply(1, Reply::Unsaid { text, at }));
            match &effects[..] {
                [Effect::Read { at, len, .. }] => (*at, *len),
                _ => panic!("{effects:?}"),
            }
        };
        let first = shown("Gut.");
        let second = shown("I put the notes to the left of the terminal, as you asked.");
        assert_eq!(first.0, at);
        assert_eq!(second.0, first.0 + first.1);
        assert!(second.1 > first.1, "a long sentence takes longer to read");
        core.handle(Input::Reply(1, Reply::Done("Gut.".into())));
        say(&mut core, "weiter");
        let text = "Ja.".to_owned();
        let effects = core.handle(Input::Reply(2, Reply::Unsaid { text, at }));
        assert!(matches!(&effects[..], [Effect::Read { at: from, .. }] if *from == at));
    }

    /// A core that the person asked for dark mode and that asks back, with
    /// the answer of the question.
    fn asked_for_dark() -> (Core, oneshot::Receiver<Option<bool>>) {
        let mut core = asking();
        let (answer, rx) = oneshot::channel();
        let confirm = chat::Event::Confirm {
            prompt: "Shall I switch to dark?".into(),
            detail: String::new(),
            always: Arc::default(),
            physical: false,
            answer,
        };
        core.handle(Input::Reply(1, Reply::Chat(confirm)));
        assert_eq!(core.state(), State::Confirming);
        (core, rx)
    }

    /// At a locked screen a voice in the room said yes and a setting
    /// changed. The question is a no at the lock, the reply ends, and what
    /// is heard goes nowhere: no sound to the ASR, no word to the LLM.
    #[test]
    fn behind_the_lock_nobody_is_heard_and_an_open_question_is_a_no() {
        let (mut core, mut rx) = asked_for_dark();
        let effects = core.handle(Input::Locked(true));
        assert_eq!(rx.try_recv(), Ok(Some(false)));
        assert!(effects.iter().any(|e| matches!(e, Effect::Stop(_))));
        assert_eq!(core.state(), State::Sleeping);
        let mut heard = speak(&mut core, 40);
        heard.extend(quiet(&mut core, 40));
        heard.extend(core.handle(Input::PttDown));
        heard.extend(speak(&mut core, 40));
        heard.extend(core.handle(Input::PttUp));
        heard.extend(quiet(&mut core, 40));
        assert!(heard.is_empty(), "{heard:?}");
        core.handle(Input::Locked(false));
        assert_eq!(core.state(), State::Listening);
        let heard = say(&mut core, "switch to dark");
        assert_eq!(asks(&heard).len(), 1, "the same words after the unlock");
    }

    /// An utterance that ended just before the lock comes back from the ASR
    /// behind it, or after the unlock: it starts nothing.
    #[test]
    fn words_from_before_the_lock_start_nothing_after_it() {
        for late in [false, true] {
            let mut core = Core::new(Config::default());
            speak(&mut core, 10);
            quiet(&mut core, 40);
            assert_eq!(core.state(), State::Transcribing);
            core.handle(Input::Locked(true));
            if late {
                core.handle(Input::Locked(false));
            }
            let effects = core.handle(text(1, false, Ok("switch to dark")));
            assert!(effects.is_empty(), "{effects:?}");
        }
    }

    /// The mute and the sleep of the person hold over the lock, and no call
    /// makes the agent listen behind it.
    #[test]
    fn the_lock_keeps_the_mode_and_the_mute_of_the_person() {
        let mic = |mic| Call::Mute {
            mic: Some(mic),
            speaker: None,
        };
        let mut core = Core::new(Config::default());
        call(&mut core, mic(true));
        call(&mut core, Call::Sleep);
        core.handle(Input::Locked(true));
        for open in [
            mic(false),
            Call::Wake,
            Call::Talk(true),
            Call::Confirm(true),
        ] {
            let (effects, record) = call(&mut core, open);
            assert!(effects.is_empty(), "{effects:?}");
            assert_eq!(record["locked"], true);
        }
        core.handle(Input::Locked(false));
        let record = core.record();
        assert_eq!(record["muted"]["mic"], true);
        assert_eq!(
            (&record["awake"], &record["locked"]),
            (&json!(false), &json!(false))
        );
    }

    /// The question of a helper waits for the person who comes back, also
    /// one that comes behind the lock; its time starts at the unlock.
    #[test]
    fn the_question_of_a_helper_waits_until_the_unlock() {
        for before in [true, false] {
            let mut core = with_coder();
            let (answer, mut rx) = oneshot::channel();
            let ask = Input::Agent(agents::Event::Ask {
                name: "coder".into(),
                voice: "ryan".into(),
                prompt: "Coder asks: write x. Allow?".into(),
                detail: String::new(),
                physical: false,
                answer,
            });
            let locks = |core: &mut Core| core.handle(Input::Locked(true));
            let mut effects = Vec::new();
            if before {
                core.handle(ask);
                locks(&mut core);
                core.sub_until = Instant::now();
            } else {
                locks(&mut core);
                effects.extend(core.handle(ask));
            }
            effects.extend(core.handle(Input::Step(Step::default())));
            assert!(effects.is_empty(), "nothing is said or shown: {effects:?}");
            assert!(rx.try_recv().is_err(), "no answer behind the lock");
            core.handle(Input::Locked(false));
            core.handle(Input::Reply(core.replies, Reply::Done(String::new())));
            assert_eq!(core.state(), State::Confirming);
            call(&mut core, Call::Confirm(true));
            assert_eq!(rx.try_recv(), Ok(true));
        }
    }

    /// The result of a coding task waits until the user and the reply
    /// are done, then is said.
    #[test]
    fn a_coding_result_waits_for_the_agent_to_listen() {
        let mut core = Core::new(Config::default());
        speak(&mut core, 10);
        let done = coder::Event::Done {
            ok: true,
            said: "Fertig.".into(),
        };
        assert!(no_ask(&core.handle(Input::Code(done))), "no cut speech");
        quiet(&mut core, 26);
        let effects = core.handle(text(1, false, Ok("Wie spät ist es?")));
        assert_eq!(asks(&effects), [(1, "Wie spät ist es?")]);
        let effects = core.handle(Input::Reply(1, Reply::Done("Zehn.".into())));
        assert!(
            matches!(&effects[..], [Effect::Ask { reply: 2, text, say: true, .. }] if text == "Fertig."),
            "{effects:?}"
        );
        assert_eq!(core.coder().unwrap()["state"], "done");
        core.handle(Input::Reply(2, Reply::Done("Fertig.".into())));
        assert_eq!(core.state(), State::Listening);
        assert_eq!(core.record()["last_reply"], "Fertig.");
    }

    /// A core with the working ACP agent `coder`.
    fn with_coder() -> Core {
        let mut core = Core::new(Config::default());
        let record = json!({"name": "coder", "state": "working"});
        core.handle(Input::Agent(agents::Event::State(record)));
        core
    }

    /// The `agents` of the state come in the order of their reports, the
    /// latest last, not by name, so that a reader that starts late (the
    /// helper machine of the kit seeds from it) picks the latest helper.
    #[test]
    fn the_agents_of_the_record_keep_the_order_of_their_reports() {
        let mut core = Core::new(Config::default());
        for (name, state) in [("coder", "idle"), ("atlas", "idle"), ("coder", "done")] {
            let record = json!({"name": name, "state": state});
            core.handle(Input::Agent(agents::Event::State(record)));
        }
        let names = |core: &Core| -> Vec<String> {
            let agents = core.record()["agents"].clone();
            let names = agents.as_array().unwrap().iter();
            names
                .map(|a| a["name"].as_str().unwrap().to_owned())
                .collect()
        };
        assert_eq!(names(&core), ["atlas", "coder"], "coder reported last");
        core.handle(Input::Agent(agents::Event::State(
            json!({"name": "atlas", "state": "working"}),
        )));
        assert_eq!(names(&core), ["coder", "atlas"], "atlas reported last");
        core.handle(Input::Agent(agents::Event::Gone("coder".into())));
        assert_eq!(names(&core), ["atlas"]);
    }

    /// An ACP agent: its state shows, its question is spoken in its voice
    /// when the user is done and waits for yes or no.
    #[test]
    fn a_sub_agent_asks_in_its_voice_when_the_user_is_done() {
        let mut core = with_coder();
        assert_eq!(core.state(), State::Working);
        assert_eq!(core.record()["agents"][0]["name"], "coder");
        speak(&mut core, 10);
        let (answer, mut rx) = oneshot::channel();
        let ask = agents::Event::Ask {
            name: "coder".into(),
            voice: "ryan".into(),
            prompt: "Coder fragt: Write x. Erlauben?".into(),
            detail: String::new(),
            physical: false,
            answer,
        };
        assert!(no_ask(&core.handle(Input::Agent(ask))), "no cut speech");
        quiet(&mut core, 26);
        let effects = core.handle(text(1, false, Ok("Wie spät ist es?")));
        assert_eq!(asks(&effects), [(1, "Wie spät ist es?")]);
        let effects = core.handle(Input::Reply(1, Reply::Done("Zehn.".into())));
        let [
            Effect::Ask {
                reply: 2,
                voice,
                say: true,
                ..
            },
            Effect::Confirm { id: 1, .. },
        ] = &effects[..]
        else {
            panic!("{effects:?}");
        };
        assert_eq!(voice.as_deref(), Some("ryan"));
        core.handle(Input::Reply(2, Reply::Done("Coder fragt".into())));
        assert_eq!(core.state(), State::Confirming);
        say(&mut core, "Ja.");
        assert_eq!(rx.try_recv(), Ok(true));
        assert_eq!(core.state(), State::Working);
    }

    /// The question on the screen showed long enough for a key.
    fn wait_for_key(core: &mut Core) {
        core.shown_at = Instant::now().checked_sub(KEY_DELAY).expect("uptime");
    }

    fn sub_question(core: &mut Core, physical: bool) -> oneshot::Receiver<bool> {
        let (answer, rx) = oneshot::channel();
        let ask = agents::Event::Ask {
            name: "coder".into(),
            voice: "ryan".into(),
            prompt: "Coder fragt: ls. Erlauben?".into(),
            detail: "ls -la /home".into(),
            physical,
            answer,
        };
        let effects = core.handle(Input::Agent(ask));
        let [(reply, _)] = asks(&effects)[..] else {
            panic!("{effects:?}");
        };
        core.handle(Input::Reply(reply, Reply::Done("Coder fragt".into())));
        assert_eq!(core.state(), State::Confirming);
        rx
    }

    /// A spoken yes to a question that takes a key is told why it counts
    /// as nothing, and the question still waits for the key.
    #[test]
    fn a_spoken_yes_to_a_key_question_hears_that_it_needs_a_key() {
        let mut core = with_coder();
        let mut rx = sub_question(&mut core, true);
        let effects = say(&mut core, "Ja.");
        let need = Config::default().phrases.need_key;
        assert_eq!(need, "For this I need a key press or a click.");
        let said = effects
            .iter()
            .any(|e| matches!(e, Effect::Ask { text, say: true, .. } if *text == need));
        assert!(said, "{effects:?}");
        assert!(rx.try_recv().is_err(), "no answer without the key");
        wait_for_key(&mut core);
        core.handle(Input::ConfirmKey(true));
        assert_eq!(rx.try_recv(), Ok(true));
    }

    /// A key press right after a question shows was meant for the one
    /// before, which the sub-agent replaced: it answers nothing, and
    /// the question stays open.
    #[test]
    fn a_key_does_not_answer_a_question_that_just_showed() {
        let mut core = with_coder();
        let mut rx = sub_question(&mut core, true);
        core.handle(Input::ConfirmKey(true));
        assert!(rx.try_recv().is_err(), "the question just showed");
        assert!(core.sub_confirm.is_some());
        assert_eq!(core.state(), State::Confirming);
        wait_for_key(&mut core);
        core.handle(Input::ConfirmKey(true));
        assert_eq!(rx.try_recv(), Ok(true));
    }

    /// A question of the reply, asked while a question of a sub-agent
    /// waits for a key, does not take the key rule from it: after a
    /// spoken yes to the first, a second one counts as nothing. The
    /// text of an older utterance starts the reply here.
    #[test]
    fn a_chat_question_leaves_a_sub_agent_question_physical() {
        let mut core = with_coder();
        let mut sub = sub_question(&mut core, true);
        let effects = core.handle(text(9, false, Ok("Mach das Fenster zu.")));
        let [(id, _)] = asks(&effects)[..] else {
            panic!("{effects:?}");
        };
        let (answer, mut rx) = oneshot::channel();
        let event = chat::Event::Confirm {
            prompt: "Wirklich?".into(),
            detail: String::new(),
            always: std::sync::Arc::default(),
            physical: false,
            answer,
        };
        core.handle(reply(id, event));
        let said = Reply::Said {
            text: "Wirklich?".into(),
            at: Instant::now(),
            len: Duration::from_millis(500),
        };
        core.handle(Input::Reply(id, said));
        say(&mut core, "Ja.");
        assert_eq!(rx.try_recv(), Ok(Some(true)));
        say(&mut core, "Ja.");
        assert!(sub.try_recv().is_err(), "no answer without the key");
        assert!(core.sub_confirm.is_some());
    }

    /// A sub-agent question whose screen a newer question replaced is
    /// still a no when its card cannot be shown: it is never left to be
    /// answered without a screen (review secfix c r2, DB7 a).
    #[test]
    fn an_unshowable_question_replaced_on_screen_is_still_refused() {
        let mut core = with_coder();
        let mut sub = sub_question(&mut core, true);
        let old = core.shown.expect("the sub-agent question is on the screen");
        let effects = core.handle(text(9, false, Ok("Mach das Fenster zu.")));
        let [(id, _)] = asks(&effects)[..] else {
            panic!("{effects:?}");
        };
        let (answer, mut chat_rx) = oneshot::channel();
        let event = chat::Event::Confirm {
            prompt: "Wirklich?".into(),
            detail: String::new(),
            always: std::sync::Arc::default(),
            physical: true,
            answer,
        };
        core.handle(reply(id, event));
        let new = core.shown.expect("the chat question replaced it");
        assert_ne!(old, new);
        assert!(sub.try_recv().is_err(), "the sub question still waits");
        core.handle(Input::Unshowable(old));
        assert_eq!(sub.try_recv(), Ok(false), "refused, not left pending");
        assert!(core.sub_confirm.is_none());
        assert!(chat_rx.try_recv().is_err());
        wait_for_key(&mut core);
        core.handle(Input::ConfirmKey(true));
        assert_eq!(chat_rx.try_recv(), Ok(Some(true)));
        core.handle(Input::ConfirmKey(true));
        assert_eq!(sub.try_recv(), Err(oneshot::error::TryRecvError::Closed));
    }

    /// A question that takes a key names its keys as the card does.
    #[test]
    fn the_spoken_keys_are_spelled_as_on_the_card() {
        let mut core = with_coder();
        let (answer, _rx) = oneshot::channel();
        let ask = agents::Event::Ask {
            name: "coder".into(),
            voice: "ryan".into(),
            prompt: "Coder fragt: ls. Erlauben?".into(),
            detail: String::new(),
            physical: true,
            answer,
        };
        let effects = core.handle(Input::Agent(ask));
        let [(_, said)] = asks(&effects)[..] else {
            panic!("{effects:?}");
        };
        assert!(said.contains("Alt+Y") && said.contains("Alt+N"), "{said}");
        let shown = effects.iter().find_map(|e| match e {
            Effect::Confirm { prompt, .. } => Some(prompt.clone()),
            _ => None,
        });
        assert_eq!(
            shown.as_deref(),
            Some("Coder fragt: ls. Erlauben?"),
            "the card names the keys once"
        );
        let asker = effects.iter().find_map(|e| match e {
            Effect::Confirm { name, .. } => name.clone(),
            _ => None,
        });
        assert_eq!(asker.as_deref(), Some("Coder"), "the card says who asks");
    }

    /// A permission request that runs or writes follows the rule of a
    /// security question: a spoken yes, an always word and a yes of
    /// `voice.confirm` count as nothing, a key and a button answer.
    #[test]
    fn a_physical_sub_agent_question_takes_no_spoken_yes() {
        let mut core = with_coder();
        let mut rx = sub_question(&mut core, true);
        say(&mut core, "Ja.");
        say(&mut core, "Ja, immer.");
        say(&mut core, "Coder, ja");
        call(&mut core, Call::Confirm(true));
        assert!(rx.try_recv().is_err(), "no answer without the key");
        assert!(core.sub_confirm.is_some());
        wait_for_key(&mut core);
        core.handle(Input::ConfirmKey(true));
        assert_eq!(rx.try_recv(), Ok(true));
        core.handle(Input::Reply(core.replies, Reply::Done(String::new())));

        let mut rx = sub_question(&mut core, true);
        let shown = core.shown.expect("on the screen");
        wait_for_key(&mut core);
        let (open, _) = std::sync::mpsc::channel();
        core.handle(Input::ConfirmButton {
            id: shown,
            yes: true,
            open,
        });
        assert_eq!(rx.try_recv(), Ok(true));
    }

    /// A question that takes a key says which keys, shows the whole
    /// detail, and a spoken yes that counts as nothing sounds the error.
    #[test]
    fn a_physical_sub_agent_question_names_its_keys() {
        let mut core = with_coder();
        let (answer, _rx) = oneshot::channel();
        let ask = agents::Event::Ask {
            name: "coder".into(),
            voice: "ryan".into(),
            prompt: "Coder fragt: ls. Erlauben?".into(),
            detail: "ls -la /home".into(),
            physical: true,
            answer,
        };
        let effects = core.handle(Input::Agent(ask));
        let [(reply, said)] = asks(&effects)[..] else {
            panic!("{effects:?}");
        };
        assert!(said.contains("Alt+Y") && said.contains("Alt+N"), "{said}");
        let detail = effects.iter().find_map(|e| match e {
            Effect::Confirm { detail, .. } => Some(detail.as_str()),
            _ => None,
        });
        assert_eq!(detail, Some("ls -la /home"));
        core.handle(Input::Reply(reply, Reply::Done("Coder fragt".into())));
        let effects = say(&mut core, "Ja.");
        assert!(
            effects.contains(&Effect::Earcon(Earcon::Error)),
            "{effects:?}"
        );
    }

    /// The agent sleeps and its person types with a helper: the question
    /// shows with its keys, without a word, and what the helper says waits
    /// until the agent wakes.
    #[test]
    fn a_question_of_a_helper_shows_while_the_agent_sleeps() {
        let mut core = Core::new(Config::default());
        call(&mut core, Call::Sleep);
        let said = Input::Agent(agents::Event::Said {
            voice: "ryan".into(),
            text: "Fertig.".into(),
        });
        assert_eq!(core.handle(said), []);
        let (answer, mut answered) = oneshot::channel();
        let effects = core.handle(Input::Agent(agents::Event::Ask {
            name: "coder".into(),
            voice: "ryan".into(),
            prompt: "Coder fragt: ls. Erlauben?".into(),
            detail: "ls -la /home".into(),
            physical: true,
            answer,
        }));
        let [Effect::Confirm { physical: true, .. }] = effects[..] else {
            panic!("{effects:?}");
        };
        assert_eq!(core.state(), State::Confirming);
        wait_for_key(&mut core);
        let effects = core.handle(Input::ConfirmKey(true));
        assert_eq!(effects, [Effect::ConfirmDone(1)]);
        assert_eq!(answered.try_recv(), Ok(true));
        assert_eq!(core.state(), State::Sleeping);
        let (effects, _) = call(&mut core, Call::Wake);
        assert_eq!(asks(&effects), [(1, "Fertig.")]);
    }

    /// A question makes no sleeping agent listen: a spoken yes and a request
    /// go nowhere, only the wake word counts. The question waits without an
    /// end, and its time runs from when the agent wakes.
    #[test]
    fn a_question_that_shows_during_sleep_waits_and_hears_only_the_wake_word() {
        let mut core = Core::new(Config::default());
        call(&mut core, Call::Sleep);
        let (answer, mut answered) = oneshot::channel();
        core.handle(Input::Agent(agents::Event::Ask {
            name: "coder".into(),
            voice: "ryan".into(),
            prompt: "Coder fragt: Lies x. Erlauben?".into(),
            detail: String::new(),
            physical: false,
            answer,
        }));
        core.sub_until = Instant::now();
        for words in ["Ja.", "Nein.", "Wie spät ist es?"] {
            assert_eq!(asks(&say(&mut core, words)), [], "{words}");
            assert_eq!(core.state(), State::Confirming, "{words}");
        }
        let empty = Err(oneshot::error::TryRecvError::Empty);
        assert_eq!(answered.try_recv(), empty, "no answer and no end");
        say(&mut core, "Hey Chora.");
        assert_eq!(core.record()["awake"], true);
        assert_eq!(core.state(), State::Confirming, "its time runs from now");
        say(&mut core, "Ja.");
        assert_eq!(answered.try_recv(), Ok(true));
    }

    /// An always word is no bare yes to a question of a sub-agent, and a
    /// plain yes still answers one that only looks.
    #[test]
    fn an_always_word_does_not_answer_a_sub_agent_question() {
        let mut core = with_coder();
        let mut rx = sub_question(&mut core, false);
        say(&mut core, "Ja, immer.");
        say(&mut core, "Coder, immer");
        assert!(rx.try_recv().is_err(), "an always word answers nothing");
        say(&mut core, "Ja.");
        assert_eq!(rx.try_recv(), Ok(true));
    }

    /// A looping sub-agent: its new question replaces its old ones, a
    /// dropped question is not spoken, and the texts that wait are few.
    /// They wait while the person speaks; then it says the sentences one by
    /// one, but not the dropped question.
    #[test]
    fn the_texts_of_sub_agents_are_bounded() {
        let mut core = with_coder();
        speak(&mut core, 10);
        let ask = |prompt: &str| {
            let (answer, rx) = oneshot::channel();
            let name = "coder".into();
            let (voice, prompt) = ("ryan".into(), prompt.into());
            let ask = agents::Event::Ask {
                name,
                voice,
                prompt,
                detail: String::new(),
                physical: false,
                answer,
            };
            (Input::Agent(ask), rx)
        };
        let (first, mut rx1) = ask("Eins?");
        core.handle(first);
        let (second, mut rx2) = ask("Zwei?");
        core.handle(second);
        let closed = Err(oneshot::error::TryRecvError::Closed);
        assert_eq!(rx1.try_recv(), closed, "replaced: a no");
        for i in 0..20 {
            let said = agents::Event::Said {
                voice: "ryan".into(),
                text: format!("Satz {i}."),
            };
            core.handle(Input::Agent(said));
        }
        assert_eq!(core.notes.len(), NOTES);
        assert_eq!(rx2.try_recv(), closed, "the oldest went");
        let (third, rx3) = ask("Drei?");
        core.handle(third);
        drop(rx3);
        let texts: Vec<&str> = core.notes.iter().map(|n| n.text.as_str()).collect();
        assert_eq!(texts.last(), Some(&"Drei?"));
        core.notes.retain(|n| n.ask.is_some());
        let (effects, _) = call(&mut core, Call::Cancel);
        assert_eq!(core.state(), State::Working);
        assert!(no_ask(&effects), "{effects:?}");
        assert!(core.notes.is_empty());
    }

    /// A spoken question of a sub-agent is a no after
    /// `agent_permission_s`.
    #[test]
    fn a_spoken_question_times_out() {
        let mut core = with_coder();
        let (answer, mut rx) = oneshot::channel();
        let ask = agents::Event::Ask {
            name: "coder".into(),
            voice: "ryan".into(),
            prompt: "Darf ich?".into(),
            detail: String::new(),
            physical: false,
            answer,
        };
        assert_eq!(asks(&core.handle(Input::Agent(ask))), [(1, "Darf ich?")]);
        core.handle(Input::Reply(1, Reply::Done("Darf ich?".into())));
        assert_eq!(core.state(), State::Confirming);
        let wait = Duration::from_secs(core.config.agent_permission_s.into());
        assert!(core.sub_until + Duration::from_secs(1) > Instant::now() + wait);
        core.sub_until = Instant::now();
        core.handle(Input::MicDown);
        assert_eq!(rx.try_recv(), Err(oneshot::error::TryRecvError::Closed));
        assert_eq!(core.state(), State::Working);
    }

    /// The name of an ACP agent addresses it without the LLM.
    #[test]
    fn a_sub_agent_hears_its_name() {
        let mut core = with_coder();
        let effects = say(&mut core, "Koder, schreib noch Tests.");
        assert!(
            effects.contains(&Effect::AgentPrompt {
                name: "coder".into(),
                text: "schreib noch Tests.".into()
            }),
            "{effects:?}"
        );
        let effects = say(&mut core, "Coder, stopp!");
        assert!(
            effects.contains(&Effect::AgentCancel("coder".into())),
            "{effects:?}"
        );
        core.handle(Input::Agent(agents::Event::Gone("coder".into())));
        assert_eq!(core.state(), State::Listening);
        let effects = say(&mut core, "Coder, hallo");
        assert_eq!(
            asks(&effects),
            [(1, "Coder, hallo")],
            "a gone agent: the LLM"
        );
    }

    /// What the person says reaches the log at no level, also not what
    /// they say to a sub-agent.
    #[test]
    fn utterances_stay_out_of_the_log() {
        let (_guard, lines) = crate::log::capture::all();
        let mut core = with_coder();
        let mut effects = speak(&mut core, 10);
        effects.extend(quiet(&mut core, 26));
        let turn = effects
            .iter()
            .find_map(|e| match e {
                Effect::Utterance { turn, .. } => Some(*turn),
                _ => None,
            })
            .expect("an utterance");
        core.handle(text(turn, true, Ok("Mein Kennwort ist Zwiebel")));
        core.handle(text(turn, false, Ok("Mein Kennwort ist Zwiebel")));
        say(&mut core, "Koder, nimm Zwiebel.");
        let log = lines.text();
        assert!(log.contains("turn="), "the stages still log: {log}");
        assert!(!log.contains("Zwiebel"), "{log}");
    }

    #[test]
    fn speech_records_an_utterance_and_its_text_starts_a_reply() {
        let mut core = Core::new(Config::default());
        assert_eq!(core.state(), State::Listening, "the agent starts awake");
        let effects = speak(&mut core, 10);
        assert_eq!(effects, [Effect::Mark("onset")]);
        assert_eq!(core.state(), State::Recording);
        let effects = quiet(&mut core, 25);
        assert!(
            matches!(
                &effects[1],
                Effect::Utterance {
                    turn: 1,
                    awake: true,
                    ..
                }
            ),
            "{effects:?}"
        );
        assert_eq!(core.state(), State::Transcribing);
        let effects = core.handle(text(1, false, Ok(" hallo ")));
        let [
            Effect::Say { .. },
            Effect::Ask {
                reply, text, speak, ..
            },
        ] = &effects[..]
        else {
            panic!("{effects:?}");
        };
        assert_eq!((*reply, text.as_str(), *speak), (1, "hallo", true));
        assert_eq!(core.state(), State::Thinking);
        assert_eq!(call(&mut core, Call::State).1["last_transcript"], " hallo ");
    }

    #[test]
    fn the_reply_moves_through_its_states_and_a_confirmation() {
        let mut core = asking();
        core.handle(reply(1, chat::Event::Tool("query".into())));
        assert_eq!(core.state(), State::Tool);
        let (answer, mut rx) = oneshot::channel();
        core.handle(reply(
            1,
            chat::Event::Confirm {
                prompt: "Wirklich?".into(),
                detail: String::new(),
                always: std::sync::Arc::default(),
                physical: false,
                answer,
            },
        ));
        assert_eq!(core.state(), State::Confirming);
        let (effects, record) = call(&mut core, Call::Confirm(true));
        assert_eq!(
            effects,
            [
                Effect::Speech(Control::Cancel("Wirklich?".into())),
                Effect::ConfirmDone(1)
            ]
        );
        assert_eq!(record["state"], "tool");
        assert_eq!(rx.try_recv(), Ok(Some(true)));
        core.handle(sound(1, 2000));
        assert_eq!(core.state(), State::Speaking, "the sound plays");
        core.handle(reply(1, chat::Event::Thinking));
        assert_eq!(core.state(), State::Speaking, "the sound goes on");
        assert!(
            speak(&mut core, 20).is_empty(),
            "quiet speech is no barge-in"
        );
        core.handle(Input::Reply(1, Reply::Done("Erledigt.".into())));
        let record = call(&mut core, Call::State).1;
        assert_eq!(
            (record["state"].as_str(), record["last_reply"].as_str()),
            (Some("listening"), Some("Erledigt."))
        );
    }

    #[test]
    fn cancel_and_the_key_stop_a_reply_and_its_late_events() {
        for input in [Input::PttDown, Input::Call(Call::Cancel, mpsc::channel().0)] {
            let mut core = asking();
            let (answer, mut rx) = oneshot::channel();
            core.handle(reply(
                1,
                chat::Event::Confirm {
                    prompt: "Wirklich?".into(),
                    detail: String::new(),
                    always: std::sync::Arc::default(),
                    physical: false,
                    answer,
                },
            ));
            let effects = core.handle(input);
            let done = Effect::ConfirmDone(1);
            assert_eq!(effects, [stop(), Effect::Earcon(Earcon::Cancel), done]);
            assert_eq!(core.state(), State::Listening);
            assert!(rx.try_recv().is_err(), "a dropped answer is a no");
            core.handle(sound(1, 1000));
            assert_eq!(core.state(), State::Listening, "a late event of reply 1");
        }
        let mut core = asking();
        let (effects, record) = call(&mut core, Call::Sleep);
        assert_eq!(effects, [stop(), Effect::Earcon(Earcon::Sleep)]);
        assert_eq!(record["state"], "sleeping");
    }

    #[test]
    fn a_cancel_word_stops_the_reply_with_the_words_that_played() {
        let mut core = asking();
        let said = Reply::Said {
            text: "Es ist zehn Uhr.".into(),
            at: Instant::now(),
            len: Duration::from_secs(1),
        };
        let effects = core.handle(Input::Reply(1, said));
        assert!(matches!(&effects[..], [Effect::Say { .. }]), "{effects:?}");
        let effects = say(&mut core, "Stopp!");
        let played = Effect::Stop("Es ist zehn Uhr. ".into());
        assert!(effects.contains(&played), "{effects:?}");
        assert!(effects.contains(&Effect::Earcon(Earcon::Cancel)));
        assert_eq!(core.state(), State::Listening);
        let effects = say(&mut core, "Wie spät ist es morgen?");
        assert_eq!(asks(&effects), [(2, "Wie spät ist es morgen?")]);
    }

    /// Echo or nothing: the speech goes on from the cut sentence.
    /// New words: the reply ends and they start the next one.
    /// A muted mic barges in nowhere.
    #[test]
    fn a_barge_in_pauses_the_speech_and_its_text_decides() {
        let config = Config {
            barge_in_ms: 96,
            ..Config::default()
        };
        let mut core = Core::new(config.clone());
        say(&mut core, "hallo");
        core.handle(sound(1, 5000));
        let effects: Vec<_> = (0..3).flat_map(|_| core.handle(loud())).collect();
        assert_eq!(
            effects,
            [Effect::Speech(Control::Pause), Effect::Mark("barge")]
        );
        assert_eq!(core.state(), State::Recording);
        (0..8).for_each(|_| drop(core.handle(loud())));
        let effects = quiet(&mut core, 26);
        assert!(
            effects
                .iter()
                .any(|e| matches!(e, Effect::Utterance { .. }))
        );
        assert_eq!(core.state(), State::Transcribing);
        let effects = core.handle(text(2, false, Ok("")));
        assert_eq!(effects, [Effect::Speech(Control::Resume { skip: false })]);
        assert_eq!(core.state(), State::Speaking, "the speech goes on");
        core.handle(sound(1, 5000));
        (0..11).for_each(|_| drop(core.handle(loud())));
        quiet(&mut core, 26);
        let effects = core.handle(text(3, false, Ok("Und morgen?")));
        assert_eq!(effects[1], stop());
        assert_eq!(asks(&effects), [(2, "Und morgen?")]);
        call(
            &mut core,
            Call::Mute {
                mic: Some(true),
                speaker: None,
            },
        );
        core.handle(sound(2, 5000));
        assert!((0..5).flat_map(|_| core.handle(loud())).next().is_none());
    }

    /// A cancel word drops the queue with the reply.
    #[test]
    fn speech_during_a_reply_waits_in_the_queue_and_starts_the_next() {
        let mut core = asking();
        core.handle(reply(1, chat::Event::Tool("query".into())));
        say(&mut core, "Und mach das Fenster größer.");
        assert_eq!(core.state(), State::Tool, "the reply goes on");
        assert_eq!(call(&mut core, Call::State).1["queued"], 1);
        let effects = core.handle(Input::Reply(1, Reply::Done("Gut.".into())));
        assert_eq!(asks(&effects), [(2, "Und mach das Fenster größer.")]);
        say(&mut core, "Noch etwas.");
        say(&mut core, "Vergiss es.");
        assert_eq!(call(&mut core, Call::State).1["queued"], 0);
        assert_eq!(core.state(), State::Listening);
    }

    /// After a barge-in the utterance goes on until the user's sentence
    /// ends: a pause shorter than `silence_ms` makes no second turn, and
    /// the utterance starts with the barge-in speech and its pre-roll.
    /// 11 + 15 + 10 + 25 frames after the barge-in frame, and up to
    /// `preroll_ms` (10 frames) before.
    #[test]
    fn a_barge_in_records_the_whole_sentence() {
        let mut core = Core::new(Config {
            barge_in_ms: 96,
            ..Config::default()
        });
        say(&mut core, "hallo");
        core.handle(sound(1, 5000));
        (0..20).for_each(|_| drop(core.handle(frame(0.0))));
        let mut effects: Vec<_> = (0..11).flat_map(|_| core.handle(loud())).collect();
        effects.extend(quiet(&mut core, 15));
        effects.extend((0..10).flat_map(|_| core.handle(loud())));
        effects.extend(quiet(&mut core, 26));
        let lengths: Vec<usize> = (effects.iter())
            .filter_map(|e| match e {
                Effect::Utterance { pcm, .. } => Some(pcm.len() / 768),
                _ => None,
            })
            .collect();
        let [frames] = lengths[..] else {
            panic!("one utterance: {lengths:?}");
        };
        assert!((60..=72).contains(&frames), "{frames}");
    }

    /// The HUD shows a heard text before the agent acts on it.
    #[test]
    fn the_hud_shows_a_heard_text() {
        let mut core = Core::new(Config::default());
        let effects = say(&mut core, "Wie spät ist es?");
        assert!(
            effects.iter().any(
                |e| matches!(e, Effect::Say { text, .. } if text == "Heard: Wie spät ist es?")
            ),
            "{effects:?}"
        );
    }

    /// A request while the reply thinks or runs tools goes into its next
    /// round; once the turn heard it, it no longer waits in the queue. A
    /// yes waits for a question.
    #[test]
    fn a_request_during_a_reply_goes_into_its_next_round() {
        let (_guard, lines) = crate::log::capture::all();
        let mut core = asking();
        core.handle(reply(1, chat::Event::Tool("query".into())));
        let effects = say(&mut core, "Zeig mir lieber die Agenda.");
        assert!(effects.contains(&Effect::Inject("Zeig mir lieber die Agenda.".into())));
        let effects = say(&mut core, "Ja.");
        assert!(!effects.iter().any(|e| matches!(e, Effect::Inject(_))));
        core.handle(reply(
            1,
            chat::Event::Heard("Zeig mir lieber die Agenda.".into()),
        ));
        assert_eq!(call(&mut core, Call::State).1["queued"], 1);
        let effects = core.handle(Input::Reply(1, Reply::Done("Rot.".into())));
        assert_eq!(asks(&effects), [(2, "Ja.")]);
        let log = lines.text();
        assert!(!log.contains("Agenda"), "no queued text in the log: {log}");
    }

    /// New words while the agent speaks stop the reply as a barge-in
    /// does, and start the next turn with the words that wait (log
    /// 2026-10-31: they waited until the reply ended).
    #[test]
    fn new_words_over_the_speech_stop_the_reply() {
        let (_guard, lines) = crate::log::capture::all();
        let mut core = asking();
        say(&mut core, "Mach es rot.");
        core.handle(sound(1, 5000));
        assert_eq!(core.state(), State::Speaking);
        let effects = core.handle(text(9, false, Ok("Und größer.")));
        assert!(effects.contains(&stop()), "{effects:?}");
        assert_eq!(asks(&effects), [(2, "Mach es rot. Und größer.")]);
        assert_eq!(core.state(), State::Thinking);
        let log = lines.text();
        assert!(
            !log.contains("größer"),
            "no text over the reply in the log: {log}"
        );
    }

    /// Reply 1 asks `prompt`, and its sound starts now.
    fn confirm(core: &mut Core, prompt: &str) -> oneshot::Receiver<Option<bool>> {
        let (answer, rx) = oneshot::channel();
        let event = chat::Event::Confirm {
            prompt: prompt.into(),
            detail: String::new(),
            always: std::sync::Arc::default(),
            physical: false,
            answer,
        };
        core.handle(reply(1, event));
        let said = Reply::Said {
            text: prompt.into(),
            at: Instant::now(),
            len: Duration::from_millis(500),
        };
        core.handle(Input::Reply(1, said));
        rx
    }

    #[test]
    fn spoken_yes_and_no_answer_and_two_unclear_answers_are_a_no() {
        let mut core = asking();
        for text in ["Ja, bitte.", "Bitte.", "Ja, mach das."] {
            let mut rx = confirm(&mut core, "Wirklich?");
            say(&mut core, text);
            assert_eq!(rx.try_recv(), Ok(Some(true)), "{text}");
            assert_eq!(core.state(), State::Tool);
        }
        let mut rx = confirm(&mut core, "Wirklich?");
        say(&mut core, "Nein, lieber nicht.");
        assert_eq!(rx.try_recv(), Ok(Some(false)));
        let mut rx = confirm(&mut core, "Wirklich?");
        say(&mut core, "1.5");
        assert!(rx.try_recv().is_err(), "one unclear answer waits");
        say(&mut core, "Keine Ahnung.");
        assert_eq!(rx.try_recv(), Ok(None), "two: not understood");
        assert_eq!(call(&mut core, Call::State).1["queued"], 0);
    }

    /// A new request is a no and the next turn, also with a yes word in
    /// it (review 0.9.0-rc.3).
    #[test]
    fn a_new_request_in_a_confirmation_is_a_no() {
        let mut core = asking();
        for text in [
            "Zeig mir lieber die Agenda für heute.",
            "Ja, die Skalierung des Bildschirms.",
        ] {
            let mut rx = confirm(&mut core, "Wirklich?");
            say(&mut core, text);
            assert_eq!(rx.try_recv(), Ok(Some(false)), "{text}");
            assert_eq!(call(&mut core, Call::State).1["queued"], 1);
            core.queue.clear();
        }
    }

    /// The confirmation waits `confirm_timeout_ms` from the end of the
    /// spoken question, not from when the reply asks (log 2026-10-31: the
    /// question played for 3 s of the 8 s), then it is no answer.
    #[test]
    fn the_confirmation_times_out_from_the_end_of_its_question() {
        let mut core = asking();
        let (answer, mut rx) = oneshot::channel();
        let prompt = "Soll ich das entfernen?";
        let confirm = chat::Event::Confirm {
            prompt: prompt.into(),
            detail: String::new(),
            always: std::sync::Arc::default(),
            physical: false,
            answer,
        };
        core.handle(reply(1, confirm));
        let wait = Duration::from_millis(core.config.confirm_timeout_ms.into());
        assert_eq!(wait, Duration::from_secs(15));
        assert!(core.confirm_until > Instant::now() + wait, "not yet said");
        let at = Instant::now() + Duration::from_secs(2);
        let len = Duration::from_secs(3);
        let said = Reply::Said {
            text: prompt.into(),
            at,
            len,
        };
        core.handle(Input::Reply(1, said));
        assert_eq!(core.confirm_until, at + len + wait);
        assert_eq!(core.state(), State::Confirming);
        core.confirm_until = Instant::now();
        core.handle(frame(0.0));
        assert_eq!(rx.try_recv(), Err(oneshot::error::TryRecvError::Closed));
        assert_eq!(core.state(), State::Thinking);
    }

    /// A recording that renders slower than real time holds the time of
    /// the scene: the question waits that much longer, so the person of
    /// the recording has the whole window to answer (playbook beat 9).
    #[test]
    fn a_held_recording_moves_the_end_of_the_question_on() {
        let mut core = asking();
        let mut rx = confirm(&mut core, "Wirklich?");
        let until = core.confirm_until;
        let held = Duration::from_secs(30);
        let stepped = Step { held, stands: None };
        core.handle(Input::Step(stepped));
        assert_eq!(core.confirm_until, until + held);
        core.handle(frame(0.0));
        assert!(rx.try_recv().is_err(), "the question still waits");
        assert_eq!(core.state(), State::Confirming);
        core.answer(Some(true));
        let before = core.confirm_until;
        core.handle(Input::Step(stepped));
        assert_eq!(core.confirm_until, before, "no question, nothing moves");
    }

    /// The end of the demo on 12-23: a take pauses between two stretches for
    /// longer than the question waits. No step comes in the pause, so the
    /// question ended before the next one could move its end on.
    #[test]
    fn a_question_waits_while_a_recording_pauses() {
        let mut core = asking();
        let mut rx = confirm(&mut core, "Wirklich?");
        let now = Instant::now();
        let step = now.checked_sub(Duration::from_secs(20)).expect("a time");
        let stands = Some((step, now + Duration::from_secs(60)));
        let held = Duration::ZERO;
        core.handle(Input::Step(Step { held, stands }));
        core.confirm_until = step + Duration::from_secs(5);
        core.handle(frame(0.0));
        assert!(
            rx.try_recv()
                .is_err_and(|e| e == oneshot::error::TryRecvError::Empty)
        );
        assert_eq!(core.state(), State::Confirming, "the scene stands");
        core.handle(Input::Step(Step::default()));
        core.handle(frame(0.0));
        assert_eq!(core.state(), State::Thinking, "the scene runs again");
    }

    /// A short yes (224 ms) right after the sound of the question ends
    /// answers it: the speech gate hears it, not only the barge-in gate.
    #[test]
    fn a_short_yes_right_after_the_question_answers_it() {
        let mut core = asking();
        let mut rx = confirm(&mut core, "Shall I change the screen?");
        core.sound_end = Instant::now().checked_sub(Duration::from_millis(300));
        let mut effects = speak(&mut core, 7);
        effects.extend(quiet(&mut core, 26));
        let turn = effects.iter().find_map(|e| match e {
            Effect::Utterance { turn, .. } => Some(*turn),
            _ => None,
        });
        let turn = turn.expect("the speech gate heard the yes");
        core.handle(text(turn, false, Ok("Ja.")));
        assert_eq!(rx.try_recv(), Ok(Some(true)));
    }

    /// The user's decision on 4.4: a question about a security setting
    /// takes no spoken yes and no yes of `voice.confirm`, only the key.
    /// A key answers no other question.
    #[test]
    fn only_the_key_answers_a_physical_question() {
        let mut core = asking();
        let (answer, mut rx) = oneshot::channel();
        let prompt = "Security setting! Shall I set allow programs?";
        let event = chat::Event::Confirm {
            prompt: prompt.into(),
            detail: String::new(),
            always: std::sync::Arc::default(),
            physical: true,
            answer,
        };
        let effects = core.handle(reply(1, event));
        assert!(
            matches!(effects[..], [Effect::Confirm { physical: true, .. }]),
            "{effects:?}"
        );
        let said = Reply::Said {
            text: prompt.into(),
            at: Instant::now(),
            len: Duration::from_millis(500),
        };
        core.handle(Input::Reply(1, said));
        say(&mut core, "Ja.");
        say(&mut core, "Ja, immer.");
        call(&mut core, Call::Confirm(true));
        assert!(rx.try_recv().is_err(), "no answer without the key");
        assert_eq!(core.state(), State::Confirming);
        wait_for_key(&mut core);
        core.handle(Input::ConfirmKey(true));
        assert_eq!(rx.try_recv(), Ok(Some(true)));
        let mut rx = confirm(&mut core, "Wirklich?");
        wait_for_key(&mut core);
        core.handle(Input::ConfirmKey(true));
        assert!(rx.try_recv().is_err());
        say(&mut core, "Ja.");
        assert_eq!(rx.try_recv(), Ok(Some(true)));
    }

    /// A muted speaker queued no sentence, so the answer cancels none.
    #[test]
    fn an_answer_with_a_muted_speaker_cancels_no_speech() {
        let mut core = asking();
        call(
            &mut core,
            Call::Mute {
                mic: None,
                speaker: Some(true),
            },
        );
        confirm(&mut core, "Wirklich?");
        core.confirm_until = Instant::now();
        let effects = core.handle(frame(0.0));
        assert!(
            !effects
                .iter()
                .any(|e| matches!(e, Effect::Speech(Control::Cancel(_)))),
            "{effects:?}"
        );
    }

    /// An answer, by button, key or voice, stops the speech of the
    /// question at once.
    #[test]
    fn an_answer_cancels_the_speech_of_the_question() {
        let mut core = asking();
        let (answer, _rx) = oneshot::channel();
        let prompt = "Shall I set allow programs?";
        let event = chat::Event::Confirm {
            prompt: prompt.into(),
            detail: String::new(),
            always: std::sync::Arc::default(),
            physical: true,
            answer,
        };
        let effects = core.handle(reply(1, event));
        let id = effects.iter().find_map(|e| match e {
            Effect::Confirm { id, .. } => Some(*id),
            _ => None,
        });
        wait_for_key(&mut core);
        let (open, _) = std::sync::mpsc::channel();
        let effects = core.handle(Input::ConfirmButton {
            id: id.unwrap(),
            yes: false,
            open,
        });
        assert_eq!(
            effects.first(),
            Some(&Effect::Speech(Control::Cancel(prompt.into()))),
            "{effects:?}"
        );
    }

    /// A button of a HUD answers the question on the screen by its id,
    /// also one that waits for a key; a stale id answers nothing.
    /// A normal question takes a button too.
    #[test]
    fn a_button_answers_the_open_question_by_its_id() {
        let button = |core: &mut Core, id: u64, yes: bool| {
            let (open, rx) = std::sync::mpsc::channel();
            core.handle(Input::ConfirmButton { id, yes, open });
            rx.recv().unwrap()
        };
        let mut core = asking();
        let (answer, mut rx) = oneshot::channel();
        let event = chat::Event::Confirm {
            prompt: "Security setting! Shall I set allow programs?".into(),
            detail: String::new(),
            always: std::sync::Arc::default(),
            physical: true,
            answer,
        };
        let effects = core.handle(reply(1, event));
        let Some(&Effect::Confirm { id, .. }) = effects.first() else {
            panic!("{effects:?}");
        };
        wait_for_key(&mut core);
        assert!(!button(&mut core, id + 1, true), "another id");
        assert!(rx.try_recv().is_err());
        assert!(button(&mut core, id, true));
        assert_eq!(rx.try_recv(), Ok(Some(true)));
        assert!(!button(&mut core, id, false), "the question ended");
        let mut rx = confirm(&mut core, "Wirklich?");
        wait_for_key(&mut core);
        assert!(button(&mut core, id + 1, false));
        assert_eq!(rx.try_recv(), Ok(Some(false)));
    }

    /// sh-26: a click that lands right after a question showed, also
    /// after a sub-agent replaced the question, was meant for what was
    /// there before, and counts as nothing; a later click answers.
    #[test]
    fn a_button_too_soon_after_the_question_counts_as_nothing() {
        let button = |core: &mut Core, id: u64, yes: bool| {
            let (open, rx) = std::sync::mpsc::channel();
            core.handle(Input::ConfirmButton { id, yes, open });
            rx.recv().unwrap()
        };
        let mut core = asking();
        let mut rx = confirm(&mut core, "Wirklich?");
        let id = core.shown.expect("on the screen");
        assert!(!button(&mut core, id, true), "too soon");
        assert!(rx.try_recv().is_err());
        core.shown_at = Instant::now()
            .checked_sub(Duration::from_millis(400))
            .expect("uptime");
        let replaced = core.show(("Und das?".into(), String::new()), false, None);
        let Some(&Effect::Confirm { id, .. }) = replaced.last() else {
            panic!("{replaced:?}");
        };
        assert!(!button(&mut core, id, true), "too soon after the replace");
        assert!(rx.try_recv().is_err());
        core.shown_at = Instant::now()
            .checked_sub(Duration::from_millis(400))
            .expect("uptime");
        assert!(button(&mut core, id, false));
        assert_eq!(rx.try_recv(), Ok(Some(false)));
    }

    /// Review rc3 round 2, 1.5: a yes that starts before the deadline
    /// answers, although its text comes after it.
    #[test]
    fn a_yes_that_starts_in_time_answers_after_the_deadline() {
        let mut core = asking();
        let mut rx = confirm(&mut core, "Wirklich?");
        core.sound_end = Instant::now().checked_sub(Duration::from_millis(300));
        let mut effects = speak(&mut core, 7);
        core.confirm_until = Instant::now();
        effects.extend(quiet(&mut core, 26));
        let turn = effects.iter().find_map(|e| match e {
            Effect::Utterance { turn, .. } => Some(*turn),
            _ => None,
        });
        assert!(!effects.iter().any(|e| matches!(e, Effect::ConfirmDone(_))));
        core.handle(text(turn.expect("an utterance"), false, Ok("Ja.")));
        assert_eq!(rx.try_recv(), Ok(Some(true)));
    }

    /// Review rc3 round 3, 2.12: a text said before the question, still
    /// in the ASR, does not keep the question open after its deadline.
    #[test]
    fn an_older_utterance_does_not_keep_a_question_open() {
        let mut core = asking();
        speak(&mut core, 10);
        quiet(&mut core, 26);
        assert_eq!(core.pending.len(), 1);
        let mut rx = confirm(&mut core, "Wirklich?");
        core.confirm_until = Instant::now();
        let effects = core.handle(frame(0.0));
        assert!(
            effects.iter().any(|e| matches!(e, Effect::ConfirmDone(_))),
            "{effects:?}"
        );
        assert_eq!(rx.try_recv(), Err(oneshot::error::TryRecvError::Closed));
    }

    /// Review 0.9.0-rc.3: a text said before the question plays never
    /// answers it, queued or still in the ASR.
    /// Asked, not yet said: nothing answers.
    /// Speech that started before the question played.
    #[test]
    fn speech_before_the_question_plays_does_not_answer_it() {
        let mut core = asking();
        say(&mut core, "Ja.");
        assert_eq!(call(&mut core, Call::State).1["queued"], 1);
        let mut rx = confirm(&mut core, "Soll ich den Bildschirm ändern?");
        assert!(rx.try_recv().is_err(), "the queued yes waits");
        assert_eq!(call(&mut core, Call::State).1["queued"], 1);
        let (answer, mut rx) = oneshot::channel();
        let event = chat::Event::Confirm {
            prompt: "Soll ich das Fenster schließen?".into(),
            detail: String::new(),
            always: std::sync::Arc::default(),
            physical: false,
            answer,
        };
        core.handle(reply(1, event));
        say(&mut core, "Ja.");
        assert!(rx.try_recv().is_err(), "the question did not play");
        let mut effects = speak(&mut core, 10);
        let mut rx = confirm(&mut core, "Wirklich?");
        effects.extend(quiet(&mut core, 26));
        let turn = effects.iter().find_map(|e| match e {
            Effect::Utterance { turn, .. } => Some(*turn),
            _ => None,
        });
        core.handle(text(turn.unwrap(), false, Ok("Mach das.")));
        assert!(rx.try_recv().is_err(), "said before the question");
        say(&mut core, "Ja.");
        assert_eq!(rx.try_recv(), Ok(Some(true)));
    }

    /// Each question goes out with its full command, and its end when
    /// it is answered or dropped.
    /// A timeout ends it too.
    #[test]
    fn a_question_shows_its_full_command_until_it_ends() {
        let mut core = asking();
        let (answer, _rx) = oneshot::channel();
        let event = chat::Event::Confirm {
            prompt: "Soll ich das Programm foot starten?".into(),
            detail: "foot -e sh".into(),
            always: std::sync::Arc::default(),
            physical: false,
            answer,
        };
        let effects = core.handle(reply(1, event));
        let shown = Effect::Confirm {
            id: 1,
            prompt: "Soll ich das Programm foot starten?".into(),
            detail: "foot -e sh".into(),
            physical: false,
            name: None,
        };
        assert_eq!(effects, [shown]);
        let said = Reply::Said {
            text: "Soll ich das Programm foot starten?".into(),
            at: Instant::now(),
            len: Duration::from_millis(500),
        };
        core.handle(Input::Reply(1, said));
        let effects = say(&mut core, "Ja.");
        assert!(effects.contains(&Effect::ConfirmDone(1)), "{effects:?}");
        let mut rx = confirm(&mut core, "Wirklich?");
        core.confirm_until = Instant::now();
        let effects = core.handle(frame(0.0));
        assert_eq!(
            effects,
            [
                Effect::Speech(Control::Cancel("Wirklich?".into())),
                Effect::ConfirmDone(2)
            ]
        );
        assert!(rx.try_recv().is_err());
    }

    /// Review 0.9.0-rc.3: any text but a pure yes or no goes into the
    /// next round of the reply that thinks.
    #[test]
    fn short_texts_go_into_the_next_round() {
        let mut core = asking();
        for text in [
            "Und größer.",
            "Nein, rot.",
            "Zeig mir nicht die Agenda, sondern den Kalender.",
        ] {
            let effects = say(&mut core, text);
            assert!(effects.contains(&Effect::Inject(text.into())), "{text}");
        }
        let effects = say(&mut core, "Ja.");
        assert!(!effects.iter().any(|e| matches!(e, Effect::Inject(_))));
    }

    #[test]
    fn sleep_and_wake_words_and_the_code_cancel_word() {
        let mut core = Core::new(Config::default());
        let effects = say(&mut core, "Schlaf.");
        assert_eq!(effects.last(), Some(&Effect::Earcon(Earcon::Sleep)));
        assert_eq!(core.state(), State::Sleeping);
        let effects = say(&mut core, "Wie spät ist es?");
        assert!(no_ask(&effects), "asleep, only a wake word counts");
        assert_eq!(core.state(), State::Sleeping);
        let effects = say(&mut core, "Hallo Cora.");
        assert_eq!(effects.last(), Some(&Effect::Earcon(Earcon::Wake)));
        assert_eq!(core.state(), State::Listening);
        let effects = say(&mut core, "Coding-Aufgabe abbrechen.");
        assert!(effects.contains(&Effect::StopCode), "{effects:?}");
        assert!(no_ask(&effects), "{effects:?}");
    }

    /// Live 2026-10-31: 1856 ms of speech in 2848 ms went to the LLM.
    #[test]
    fn a_slow_sleep_word_during_a_reply_acts_at_once() {
        let mut core = asking();
        let mut effects = speak(&mut core, 58);
        effects.extend(quiet(&mut core, 26));
        let turn = effects
            .iter()
            .find_map(|e| match e {
                Effect::Utterance { turn, .. } => Some(*turn),
                _ => None,
            })
            .expect("an utterance");
        let effects = core.handle(text(turn, false, Ok("Schlaf jetzt.")));
        assert!(effects.contains(&stop()), "{effects:?}");
        assert!(effects.contains(&Effect::Earcon(Earcon::Sleep)));
        assert!(!effects.iter().any(|e| matches!(e, Effect::Inject(_))));
        assert_eq!(core.state(), State::Sleeping);
        assert_eq!(call(&mut core, Call::State).1["queued"], 0);
    }

    #[test]
    fn the_agents_own_words_come_back_as_echo() {
        let mut core = asking();
        core.handle(Input::Reply(
            1,
            Reply::Said {
                text: "Heute hast du drei Termine.".into(),
                at: Instant::now(),
                len: Duration::from_secs(2),
            },
        ));
        core.handle(Input::Reply(1, Reply::Done("Heute ...".into())));
        let effects = say(&mut core, "drei Termine");
        assert!(no_ask(&effects), "{effects:?}");
    }

    /// The end of a question, heard again by the mic, is no answer to
    /// it; a yes in other words is.
    #[test]
    fn the_echo_of_a_question_does_not_answer_it() {
        let mut core = asking();
        let mut rx = confirm(&mut core, "Soll ich das löschen, ja oder nein?");
        say(&mut core, "Ja.");
        assert!(rx.try_recv().is_err(), "the echo of the question");
        assert_eq!(core.state(), State::Confirming);
        say(&mut core, "Bitte.");
        assert_eq!(rx.try_recv(), Ok(Some(true)));
    }

    #[test]
    fn the_key_records_asleep_and_its_text_gets_a_reply() {
        let mut core = Core::new(Config::default());
        call(&mut core, Call::Sleep);
        call(&mut core, Call::Talk(true));
        quiet(&mut core, 10);
        assert_eq!(core.state(), State::Recording);
        call(&mut core, Call::Talk(false));
        let effects = quiet(&mut core, 1);
        assert!(matches!(
            &effects[1],
            Effect::Utterance { awake: false, .. }
        ));
        let effects = core.handle(text(1, false, Ok("Wie spät ist es?")));
        assert_eq!(asks(&effects), [(1, "Wie spät ist es?")]);
        core.handle(Input::Reply(1, Reply::Done("Zehn.".into())));
        assert_eq!(core.state(), State::Sleeping, "and asleep again");
    }

    /// The utterance starts with the 3 frames of its onset.
    #[test]
    fn interim_texts_come_every_asr_interim_ms_while_recording() {
        let mut core = Core::new(Config {
            asr_interim_ms: 320,
            ..Config::default()
        });
        let effects = speak(&mut core, 25);
        let lengths: Vec<_> = effects
            .iter()
            .filter_map(|e| match e {
                Effect::Interim { turn: 1, pcm } => Some(pcm.len() / 768),
                _ => None,
            })
            .collect();
        assert_eq!(lengths, [13, 23], "{effects:?}");
        core.handle(text(1, true, Ok("hallo")));
        assert_eq!(call(&mut core, Call::State).1["last_transcript"], "hallo");
        quiet(&mut core, 30);
        assert_eq!(core.state(), State::Transcribing);
        core.handle(text(1, true, Ok("late interim")));
        assert_eq!(call(&mut core, Call::State).1["last_transcript"], "hallo");
        core.handle(text(1, false, Ok("hallo chora")));
        assert_eq!(
            call(&mut core, Call::State).1["last_transcript"],
            "hallo chora"
        );
    }

    #[test]
    fn a_failed_transcript_sounds_the_error_and_says_so_once() {
        let mut core = Core::new(Config::default());
        speak(&mut core, 10);
        quiet(&mut core, 30);
        let old = core.handle(text(0, false, Err("old turn")));
        assert_eq!(old, [Effect::Earcon(Earcon::Error)]);
        assert_eq!(core.state(), State::Transcribing);
        let effects = core.handle(text(1, false, Err("timeout")));
        assert_eq!(effects[0], Effect::Earcon(Earcon::Error));
        assert_eq!(asks(&effects[1..]), [(1, "I did not understand you.")]);
        core.handle(Input::Reply(1, Reply::Done(String::new())));
        assert_eq!(core.state(), State::Listening, "said once");
    }

    #[test]
    fn a_failing_tts_sounds_the_error_once_per_reply() {
        let mut core = asking();
        let failed = || Input::Reply(1, Reply::Failed);
        assert_eq!(core.handle(failed()), [Effect::Earcon(Earcon::Error)]);
        assert_eq!(core.handle(failed()), []);
    }

    #[test]
    fn cancel_drops_the_utterance_with_an_earcon() {
        let mut core = Core::new(Config::default());
        speak(&mut core, 10);
        let (effects, record) = call(&mut core, Call::Cancel);
        assert_eq!(effects, [Effect::Earcon(Earcon::Cancel)]);
        assert_eq!(record["state"], "listening");
        let after = quiet(&mut core, 40);
        assert!(after.is_empty(), "no utterance after a cancel: {after:?}");
        let (effects, _) = call(&mut core, Call::Cancel);
        assert!(effects.is_empty(), "nothing to cancel");
    }

    /// Asleep, speech still records: the ASR looks for the wake word.
    #[test]
    fn sleep_and_wake_switch_the_state_and_count_seq() {
        let mut core = Core::new(Config::default());
        let (effects, record) = call(&mut core, Call::Sleep);
        assert_eq!(effects, [Effect::Earcon(Earcon::Sleep)]);
        assert_eq!(
            (record["state"].as_str(), record["awake"].as_bool()),
            (Some("sleeping"), Some(false))
        );
        speak(&mut core, 10);
        let effects = quiet(&mut core, 25);
        assert!(matches!(
            &effects[1],
            Effect::Utterance { awake: false, .. }
        ));
        assert_eq!(core.state(), State::Sleeping);
        let (effects, record) = call(&mut core, Call::Wake);
        assert_eq!(effects, [Effect::Earcon(Earcon::Wake)]);
        assert_eq!(record["state"], "listening");
        assert_eq!(record["seq"], 4);
    }

    #[test]
    fn mute_switches_mic_and_speaker_separately() {
        let mut core = Core::new(Config::default());
        let (_, record) = call(
            &mut core,
            Call::Mute {
                mic: Some(true),
                speaker: None,
            },
        );
        assert_eq!(record["muted"], json!({"mic": true, "speaker": false}));
        assert!(
            speak(&mut core, 10).is_empty(),
            "a muted mic starts no turn"
        );
        core.handle(Input::PttDown);
        assert_eq!(
            speak(&mut core, 1),
            [Effect::Mark("onset")],
            "the key still records"
        );
        core.handle(Input::PttUp);
        let (_, record) = call(
            &mut core,
            Call::Mute {
                mic: Some(false),
                speaker: Some(true),
            },
        );
        assert_eq!(record["muted"], json!({"mic": false, "speaker": true}));
        let (effects, _) = call(&mut core, Call::Sleep);
        assert!(effects.is_empty(), "a muted speaker plays no earcon");
    }

    /// The pre-roll of a sentence holds nothing that was said while the mic
    /// was muted, neither after the unmute nor for the push-to-talk key.
    #[test]
    fn a_sentence_brings_no_sound_from_the_muted_time() {
        let mute = |mic| Call::Mute {
            mic: Some(mic),
            speaker: None,
        };
        let hear = |core: &mut Core, sample: i16, prob: f32, frames: usize| {
            let frame = Frame {
                samples: vec![sample; 768],
                prob,
            };
            let heard = (0..frames).flat_map(|_| core.handle(Input::Frame(frame.clone())));
            heard.collect::<Vec<_>>()
        };
        let sent = |effects: Vec<Effect>| {
            let pcm = effects.into_iter().find_map(|e| match e {
                Effect::Utterance { pcm, .. } => Some(pcm),
                _ => None,
            });
            pcm.expect("the sentence")
        };
        let mut core = Core::new(Config::default());
        call(&mut core, mute(true));
        hear(&mut core, 7, 0.9, 20);
        call(&mut core, mute(false));
        hear(&mut core, 1, 0.9, 10);
        let pcm = sent(hear(&mut core, 0, 0.0, 40));
        assert!(pcm.contains(&1) && !pcm.contains(&7), "after the unmute");
        call(&mut core, mute(true));
        hear(&mut core, 7, 0.9, 20);
        core.handle(Input::PttDown);
        hear(&mut core, 1, 0.9, 10);
        core.handle(Input::PttUp);
        let pcm = sent(hear(&mut core, 0, 0.0, 1));
        assert!(pcm.contains(&1) && !pcm.contains(&7), "before the key");
    }

    /// A mute in the middle of a sentence drops the sentence: nothing of it
    /// reaches the ASR. The held key is an explicit request, and its
    /// sentence goes out.
    #[test]
    fn a_mute_drops_the_sentence_in_progress_but_not_that_of_the_key() {
        let mute = Call::Mute {
            mic: Some(true),
            speaker: None,
        };
        let sent = |effects: &[Effect]| {
            let utterance = |e: &Effect| matches!(e, Effect::Utterance { .. });
            effects.iter().any(utterance)
        };
        let mut core = Core::new(Config::default());
        speak(&mut core, 10);
        assert_eq!(core.state(), State::Recording);
        call(&mut core, mute);
        assert_eq!(core.state(), State::Listening);
        assert!(!sent(&quiet(&mut core, 40)), "the sentence went out");
        let mut core = Core::new(Config::default());
        core.handle(Input::PttDown);
        speak(&mut core, 10);
        call(&mut core, mute);
        speak(&mut core, 10);
        core.handle(Input::PttUp);
        assert!(sent(&quiet(&mut core, 1)), "the sentence of the key");
        let mut core = Core::new(Config::default());
        core.handle(Input::PttDown);
        speak(&mut core, 10);
        core.handle(Input::PttUp);
        call(&mut core, mute);
        assert!(sent(&quiet(&mut core, 1)), "a mute right after the key");
    }

    /// `listen: push_to_talk`: speech outside the key starts nothing and
    /// the key still does; the record tells the mode.
    #[test]
    fn push_to_talk_listens_only_while_the_key_is_held() {
        let mut core = Core::new(Config {
            listen: Listen::PushToTalk,
            ..Config::default()
        });
        assert!(
            speak(&mut core, 10).is_empty(),
            "speech alone starts no turn"
        );
        assert_eq!(quiet(&mut core, 30), vec![]);
        core.handle(Input::PttDown);
        assert_eq!(speak(&mut core, 1), [Effect::Mark("onset")]);
        core.handle(Input::PttUp);
        let (_, record) = call(&mut core, Call::State);
        assert_eq!(record["listen"], "push_to_talk");
        let mut core = Core::new(Config::default());
        let (_, record) = call(&mut core, Call::State);
        assert_eq!(record["listen"], "always");
    }

    #[test]
    fn a_failing_mic_sounds_the_error_once() {
        let mut core = Core::new(Config::default());
        let down = |core: &mut Core| core.handle(Input::MicDown);
        assert_eq!(down(&mut core), [Effect::Earcon(Earcon::Error)]);
        assert_eq!(down(&mut core), Vec::<Effect>::new());
        core.handle(frame(0.0));
        assert_eq!(
            down(&mut core),
            [Effect::Earcon(Earcon::Error)],
            "again after it worked"
        );
    }
}
