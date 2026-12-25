//! The program of a part of a look, such as its desktop: it draws with the
//! theme of the look and runs until the plugin that started it ends
//! ([`chora_kit::part`]).

use std::{
    path::PathBuf,
    process::ExitCode,
    time::{Duration, Instant},
};

use chora_kit::{
    clock,
    part::Link,
    runtime::{self, Plugin, Runtime},
};
use chora_scene::{
    Event,
    ipc::{ClientError, RpcError},
};
use clap::{CommandFactory as _, FromArgMatches as _, Parser};

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::theme::{Sheet, Theme, cache_dir};

/// How often [`Block::tick`] runs.
const TICK: Duration = Duration::from_secs(1);
/// The time between two frames of a movement: 60 Hz.
const FRAME: Duration = Duration::from_micros(16_667);

/// A part of a look, which the plugin of the look starts and ends.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// The client name of the plugin.
    #[arg(long, value_name = "NAME")]
    manager: String,
    /// The theme directory.
    #[arg(long, value_name = "DIR")]
    theme: PathBuf,
    /// The base font family.
    #[arg(long, value_name = "NAME", default_value = "sans-serif")]
    family: String,
}

/// What a part of a look does besides its events.
pub trait Block: Plugin {
    /// What its plugin tells it.
    type Order: DeserializeOwned;

    /// Its plugin.
    fn link(&self) -> &Link;

    /// Does what its plugin says.
    ///
    /// # Errors
    ///
    /// The socket fails.
    fn told(&mut self, order: Self::Order) -> Result<(), ClientError>;

    /// Its plugin started again and knows nothing of the part: the next
    /// [`Self::tick`] asks it what to show.
    fn forget(&mut self);

    /// Whether it moves something and wants frames.
    fn moves(&self) -> bool;

    /// Shows the next frame of what moves, at [`clock::now`].
    ///
    /// # Errors
    ///
    /// The socket fails.
    fn frame(&mut self) -> Result<(), ClientError>;

    /// When something waits for a time, such as a tooltip, which
    /// [`Self::rest`] then shows.
    fn due(&self) -> Option<Instant> {
        None
    }

    /// Shows what is due at [`clock::now`].
    ///
    /// # Errors
    ///
    /// The socket fails.
    fn rest(&mut self) -> Result<(), ClientError> {
        Ok(())
    }

    /// Once a second.
    ///
    /// # Errors
    ///
    /// The socket fails.
    fn tick(&mut self) -> Result<(), ClientError>;

    /// The plugin ended, and the part with it.
    fn done(&self) -> bool;
}

/// Runs the part `topic` as the program `program` with its arguments until
/// its plugin ends. `start` connects it, with the name of the plugin and
/// the theme with the `sheets` that its pictures name.
pub fn run<B: Block>(
    program: &'static str,
    topic: &str,
    sheets: &[Sheet],
    start: impl Fn(&str, Theme) -> Result<B, ClientError>,
) -> ExitCode {
    let matches = Args::command().name(program).get_matches();
    let args = Args::from_arg_matches(&matches).unwrap_or_else(|err| err.exit());
    let theme = || {
        let cache = cache_dir(program)?;
        Theme::load(&args.theme, &cache, sheets, &args.family)
            .map(Theme::hard_text)
            .map_err(|e| format!("theme: {e}"))
    };
    runtime::run(topic, || {
        let mut block = start(&args.manager, theme()?)?;
        Ok(serve(&mut block)?)
    })
}

/// Subscribes a part to its plugin `manager` and to `events` of the core,
/// and exports the state and the clock of a recording.
///
/// # Errors
///
/// The socket fails.
pub fn connect(
    rt: &mut Runtime<()>,
    manager: &str,
    topic: &'static str,
    events: &[&str],
) -> Result<Link, ClientError> {
    let link = Link::new(manager, topic);
    let told = link.event();
    let events = [events, &["client.connected", &told]].concat();
    rt.announce(&events, vec![runtime::state_method(), clock::method()])?;
    Ok(link)
}

/// Answers a call of a part. A recording moves the clock of the
/// animations: what is due shows, and what moves goes one frame on.
///
/// # Errors
///
/// It is another method, or the socket fails.
pub fn call(block: &mut impl Block, method: &str, params: Value) -> Result<Value, RpcError> {
    if method != clock::METHOD {
        return Err(RpcError::method_not_found(method));
    }
    let answer = clock::step(params)?;
    block
        .rest()
        .and_then(|()| block.frame())
        .map_err(RpcError::rejected)?;
    Ok(answer)
}

/// Gives an event to a part: what its plugin says, or an event of the core
/// that comes from the person.
///
/// # Errors
///
/// The socket fails.
pub fn give<B: Block>(block: &mut B, event: Event) -> Result<(), ClientError> {
    if !runtime::from_person(&event, block.runtime().accepts_injected()) {
        return Ok(());
    }
    if let Some(order) = block.link().order(&event) {
        return block.told(order);
    }
    if block.link().came(&event) {
        block.forget();
        return Ok(());
    }
    runtime::dispatch(block, event)
}

/// Hears events and shows frames until the part is done. The frames of a
/// recording come with its steps (`clock.step`).
fn serve(block: &mut impl Block) -> Result<(), ClientError> {
    let mut tick = Instant::now() + TICK;
    let mut frame = Instant::now();
    while !block.done() {
        let moves = block.moves() && !clock::held();
        let until = if moves { frame.min(tick) } else { tick };
        let until = (block.due()).map_or(until, |due| until.min(clock::real(due)));
        hear(block, until.saturating_duration_since(Instant::now()))?;
        let now = Instant::now();
        block.rest()?;
        if block.moves() && !clock::held() && now >= frame {
            block.frame()?;
            frame = now + FRAME;
        }
        if now >= tick {
            block.tick()?;
            tick = now + TICK;
        }
    }
    Ok(())
}

/// Handles the next event, or none after a time.
fn hear(block: &mut impl Block, timeout: Duration) -> Result<(), ClientError> {
    let conn = &mut block.runtime().conn;
    let Some(event) = conn.next_event_timeout(timeout)? else {
        return Ok(());
    };
    let (event, next) = runtime::last_move(conn, event)?;
    give(block, event)?;
    next.map_or(Ok(()), |next| give(block, next))
}
