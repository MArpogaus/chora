//! A fake core for the tests of a plugin: the scene model of the core
//! behind a socket, without a renderer and without layout.
#![allow(
    clippy::unwrap_used,
    clippy::missing_panics_doc,
    reason = "a fake core for tests: a failure is a failed test"
)]

use std::{
    io::{BufRead, BufReader, Write},
    os::unix::net::{UnixListener, UnixStream},
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

use crate::{conn::Conn, runtime::Runtime};
use chora_scene::{Command, ipc::RpcError};

use serde_json::{Value, json};

pub mod look;
mod script;
mod stand_ins;

pub use chora_scene::testing::TempDir;

pub use stand_ins::stand_ins;

pub use script::{
    Script, Subject, created, created_asked, created_by, created_child, detach, output, owner,
    phases, surface,
};

/// The scene model of the fake core, shared with the test.
pub type Model = Arc<Mutex<Core>>;

/// The lines that a recorder of the fake core wrote, one per request.
pub type Log = Arc<Mutex<Vec<String>>>;

/// Gives the answer of a request, or `None` for the answer of the fake core.
type Responder = Arc<dyn Fn(&str, &Value) -> Option<Value> + Send + Sync>;

/// Gives the line that a request leaves in a log, or `None` for no line.
type Recorder = (
    Arc<dyn Fn(&str, &Value) -> Option<String> + Send + Sync>,
    Log,
);

/// What the fake core keeps of a connection.
#[derive(Default)]
pub struct Core {
    /// The scene that the plugin built.
    pub scene: chora_scene::Scene,
    /// The focus commands that the plugin sent.
    pub focuses: Vec<Option<String>>,
    /// The methods that the plugin called through `methods.call`.
    pub calls: Vec<String>,
    /// How often the plugin asked `scene.query`.
    pub queries: usize,
    /// How often the plugin waited for the core: the requests that it
    /// sends in one go (`Conn::call_all`) are one round trip.
    pub round_trips: usize,
    /// The selectors that the plugin asked `scene.query`, in order.
    pub selectors: Vec<String>,
    /// The parameters of each `methods.call`: client, method and params.
    pub called: Vec<Value>,
    /// The events that the plugin emitted through `events.emit`.
    pub emits: Vec<Value>,
    /// The methods whose next call fails, in the order that they were planted.
    pub refusals: Vec<(String, i64)>,
    /// The bindings that the plugin let go with `input.ungrab`.
    pub ungrabs: Vec<Value>,
    /// What `methods.call` answers for a method, by its name: looked up
    /// by client first, then by method, else null.
    pub answers: std::collections::HashMap<String, Value>,
    /// Whether `activation.token` mints a token; without, it answers null.
    pub mints_tokens: bool,
    /// Whether `scene.query` answers every selector; else only `id:`.
    pub selects: bool,
    /// The answers of `methods.call` by client and method: looked up by
    /// client first, then by method, else null.
    pub client_answers: Vec<((String, String), Value)>,
    /// The bindings that another client holds: their `input.grab` fails.
    pub held: Vec<String>,
    /// The bindings that the core grants only to a client that holds a
    /// claim, as it does for a pointer button that a window manager holds:
    /// without a claim their `input.grab` fails.
    pub held_without_claim: Vec<String>,
    /// The bindings whose key the core does not know: their `input.grab`
    /// fails with `INVALID_PARAMS`.
    unknown_keys: Vec<String>,
    /// The bindings that the plugin grabbed with `input.grab`.
    pub grabs: Vec<Value>,
    responders: Vec<Responder>,
    recorders: Vec<Recorder>,
}

/// A fake core on a socket of its own, with one model for the
/// connections to it.
pub struct FakeCore {
    path: PathBuf,
    model: Model,
}

impl FakeCore {
    /// Starts a fake core that answers on a new socket.
    ///
    /// # Panics
    ///
    /// The socket cannot be bound.
    #[must_use]
    pub fn start() -> Self {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let n = COUNT.fetch_add(1, Ordering::Relaxed);
        let path = chora_scene::testing::run_dir().join(format!("fake-core-{n}.sock"));
        let listener = UnixListener::bind(&path).unwrap();
        let model = Model::default();
        let shared = model.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let model = shared.clone();
                std::thread::spawn(move || serve(&stream, &model));
            }
        });
        Self { path, model }
    }

    /// The path of the socket, for a child process that reads it from
    /// `CHORA_SOCKET`.
    #[must_use]
    pub fn socket(&self) -> &std::path::Path {
        &self.path
    }

    /// Makes `scene.query` answer every selector (`kind:`, `owner:`, ...)
    /// from the model, as the core does; by default it answers `id:` only.
    #[must_use]
    pub fn selecting(self) -> Self {
        self.model.lock().unwrap().selects = true;
        self
    }

    /// Plants a refusal: the next call of `method` fails with
    /// `REJECTED`, as when the client of a method is gone. The call after
    /// it passes again.
    pub fn refuse_next(&self, method: &str) {
        let refusal = (method.to_owned(), RpcError::REJECTED);
        self.model.lock().unwrap().refusals.push(refusal);
    }

    /// As [`Self::refuse_next`] with `LIMIT_REACHED`, as when a client emits
    /// more events than the core takes in a second.
    pub fn limit_next(&self, method: &str) {
        let refusal = (method.to_owned(), RpcError::LIMIT_REACHED);
        self.model.lock().unwrap().refusals.push(refusal);
    }

    /// Plants the answer that every call of `method` through
    /// `methods.call` gets, as when the client that serves it is there.
    pub fn answer_with(&self, method: &str, answer: Value) {
        (self.model.lock().unwrap().answers).insert(method.to_owned(), answer);
    }

    /// Plants the answer of the method `method` of the client `client`
    /// for `methods.call`, as the state of voice; null without.
    pub fn answer_call(&self, client: &str, method: &str, answer: Value) {
        self.model
            .lock()
            .unwrap()
            .client_answers
            .push(((client.to_owned(), method.to_owned()), answer));
    }

    /// Plants a binding whose key the core does not know: the `input.grab`
    /// of it fails with `INVALID_PARAMS`.
    pub fn unknown_key(&self, binding: &str) {
        let mut core = self.model.lock().unwrap();
        core.unknown_keys.push(binding.into());
    }

    /// Plants a binding that another client holds: the `input.grab` of it
    /// fails with `REJECTED`, every time.
    pub fn hold(&self, binding: &str) {
        self.model.lock().unwrap().held.push(binding.to_owned());
    }

    /// Plants a binding that another client holds for the clients without a
    /// claim: the `input.grab` of it fails with `REJECTED` until the
    /// connection holds a claim of the scene, as the core does for a pointer
    /// button that a window manager shares (D55).
    pub fn hold_without_claim(&self, binding: &str) {
        (self.model.lock().unwrap().held_without_claim).push(binding.to_owned());
    }

    /// Plants a responder: it gets the method and the parameters of each
    /// request, and a `Some` is the result; with `None` the fake core
    /// answers as it does without it. The first responder that answers wins.
    pub fn respond(
        &self,
        responder: impl Fn(&str, &Value) -> Option<Value> + Send + Sync + 'static,
    ) {
        self.model
            .lock()
            .unwrap()
            .responders
            .push(Arc::new(responder));
    }

    /// Makes `output.list` answer with what `outputs` returns at each call,
    /// a JSON list of outputs: they change while the plugin starts.
    pub fn outputs_by(&self, outputs: impl Fn() -> Value + Send + Sync + 'static) {
        self.respond(move |method, _| (method == "output.list").then(&outputs));
    }

    /// Makes `output.list` answer with `outputs`, a JSON list of outputs.
    pub fn outputs(&self, outputs: Value) {
        self.respond(move |method, _| (method == "output.list").then(|| outputs.clone()));
    }

    /// Plants a recorder: `line` gets the method and the parameters of each
    /// request, and a `Some` is appended to the log that this returns.
    ///
    /// The recorders run under the lock of the model, before the fake core
    /// answers: `line` must not lock [`Self::model`] or call the core, or
    /// the test deadlocks; keep it to reading its arguments.
    #[must_use]
    pub fn record(
        &self,
        line: impl Fn(&str, &Value) -> Option<String> + Send + Sync + 'static,
    ) -> Log {
        let log = Log::default();
        (self.model.lock().unwrap().recorders).push((Arc::new(line), log.clone()));
        log
    }

    /// Records each list of events that a plugin subscribes, as JSON: the
    /// last one is what it listens for, and no other event reaches it.
    #[must_use]
    pub fn record_subscribed(&self) -> Log {
        self.record(|method, params| (method == "events.subscribe").then(|| params.to_string()))
    }

    /// Makes `activation.token` mint a new token on each call, as the
    /// core does for a plugin that holds an act.
    pub fn mint_tokens(&self) {
        self.model.lock().unwrap().mints_tokens = true;
    }

    /// The scene model, shared with the fake core.
    #[must_use]
    pub fn model(&self) -> Model {
        self.model.clone()
    }

    /// Connects a plugin named `name`.
    ///
    /// # Panics
    ///
    /// The connection fails.
    #[must_use]
    pub fn connect(&self, name: &str) -> Conn {
        Conn::connect_at(name, &self.path).unwrap()
    }

    /// A runtime of a plugin named `name`, on a connection to this fake
    /// core, with no outputs of its own: the one place where a test of a
    /// plugin connects (`plugins/clippy.toml` bans `Runtime::with` outside
    /// the kit).
    ///
    /// # Panics
    ///
    /// The connection fails.
    #[must_use]
    pub fn runtime<A>(&self, name: &str) -> Runtime<A> {
        Runtime::with(self.connect(name), name, Vec::new())
    }
}

impl Drop for FakeCore {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Answers the requests of one connection.
fn serve(stream: &UnixStream, model: &Model) {
    let mut writer = stream.try_clone().unwrap();
    let mut owner = String::new();
    let mut reader = BufReader::new(stream);
    loop {
        if reader.buffer().is_empty() {
            model.lock().unwrap().round_trips += 1;
        }
        let mut line = String::new();
        if !reader.read_line(&mut line).is_ok_and(|read| read > 0) {
            return;
        }
        let request: Value = serde_json::from_str(&line).unwrap();
        if request["method"] == "hello" {
            request["params"]["name"]
                .as_str()
                .unwrap_or_default()
                .clone_into(&mut owner);
        }
        let answer = match answer(model, &owner, &request) {
            Ok(result) => json!({"jsonrpc": "2.0", "id": request["id"], "result": result}),
            Err((code, message)) => json!({"jsonrpc": "2.0", "id": request["id"],
                "error": {"code": code, "message": message}}),
        };
        writeln!(writer, "{answer}").unwrap();
    }
}

/// What a request meets first: the recorders see it, a planted refusal or a
/// held binding fails it. The responders are those that may answer it.
fn admit(
    model: &Model,
    owner: &str,
    method: &str,
    params: &Value,
) -> Result<Vec<Responder>, (i64, String)> {
    let mut core = model.lock().unwrap();
    for (line, log) in &core.recorders {
        if let Some(line) = line(method, params) {
            log.lock().unwrap().push(line);
        }
    }
    if let Some(at) = core.refusals.iter().position(|(m, _)| m == method) {
        let (_, answer) = core.refusals.remove(at);
        return Err((answer, format!("{method} is refused")));
    }
    if method == "input.grab" {
        let binding = params["binding"].as_str().unwrap_or_default();
        if core.unknown_keys.iter().any(|unknown| unknown == binding) {
            return Err((RpcError::INVALID_PARAMS, "unknown key".to_owned()));
        }
        if core.held.iter().any(|held| held == binding) {
            return Err((RpcError::REJECTED, "held by another client".to_owned()));
        }
        if core.held_without_claim.iter().any(|held| held == binding)
            && !core.scene.holds_claim(owner)
        {
            return Err((RpcError::REJECTED, "held by claims".to_owned()));
        }
        core.grabs.push(params["binding"].clone());
    }
    Ok(core.responders.clone())
}

/// The overlay roots of the outputs that the commands put nodes on, as
/// the core keeps one for each output.
fn add_overlays(scene: &mut chora_scene::Scene, commands: &[Command]) {
    for command in commands {
        if let Command::Create { parent, .. } = command
            && let Some(output) = parent.strip_prefix("screen:")
        {
            scene.add_overlay(output);
        }
    }
}

fn answer(model: &Model, owner: &str, request: &Value) -> Result<Value, (i64, String)> {
    let params = &request["params"];
    let method = request["method"].as_str().unwrap_or_default();
    let responders = admit(model, owner, method, params)?;
    if method != "hello"
        && let Some(result) = responders.iter().find_map(|r| r(method, params))
    {
        return Ok(result);
    }
    match method {
        "hello" => Ok(json!({"version": chora_scene::ipc::VERSION})),
        "scene.apply" => {
            let commands: Vec<Command> =
                serde_json::from_value(params["commands"].clone()).unwrap();
            let mut core = model.lock().unwrap();
            core.focuses.extend(commands.iter().filter_map(|c| match c {
                Command::Focus { surface } => Some(surface.clone()),
                _ => None,
            }));
            add_overlays(&mut core.scene, &commands);
            match core.scene.apply(owner, &commands) {
                Ok(_) => Ok(Value::Null),
                Err(e) => Err((e.code(), e.to_string())),
            }
        }
        "activation.token" if model.lock().unwrap().mints_tokens => Ok(activation_token()),
        "input.grab" => Ok(params["binding"].clone()),
        "input.ungrab" => {
            let mut core = model.lock().unwrap();
            core.ungrabs.push(params["binding"].clone());
            Ok(Value::Null)
        }
        "methods.call" => {
            let method = params["method"].as_str().unwrap_or_default().to_owned();
            let mut core = model.lock().unwrap();
            core.calls.push(method.clone());
            core.called.push(params.clone());
            let client = params["client"].as_str().unwrap_or_default();
            let by_client = (core.client_answers.iter())
                .find(|((c, m), _)| c == client && *m == method)
                .map(|(_, answer)| answer.clone());
            Ok(by_client
                .or_else(|| core.answers.get(&method).cloned())
                .unwrap_or(Value::Null))
        }
        "output.list" => Ok(json!([])),
        "events.emit" => {
            model.lock().unwrap().emits.push(params.clone());
            Ok(Value::Null)
        }
        "scene.query" => Ok(query(
            model,
            params["selector"].as_str().unwrap_or_default(),
            params["filter"]["focused"].as_bool().unwrap_or(false),
        )),
        _ => Ok(Value::Null),
    }
}

/// A new activation token, as the core mints one for a plugin.
fn activation_token() -> Value {
    static TOKENS: AtomicUsize = AtomicUsize::new(0);
    let n = TOKENS.fetch_add(1, Ordering::Relaxed);
    json!({"token": format!("fake-token-{}-{n}", std::process::id())})
}

/// The nodes that a selector finds: every selector when the core selects,
/// else only `id:`; with `focused` only the node or surface that has the
/// keyboard.
fn query(model: &Model, selector: &str, focused: bool) -> Value {
    let mut core = model.lock().unwrap();
    core.queries += 1;
    core.selectors.push(selector.to_owned());
    let found: Vec<Value> = if core.selects {
        let selector = selector.parse::<chora_scene::Selector>().unwrap();
        (core.scene.query(&selector).into_iter())
            .filter_map(|n| serde_json::to_value(n).ok())
            .collect()
    } else {
        let id = selector.strip_prefix("id:");
        (id.and_then(|id| core.scene.node(id)))
            .and_then(|n| serde_json::to_value(n).ok())
            .into_iter()
            .collect()
    };
    let focus = [core.scene.focused_surface(), core.scene.focused_node()];
    let found: Vec<Value> = found
        .into_iter()
        .filter(|n| !focused || focus.contains(&n["id"].as_str()))
        .collect();
    Value::Array(found)
}

/// The `focus.changed` of the core that focuses `surface`, or nothing,
/// for the cells of a look (`kit::wm::focus` reads it).
#[must_use]
pub fn focus_changed(surface: Option<&str>) -> chora_scene::Event {
    chora_scene::Event::FocusChanged {
        surface: surface.map(String::from),
    }
}

/// Writes a setting of the system next to the settings file `look`.
///
/// # Panics
///
/// The file cannot be written, or there is no such setting.
pub fn write_system(look: &std::path::Path, key: &str, value: impl Into<Value>) {
    crate::system::set_beside(look, key, value.into()).unwrap();
}

/// Whether a window that is grabbed now wobbles.
pub fn wobbles(driver: &mut crate::effects::Driver) -> bool {
    let target = crate::effects::Target {
        node: "w".into(),
        origin: [0.0; 2],
        size: [400.0, 300.0],
        set_size: false,
    };
    driver.grab("w", &target, [20.0, 10.0]);
    let wobbles = driver.animating();
    driver.cancel("w");
    wobbles
}

/// Changes a setting of the system next to the settings file `look` and
/// hands the plugin its event, on the way of a real one.
///
/// # Panics
///
/// The file cannot be written, or the plugin fails.
pub fn set_system<P: crate::runtime::Plugin>(
    plugin: &mut P,
    look: &std::path::Path,
    key: &str,
    value: impl Into<Value>,
) {
    let value = value.into();
    write_system(look, key, value.clone());
    let event = chora_scene::Event::Emitted {
        event: crate::system::EVENT.into(),
        client: "choractl".into(),
        data: json!({"key": key, "value": value}),
    };
    crate::runtime::dispatch(plugin, event).unwrap();
}

/// Loads the settings file of a look as the release 0.9.0-rc.3 shipped it,
/// and each of its keys alone, as that release saved only what a person
/// changed: whoever updates keeps theirs. Answers the settings of the whole.
#[must_use]
pub fn release_settings<S: crate::settings::Settings>(name: &str, default: &'static str) -> S {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/configs/0.9.0-rc.3")
        .join(name);
    let text = std::fs::read_to_string(&path).unwrap();
    let all = crate::settings::value_of(&text).unwrap();
    let dir = TempDir::new("release");
    for (key, value) in all.as_object().unwrap() {
        let alone = dir.path().join(name);
        std::fs::write(&alone, json!({key: value}).to_string()).unwrap();
        let file = crate::settings::File::<S>::load(alone, default).unwrap();
        assert_eq!(file.broken(), None, "{key} alone");
    }
    let file = crate::settings::File::<S>::load(path, default).unwrap();
    assert_eq!(file.broken(), None);
    file.value
}

/// The text of a page of `docs/`, for a test that tries what it says.
#[must_use]
pub fn docs_page(name: &str) -> String {
    let docs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    std::fs::read_to_string(docs.join(name)).unwrap()
}

/// Whether the model has a node.
pub fn has(model: &Model, id: &str) -> bool {
    model.lock().unwrap().scene.node(id).is_some()
}

/// The text of a text node of the model.
pub fn text(model: &Model, id: &str) -> Option<String> {
    model.lock().unwrap().scene.node(id)?.props.text.clone()
}

/// The variable that tells a test that it runs as the child of
/// [`stderr_of`].
const CHILD: &str = "CHORA_TEST_STDERR_CHILD";

/// True in the child process of [`stderr_of`]: the test prints what it
/// pins and returns.
#[must_use]
pub fn in_child() -> bool {
    std::env::var_os(CHILD).is_some()
}

/// What the test `test` of the running test binary writes to stderr:
/// the binary runs again with only that test, which sees [`in_child`].
/// Use it to pin a line of a log.
#[must_use]
pub fn stderr_of(test: &str) -> String {
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test, "--nocapture", "--test-threads=1"])
        .env(CHILD, "1")
        .output()
        .unwrap();
    assert!(out.status.success(), "the child test {test} failed");
    String::from_utf8(out.stderr).unwrap()
}
