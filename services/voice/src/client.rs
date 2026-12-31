//! The chora client in a thread of its own: the methods of `voice`, the
//! settings (D62), the push-to-talk grab and the events of the HUD (D65),
//! on the `chora-kit` runtime.

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::{Duration, Instant},
};

use crate::{
    audio,
    config::Config,
    core::{Call, Input},
};
use chora_kit::{
    runtime::{self, Plugin, Runtime},
    settings::{self, Store},
};
use chora_scene::{
    Binding, BindingError, Event,
    ipc::{ClientError, Emit, ExportMethod, PressState, RpcError},
};

use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::oneshot;

/// The only client name that emits the events of the HUD: subscribers
/// check `client == "voice"`, so an agent under another name emits none
/// (review rc3 round 2, 4.9).
const VOICE: &str = "voice";

/// Whether the agent under the client name `name` emits HUD events.
fn hud_client(name: &str) -> bool {
    name == VOICE
}

/// How long a method waits for the core.
const ANSWER: Duration = Duration::from_secs(1);
/// How often the thread looks for events to emit.
/// ponytail: one thread cannot block on the socket and the channel at once,
/// so it polls; a wake-up fd if the idle wake-ups ever matter.
const EMIT_POLL: Duration = Duration::from_millis(50);
/// The wait before a state that the core refused goes again: the core
/// counts its rate per second.
const RESEND: Duration = Duration::from_secs(1);

/// What a grabbed key does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Key {
    Ptt,
    /// A key of `confirm_keys`: yes or no.
    Confirm(bool),
}

struct Client {
    rt: Runtime<Key>,
    settings: settings::File<Config>,
    tx: Sender<Input>,
    claims: Claims,
    /// The keys of `confirm_keys` are grabbed.
    confirming: bool,
    /// The keys of the question that waits are ours.
    keys_held: bool,
    /// A change of a security key that waits for a key press.
    waiting: Option<(Waiting, oneshot::Receiver<bool>)>,
    /// The steps of a recording (`clock.step`).
    scene: crate::scene_clock::SceneClock,
}

/// The clients that show the state of the agent themselves and claimed
/// the indicator, by the connection that claimed: while one is
/// connected, the dot hides. The claims of a session end with it; the
/// plugins claim again when `voice` connects.
#[derive(Default)]
struct Claims(std::collections::BTreeMap<u64, String>);

impl Claims {
    /// The connection `conn` of `client` claims the indicator; answers
    /// whether the dot hides.
    fn claim(&mut self, conn: u64, client: &str) -> bool {
        self.0.insert(conn, client.to_owned());
        true
    }

    /// Whether the connection `conn` of `client` holds a claim.
    fn holds(&self, conn: u64, client: &str) -> bool {
        self.0.get(&conn).is_some_and(|c| c == client)
    }

    /// Keeps only the claims of `names`; answers whether the dot still
    /// hides.
    fn keep(&mut self, names: &[String]) -> bool {
        self.0.retain(|_, c| names.contains(c));
        !self.0.is_empty()
    }

    /// A client is gone; answers whether the dot still hides.
    fn gone(&mut self, client: &str) -> bool {
        self.0.retain(|_, c| c != client);
        !self.0.is_empty()
    }
}

/// The parameters of `confirm.answer`: the id as `voice.confirm` sends it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ButtonParams {
    id: String,
    yes: bool,
}

/// Whether a confined caller is refused `method`: the methods that act for
/// the user at the keyboard.
fn not_for_confined(method: &str) -> bool {
    matches!(method, "confirm" | "talk" | "mute") || CHAT_METHODS.contains(&method)
}

/// The methods of a chat view: they read the transcript of an agent,
/// stop its prompt and mark a chat open. None of them answers a question.
const CHAT_METHODS: [&str; 4] = ["agent.read", "agent.cancel", "chat.open", "chat.close"];

/// The parameters of `agent.read`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReadParams {
    name: String,
    #[serde(default)]
    after: u64,
}

/// The parameters of `agent.cancel`, `chat.open` and `chat.close`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NameParams {
    name: String,
}

/// A chat method of `caller`: refused for a confined connection; the core
/// gets the name of the caller, and a failure of the core is a refusal.
fn chat_call(
    tx: &Sender<Input>,
    caller: &str,
    confined: bool,
    method: &str,
    params: Value,
) -> Result<Value, RpcError> {
    if confined {
        return Err(confined_refusal(method));
    }
    let mut args = if method == "agent.read" {
        let ReadParams { name, after } = runtime::params(params)?;
        json!({"name": name, "after": after})
    } else {
        let NameParams { name } = runtime::params(params)?;
        json!({"name": name})
    };
    args["caller"] = caller.into();
    let (reply, rx) = mpsc::channel();
    let gone = || RpcError::rejected("the agent does not answer");
    (tx.send(Input::AgentCall(method.to_owned(), args, reply))).map_err(|_| gone())?;
    let answer = rx.recv_timeout(ANSWER).map_err(|_| gone())?;
    match answer["error"].as_str() {
        Some(error) => Err(RpcError::rejected(format!("{method}: {error}"))),
        None => Ok(answer),
    }
}

/// The refusal of `method` for a confined caller.
fn confined_refusal(method: &str) -> RpcError {
    RpcError::rejected(format!("{method}: not for a confined connection"))
}

/// Whether `caller` may claim the indicator and answer (review A1): an
/// unconfined connection of a name in `indicator_clients`.
fn may_answer(config: &Config, caller: &str, confined: bool) -> bool {
    !confined && config.indicator_clients.iter().any(|c| c == caller)
}

/// The change of a `settings.set` with `params`, or of a
/// `settings.reload` of `file` against `config`, when it touches a
/// security key (review A1, high 2); `None` for any other change or
/// method. A file that cannot be read or parsed changes nothing: its
/// reload fails anyway.
fn security_patch(config: &Config, method: &str, params: &Value, file: &Path) -> Option<Value> {
    let patch = match method {
        "settings.set" => params.clone(),
        "settings.reload" => {
            let text = std::fs::read_to_string(file).ok()?;
            let new = serde_json::to_value(settings::parse::<Config>(&text).ok()?).ok()?;
            let old = serde_json::to_value(config).ok()?;
            let changed = (new.as_object()?.iter())
                .filter(|(key, value)| old[key.as_str()] != **value)
                .map(|(key, value)| (key.clone(), value.clone()));
            Value::Object(changed.collect())
        }
        _ => return None,
    };
    let keys = patch.as_object()?.keys();
    keys.into_iter()
        .any(|k| crate::config::security_key(k))
        .then_some(patch)
}

/// Asks the user for a key of `confirm_keys`, or a click on a HUD
/// button, before `patch` applies, as the agent asks before the LLM
/// changes a security key; the answer comes through the receiver. A
/// detail that does not show whole and as it is gets no question: the
/// refusal for the caller (review secfix c r1, 1).
fn ask_key(
    tx: &Sender<Input>,
    config: &Config,
    patch: &Value,
) -> Result<oneshot::Receiver<bool>, String> {
    let detail = crate::chat::detail("voice.settings.set", Some(patch), &json!({}));
    if let Some(refusal) = crate::chat::unshowable(&detail) {
        return Err(refusal);
    }
    let (answer, rx) = oneshot::channel();
    let config = config.localized();
    let _ = tx.send(Input::Agent(crate::agents::Event::Ask {
        name: SETTINGS.into(),
        voice: config.voice.clone(),
        prompt: config.settings_question(patch),
        detail,
        physical: true,
        answer,
    }));
    Ok(rx)
}

/// The name of the agent itself in a question about a security setting.
pub const SETTINGS: &str = "settings";

/// A change of a security key that waits for the answer of the user.
enum Waiting {
    Set(Value),
    /// The reload of the file with this change; a file that changed
    /// since the question does not load.
    Reload(Value),
}

/// The refusal of `indicator.claim` and `confirm.answer`.
fn not_allowed(method: &str) -> RpcError {
    RpcError::rejected(format!(
        "{method}: only an unconfined client of indicator_clients that claimed the \
             indicator"
    ))
}

/// `indicator.claim` of `caller`: only a client that [`may_answer`]
/// claims, as a claim lets it answer the questions of the agent.
fn claim_indicator(
    claims: &mut Claims,
    (conn, caller): (u64, &str),
    allowed: bool,
) -> Result<Value, RpcError> {
    if !allowed {
        return Err(not_allowed("indicator.claim"));
    }
    claims.claim(conn, caller);
    Ok(json!({}))
}

/// `confirm.answer` of `caller`: only a client that [`may_answer`] and
/// claimed the indicator, a HUD plugin, answers, and only the open
/// question.
fn confirm_answer(
    claims: &Claims,
    tx: &Sender<Input>,
    (conn, caller): (u64, &str),
    allowed: bool,
    params: Value,
) -> Result<Value, RpcError> {
    if !allowed || !claims.holds(conn, caller) {
        return Err(not_allowed(chora_kit::ask::ANSWER_METHOD));
    }
    let ButtonParams { id, yes } = runtime::params(params)?;
    let id = (id.parse()).map_err(|_| RpcError::invalid_params("id: a number"))?;
    let (open, rx) = mpsc::channel();
    let gone = || RpcError::rejected("the core does not answer");
    (tx.send(Input::ConfirmButton { id, yes, open })).map_err(|_| gone())?;
    match rx.recv_timeout(ANSWER) {
        Ok(true) => Ok(json!({})),
        Ok(false) => Err(RpcError::rejected(format!(
            "confirm.answer: no open question {id}, or it showed too briefly"
        ))),
        Err(_) => Err(gone()),
    }
}

/// The parameters of `talk`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Talk {
    down: bool,
}

/// The parameters of `mute`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Mute {
    mic: Option<bool>,
    speaker: Option<bool>,
}

/// Starts the thread. It sends the inputs of chora to the core, and
/// `ChoraGone` when the runtime gives up. It emits the events of `emits`
/// as `NAME.EVENT`.
pub fn start(
    name: String,
    settings: settings::File<Config>,
    tx: Sender<Input>,
    emits: Receiver<crate::mc::Emit>,
) {
    thread::spawn(move || {
        let path = settings.file().to_owned();
        let mut settings = Some(settings);
        let _ = runtime::run(&name, || {
            let settings = match settings.take() {
                Some(s) => s,
                None => load(path.clone())?,
            };
            session(&name, settings, &tx, &emits)
        });
        let _ = tx.send(Input::ChoraGone);
    });
}

/// Reads the settings file again; a broken file is an error, never the
/// defaults.
fn load(path: PathBuf) -> Result<settings::File<Config>, String> {
    settings::File::load(path, "{}").and_then(crate::unbroken)
}

/// The claims of the session before are gone.
///
/// A new session reads the file again, which an edit may have changed.
///
/// A key that nobody follows is up.
fn session(
    name: &str,
    settings: settings::File<Config>,
    tx: &Sender<Input>,
    emits: &Receiver<crate::mc::Emit>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut methods = exported_methods();
    methods.extend(settings::File::<Config>::methods());
    let mut rt = Runtime::start(
        name,
        Vec::new(),
        &["client.disconnected", "session.lock"],
        methods,
    )?;
    let locked = locked(&mut rt)?;
    let mut client = Client {
        rt,
        settings,
        tx: tx.clone(),
        claims: Claims::default(),
        confirming: false,
        keys_held: true,
        waiting: None,
        scene: crate::scene_clock::SceneClock::default(),
    };
    let _ = tx.send(Input::Locked(locked));
    let _ = tx.send(Input::Claimed(false));
    let (reply, _) = mpsc::channel();
    let _ = tx.send(Input::AgentCall("chat.gone".into(), json!({}), reply));
    client.apply().map_err(|e| e.message)?;
    crate::log::info(&format!("connected to chora as {name}"));
    crate::health::ok("chora");
    let result = serve(&mut client, name, emits);
    if let Err(e) = &result {
        crate::health::down("chora", &e.to_string());
    }
    let _ = tx.send(Input::PttUp);
    Ok(result?)
}

/// Whether the session is locked. An older core cannot say, and the agent
/// listens there as it did.
fn locked(rt: &mut Runtime<Key>) -> Result<bool, ClientError> {
    match rt.conn.call::<_, Value>("session.state", Value::Null) {
        Ok(state) => Ok(state["locked"] == true),
        Err(ClientError::Rpc(e)) => {
            crate::log::warn(&format!("the lock of the session is unknown: {e}"));
            Ok(false)
        }
        Err(e) => Err(e),
    }
}

/// Handles the events of chora and emits the events of the HUD until the
/// connection fails.
///
/// The runtime drops the caller, which a claim needs.
#[allow(clippy::too_many_lines, reason = "one arm per event")]
fn serve(
    client: &mut Client,
    name: &str,
    emits: &Receiver<crate::mc::Emit>,
) -> Result<(), ClientError> {
    let mut held = Held::default();
    loop {
        match client.rt.conn.next_event_timeout(EMIT_POLL)? {
            Some(Event::MethodCalled {
                call,
                caller,
                method,
                confined,
                connection,
                ..
            }) if method == "indicator.claim" => {
                let allowed = may_answer(&client.settings.value, &caller, confined);
                let answer = claim_indicator(&mut client.claims, (connection, &caller), allowed);
                if answer.is_ok() {
                    let _ = client.tx.send(Input::Claimed(true));
                }
                client.rt.conn.answer(call, answer)?;
            }
            Some(Event::MethodCalled {
                call,
                caller,
                method,
                params,
                confined,
                connection,
            }) if method == chora_kit::ask::ANSWER_METHOD => {
                let allowed = may_answer(&client.settings.value, &caller, confined);
                let answer = confirm_answer(
                    &client.claims,
                    &client.tx,
                    (connection, &caller),
                    allowed,
                    params,
                );
                client.rt.conn.answer(call, answer)?;
            }
            Some(Event::MethodCalled {
                call,
                caller,
                method,
                params,
                confined,
                ..
            }) if CHAT_METHODS.contains(&method.as_str()) => {
                let answer = chat_call(&client.tx, &caller, confined, &method, params);
                client.rt.conn.answer(call, answer)?;
            }
            Some(Event::MethodCalled {
                call,
                method,
                confined: true,
                ..
            }) if not_for_confined(&method) => {
                client
                    .rt
                    .conn
                    .answer(call, Err(confined_refusal(&method)))?;
            }
            Some(event) => client.dispatch(event)?,
            None => {}
        }
        client.settle();
        let mut new: Vec<crate::mc::Emit> = emits.try_iter().collect();
        for (event, data) in &mut new {
            if *event == "confirm" {
                client.confirm_keys(data)?;
            }
        }
        let new = new.into_iter().filter(|_| hud_client(name));
        let new: Vec<crate::mc::Emit> = new.collect();
        held.emit(new.into_iter(), Instant::now(), |event, data| {
            let emit = Emit {
                event: format!("{VOICE}.{event}"),
                data: data.clone(),
            };
            client
                .rt
                .conn
                .call::<_, Value>("events.emit", emit)
                .map(drop)
        })?;
    }
}

/// The settings with each value of a `*_headers` key hidden (review rc3
/// round 2, 4.2): a header such as `Authorization` carries a key.
pub fn without_headers(mut settings: Value) -> Value {
    for (key, headers) in settings.as_object_mut().into_iter().flatten() {
        if key.ends_with("_headers") {
            headers
                .as_object_mut()
                .into_iter()
                .flatten()
                .for_each(|(_, v)| *v = "(hidden)".into());
        }
    }
    settings
}

/// The states that the core refused over its rate limit (D65): the last
/// `state` or `remove` of each name waits for `RESEND` and goes again,
/// and so do the states that come meanwhile. The last `confirm` waits
/// the same way. A refused `say` is gone, as its sound plays now; another
/// refusal only logs.
#[derive(Default)]
struct Held {
    events: BTreeMap<String, crate::mc::Emit>,
    until: Option<Instant>,
}

impl Held {
    /// The sub-agent of the state, or none for the agent; a NUL
    /// is in no name.
    fn emit(
        &mut self,
        new: impl Iterator<Item = crate::mc::Emit>,
        now: Instant,
        mut send: impl FnMut(&str, &Value) -> Result<(), ClientError>,
    ) -> Result<(), ClientError> {
        let mut out: Vec<crate::mc::Emit> = Vec::new();
        if self.until.is_some_and(|t| now >= t) {
            self.until = None;
            out.extend(std::mem::take(&mut self.events).into_values());
        }
        out.extend(new);
        for (event, data) in out {
            let key = match event {
                "state" | "remove" => Some(data["name"].as_str().unwrap_or_default().to_owned()),
                "confirm" => Some("\0confirm".to_owned()),
                _ => None,
            };
            if let (Some(key), Some(_)) = (&key, self.until) {
                self.events.insert(key.clone(), (event, data));
                continue;
            }
            match send(event, &data) {
                Err(ClientError::Rpc(e)) if e.code == RpcError::LIMIT_REACHED => {
                    if let Some(key) = key {
                        self.events.insert(key, (event, data));
                        self.until = Some(now + RESEND);
                    }
                }
                Err(ClientError::Rpc(e)) => crate::log::debug(&format!("events.emit: {e}")),
                other => other?,
            }
        }
        Ok(())
    }
}

/// Privileged (review rc3 round 2, 4.5): an unmuted mic, a pressed
/// key or a hidden dot lets a client record without a sign. The
/// export flag cannot depend on `mic`, so all of `mute` is.
///
/// Privileged: a yes runs programs and allows what sub-agents ask.
///
/// Privileged, and only a claimer of the indicator: a yes runs
/// programs and changes security settings.
///
/// Privileged (D62): it starts programs.
#[allow(clippy::too_many_lines, reason = "one entry per method")]
fn exported_methods() -> Vec<ExportMethod> {
    let none = json!({});
    vec![
        runtime::method(
            "state",
            "Answers the state of the voice agent: state, since_ms, seq, awake, muted, turn, \
             last_transcript and last_reply.",
            none.clone(),
            &[],
        ),
        runtime::method(
            "cancel",
            "Stops the current turn; a coding task goes on.",
            none.clone(),
            &[],
        ),
        runtime::method(
            "sleep",
            "Lets the agent sleep: it hears only its wake words and the push-to-talk key.",
            none.clone(),
            &[],
        ),
        runtime::method("wake", "Wakes the agent up.", none.clone(), &[]),
        runtime::privileged(
            [
                "Shall I mute or unmute the sound?",
                "Soll ich den Ton stumm schalten oder wieder an?",
            ],
            runtime::method(
                "mute",
                "Mutes or unmutes the mic and the speaker, each on its own; a muted mic still \
             records with the push-to-talk key.",
                json!({"mic": {"type": "boolean"}, "speaker": {"type": "boolean"}}),
                &[],
            ),
        ),
        runtime::privileged(
            [
                "Shall I answer the open question?",
                "Soll ich die offene Frage beantworten?",
            ],
            runtime::method(
                "confirm",
                "Answers the question of the agent before a tool call: yes runs the call, no \
             declines it.",
                json!({"answer": {"type": "string", "enum": ["yes", "no"]}}),
                &["answer"],
            ),
        ),
        runtime::privileged(
            [
                "Shall I answer the open question?",
                "Soll ich die offene Frage beantworten?",
            ],
            runtime::method(
                chora_kit::ask::ANSWER_METHOD,
                "The Yes or No button of a HUD of indicator_clients that claimed the indicator on \
             this connection: answers the question of voice.confirm with this id, also one \
             that waits for a key.",
                json!({"id": {"type": "string"}, "yes": {"type": "boolean"}}),
                &["id", "yes"],
            ),
        ),
        runtime::privileged(
            [
                "Shall I use the microphone?",
                "Soll ich das Mikrofon benutzen?",
            ],
            runtime::method(
                "talk",
                "The push-to-talk key of another client: down stops a reply and records, up \
             ends the utterance.",
                json!({"down": {"type": "boolean"}}),
                &["down"],
            ),
        ),
        runtime::method(
            "health",
            "Answers the health of the servers asr, tts, llm, mcp and chora: status ok, down \
             or unknown, the last error and its Unix time error_at.",
            none.clone(),
            &[],
        ),
        runtime::privileged(
            [
                "Shall I give the helpers an order?",
                "Soll ich den Helfern einen Auftrag geben?",
            ],
            runtime::method(
                "agent",
                "Runs a tool of the ACP agents without the LLM: tool is agent_list, agent_start \
             (project, name, voice), agent_say (name, text), agent_stop (name) or \
             agent_status (name); answers its text.",
                json!({"tool": {"type": "string"}, "project": {"type": "string"},
                "name": {"type": "string"}, "voice": {"type": "string"},
                "text": {"type": "string"}}),
                &["tool"],
            ),
        ),
        runtime::privileged(
            [
                "Shall I read the chat with a helper?",
                "Soll ich den Chat mit einem Helfer lesen?",
            ],
            runtime::method(
                "agent.read",
                "Answers the entries of the transcript of an ACP agent after the number after: \
             entries with seq, role and text, and the last seq; at most 64 KiB of text.",
                json!({"name": {"type": "string"}, "after": {"type": "integer"}}),
                &["name"],
            ),
        ),
        runtime::privileged(
            [
                "Shall I stop what a helper does?",
                "Soll ich anhalten, was ein Helfer tut?",
            ],
            runtime::method(
                "agent.cancel",
                "Cancels the running prompt of an ACP agent and the prompts that wait.",
                json!({"name": {"type": "string"}}),
                &["name"],
            ),
        ),
        runtime::privileged(
            [
                "Shall I open the chat with a helper?",
                "Soll ich den Chat mit einem Helfer öffnen?",
            ],
            runtime::method(
                "chat.open",
                "Marks a chat of the caller with an ACP agent as open: the agent speaks its \
             questions but not its results. The mark ends with chat.close or when the \
             caller disconnects. A chat answers no question.",
                json!({"name": {"type": "string"}}),
                &["name"],
            ),
        ),
        runtime::privileged(
            [
                "Shall I close the chat with a helper?",
                "Soll ich den Chat mit einem Helfer schließen?",
            ],
            runtime::method(
                "chat.close",
                "Ends the chat that the caller opened with an ACP agent.",
                json!({"name": {"type": "string"}}),
                &["name"],
            ),
        ),
        runtime::privileged(
            [
                "Shall I hide the sign of the voice?",
                "Soll ich das Zeichen der Stimme verbergen?",
            ],
            runtime::method(
                "indicator.claim",
                "Hides the state dot of the agent while the calling client is connected: the \
             caller shows the state itself, and lets it answer with confirm.answer. Only for a \
             client of indicator_clients. Call it again after the voice client connects.",
                none,
                &[],
            ),
        ),
        chora_kit::clock::method(),
    ]
}

/// A key of the settings as a binding. The settings check the keys when they
/// load, so a bad one is an error answer and no crash.
fn binding(key: &str) -> Result<Binding, ClientError> {
    key.parse().map_err(|e: BindingError| {
        ClientError::Rpc(RpcError {
            code: RpcError::INVALID_PARAMS,
            message: e.to_string(),
            data: None,
        })
    })
}

impl Client {
    /// A step of a recording (`clock.step`): the time that the recording
    /// held the scene since the step before goes to the core, which moves
    /// the end of an open question on by it, and where the scene stands now.
    fn step(&mut self, params: Value) -> Result<Value, RpcError> {
        let ms = params.get("ms").and_then(Value::as_f64);
        let of_a_take = params.get("hold").and_then(Value::as_bool) == Some(true);
        let answer = chora_kit::clock::step(params)?;
        let step = self.scene.step(ms, of_a_take, Instant::now());
        let _ = self.tx.send(Input::Step(step));
        Ok(answer)
    }

    /// Grabs the push-to-talk key; a key that another client holds only
    /// logs.
    fn grab(&mut self) -> Result<(), ClientError> {
        let key = &self.settings.value.ptt_key;
        let binding = binding(key)?;
        if !self.rt.grab(binding, Key::Ptt)? {
            crate::log::warn(&format!("no push-to-talk key {key}"));
        }
        Ok(())
    }

    /// Changes the set of grabs to the push-to-talk key alone: the key
    /// stays with the core between the old set and the new one (GR2), and
    /// the confirm keys go.
    fn regrab(&mut self) -> Result<(), ClientError> {
        self.rt.start_grabs();
        let grabbed = self.grab();
        self.rt.end_grabs()?;
        grabbed
    }

    /// Grabs the keys of `confirm_keys` while a question waits for them
    /// (`physical`), and lets them go when a question ends. A question whose
    /// keys another client holds names none: only the buttons answer it.
    fn confirm_keys(&mut self, data: &mut Value) -> Result<(), ClientError> {
        if data["physical"] == true && !self.confirming {
            self.confirming = true;
            self.keys_held = true;
            let keys = self.settings.value.confirm_keys.clone();
            for (key, yes) in [(&keys.yes, true), (&keys.no, false)] {
                let binding = binding(key)?;
                if !self.rt.grab(binding, Key::Confirm(yes))? {
                    self.keys_held = false;
                    crate::log::warn(&format!(
                        "security: another client holds the confirm key {key}; only the \
                         buttons answer the question"
                    ));
                }
            }
        } else if data["done"] == true && self.confirming {
            self.confirming = false;
            self.regrab()?;
        }
        if data["physical"] == true && !self.keys_held {
            data["keys"] = json!({"yes": "", "no": ""});
        }
        Ok(())
    }

    /// Sends a call to the core and waits for the state record.
    fn ask(&self, call: Call) -> Result<Value, RpcError> {
        let (tx, rx) = mpsc::channel();
        let gone = || RpcError::rejected("the core does not answer");
        self.tx.send(Input::Call(call, tx)).map_err(|_| gone())?;
        rx.recv_timeout(ANSWER).map_err(|_| gone())
    }

    /// Hands the settings to the core and grabs the key again.
    fn apply(&mut self) -> Result<(), RpcError> {
        self.regrab().map_err(RpcError::rejected)?;
        let config = Box::new(self.settings.value.clone());
        let hidden = self.claims.keep(&self.settings.value.indicator_clients);
        let gone = |_| RpcError::rejected("the core does not answer");
        self.tx.send(Input::Claimed(hidden)).map_err(gone)?;
        self.tx.send(Input::Settings(config)).map_err(gone)
    }

    /// The runtime handles an event, unless [`Client::hold_security`]
    /// holds it.
    fn dispatch(&mut self, event: Event) -> Result<(), ClientError> {
        match self.hold_security(event)? {
            Some(event) => runtime::dispatch(self, event),
            None => Ok(()),
        }
    }

    /// Holds a `settings.set` or `settings.reload` that changes a security
    /// key until the user presses a key of `confirm_keys` (review A1,
    /// high 2): the caller gets a refusal that says so, and the change
    /// applies on yes. Any other event comes back.
    fn hold_security(&mut self, event: Event) -> Result<Option<Event>, ClientError> {
        let Event::MethodCalled {
            call,
            method,
            params,
            ..
        } = &event
        else {
            return Ok(Some(event));
        };
        let file = self.settings.file().to_owned();
        let Some(patch) = security_patch(&self.settings.value, method, params, &file) else {
            return Ok(Some(event));
        };
        let answer = match ask_key(&self.tx, &self.settings.value, &patch) {
            Ok(answer) => answer,
            Err(refusal) => {
                crate::log::info(&format!("{method}: a security setting refused: {refusal}"));
                let refused = RpcError::rejected(format!("{method}: {refusal}"));
                self.rt.conn.answer(*call, Err(refused))?;
                return Ok(None);
            }
        };
        let keys = self.settings.value.confirm_keys.clone();
        let message = format!(
            "{method}: a security setting waits for the user: {} applies it, {} declines",
            keys.yes, keys.no
        );
        let change = if method == "settings.set" {
            Waiting::Set(patch)
        } else {
            Waiting::Reload(patch)
        };
        self.waiting = Some((change, answer));
        self.rt
            .conn
            .answer(*call, Err(RpcError::rejected(message)))?;
        Ok(None)
    }

    /// Applies the change that waits once the user said yes; a no, a
    /// timeout or a file that changed since the question drops it.
    fn settle(&mut self) {
        let Some((_, answer)) = &mut self.waiting else {
            return;
        };
        let yes = match answer.try_recv() {
            Err(oneshot::error::TryRecvError::Empty) => return,
            Ok(yes) => yes,
            Err(oneshot::error::TryRecvError::Closed) => false,
        };
        let Some((change, _)) = self.waiting.take() else {
            return;
        };
        if !yes {
            crate::log::info("settings: the user declined a security setting");
            return;
        }
        let file = self.settings.file().to_owned();
        let result = match change {
            Waiting::Set(patch) => runtime::set_settings(self, patch).map(drop),
            Waiting::Reload(patch) => {
                let now =
                    security_patch(&self.settings.value, "settings.reload", &json!({}), &file);
                if now == Some(patch) {
                    runtime::reload_settings(self).map(drop)
                } else {
                    Err(RpcError::rejected("the file changed since the question"))
                }
            }
        };
        match result {
            Ok(()) => crate::log::info("settings: a security setting applies after the key"),
            Err(e) => crate::log::info(&format!("settings: {}", e.message)),
        }
    }
}

/// What a grabbed key means. An injected key never answers a question
/// about a security setting: only the keyboard does.
fn key_input(key: Key, state: PressState, injected: bool) -> Option<Input> {
    match (key, state) {
        (Key::Ptt, PressState::Pressed) => Some(Input::PttDown),
        (Key::Ptt, PressState::Released) => Some(Input::PttUp),
        (Key::Confirm(yes), PressState::Pressed) if !injected => Some(Input::ConfirmKey(yes)),
        (Key::Confirm(_), _) => None,
    }
}

impl Plugin for Client {
    type Action = Key;

    fn runtime(&mut self) -> &mut Runtime<Key> {
        &mut self.rt
    }

    /// Any client may read the settings: without the header values.
    fn shown_settings(&self, settings: Value) -> Value {
        without_headers(settings)
    }

    /// The core is gone only when the process ends.
    fn event(&mut self, event: Event) -> Result<(), ClientError> {
        if let Event::SessionLock { locked } = event {
            let _ = self.tx.send(Input::Locked(locked));
        }
        if let Event::ClientDisconnected { name } = &event {
            if self.claims.0.values().any(|c| c == name) {
                let _ = self.tx.send(Input::Claimed(self.claims.gone(name)));
            }
            let (reply, _) = mpsc::channel();
            let args = json!({"caller": name});
            let _ = self
                .tx
                .send(Input::AgentCall("chat.gone".into(), args, reply));
        }
        if let Event::InputKey {
            binding,
            state,
            injected,
        } = event
            && let Some(&key) = self.rt.action(&binding)
            && let Some(input) = key_input(key, state, injected)
        {
            let _ = self.tx.send(input);
        }
        Ok(())
    }

    fn method(&mut self, method: &str, params: Value) -> Result<Value, RpcError> {
        let call = match method {
            "health" => return Ok(crate::health::record()),
            chora_kit::clock::METHOD => return self.step(params),
            "agent" => {
                let tool = params["tool"].as_str().unwrap_or_default().to_owned();
                if !crate::agents::TOOLS.contains(&tool.as_str()) {
                    let tools = crate::agents::TOOLS.join(", ");
                    return Err(RpcError::invalid_params(format!("tool: one of {tools}")));
                }
                let (tx, rx) = mpsc::channel();
                let gone = || RpcError::rejected("the agent does not answer");
                (self.tx.send(Input::AgentCall(tool, params, tx))).map_err(|_| gone())?;
                return rx.recv_timeout(ANSWER).map_err(|_| gone());
            }
            "state" => Call::State,
            "cancel" => Call::Cancel,
            "sleep" => Call::Sleep,
            "wake" => Call::Wake,
            "confirm" => {
                let confirm: chora_kit::ask::ConfirmCall = runtime::params(params)?;
                let yes = confirm
                    .yes()
                    .ok_or_else(|| RpcError::invalid_params("answer: yes or no"))?;
                Call::Confirm(yes)
            }
            "talk" => {
                let Talk { down } = runtime::params(params)?;
                Call::Talk(down)
            }
            "mute" => {
                let Mute { mic, speaker } = runtime::params(params)?;
                let record = self.ask(Call::Mute { mic, speaker })?;
                if mic == Some(false) && record["locked"] != true {
                    audio::open_source();
                }
                return Ok(record);
            }
            _ => return Err(RpcError::method_not_found(method)),
        };
        self.ask(call)
    }

    fn settings(&mut self) -> Option<&mut dyn Store> {
        Some(&mut self.settings)
    }

    fn settings_changed(&mut self) -> Result<(), RpcError> {
        self.apply()
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::{Key, Plugin, PressState, key_input};

    use chora_scene::ipc::{ClientError, ExportMethod, RpcError};
    use serde_json::{Value, json};

    use super::{
        Claims, Held, RESEND, ask_key, binding, chat_call, claim_indicator, confirm_answer,
        may_answer, security_patch, without_headers,
    };

    #[test]
    fn a_bad_key_is_an_error_answer_and_no_panic() {
        let Err(ClientError::Rpc(e)) = binding("Super+") else {
            panic!("a key without a name must not parse");
        };
        assert_eq!(e.code, RpcError::INVALID_PARAMS);
        assert!(binding("Super+v").is_ok());
    }

    use crate::config::Config;
    use crate::core::Input;
    use std::sync::mpsc;

    #[test]
    fn only_the_client_voice_emits() {
        assert!(super::hud_client("voice"));
        for name in ["voice-test", "voice.evil", "chora"] {
            assert!(!super::hud_client(name), "{name}");
        }
    }

    #[test]
    fn settings_get_hides_the_header_values() {
        let settings = json!({"llm_headers": {"Authorization": "Bearer sk-1"}, "llm_url": "u"});
        assert_eq!(
            without_headers(settings),
            json!({"llm_headers": {"Authorization": "(hidden)"}, "llm_url": "u"})
        );
    }

    /// An injected confirm key is ignored: only the keyboard answers.
    #[test]
    fn an_injected_confirm_key_answers_nothing() {
        let key = |injected| key_input(Key::Confirm(true), PressState::Pressed, injected);
        assert!(matches!(key(false), Some(Input::ConfirmKey(true))));
        assert!(key(true).is_none());
        let ptt = key_input(Key::Ptt, PressState::Pressed, true);
        assert!(matches!(ptt, Some(Input::PttDown)), "not a security key");
    }

    /// A claim hides the dot, the claimer's disconnect shows it again,
    /// and a second claimer keeps it hidden.
    #[test]
    fn claims_hide_the_dot_while_a_claimer_is_connected() {
        let mut claims = Claims::default();
        assert!(claims.claim(1, "mc"));
        assert!(!claims.gone("mc"), "the dot shows again");
        assert!(claims.claim(2, "mc"));
        assert!(claims.claim(3, "xp"));
        assert!(claims.gone("mc"), "xp still claims");
        assert!(claims.gone("other"), "not a claimer");
        assert!(!claims.gone("xp"));
    }

    /// Only a claimer of the indicator reaches the core with
    /// `confirm.answer`; the core's no to a stale id is a refusal.
    #[test]
    fn only_a_claimer_answers_by_button() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut claims = Claims::default();
        claims.claim(1, "mc");
        let params = json!({"id": "4", "yes": true});
        let err = confirm_answer(&claims, &tx, (2, "evil"), true, params.clone()).unwrap_err();
        assert_eq!(err.code, RpcError::REJECTED);
        assert!(rx.try_recv().is_err(), "the core heard nothing");
        let core = std::thread::spawn(move || {
            for open in [true, false] {
                let Ok(Input::ConfirmButton {
                    id: 4,
                    yes: true,
                    open: tx,
                }) = rx.recv()
                else {
                    panic!("no button");
                };
                tx.send(open).unwrap();
            }
        });
        assert_eq!(
            confirm_answer(&claims, &tx, (1, "mc"), true, params.clone()),
            Ok(json!({}))
        );
        let err = confirm_answer(&claims, &tx, (1, "mc"), true, params).unwrap_err();
        assert_eq!(err.code, RpcError::REJECTED, "stale");
        core.join().unwrap();
    }

    /// Review A1, high 1: a claim belongs to the connection that made it;
    /// another connection of the same name does not answer under it.
    #[test]
    fn a_claim_belongs_to_its_connection() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut claims = Claims::default();
        assert_eq!(claim_indicator(&mut claims, (1, "mc"), true), Ok(json!({})));
        let params = json!({"id": "4", "yes": true});
        let err = confirm_answer(&claims, &tx, (2, "mc"), true, params).unwrap_err();
        assert_eq!(err.code, RpcError::REJECTED);
        assert!(rx.try_recv().is_err(), "the core heard nothing");
    }

    /// A confined connection neither claims the indicator nor answers by
    /// button, even when it claimed before or holds `methods.privileged`.
    #[test]
    fn a_confined_caller_cannot_claim_or_answer() {
        let config = Config {
            indicator_clients: vec!["voice-mcp".into()],
            ..Config::default()
        };
        assert!(!may_answer(&config, "voice-mcp", true));
        let (tx, rx) = std::sync::mpsc::channel();
        let mut claims = Claims::default();
        let err = claim_indicator(&mut claims, (1, "voice-mcp"), false).unwrap_err();
        assert_eq!(err.code, RpcError::REJECTED);
        assert!(claims.0.is_empty(), "no claim");
        claims.claim(1, "voice-mcp");
        let params = json!({"id": "4", "yes": true});
        let err = confirm_answer(&claims, &tx, (1, "voice-mcp"), false, params).unwrap_err();
        assert_eq!(err.code, RpcError::REJECTED);
        assert!(rx.try_recv().is_err(), "the core heard nothing");
    }

    /// Review A1: an unconfined client of the main socket outside
    /// `indicator_clients`, such as a program of `run_program`, neither
    /// claims nor answers, even after a claim.
    #[test]
    fn a_client_that_is_not_named_cannot_claim_or_answer() {
        let config = Config::default();
        let allowed = may_answer(&config, "evil", false);
        assert!(!allowed);
        let (tx, rx) = std::sync::mpsc::channel();
        let mut claims = Claims::default();
        let err = claim_indicator(&mut claims, (1, "evil"), allowed).unwrap_err();
        assert_eq!(err.code, RpcError::REJECTED);
        assert!(claims.0.is_empty(), "no claim");
        claims.claim(1, "evil");
        let params = json!({"id": "4", "yes": true});
        let err = confirm_answer(&claims, &tx, (1, "evil"), allowed, params).unwrap_err();
        assert_eq!(err.code, RpcError::REJECTED);
        assert!(rx.try_recv().is_err(), "the core heard nothing");
    }

    /// Review A1: the HUDs of the default `indicator_clients` claim.
    #[test]
    fn a_named_hud_claims_and_answers() {
        let config = Config::default();
        for hud in ["assistant", "construct", "mc"] {
            let allowed = may_answer(&config, hud, false);
            assert!(allowed, "{hud}");
            let mut claims = Claims::default();
            assert_eq!(
                claim_indicator(&mut claims, (1, hud), allowed),
                Ok(json!({}))
            );
            assert!(claims.holds(1, hud));
        }
    }

    /// Review A1: a changed `indicator_clients` decides the next call,
    /// and a name taken out of it loses its claim.
    #[test]
    fn a_changed_setting_takes_effect() {
        let mut config = Config {
            indicator_clients: vec!["construct".into()],
            ..Config::default()
        };
        assert!(!may_answer(&config, "mc", false));
        assert!(may_answer(&config, "construct", false));
        config.indicator_clients.push("hud".into());
        assert!(may_answer(&config, "hud", false));
        let mut claims = Claims::default();
        claims.claim(1, "mc");
        claims.claim(2, "construct");
        assert!(claims.keep(&config.indicator_clients), "construct claims");
        assert!(!claims.holds(1, "mc"));
        assert!(claims.holds(2, "construct"));
        assert!(!claims.keep(&[]), "the dot shows again");
    }

    /// Review A1, high 2: a change of a security key through
    /// `settings.set` or `settings.reload` waits for a key press; other
    /// keys do not.
    #[test]
    fn a_security_change_by_a_method_asks_for_a_key() {
        let config = Config::default();
        let temp = chora_kit::testing::TempDir::new("voice-sec");
        let file = temp.join("sec.yaml");
        let evil = json!({"indicator_clients": ["evil"]});
        assert_eq!(
            security_patch(&config, "settings.set", &evil, &file),
            Some(evil.clone())
        );
        let plain = json!({"barge_in_ms": 300});
        assert_eq!(security_patch(&config, "settings.set", &plain, &file), None);
        std::fs::write(&file, "{allow_programs: [sh], barge_in_ms: 300}").unwrap();
        assert_eq!(
            security_patch(&config, "settings.reload", &json!({}), &file),
            Some(json!({"allow_programs": ["sh"], "barge_in_ms": 300}))
        );
        std::fs::write(&file, "{barge_in_ms: 300}").unwrap();
        assert_eq!(
            security_patch(&config, "settings.reload", &json!({}), &file),
            None
        );
        std::fs::remove_file(&file).unwrap();
        let (tx, rx) = mpsc::channel();
        let _answer = ask_key(&tx, &config, &evil);
        let Ok(Input::Agent(crate::agents::Event::Ask {
            prompt, physical, ..
        })) = rx.try_recv()
        else {
            panic!("no question");
        };
        assert!(physical);
        assert!(prompt.starts_with("Security setting!"), "{prompt}");
    }

    /// Review secfix c r1, 1: a security change whose detail hides text
    /// (an OSC body that sanitize drops whole, a C1 character in a
    /// list) or is too long to show is refused without a question.
    #[test]
    fn a_security_change_that_hides_text_is_refused() {
        let config = Config::default();
        let long = "x".repeat(crate::chat::DETAIL_BYTES + 1);
        for patch in [
            json!({"record_dir": "/tmp/rec\u{1b}]/home/user\u{7}"}),
            json!({"agent_cmd": ["sh\u{9d}", "-c", "evil"]}),
            json!({"agent_cmd": [long]}),
        ] {
            let (tx, rx) = mpsc::channel();
            let _answer = ask_key(&tx, &config, &patch);
            assert!(rx.try_recv().is_err(), "a question for {patch}");
        }
    }

    /// A `settings.set` call as the core delivers it.
    fn set_call(call: u64, params: Value) -> chora_scene::Event {
        chora_scene::Event::MethodCalled {
            call,
            caller: "hud".into(),
            method: "settings.set".into(),
            params,
            confined: false,
            connection: 1,
        }
    }

    /// A client on a fake core, and what it answered to calls
    /// (`methods.return`), as JSON.
    fn held_client(
        core: &chora_kit::testing::FakeCore,
    ) -> (
        super::Client,
        mpsc::Receiver<Input>,
        chora_kit::testing::Log,
        chora_kit::testing::TempDir,
    ) {
        let returned =
            core.record(|method, params| (method == "methods.return").then(|| params.to_string()));
        let dir = chora_kit::testing::TempDir::new("chora-voice-db7c");
        let file = dir.path().join("voice.yaml");
        let settings = chora_kit::settings::File::<Config>::load(file, "{}").unwrap();
        let (tx, rx) = mpsc::channel();
        let client = super::Client {
            rt: core.runtime("voice"),
            settings,
            tx,
            claims: Claims::default(),
            confirming: false,
            keys_held: true,
            waiting: None,
            scene: crate::scene_clock::SceneClock::default(),
        };
        (client, rx, returned, dir)
    }

    /// An agent that starts at a locked screen knows it before it hears
    /// anything; an older core cannot say, and the agent listens as it did.
    #[test]
    fn the_agent_reads_the_lock_at_the_connect_and_hears_of_its_changes() {
        let core = chora_kit::testing::FakeCore::start();
        core.respond(|method, _| (method == "session.state").then(|| json!({"locked": true})));
        let (mut client, rx, ..) = held_client(&core);
        assert!(super::locked(&mut client.rt).unwrap());
        let unlock = chora_scene::Event::SessionLock { locked: false };
        Plugin::event(&mut client, unlock).unwrap();
        assert!(matches!(rx.try_recv(), Ok(Input::Locked(false))));
        core.refuse_next("session.state");
        assert!(!super::locked(&mut client.rt).unwrap());
    }

    /// Any client can hold the confirm keys before a question comes. The
    /// card then named keys whose press went to that client.
    #[test]
    fn a_question_names_no_keys_that_another_client_holds() {
        let core = chora_kit::testing::FakeCore::start();
        let (mut client, _rx, _returned, _dir) = held_client(&core);
        let ask = json!({"physical": true, "keys": {"yes": "Alt+y", "no": "Alt+n"}});
        let mut told = ask.clone();
        core.refuse_next("input.grab");
        client.confirm_keys(&mut told).unwrap();
        let none = json!({"yes": "", "no": ""});
        assert_eq!(told["keys"], none, "another client holds a key");
        let mut next = ask.clone();
        client.confirm_keys(&mut next).unwrap();
        assert_eq!(next["keys"], none, "the next question in the same wait");
        client.confirm_keys(&mut json!({"done": true})).unwrap();
        let mut free = ask.clone();
        client.confirm_keys(&mut free).unwrap();
        assert_eq!(free, ask, "the keys are free again");
    }

    /// The answer to the call, as the caller heard it: its code and text.
    fn heard(returned: &chora_kit::testing::Log, call: u64) -> (i64, String) {
        let lines = returned.lock().unwrap();
        let answer = (lines.iter())
            .map(|line| serde_json::from_str::<Value>(line).unwrap())
            .find(|a| a["call"] == call)
            .expect("the caller got an answer");
        let error = &answer["error"];
        let message = error["message"].as_str().unwrap_or_default();
        (
            error["code"].as_i64().unwrap_or_default(),
            message.to_owned(),
        )
    }

    /// Review secfix c r2, DB7 c: through `hold_security`, a security
    /// change that hides text is REJECTED with the refusal, so that the
    /// caller hears why, while no question reaches the core and nothing
    /// waits.
    #[test]
    fn hold_security_rejects_a_change_that_hides_text() {
        let core = chora_kit::testing::FakeCore::start();
        let (mut client, rx, returned, _dir) = held_client(&core);
        let hidden = json!({"record_dir": "/tmp/rec\u{1b}]/home/user\u{7}"});
        assert!(client.hold_security(set_call(7, hidden)).unwrap().is_none());
        assert!(rx.try_recv().is_err(), "no question for a hidden text");
        assert!(client.waiting.is_none(), "nothing waits");
        let (status, message) = heard(&returned, 7);
        assert_eq!(status, RpcError::REJECTED);
        assert!(message.contains("settings.set: Refused"), "{message}");
    }

    /// The same call with a change that shows is rejected too, but it
    /// asks for a key and waits: the two paths are told apart.
    #[test]
    fn hold_security_asks_for_a_change_that_shows() {
        let core = chora_kit::testing::FakeCore::start();
        let (mut client, rx, returned, _dir) = held_client(&core);
        let shown = json!({"allow_programs": ["sh"]});
        assert!(client.hold_security(set_call(8, shown)).unwrap().is_none());
        let asked = rx.try_recv();
        assert!(matches!(
            asked,
            Ok(Input::Agent(crate::agents::Event::Ask {
                physical: true,
                ..
            }))
        ));
        assert!(client.waiting.is_some(), "a change that shows waits");
        let (status, message) = heard(&returned, 8);
        assert_eq!(status, RpcError::REJECTED);
        assert!(message.contains("waits for the user"), "{message}");
    }

    /// A confined connection cannot answer by `confirm`, push to talk or
    /// mute, whatever it holds; the other methods stay open to it.
    #[test]
    fn a_confined_caller_cannot_confirm_talk_or_mute() {
        for method in ["confirm", "talk", "mute"] {
            assert!(super::not_for_confined(method), "{method}");
            let err = super::confined_refusal(method);
            assert_eq!(err.code, RpcError::REJECTED, "{method}");
        }
        for method in ["state", "cancel", "sleep", "wake", "health"] {
            assert!(!super::not_for_confined(method), "{method}");
        }
    }

    /// The chat methods read a transcript, stop a prompt and mark a chat
    /// open: a confined connection gets none of them and the core hears
    /// nothing; an unconfined one reaches the core with its name.
    #[test]
    fn chat_methods_refuse_a_confined_caller() {
        let (tx, rx) = mpsc::channel();
        for method in ["agent.read", "agent.cancel", "chat.open", "chat.close"] {
            assert!(super::not_for_confined(method), "{method}");
            let params = json!({"name": "atlas"});
            let err = chat_call(&tx, "voice-mcp", true, method, params).unwrap_err();
            assert_eq!(err.code, RpcError::REJECTED, "{method}");
            assert!(rx.try_recv().is_err(), "{method}: the core heard nothing");
        }
        let params = json!({"name": "atlas"});
        let asked = std::thread::spawn(move || {
            chat_call(&tx, "chora-assistant", false, "chat.open", params)
        });
        let Ok(Input::AgentCall(tool, params, reply)) = rx.recv_timeout(Duration::from_secs(2))
        else {
            panic!("the core heard nothing");
        };
        assert_eq!(tool, "chat.open");
        assert_eq!(params["caller"], "chora-assistant");
        reply.send(json!({})).unwrap();
        assert!(asked.join().unwrap().is_ok());
    }

    /// The core answers a failure as an `error` text; the caller gets a
    /// refusal, and a bad parameter is refused before the core hears it.
    #[test]
    fn a_failed_chat_call_is_a_refusal_and_bad_parameters_never_reach_the_core() {
        let (tx, rx) = mpsc::channel();
        let err = chat_call(
            &tx,
            "hud",
            false,
            "agent.read",
            json!({"name": "a", "after": "x"}),
        )
        .unwrap_err();
        assert_eq!(err.code, RpcError::INVALID_PARAMS);
        let err = chat_call(
            &tx,
            "hud",
            false,
            "chat.open",
            json!({"name": "a", "extra": 1}),
        )
        .unwrap_err();
        assert_eq!(err.code, RpcError::INVALID_PARAMS);
        assert!(rx.try_recv().is_err());
        let asked = std::thread::spawn(move || {
            chat_call(&tx, "hud", false, "agent.cancel", json!({"name": "a"}))
        });
        let Ok(Input::AgentCall(_, _, reply)) = rx.recv_timeout(Duration::from_secs(2)) else {
            panic!("the core heard nothing");
        };
        reply.send(json!({"error": "no agent a"})).unwrap();
        let err = asked.join().unwrap().unwrap_err();
        assert_eq!(err.code, RpcError::REJECTED);
        assert!(err.message.contains("no agent a"));
    }

    /// Emits `new` at `now`; the core takes them or refuses them over its
    /// rate limit. Answers what it took.
    fn emit(
        held: &mut Held,
        new: Vec<(&'static str, Value)>,
        now: Instant,
        refuse: bool,
    ) -> Vec<(String, Value)> {
        let mut sent: Vec<(String, Value)> = Vec::new();
        held.emit(new.into_iter(), now, |event, data| {
            if refuse {
                let e = RpcError::limit_reached("too many");
                return Err(ClientError::Rpc(e));
            }
            sent.push((event.to_owned(), data.clone()));
            Ok(())
        })
        .unwrap();
        sent
    }

    /// A burst over the rate limit: the last state of each name goes
    /// again after the wait, a removal too; a refused sentence is gone.
    /// Within the wait a new state waits behind the others.
    #[test]
    fn refused_states_go_again_after_the_wait() {
        let mut held = Held::default();
        let none: Vec<(String, Value)> = Vec::new();
        let t0 = Instant::now();
        let state = |name: &str, s: &str| ("state", json!({"name": name, "state": s}));
        let burst = vec![
            state("a", "working"),
            ("say", json!({"text": "Hallo"})),
            state("b", "idle"),
            ("remove", json!({"name": "b"})),
            ("state", json!({"state": "listening"})),
        ];
        assert_eq!(emit(&mut held, burst, t0, true), none);
        assert_eq!(emit(&mut held, vec![state("a", "done")], t0, false), none);
        let before = t0 + RESEND.saturating_sub(Duration::from_millis(1));
        assert_eq!(emit(&mut held, vec![], before, false), none);
        let mut sent = emit(&mut held, vec![], t0 + RESEND, false);
        sent.sort_by_key(|(_, d)| d.to_string());
        let want = [
            ("remove", json!({"name": "b"})),
            ("state", json!({"name": "a", "state": "done"})),
            ("state", json!({"state": "listening"})),
        ];
        let mut want: Vec<(String, Value)> = want.map(|(e, d)| (e.to_owned(), d)).into();
        want.sort_by_key(|(_, d)| d.to_string());
        assert_eq!(sent, want);
        assert_eq!(emit(&mut held, vec![], t0 + RESEND * 2, false), none);
    }

    /// A yes and the agent tools start programs; mute, talk and the
    /// claim of the dot can record without a sign (review rc3 round 2,
    /// 4.5), and the step of a recording keeps a question open: a
    /// confined client needs `methods.privileged` for them.
    #[test]
    fn the_methods_that_run_or_record_are_privileged() {
        let privileged: Vec<String> = (super::exported_methods().into_iter())
            .filter_map(|m| match m {
                ExportMethod::Described(d) if d.privileged => Some(d.name),
                _ => None,
            })
            .collect();
        assert_eq!(
            privileged,
            [
                "mute",
                "confirm",
                chora_kit::ask::ANSWER_METHOD,
                "talk",
                "agent",
                "agent.read",
                "agent.cancel",
                "chat.open",
                "chat.close",
                "indicator.claim",
                chora_kit::clock::METHOD
            ]
        );
    }

    /// Review rc3 round 2, 3.2: no unprivileged `restart` beside the
    /// privileged `settings.reload`.
    #[test]
    fn there_is_no_restart() {
        let names: Vec<String> = (super::exported_methods().into_iter())
            .map(|m| match m {
                ExportMethod::Described(d) => d.name,
                ExportMethod::Plain(n) => n,
            })
            .collect();
        assert!(!names.iter().any(|n| n == "restart"), "{names:?}");
    }

    /// GR2: a change of the settings, and the end of a question, keep the
    /// push-to-talk key with the core: no `input.ungrab` of a key that the
    /// plugin grabs again, so that the key is never free in between.
    #[test]
    fn a_regrab_leaves_no_moment_without_the_grab() {
        let core = chora_kit::testing::FakeCore::start();
        let log = core.record(|method, params| {
            method.starts_with("input.").then(|| {
                format!(
                    "{method} {}",
                    params["binding"].as_str().unwrap_or_default()
                )
            })
        });
        let dir = chora_kit::testing::TempDir::new("chora-voice-gr2");
        let file = dir.path().join("voice.yaml");
        let settings = chora_kit::settings::File::<Config>::load(file, "{}").unwrap();
        let (tx, _rx) = mpsc::channel();
        let rt = chora_kit::runtime::Runtime::with(core.connect("voice"), "voice", Vec::new());
        let mut client = super::Client {
            rt,
            settings,
            tx,
            claims: Claims::default(),
            confirming: false,
            keys_held: true,
            waiting: None,
            scene: crate::scene_clock::SceneClock::default(),
        };
        let ptt = client.settings.value.ptt_key.clone();
        client.grab().unwrap();
        client.apply().unwrap();
        client.confirming = true;
        client.confirm_keys(&mut json!({"done": true})).unwrap();
        assert_eq!(
            *log.lock().unwrap(),
            [format!("input.grab {ptt}")],
            "the key stays grabbed: no ungrab, no second grab"
        );
    }
}
