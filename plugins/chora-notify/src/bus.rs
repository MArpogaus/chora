//! The notification server of the freedesktop specification on the
//! session bus, so that `notify-send` and programs show their notifications.
//! zbus serves the bus on its own thread while the main loop does not call
//! it; the calls reach the main loop through a channel, and the main loop
//! sends the signals.

use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
        mpsc::{Receiver, Sender, channel},
    },
};

use zbus::{
    Connection, OwnedVariant, block_on,
    fdo::{RequestNameFlags, RequestNameReply},
};

const NAME: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";

/// The next id of a notification: the calls of the bus and the methods of
/// the live API draw from the same count.
pub type Ids = Arc<AtomicU32>;

/// The id for a call that replaces `replaces`, or the next free one.
pub fn next_id(ids: &Ids, replaces: u32) -> u32 {
    if replaces != 0 {
        return replaces;
    }
    let mut id = ids.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
    if id == 0 {
        id = ids.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
    }
    id
}

/// A notification as the main loop gets it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Note {
    /// Its id, which `replaces_id` names.
    pub id: u32,
    /// The icon: a name of the icon theme or a path; empty for none.
    pub icon: String,
    /// The bold title.
    pub summary: String,
    /// The text below it.
    pub body: String,
    /// The keys of the actions, without their labels.
    pub actions: Vec<String>,
    /// How long it shows.
    pub life: Life,
    /// Whether it calls for the person at once. One that only stays until
    /// something closes it, as `Starting ...`, does not.
    pub urgent: bool,
}

/// How long a notification shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Life {
    /// The shortest time of the settings.
    Standard,
    /// The milliseconds that a client of the bus asks for, within the
    /// times of the settings.
    Asked(u32),
    /// The milliseconds of a plugin, kept as they are: its notice answers
    /// what the person just did, such as a key for the volume.
    Own(u32),
    /// Until something closes it.
    UntilClosed,
}

impl Life {
    /// The life that `expire_ms` names: below 0 the standard, 0 no end,
    /// else `timed` of it.
    pub fn of(expire_ms: i32, timed: impl FnOnce(u32) -> Self) -> Self {
        match u32::try_from(expire_ms) {
            Err(_) => Self::Standard,
            Ok(0) => Self::UntilClosed,
            Ok(ms) => timed(ms),
        }
    }
}

/// A call of a client.
#[derive(Debug, PartialEq, Eq)]
pub enum Request {
    /// Show a notification, or update the one with the same id.
    Notify(Note),
    /// `CloseNotification`.
    Close(u32),
    /// A click on the notification, which a view printed.
    Press(u32),
}

/// Why a notification closed, as the specification numbers it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// Its time ran out.
    Expired = 1,
    /// A click closed it.
    Dismissed = 2,
    /// `CloseNotification` closed it.
    Closed = 3,
}

/// The action of a click on the notice itself.
pub const DEFAULT: &str = "default";

/// A signal for the clients.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Signal {
    /// `NotificationClosed`.
    Closed(u32, Reason),
    /// `ActionInvoked`.
    Action(u32, String),
}

/// The icon of a notification: the `image-path` hint before `app_icon`,
/// as the specification orders them.
fn icon(app_icon: &str, hints: &HashMap<String, OwnedVariant>) -> String {
    ["image-path", "image_path"]
        .iter()
        .find_map(|key| {
            let value = hints.get(*key)?;
            String::try_from(value.try_clone().ok()?).ok()
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| app_icon.into())
        .trim_start_matches("file://")
        .into()
}

/// Whether the hint `urgency` is 2, critical.
fn urgent(hints: &HashMap<String, OwnedVariant>) -> bool {
    let level = hints.get("urgency").and_then(|v| v.try_clone().ok());
    level.and_then(|v| u8::try_from(v).ok()) == Some(2)
}

/// The keys of an action list, which alternates keys and labels.
fn action_keys(actions: &[String]) -> Vec<String> {
    let (pairs, _) = actions.as_chunks::<2>();
    pairs.iter().map(|[key, _]| key.clone()).collect()
}

/// The object on the bus.
struct Server {
    requests: Sender<Request>,
    ids: Ids,
}

#[zbus::interface(name = "org.freedesktop.Notifications")]
impl Server {
    #[allow(
        clippy::too_many_arguments,
        clippy::needless_pass_by_value,
        reason = "the arguments of the specification, as zbus hands them over"
    )]
    fn notify(
        &mut self,
        app_name: String,
        replaces_id: u32,
        app_icon: String,
        summary: String,
        body: String,
        actions: Vec<String>,
        hints: HashMap<String, OwnedVariant>,
        expire_timeout: i32,
    ) -> u32 {
        let _ = app_name;
        let id = next_id(&self.ids, replaces_id);
        let urgent = urgent(&hints);
        let _ = self.requests.send(Request::Notify(Note {
            id,
            icon: icon(&app_icon, &hints),
            summary,
            body,
            actions: action_keys(&actions),
            life: match Life::of(expire_timeout, Life::Asked) {
                Life::Standard if urgent => Life::UntilClosed,
                life => life,
            },
            urgent,
        }));
        id
    }

    fn close_notification(&self, id: u32) {
        let _ = self.requests.send(Request::Close(id));
    }

    #[allow(clippy::unused_self, reason = "zbus calls it on the object")]
    fn get_capabilities(&self) -> Vec<&str> {
        vec!["actions", "body", "icon-static"]
    }

    #[expect(
        clippy::unused_self,
        reason = "a D-Bus interface method; its signature is fixed"
    )]
    fn get_server_information(&self) -> (&str, &str, &str, &str) {
        ("chora-notify", "chora", env!("CARGO_PKG_VERSION"), "1.2")
    }
}

/// The server on the session bus.
pub struct Bus {
    conn: Connection,
    /// The calls of the clients.
    pub requests: Receiver<Request>,
}

/// Why the server did not start.
#[derive(Debug, PartialEq, Eq)]
pub enum StartError {
    /// Another server owns the name.
    Taken,
    /// The bus failed.
    Failed(String),
}

impl std::fmt::Display for StartError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Taken => write!(f, "{NAME} has another owner"),
            Self::Failed(err) => f.write_str(err),
        }
    }
}

impl std::error::Error for StartError {}

impl Bus {
    /// Takes the name on the session bus, if no other server has it: it
    /// never queues for the name, nor takes it from its owner.
    ///
    /// # Errors
    ///
    /// The bus fails, or another server owns the name.
    pub fn start(ids: Ids) -> Result<Self, StartError> {
        Self::on(
            block_on(Connection::session()).map_err(|e| StartError::Failed(e.to_string()))?,
            ids,
        )
    }

    /// Takes the name on a connection, as [`Self::start`].
    ///
    /// # Errors
    ///
    /// The bus fails, or another server owns the name.
    pub fn on(conn: Connection, ids: Ids) -> Result<Self, StartError> {
        let failed = |e: zbus::Error| StartError::Failed(e.to_string());
        let (tx, requests) = channel();
        let server = Server { requests: tx, ids };
        let reply = block_on(async {
            conn.object_server().at(PATH, server).await?;
            conn.request_name_with_flags(NAME, RequestNameFlags::DO_NOT_QUEUE)
                .await
        });
        match reply {
            Ok(RequestNameReply::PrimaryOwner | RequestNameReply::AlreadyOwner) => {
                Ok(Self { conn, requests })
            }
            Ok(_) | Err(zbus::Error::NameTaken) => Err(StartError::Taken),
            Err(err) => Err(failed(err)),
        }
    }

    /// Whether the bus ended, or closed the connection: no client reaches
    /// this server any more, and the name is free.
    pub fn is_lost(&self) -> bool {
        self.conn.is_closed()
    }

    /// Sends a signal to the clients.
    pub fn emit(&self, signal: &Signal) {
        let sent = match signal {
            Signal::Closed(id, reason) => block_on(self.conn.emit_signal(
                None::<()>,
                PATH,
                NAME,
                "NotificationClosed",
                &(*id, *reason as u32),
            )),
            Signal::Action(id, key) => block_on(self.conn.emit_signal(
                None::<()>,
                PATH,
                NAME,
                "ActionInvoked",
                &(*id, key),
            )),
        };
        if let Err(err) = sent {
            crate::log::log_warn!("{err}");
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A private session bus: its address and the daemon. `None` without
    /// a `dbus-daemon` to start.
    pub(crate) fn private_bus() -> Option<(String, KillOnDrop)> {
        bus_at("unix:tmpdir=/tmp")
    }

    /// A session bus at an address, as [`private_bus`].
    pub(crate) fn bus_at(at: &str) -> Option<(String, KillOnDrop)> {
        let daemon = std::process::Command::new("dbus-daemon")
            .args(["--session", "--nofork", "--print-address"])
            .arg(format!("--address={at}"))
            .stdout(std::process::Stdio::piped())
            .spawn()
            .ok()?;
        let mut daemon = KillOnDrop(daemon);
        let mut address = String::new();
        let stdout = daemon.0.stdout.take().unwrap();
        std::io::BufRead::read_line(&mut std::io::BufReader::new(stdout), &mut address).unwrap();
        Some((address.trim().to_owned(), daemon))
    }

    pub(crate) fn connect(address: &str) -> Connection {
        block_on(zbus::connection::Builder::address(address).build()).unwrap()
    }

    #[test]
    fn a_second_server_finds_the_name_taken() {
        let Some((address, _daemon)) = private_bus() else {
            return;
        };
        let first = Bus::on(connect(&address), Ids::default()).expect("the name is free");
        assert_eq!(
            Bus::on(connect(&address), Ids::default()).err(),
            Some(StartError::Taken)
        );
        drop(first);
    }

    #[test]
    fn a_client_is_answered_while_the_main_loop_does_not_call_the_bus() {
        let Some((address, _daemon)) = private_bus() else {
            return;
        };
        let bus = Bus::on(connect(&address), Ids::default()).expect("the name is free");
        let (tx, answers) = channel();
        std::thread::spawn(move || {
            let client = connect(&address);
            let close =
                client.call_method(Some(NAME), PATH, Some(NAME), "CloseNotification", &7_u32);
            tx.send(block_on(close).is_ok()).unwrap();
        });
        let wait = std::time::Duration::from_secs(10);
        assert_eq!(answers.recv_timeout(wait), Ok(true));
        assert_eq!(bus.requests.try_recv(), Ok(Request::Close(7)));
    }

    pub(crate) struct KillOnDrop(std::process::Child);

    impl Drop for KillOnDrop {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    #[test]
    fn actions_come_in_pairs() {
        let list = ["default", "Open", "later", "Later", "odd"].map(String::from);
        assert_eq!(action_keys(&list), ["default", "later"]);
    }

    #[test]
    fn the_image_path_comes_before_the_app_icon() {
        let mut hints = HashMap::new();
        assert_eq!(icon("mail", &hints), "mail");
        hints.insert(
            "image-path".into(),
            OwnedVariant::try_from(zbus::Variant::from("file:///tmp/a.png")).unwrap(),
        );
        assert_eq!(icon("mail", &hints), "/tmp/a.png");
    }

    /// A critical notification does not expire by itself, as the
    /// specification says; a client that names a time gets it.
    #[test]
    fn a_critical_notification_stays_until_it_is_closed() {
        let (tx, rx) = channel();
        let mut server = Server {
            requests: tx,
            ids: Ids::default(),
        };
        let mut life = |urgency: u8, expire| {
            let text = String::new;
            let hints = HashMap::from([("urgency".to_owned(), OwnedVariant::from(urgency))]);
            server.notify(text(), 0, text(), text(), text(), Vec::new(), hints, expire);
            match rx.try_recv() {
                Ok(Request::Notify(note)) => note.life,
                other => panic!("{other:?}"),
            }
        };
        assert_eq!(life(2, -1), Life::UntilClosed);
        assert_eq!(life(2, 5000), Life::Asked(5000));
        assert_eq!(life(1, -1), Life::Standard);
    }

    #[test]
    fn ids_count_up_and_replace() {
        let (tx, rx) = channel();
        let mut server = Server {
            requests: tx,
            ids: Ids::default(),
        };
        let mut notify = |replaces| {
            server.notify(
                "app".into(),
                replaces,
                String::new(),
                "s".into(),
                "b".into(),
                Vec::new(),
                HashMap::new(),
                -1,
            )
        };
        assert_eq!(notify(0), 1);
        assert_eq!(notify(0), 2);
        assert_eq!(notify(7), 7);
        let ids: Vec<u32> = rx
            .try_iter()
            .map(|r| match r {
                Request::Notify(note) => note.id,
                Request::Close(_) | Request::Press(_) => 0,
            })
            .collect();
        assert_eq!(ids, [1, 2, 7]);
    }
}
