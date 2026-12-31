//! The connection skeleton that every plugin repeats: `hello` with the
//! name of the plugin, calls, node queries, and a transaction that
//! tolerates a surface that closed between the event and the answer.

use std::time::Duration;

use chora_scene::{
    Command, Event, Node, OutputInfo,
    ipc::{Client, ClientError, Hello, Query, RpcError},
};

use serde_json::Value;

/// How long [`Conn::call_agent`] waits for the voice agent: its own bound
/// for the core is one second (`ANSWER` in services/voice client.rs) and
/// an answer inside it must not count as failed, so this is that bound
/// plus half a second; still below the five seconds of a reservation.
pub const AGENT_DEADLINE: Duration = Duration::from_millis(1500);

/// How long [`Conn::call_method`] waits for a peer: well below the five
/// seconds of a handover reservation (state.rs `RESERVATION`).
pub const CALL_DEADLINE: Duration = Duration::from_millis(800);

/// A connection with the name of the plugin, for the log lines.
pub struct Conn {
    client: Client,
    name: String,
    /// Whether the plugin handles a method call of a confined caller now.
    pub(crate) serving_confined: bool,
}

impl Conn {
    /// Connects to the socket in `CHORA_SOCKET` and sends `hello` with
    /// `resume`: a restart of the plugin takes its nodes again, and a
    /// second instance must not take the nodes of a running one.
    ///
    /// # Errors
    ///
    /// The socket is missing or fails, or the core refuses the `hello`.
    pub fn connect(name: &str) -> Result<Self, ClientError> {
        let path = std::env::var_os(chora_scene::ipc::SOCKET_ENV).ok_or(ClientError::NoSocket)?;
        Self::connect_at(name, path.as_ref())
    }

    /// Connects as [`Self::connect`] does, to the socket at `path`; for
    /// the tests of a plugin against a fake core.
    ///
    /// # Errors
    ///
    /// The socket fails, or the core refuses the `hello`.
    pub fn connect_at(name: &str, path: &std::path::Path) -> Result<Self, ClientError> {
        Self::hello(name, path, true)
    }

    /// Connects for a call or two, as a program that asks and ends: it has
    /// no nodes to keep, so that the program may run more than once at the
    /// same time, where the core refuses a second [`Self::connect`].
    ///
    /// # Errors
    ///
    /// No socket is named, the socket fails, or the core refuses the
    /// `hello`.
    pub fn visit(name: &str) -> Result<Self, ClientError> {
        let path = std::env::var_os(chora_scene::ipc::SOCKET_ENV).ok_or(ClientError::NoSocket)?;
        Self::hello(name, path.as_ref(), false)
    }

    fn hello(name: &str, path: &std::path::Path, resume: bool) -> Result<Self, ClientError> {
        let hello = Hello {
            name: name.into(),
            resume,
            ..Hello::default()
        };
        Ok(Self {
            client: Client::connect(path, &hello)?,
            name: name.into(),
            serving_confined: false,
        })
    }

    /// Whether the core renders in software, as on llvmpipe, so that a
    /// plugin can choose a cheaper look.
    #[must_use]
    pub fn software(&self) -> bool {
        self.client.software()
    }

    /// The client name of the plugin.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// An activation token of the plugin for [`crate::launch::run`] and
    /// [`crate::launch`]. It carries the act of the person when the act
    /// went to this plugin: a key or button it grabbed, a key to its node
    /// or a press on its node. `None` when the core refuses one, and while
    /// the plugin handles a method call of a confined caller, so that such
    /// a caller never turns an earlier act of the person into a token; the
    /// core refuses the stamp then too.
    pub fn activation_token(&mut self) -> Option<String> {
        if self.serving_confined {
            return None;
        }
        let answer: Value = self.call("activation.token", Value::Null).ok()?;
        answer["token"].as_str().map(str::to_owned)
    }

    /// Subscribes the connection to events of the core, for a short-lived
    /// client (a launch) that reads them with [`Self::next_event_timeout`];
    /// a plugin subscribes with its runtime.
    ///
    /// # Errors
    ///
    /// The socket fails, or the core answers with an error.
    pub fn listen(&mut self, events: &[&str]) -> Result<(), ClientError> {
        self.call::<_, Value>("events.subscribe", serde_json::json!({ "events": events }))
            .map(drop)
    }

    /// The outputs of the core.
    ///
    /// # Errors
    ///
    /// The socket fails, or the core answers with an error.
    pub fn outputs(&mut self) -> Result<Vec<OutputInfo>, ClientError> {
        self.call("output.list", Value::Null)
    }

    /// Sends a request and waits for its response.
    ///
    /// # Errors
    ///
    /// The socket fails, or the core answers with an error.
    pub fn call<P: serde::Serialize, R: serde::de::DeserializeOwned>(
        &mut self,
        method: &str,
        params: P,
    ) -> Result<R, ClientError> {
        self.client.call(method, params)
    }

    /// Calls a method of the core as [`Self::call`] does, and gives up
    /// after `timeout` without an answer.
    ///
    /// # Errors
    ///
    /// The socket fails, the core answers with an error, or the time ends.
    pub fn call_within<P: serde::Serialize, R: serde::de::DeserializeOwned>(
        &mut self,
        method: &str,
        params: P,
        timeout: Duration,
    ) -> Result<R, ClientError> {
        self.client.call_within(method, params, timeout)
    }

    /// Calls `method` of the plugin `client` through `methods.call` and
    /// gives up after [`CALL_DEADLINE`]. A look serves frames and keys on
    /// one thread, so a peer that does not answer must not hold it: the
    /// core waits ten seconds for a peer, a handover reservation lasts
    /// five. The caller logs what failed and leaves things where they are.
    ///
    /// # Errors
    ///
    /// The socket fails, the peer or the core answers with an error, or
    /// the peer does not answer within [`CALL_DEADLINE`].
    pub fn call_method<R: serde::de::DeserializeOwned>(
        &mut self,
        client: &str,
        method: &str,
        params: impl serde::Serialize,
    ) -> Result<R, ClientError> {
        let call = serde_json::json!({"client": client, "method": method, "params": params});
        self.call_within("methods.call", call, CALL_DEADLINE)
    }

    /// Calls `method` of the voice agent `client` as [`Self::call_method`]
    /// does, but waits [`AGENT_DEADLINE`]: the agent has its own answer
    /// bound, and an answer inside it must reach the caller.
    ///
    /// # Errors
    ///
    /// As [`Self::call_method`], with the longer wait.
    pub fn call_agent<R: serde::de::DeserializeOwned>(
        &mut self,
        client: &str,
        method: &str,
        params: impl serde::Serialize,
    ) -> Result<R, ClientError> {
        let call = serde_json::json!({"client": client, "method": method, "params": params});
        self.call_within("methods.call", call, AGENT_DEADLINE)
    }

    /// Sends all calls at once and waits for their answers in one round
    /// trip, as a plugin does that asks the core several things in a row
    /// (`output.add` for each face of a cube). Each answer stands in the
    /// place of its call; an error answers that call alone.
    ///
    /// # Errors
    ///
    /// The socket fails or closes.
    pub fn call_all(
        &mut self,
        calls: &[(&str, Value)],
    ) -> Result<Vec<Result<Value, RpcError>>, ClientError> {
        self.client.call_all(calls)
    }

    /// Answers a call of an exported method.
    ///
    /// # Errors
    ///
    /// The socket fails.
    pub fn answer(
        &mut self,
        call: u64,
        result: Result<Value, RpcError>,
    ) -> Result<(), ClientError> {
        self.client.answer(call, result)
    }

    /// The next event, from the socket.
    ///
    /// # Errors
    ///
    /// The socket fails or closes.
    pub fn next_event(&mut self) -> Result<Event, ClientError> {
        self.client.next_event()
    }

    /// The next event, or `None` after `timeout` without one. The timeout
    /// drives the clock and the frames of the effects.
    ///
    /// # Errors
    ///
    /// The socket fails or closes.
    pub fn next_event_timeout(&mut self, timeout: Duration) -> Result<Option<Event>, ClientError> {
        self.client.next_event_timeout(timeout)
    }

    /// Applies a transaction and returns the error of the core, if any.
    ///
    /// # Errors
    ///
    /// The socket fails.
    pub fn try_apply(&mut self, commands: Vec<Command>) -> Result<Option<RpcError>, ClientError> {
        self.client.apply(commands)
    }

    /// Applies a transaction. A rejected transaction only logs: a surface
    /// can disappear between an event and the answer to it.
    ///
    /// # Errors
    ///
    /// The socket fails.
    pub fn apply(&mut self, commands: Vec<Command>) -> Result<(), ClientError> {
        if let Some(err) = self.try_apply(commands)?
            && !err.is_gone_surface()
        {
            eprintln!("{}: {err}", self.name);
        }
        Ok(())
    }

    /// Applies a change of nodes that may be gone, as a mark under the
    /// pointer that leaves because its button went; whether the change
    /// was made. Any other refusal logs.
    ///
    /// # Errors
    ///
    /// The socket fails.
    pub fn apply_if_there(&mut self, commands: Vec<Command>) -> Result<bool, ClientError> {
        let refused = self.try_apply(commands)?;
        if let Some(err) = &refused
            && err.code != RpcError::UNKNOWN_NODE
            && !err.is_gone_surface()
        {
            eprintln!("{}: {err}", self.name);
        }
        Ok(refused.is_none())
    }

    /// Removes the nodes that the core kept for the plugin since its last
    /// run, for a plugin that builds its scene anew: a kept node would make
    /// the create of the same id fail. Returns the nodes as they were.
    ///
    /// # Errors
    ///
    /// The socket fails, or a node cannot be read.
    pub fn take_kept(&mut self) -> Result<Vec<Node>, ClientError> {
        let kept = self.query(&format!("owner:{}", self.name))?;
        let owned = |id: &str| kept.iter().any(|node| node.id == id);
        let roots = (kept.iter())
            .filter(|node| node.parent.as_deref().is_none_or(|parent| !owned(parent)))
            .map(|node| Command::Remove {
                id: node.id.clone(),
                to: None,
            })
            .collect::<Vec<_>>();
        if !roots.is_empty() {
            self.apply(roots)?;
        }
        Ok(kept)
    }

    /// The nodes that match a selector.
    ///
    /// # Errors
    ///
    /// The socket fails, or a node cannot be read.
    pub fn query(&mut self, selector: &str) -> Result<Vec<Node>, ClientError> {
        let nodes: Vec<Value> = self.call("scene.query", Query::new(selector))?;
        nodes.into_iter().map(node).collect()
    }
}

/// A node of a query. The core leaves out `effects` when a node has none,
/// but `Node` needs the field, so it comes back here as an empty list.
fn node(mut value: Value) -> Result<Node, ClientError> {
    if let Some(object) = value.as_object_mut() {
        object
            .entry("effects")
            .or_insert_with(|| Value::Array(Vec::new()));
    }
    Ok(serde_json::from_value(value)?)
}

/// A core that answers from a script, for the tests of the kit.
#[cfg(test)]
pub(crate) mod fake_core {
    use std::{
        io::{BufRead, BufReader, Write},
        os::unix::net::UnixListener,
        path::PathBuf,
        sync::atomic::{AtomicU32, Ordering},
        thread::JoinHandle,
    };

    use serde_json::{Value, json};

    /// What the core answers to a request: a result, an error message, or
    /// nothing at all.
    pub(crate) enum Answer {
        Result(Value),
        Error(&'static str),
        Silence,
    }

    static COUNT: AtomicU32 = AtomicU32::new(0);

    /// Serves one connection with `script`, which gets the method and the
    /// parameters of each request, until the client leaves. The thread
    /// returns the methods that came. The socket goes from the disk as soon as
    /// the client is in: a file left behind would refuse a later test process
    /// with the same number.
    pub(crate) fn serve(
        script: impl Fn(&str, &Value) -> Answer + Send + 'static,
    ) -> (PathBuf, JoinHandle<Vec<String>>) {
        let path = std::env::temp_dir().join(format!(
            "chora-kit-fake-{}-{}.sock",
            std::process::id(),
            COUNT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_file(&path);
        let listener = UnixListener::bind(&path).expect("bind the fake core");
        let socket = path.clone();
        let thread = std::thread::spawn(move || {
            let (stream, _) = listener.accept().expect("a client");
            let _ = std::fs::remove_file(&socket);
            let mut writer = stream.try_clone().expect("clone");
            let mut methods = Vec::new();
            for line in BufReader::new(stream).lines().map_while(Result::ok) {
                let request: Value = serde_json::from_str(&line).expect("json");
                let method = request["method"].as_str().unwrap_or_default().to_owned();
                let id = request["id"].clone();
                let reply = match script(&method, &request["params"]) {
                    Answer::Result(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
                    Answer::Error(message) => {
                        json!({"jsonrpc": "2.0", "id": id, "error": {"code": 1, "message": message}})
                    }
                    Answer::Silence => {
                        methods.push(method);
                        continue;
                    }
                };
                methods.push(method);
                writeln!(writer, "{reply}").expect("reply");
            }
            methods
        });
        (path, thread)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::testing::FakeCore;

    /// The calls go out together and each answer stands in the place of its
    /// call: a refused one fails alone, the others pass.
    #[test]
    fn call_all_answers_each_call_in_its_place() {
        let core = FakeCore::start();
        let mut conn = core.connect("test");
        core.refuse_next("events.emit");
        let calls: Vec<(&str, Value)> = vec![
            ("input.grab", json!({"binding": 1})),
            ("events.emit", json!({"name": "a"})),
            ("input.grab", json!({"binding": 3})),
        ];
        let answers = conn.call_all(&calls).unwrap();
        assert_eq!(answers.len(), 3);
        assert_eq!(answers[0].as_ref().ok(), Some(&json!(1)));
        assert!(answers[1].is_err(), "{answers:?}");
        assert_eq!(answers[2].as_ref().ok(), Some(&json!(3)));
        let after: Value = conn.call("input.grab", json!({"binding": 4})).unwrap();
        assert_eq!(after, json!(4), "a call after them gets its own answer");
    }
}
