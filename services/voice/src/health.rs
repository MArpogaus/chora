//! The health of the servers for `voice.health` and the state record
//! (docs/voice.md section 6): each actor reports its successes and
//! failures here. A server that is down gets a backoff for the actors
//! that may skip a try, such as the TTS.

use std::{
    collections::BTreeMap,
    sync::Mutex,
    time::{Duration, Instant, SystemTime},
};

use crate::config::Backend;

use serde_json::{Value, json};
use tokio_tungstenite::tungstenite::{
    client::IntoClientRequest,
    http::{HeaderName, HeaderValue},
};

/// The servers and connections of `voice.health`.
pub const SERVERS: [&str; 5] = ["asr", "tts", "llm", "mcp", "chora"];

/// The longest backoff of a server that is down.
const MAX_BACKOFF: Duration = Duration::from_secs(30);

#[derive(Default)]
struct Status {
    /// None before the first report.
    up: Option<bool>,
    error: String,
    /// When the last error came.
    at: Option<SystemTime>,
    /// Failures in a row.
    failures: u32,
    retry_at: Option<Instant>,
}

/// ponytail: one global lock for a few reports per turn; per-server
/// atomics if it ever shows in a profile.
static HEALTH: Mutex<BTreeMap<&'static str, Status>> = Mutex::new(BTreeMap::new());

fn with<T>(server: &'static str, f: impl FnOnce(&mut Status) -> T) -> T {
    let mut health = HEALTH
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    f(health.entry(server).or_default())
}

/// The server answered.
pub fn ok(server: &'static str) {
    with(server, |s| {
        if s.up == Some(false) {
            crate::log::info(&format!("{server}: up again"));
        }
        s.up = Some(true);
        s.failures = 0;
        s.retry_at = None;
    });
}

/// The server failed with `error`; answers whether it was up before, so
/// that a caller tells the user once per outage.
pub fn down(server: &'static str, error: &str) -> bool {
    with(server, |s| {
        let was_up = s.up != Some(false);
        s.up = Some(false);
        s.error = error.chars().take(300).collect();
        s.at = Some(SystemTime::now());
        let backoff = Duration::from_secs(1) * 2u32.saturating_pow(s.failures.min(5));
        s.failures += 1;
        s.retry_at = Some(Instant::now() + backoff.min(MAX_BACKOFF));
        was_up
    })
}

/// Whether a try is due: the server is not down, or its backoff (1 s,
/// doubling per failure, at most 30 s) has passed.
pub fn ready(server: &'static str) -> bool {
    with(server, |s| s.retry_at.is_none_or(|at| Instant::now() >= at))
}

/// The backoff before the next try of a server, for a loop that waits.
pub fn wait(server: &'static str) -> Duration {
    with(server, |s| {
        s.retry_at.map_or(Duration::ZERO, |at| {
            at.saturating_duration_since(Instant::now())
        })
    })
}

/// The interval of the probes of a server that is up.
const PROBE: Duration = Duration::from_secs(30);

/// The websocket of a server.
pub type Socket =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

/// Installs the ring crypto provider of rustls for the https and wss
/// clients. Err: a provider is set already, which is fine.
pub fn install_tls() {
    let _ = rustls::crypto::ring::default_provider().install_default();
}

/// A URL for an error text or the log: scheme, host, port and path.
/// The userinfo and the query can carry a key, and `voice.health`
/// answers the text to any client.
pub fn shown(url: &str) -> String {
    let Some(mut url) = reqwest::Url::parse(url).ok().filter(reqwest::Url::has_host) else {
        return "a URL that does not parse".into();
    };
    let _ = url.set_username("");
    let _ = url.set_password(None);
    url.set_query(None);
    url.set_fragment(None);
    url.into()
}

/// A websocket to the server `b`, with its headers.
///
/// # Errors
///
/// A wrong URL or header, or no connection.
pub async fn connect(b: &Backend) -> Result<Socket, String> {
    install_tls();
    let fail = |e: &dyn std::fmt::Display| format!("{}: {e}", shown(&b.url));
    let mut request = b.url.as_str().into_client_request().map_err(|e| fail(&e))?;
    for (name, value) in &b.headers {
        let name = HeaderName::from_bytes(name.as_bytes()).map_err(|e| fail(&e))?;
        let value = HeaderValue::from_str(value).map_err(|e| fail(&e))?;
        request.headers_mut().insert(name, value);
    }
    let (ws, _) = tokio_tungstenite::connect_async(request)
        .await
        .map_err(|e| fail(&e))?;
    Ok(ws)
}

/// The ASR and the TTS of the probes.
pub type Probed = [Result<Backend, String>; 2];

/// Probes the websockets of the ASR and the TTS (`servers`) at the start,
/// after a change of `servers`, every 30 s, and when the backoff of a
/// server that is down ends: a connect without a request, so that
/// `voice.health` shows an outage and its end without a turn.
pub async fn probe(mut servers: tokio::sync::watch::Receiver<Probed>) {
    loop {
        let now = servers.borrow_and_update().clone();
        for (server, backend) in ["asr", "tts"].into_iter().zip(now) {
            let result = match backend {
                Ok(b) => tokio::time::timeout(Duration::from_secs(5), connect(&b))
                    .await
                    .unwrap_or_else(|_| Err(format!("{}: no answer within 5 s", shown(&b.url)))),
                Err(e) => Err(e),
            };
            match result {
                Ok(_) => ok(server),
                Err(e) => drop(down(server, &e)),
            }
        }
        let next = ["asr", "tts"]
            .map(wait)
            .into_iter()
            .filter(|w| !w.is_zero())
            .min();
        tokio::select! {
            () = tokio::time::sleep(next.unwrap_or(PROBE)) => {}
            changed = servers.changed() => if changed.is_err() { return },
        }
    }
}

/// `{SERVER: {status, error, error_at}}` for each of `SERVERS`; the
/// status is `ok`, `down` or `unknown` before the first report, and
/// `error_at` the Unix time of the last error.
pub fn record() -> Value {
    SERVERS
        .iter()
        .map(|&server| {
            let value = with(server, |s| {
                let status = match s.up {
                    Some(true) => "ok",
                    Some(false) => "down",
                    None => "unknown",
                };
                let at =
                    s.at.and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
                        .map(|d| d.as_secs());
                json!({"status": status, "error": s.error, "error_at": at})
            });
            (server.to_owned(), value)
        })
        .collect::<serde_json::Map<_, _>>()
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failure_is_down_with_a_backoff_until_the_server_answers() {
        let s = "test-health";
        assert!(ready(s), "unknown is ready");
        assert!(down(s, "refused"), "the first failure of an outage");
        assert!(!down(s, "refused again"));
        assert!(
            !ready(s) && wait(s) > Duration::from_millis(1500),
            "2 s after two"
        );
        ok(s);
        assert!(ready(s) && wait(s) == Duration::ZERO);
        assert!(down(s, "x"), "a new outage");
        let record = record();
        assert_eq!(record.as_object().unwrap().len(), SERVERS.len());
        assert!(record["asr"]["status"].is_string());
    }

    #[test]
    fn a_shown_url_has_no_userinfo_and_no_query() {
        assert_eq!(
            shown("https://user:pw@example.org:8443/v1?api_key=sk-1#x"),
            "https://example.org:8443/v1"
        );
        assert_eq!(
            shown("ws://127.0.0.1:8881/v1/realtime?intent=transcription"),
            "ws://127.0.0.1:8881/v1/realtime"
        );
        assert_eq!(shown("user:pw@host?key=sk-1"), "a URL that does not parse");
    }

    /// The error of a server that is away names it without the key in
    /// its URL: `voice.health` answers the text to any client.
    #[tokio::test]
    async fn a_connect_error_has_no_key_of_the_url() {
        let backend = Backend {
            url: "ws://user:hunter2@127.0.0.1:1/v1/realtime?api_key=sk-1".into(),
            model: String::new(),
            headers: Vec::new(),
        };
        let Err(error) = connect(&backend).await else {
            panic!("nothing listens");
        };
        assert!(
            error.starts_with("ws://127.0.0.1:1/v1/realtime: "),
            "{error}"
        );
        assert!(
            !error.contains("sk-1") && !error.contains("hunter2"),
            "{error}"
        );
    }
}
