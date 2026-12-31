//! The safety layer: the only built-in behavior (D23).
//!
//! Besides the bindings, the reset and the injection mark (D23), a
//! watchdog watches the frames of each output. After two seconds of
//! slow frames it removes the effects of the client whose visible nodes
//! cost the most. It disconnects that client, at most once a minute,
//! only when its own load reaches the owner budget (D57); below it the
//! slowdown is shared and the watchdog removes the effects of all
//! clients and disconnects none. The emergency reset is for the
//! binding and SIGUSR1 only. `CHORA_FRAME_BUDGET_US` sets a fixed
//! budget in microseconds, for tests, `CHORA_OWNER_LOAD_BUDGET` the
//! owner budget.
//!
//! The time that the process waited for a CPU during a frame is no cost
//! of the scene: on a busy host the watchdog takes it off the time of
//! the frame, says at most once a minute that the host is busy, and acts
//! on no client ([`FrameClock`]). All threads count: a software renderer
//! draws in threads of its own, and while those wait for a CPU the main
//! thread sleeps, which still looks like a costly frame. Beside 8 busy
//! loops on 4 CPUs at 2560x1600 the main thread waited 4.3 s in 20 s and
//! the four llvmpipe threads 11.8 s each. Of a frame the clock excuses the
//! longest wait of one thread, and with the software renderer, whose
//! threads wait one after the other, what the frame took beside its work
//! ([`wait_of`]); never the bare sum: waits side by side would add
//! up to more than the frame and excuse a costly scene. A thread that ends
//! between the two readings of a frame takes its times with it. The wait counts only in a frame that is
//! over its budget, and reading the threads takes some 0.1 ms, so the
//! clock reads them only after a frame that was over the budget: a calm
//! output reads nothing, and the first frame of a slow run has no wait
//! to excuse, which only makes the watchdog stricter.

use std::{
    collections::{BTreeMap, HashMap},
    path::Path,
    time::{Duration, Instant},
};

use crate::state::State;
use chora_scene::{Effect, Event, ipc::RpcError};

use calloop::{
    LoopHandle,
    signals::{Signal, Signals},
};

/// SIGUSR1 starts the emergency reset, for example from a text console.
/// It works while the event loop dispatches: a hung shader blocks the
/// loop, and the hang watchdog aborts chora (D64).
pub fn reset_on_signal(
    handle: &LoopHandle<'static, State>,
) -> Result<(), Box<dyn std::error::Error>> {
    let signals = Signals::new(&[Signal::SIGUSR1])?;
    handle
        .insert_source(signals, |_, (), state| state.reset())
        .map_err(|e| e.error)?;
    Ok(())
}

/// How long an output rests before its slow frames count anew.
const REST: Duration = Duration::from_secs(1);
/// How long frames stay slow before the watchdog acts.
const SLOW_FOR: Duration = Duration::from_secs(2);
/// How long frames stay fast before removed effects may come back without
/// a reset.
const CALM_FOR: Duration = Duration::from_secs(10);
/// The shortest time between two disconnects of the same client.
const DISCONNECT_PAUSE: Duration = Duration::from_secs(60);
/// The load one owner may put on a frame before the watchdog may
/// disconnect it, as `Scene::load_by_owner` counts it (D57): on a slow
/// GPU, a window manager with a few nodes must not go, and two clients
/// that are each half the fault both keep their connection.
/// `CHORA_OWNER_LOAD_BUDGET` tunes it.
const OWNER_BUDGET: u64 = 4000;

/// The shortest time between two notes that the host is busy.
const BUSY_NOTE_PAUSE: Duration = Duration::from_secs(60);

/// The folder of the threads of this process in `/proc`.
const PROC_TASKS: &str = "/proc/self/task";

/// The folder that the frame clock reads. The tests of the core run in
/// parallel in one process, and the wait of the other tests would count
/// as host load, so there the clock reads an empty folder, which reads
/// like a process without threads.
fn tasks() -> &'static Path {
    #[cfg(test)]
    {
        static EMPTY: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
        EMPTY.get_or_init(|| crate::testing::scratch_dir("chora-no-tasks"))
    }
    #[cfg(not(test))]
    {
        Path::new(PROC_TASKS)
    }
}

/// What a thread did since its start, or during a frame.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Times {
    /// How long it ran on a CPU.
    ran: Duration,
    /// How long it waited on a run queue for a CPU.
    waited: Duration,
    /// It is a thread of the software renderer of Mesa, `llvmpipe-N`.
    draws: bool,
}

/// The times of each thread of the process, by thread id, from its
/// `schedstat`. `None` where the kernel does not count them. A thread that
/// cannot be read is left out.
fn times_in(tasks: &Path) -> Option<HashMap<std::ffi::OsString, Times>> {
    #[cfg(test)]
    READS.with(|reads| reads.set(reads.get() + 1));
    let threads = std::fs::read_dir(tasks).ok()?.filter_map(|task| {
        let path = task.ok()?.path();
        let schedstat = std::fs::read_to_string(path.join("schedstat")).ok()?;
        let name = std::fs::read_to_string(path.join("comm")).unwrap_or_default();
        let times = Times {
            draws: name.starts_with("llvmpipe"),
            ..times_of(&schedstat)?
        };
        Some((path.file_name()?.to_owned(), times))
    });
    Some(threads.collect())
}

#[cfg(test)]
thread_local! {
    /// How often this thread read the folder of the threads.
    static READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The times of a `schedstat` line: run time, wait, time slices.
fn times_of(schedstat: &str) -> Option<Times> {
    let mut fields = schedstat.split_ascii_whitespace();
    let mut next = || fields.next()?.parse().ok().map(Duration::from_nanos);
    Some(Times {
        ran: next()?,
        waited: next()?,
        draws: false,
    })
}

/// How much of a frame that took a time the process waited for a CPU, from
/// the times of its threads during the frame. `main` is the id of the main
/// thread.
///
/// At least the longest wait of one thread. The software renderer draws a
/// frame in steps, and each waits for its slowest thread: the main thread
/// waits, then one renderer thread, then another. No thread sleeps for a
/// GPU there, so what is left of the frame beside the work of the main
/// thread and of the longest renderer thread was waiting, as far as these
/// threads waited at all. On a GPU that rest is the cost of the scene.
///
/// The longest renderer thread is the least that the renderer needs: work
/// that goes from thread to thread in many small passes takes longer, and
/// a busy host excuses some of it. A calm one has no wait to excuse.
fn wait_of(
    took: Duration,
    main: &std::ffi::OsStr,
    frame: &HashMap<std::ffi::OsString, Times>,
) -> Duration {
    let longest = frame.values().map(|t| t.waited).max().unwrap_or_default();
    let draws = || frame.values().filter(|t| t.draws);
    let Some(drew) = draws().map(|t| t.ran).max() else {
        return longest.min(took);
    };
    let main = frame.get(main).copied().unwrap_or_default();
    let waited = main.waited + draws().map(|t| t.waited).sum::<Duration>();
    let rest = took.saturating_sub(main.ran + drew);
    longest.max(rest.min(waited)).min(took)
}

/// Measures a frame for the watchdog, on the thread that renders: the
/// time it took, and how much of it the process waited for a CPU
/// ([`wait_of`]).
#[derive(Debug, Clone)]
pub struct FrameClock {
    start: Instant,
    before: Option<HashMap<std::ffi::OsString, Times>>,
}

impl FrameClock {
    fn start_in(tasks: &Path) -> Self {
        Self {
            start: Instant::now(),
            before: times_in(tasks),
        }
    }

    /// A clock of a frame with no wait to excuse: it reads no thread.
    fn unmeasured() -> Self {
        Self {
            start: Instant::now(),
            before: None,
        }
    }

    /// How long the frame took, and how long of that the process waited
    /// for a CPU.
    fn stop(self) -> (Duration, Duration) {
        self.stop_in(tasks())
    }

    fn stop_in(self, tasks: &Path) -> (Duration, Duration) {
        let took = self.start.elapsed();
        let frame = self.before.and_then(|before| {
            let threads = times_in(tasks)?.into_iter().filter_map(|(id, now)| {
                let before = before.get(&id)?;
                let times = Times {
                    ran: now.ran.saturating_sub(before.ran),
                    waited: now.waited.saturating_sub(before.waited),
                    draws: now.draws,
                };
                Some((id, times))
            });
            Some(threads.collect())
        });
        let main = std::ffi::OsString::from(std::process::id().to_string());
        (took, wait_of(took, &main, &frame.unwrap_or_default()))
    }
}

/// The watchdog of the render times.
pub struct Watchdog {
    /// The slow frames of each output.
    outputs: HashMap<String, Run>,
    /// The client that the watchdog blamed; if frames stay slow, it goes.
    suspect: Option<String>,
    /// When each client went last.
    last_disconnect: HashMap<String, Instant>,
    /// A fixed budget from `CHORA_FRAME_BUDGET_US`.
    budget: Option<Duration>,
    /// What one owner may cost before it may be disconnected.
    owner_budget: u64,
    /// When the watchdog last said that the host is busy.
    busy_noted: Option<Instant>,
}

impl Default for Watchdog {
    fn default() -> Self {
        Self {
            outputs: HashMap::new(),
            suspect: None,
            last_disconnect: HashMap::new(),
            budget: None,
            owner_budget: OWNER_BUDGET,
            busy_noted: None,
        }
    }
}

/// The slow frames of one output.
#[derive(Default)]
struct Run {
    /// The first frame of the current run of slow frames.
    since: Option<Instant>,
    /// The last slow frame that was measured: the first one of a run is
    /// not (see `Watchdog::clock_in`), so it proves nothing about a
    /// suspect.
    last: Option<Instant>,
    /// Whether the newest frame took longer than the budget, with the
    /// time that it waited for a CPU.
    over: bool,
    /// Since when the output rests.
    rests: Option<Instant>,
}

impl Watchdog {
    /// A watchdog with the budgets of the environment, if any.
    pub fn from_env() -> Self {
        let budget = std::env::var("CHORA_FRAME_BUDGET_US")
            .ok()
            .and_then(|v| v.parse().ok())
            .map(Duration::from_micros);
        let owner_budget = std::env::var("CHORA_OWNER_LOAD_BUDGET")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(OWNER_BUDGET);
        Self {
            budget,
            owner_budget,
            ..Self::default()
        }
    }

    /// Forgets the frames of an output that went away: a run of slow
    /// frames cut by an unplug must not blame at the first slow frame
    /// after a replug.
    pub fn forget(&mut self, output: &str) {
        self.outputs.remove(output);
    }

    /// Notes that an output rests: a slow frame after a rest of `REST` is
    /// not the last one of two slow seconds. A scene that changes a few times
    /// a second and is slow each time still is.
    pub fn rested(&mut self, output: &str, now: Instant) {
        if let Some(run) = self.outputs.get_mut(output) {
            run.rests.get_or_insert(now);
        }
    }

    /// The clock for the next frame of an output.
    pub fn clock(&self, output: &str) -> FrameClock {
        self.clock_in(output, tasks())
    }

    /// The clock for the next frame of an output, reading the threads in
    /// `tasks`, but only if the last frame of the output was over its
    /// budget: a wait counts only in a frame that is over the budget, and
    /// the read costs about 0.13 ms on the frame path.
    fn clock_in(&self, output: &str, tasks: &Path) -> FrameClock {
        if self.outputs.get(output).is_some_and(|run| run.over) {
            FrameClock::start_in(tasks)
        } else {
            FrameClock::unmeasured()
        }
    }

    /// Counts a frame of an output that took a time, against a budget.
    /// The part of the time that the thread `waited` for a CPU does not
    /// count: a frame that is over the budget only with it is not slow,
    /// and one that waited for half its time is not calm either.
    /// A disconnect helps once, but not again and again, for example on
    /// a slow GPU. Another client must not wait for the pause: while the
    /// watchdog holds back, its nodes starve the core.
    fn note(
        &mut self,
        output: &str,
        budget: Duration,
        (took, waited): (Duration, Duration),
        now: Instant,
    ) -> Option<Action> {
        let budget = self.budget.unwrap_or(budget);
        let run = self.outputs.entry(output.into()).or_default();
        if run.rests.take().is_some_and(|since| now - since >= REST) {
            run.since = None;
        }
        let measured = run.over;
        run.over = took > budget;
        if took.saturating_sub(waited) <= budget {
            run.since = None;
            if took > budget && waited >= took / 2 {
                let pause = self.busy_noted.is_some_and(|t| now - t < BUSY_NOTE_PAUSE);
                self.busy_noted = self.busy_noted.filter(|_| pause).or(Some(now));
                return (!pause).then_some(Action::Busy { took, waited });
            }
            if run.last.is_some_and(|t| now - t >= CALM_FOR) {
                self.suspect = None;
            }
            return None;
        }
        if measured {
            run.last = Some(now);
        }
        let since = *run.since.get_or_insert(now);
        if now - since < SLOW_FOR {
            return None;
        }
        for run in self.outputs.values_mut() {
            run.since = None;
        }
        let Some(client) = self.suspect.take() else {
            return Some(Action::Blame);
        };
        if self
            .last_disconnect
            .get(&client)
            .is_some_and(|t| now - *t < DISCONNECT_PAUSE)
        {
            self.suspect = Some(client);
            return None;
        }
        self.last_disconnect.insert(client.clone(), now);
        Some(Action::Disconnect(client))
    }
}

#[cfg(test)]
impl Watchdog {
    /// Whether the newest frame of an output was over its budget.
    pub fn slow(&self, output: &str) -> bool {
        self.outputs
            .get(output)
            .is_some_and(|run| run.since.is_some())
    }
}

/// What the watchdog asks for after a frame.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Action {
    /// Remove the effects of the client whose nodes cost the most.
    Blame,
    Disconnect(String),
    /// Say that a frame was over the budget because it waited for a CPU.
    Busy {
        took: Duration,
        waited: Duration,
    },
}

impl State {
    /// Notes how long a frame of an output took against a budget, and acts
    /// on slow frames: the nested backend measures the render, the tty
    /// backend the time from the render to the vblank.
    pub fn frame_rendered(&mut self, output: &str, budget: Duration, frame: FrameClock) {
        self.frame_took(output, budget, frame.stop());
    }

    /// Notes a frame of an output by the time it took and the part of it
    /// that the process waited for a CPU.
    pub(crate) fn frame_took(
        &mut self,
        output: &str,
        budget: Duration,
        times: (Duration, Duration),
    ) {
        self.note_left_out(output);
        match self.watchdog.note(output, budget, times, self.time.now()) {
            Some(Action::Blame) => self.blame(output),
            Some(Action::Disconnect(client)) => self.disconnect_client(&client),
            Some(Action::Busy { took, waited }) => tracing::warn!(
                took_ms = took.as_millis(),
                waited_ms = waited.as_millis(),
                "frames are slow; the host is busy and the core waited for a CPU; no client is to blame"
            ),
            None => {}
        }
    }

    /// Tells the plugins when the layer budget of a frame left other nodes
    /// out than the frame before.
    fn note_left_out(&mut self, output: &str) {
        let nodes = self
            .assets
            .frame_left_out
            .get(output)
            .cloned()
            .unwrap_or_default();
        let before = self
            .assets
            .left_out
            .get(output)
            .map_or(&[][..], Vec::as_slice);
        if before == nodes.as_slice() {
            return;
        }
        if nodes.is_empty() {
            self.assets.left_out.remove(output);
        } else {
            self.assets
                .left_out
                .insert(output.to_owned(), nodes.clone());
        }
        let dark = self.assets.frame_dark.get(output);
        let keyboard = self.focused_surface().filter(|surface| {
            dark.is_some_and(|ids| ids.iter().any(|id| self.scene.is_within(surface, id)))
        });
        let keyboard = keyboard.map(str::to_owned);
        self.emit(&Event::LayersDropped {
            output: output.to_owned(),
            nodes,
            keyboard,
        });
    }

    /// Removes the effects of the client whose visible nodes cost the
    /// most, and makes it the suspect, so that it goes when frames stay
    /// slow. Below the owner budget no client alone causes the slowdown:
    /// then the effects of all clients go and no suspect is made (D57).
    fn blame(&mut self, output: &str) {
        let load = self.scene.load_by_owner(output);
        let Some((top, max)) = load.iter().max_by_key(|(_, load)| *load) else {
            return;
        };
        if *max < self.watchdog.owner_budget {
            self.drop_all_effects(*max, &load);
            return;
        }
        tracing::warn!(client = %top, load = *max, "frames are slow; the watchdog blames a client");
        if self.scene.drop_effects(top) {
            self.emit(&Event::EffectsDropped {
                client: top.clone(),
            });
        }
        self.watchdog.suspect = Some(top.clone());
    }

    /// No client alone reaches the owner budget: the slowdown is shared,
    /// so the effects of all clients go and no suspect is made (D57).
    fn drop_all_effects(&mut self, top_load: u64, load: &BTreeMap<String, u64>) {
        tracing::warn!(
            load = top_load,
            "frames are slow; no client alone reaches the owner budget; the watchdog drops all effects"
        );
        for client in load.keys() {
            if self.scene.drop_effects(client) {
                self.emit(&Event::EffectsDropped {
                    client: client.clone(),
                });
            }
        }
    }

    /// Disconnects all connections of a client name and removes its nodes,
    /// also those of a client with `keep_nodes` or `resume`: they are the
    /// load.
    fn disconnect_client(&mut self, client: &str) {
        tracing::warn!(%client, "frames stay slow; the watchdog disconnects a client");
        let conns: Vec<u64> = self
            .ipc
            .conn_ids()
            .into_iter()
            .filter(|c| self.ipc.name(*c) == Some(client))
            .collect();
        let error = RpcError::limit_reached(
            "frames stay slow; the watchdog disconnects this client and removes its nodes",
        );
        for conn in conns {
            self.ipc_end(conn, &error);
        }
        self.drop_nodes(client);
    }

    /// The revoke binding (D23): takes the capabilities away from every
    /// client and ends only the Wayland clients that a capability gave a
    /// protocol. It also drops the unused activation tokens of no client.
    /// The IPC connections stay.
    /// Only the clients that a capability gave a protocol go.
    pub fn revoke_all(&mut self) {
        self.forget_unused_tokens(std::time::Duration::ZERO);
        let names = self.grants.revoke_all();
        if names.is_empty() {
            return;
        }
        tracing::warn!(clients = ?names, "the revoke binding took the capabilities of every client");
        for name in names {
            self.disconnect_wayland(&name, &chora_scene::ipc::Capability::ALL);
            self.revoke_free_grabs(&name);
        }
    }

    /// The emergency reset: disconnects all clients of the IPC socket,
    /// revokes all grants, drops the unused activation tokens of no client,
    /// closes the layer surfaces and the menus that hold the keyboard, puts
    /// all surfaces in a grid that fills the output and focuses the first
    /// one.
    /// The transactions of the clients end without effect, so that a
    /// close does not start the next one.
    pub fn reset(&mut self) {
        for conn in self.ipc.conn_ids() {
            let held = self.transactions.drop_conn(conn);
            self.release(&held);
        }
        for conn in self.ipc.conn_ids() {
            self.ipc_close(conn);
        }
        self.end_graces();
        self.drop_all_virtuals();
        self.remove_client_sockets();
        self.grants.revoke_all();
        self.forget_unused_tokens(std::time::Duration::ZERO);
        self.inject_mark = None;
        self.node_grab = None;
        self.press_via = None;
        self.given_by.clear();
        self.button_grab = None;
        self.last_real_button = None;
        let pointer = self.pointer();
        pointer.unset_grab(
            self,
            smithay::utils::SERIAL_COUNTER.next_serial(),
            smithay::backend::input::InputTime::now(),
        );
        self.held.grabs.clear();
        self.free_keyboard();
        let effects = self.scene.reset(self.reset_area());
        self.send_configures(&effects);
        let first = self
            .scene
            .node(chora_scene::ROOT)
            .and_then(|r| r.children.first().cloned());
        self.focus(first.as_deref());
        tracing::info!("emergency reset");
    }

    fn send_configures(&mut self, effects: &[Effect]) {
        for effect in effects {
            if let Effect::Configure {
                surface,
                size,
                states,
            } = effect
            {
                self.configure(surface, *size, states);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::testing::{Client, Core};

    /// The Linux key codes of Ctrl, Alt and i.
    const CTRL: u32 = 29;
    const ALT: u32 = 56;
    const I: u32 = 23;

    /// Presses or releases a key on the real keyboard path.
    fn press(core: &mut Core, linux: u32, down: bool) {
        use smithay::{
            backend::input::{InputTime, KeyState},
            input::keyboard::Keycode,
        };
        crate::input::key(
            &mut core.state,
            Keycode::new(linux + 8),
            if down {
                KeyState::Pressed
            } else {
                KeyState::Released
            },
            InputTime::now(),
            false,
        );
    }

    #[test]
    fn the_reset_drops_the_waiting_tokens() {
        let mut core = Core::new();
        let mut ctl = core.admin();
        ctl.ok(&mut core, "activation.token", Value::Null);
        assert_eq!(core.state.activation_state.tokens().count(), 1);
        core.state.reset();
        assert_eq!(core.state.activation_state.tokens().count(), 0);
    }

    /// An injected shortcut never reaches the safety layer (D23).
    /// A waiting token of no client goes with the grants.
    /// The fixed binding: Ctrl+Alt+i.
    #[test]
    fn the_revoke_binding_takes_the_capabilities_of_all_clients() {
        let mut core = Core::new();
        let mut ctl = core.admin();
        let agent = json!({"client": "agent", "capabilities": ["input.inject", "input.grab-any"]});
        ctl.ok(&mut core, "grants.set", agent);
        let eye = json!({"client": "eye", "capabilities": ["screen.capture"]});
        ctl.ok(&mut core, "grants.set", eye);
        let mut agent = core.named("agent");
        agent.ok(&mut core, "input.inject", json!({"events": []}));
        let shortcut = json!({"events": [{"shortcut": {"keys": "Ctrl+Alt+i"}}]});
        agent.ok(&mut core, "input.inject", shortcut);
        let list = ctl.ok(&mut core, "grants.list", Value::Null);
        assert_eq!(
            list["agent"],
            json!(["input.inject", "input.grab-any"]),
            "{list}"
        );
        ctl.ok(&mut core, "activation.token", Value::Null);
        assert_eq!(core.state.activation_state.tokens().count(), 1);
        press(&mut core, CTRL, true);
        press(&mut core, ALT, true);
        press(&mut core, I, true);
        press(&mut core, I, false);
        assert_eq!(ctl.ok(&mut core, "grants.list", Value::Null), json!({}));
        assert_eq!(core.state.activation_state.tokens().count(), 0);
        let (_, message) = agent.fails(&mut core, "input.inject", json!({"events": []}));
        assert!(message.contains("needs a grant"), "{message}");
        assert!(!ctl.closed(&mut core), "the connections stay");
        assert!(!agent.closed(&mut core), "the connections stay");
    }

    const REFRESH: Duration = Duration::from_millis(16);
    const SLOW: Duration = Duration::from_millis(20);

    /// Notes slow frames of an output at 60 Hz for a time, from a start,
    /// and returns the actions; a blame makes `suspect` the suspect.
    fn slow_for(
        watchdog: &mut Watchdog,
        start: Instant,
        ms: u64,
        suspect: Option<&str>,
    ) -> Vec<Action> {
        let mut actions = Vec::new();
        for i in 0..ms / 16 {
            let now = start + Duration::from_millis(i * 16);
            if let Some(action) = watchdog.note("out", REFRESH, (SLOW, Duration::ZERO), now) {
                if action == Action::Blame {
                    watchdog.suspect = suspect.map(Into::into);
                }
                actions.push(action);
            }
        }
        actions
    }

    /// Slow again soon after: a blame, but no second disconnect.
    /// A single slow frame every few seconds, with a rest between them, is
    /// no slow scene.
    #[test]
    fn slow_frames_with_a_rest_between_them_blame_nobody() {
        let mut watchdog = Watchdog::default();
        let start = Instant::now();
        for seconds in (0..60).step_by(5) {
            let now = start + Duration::from_secs(seconds);
            let action = watchdog.note("out", REFRESH, (SLOW, Duration::ZERO), now);
            assert_eq!(action, None, "after {seconds} s");
            for beat in 1..4 {
                watchdog.rested("out", now + Duration::from_secs(beat));
            }
        }
    }

    /// A slow frame ten times a second, with a short rest after each.
    #[test]
    fn slow_frames_with_short_rests_still_blame() {
        let mut watchdog = Watchdog::default();
        let start = Instant::now();
        let blamed = (0..30).any(|frame| {
            let now = start + Duration::from_millis(frame * 100);
            let action = watchdog.note("out", REFRESH, (SLOW, Duration::ZERO), now);
            watchdog.rested("out", now + Duration::from_millis(50));
            action == Some(Action::Blame)
        });
        assert!(blamed);
    }

    #[test]
    fn slow_frames_blame_a_client_and_then_disconnect_it_once() {
        let mut watchdog = Watchdog::default();
        let start = Instant::now();
        let actions = slow_for(&mut watchdog, start, 4100, Some("heavy"));
        assert_eq!(actions, [Action::Blame, Action::Disconnect("heavy".into())]);
        let later = start + Duration::from_millis(4200);
        let actions = slow_for(&mut watchdog, later, 4100, Some("heavy"));
        assert_eq!(actions, [Action::Blame]);
    }

    /// Right after: the same client stays, but a new suspect goes at once.
    /// Frames get fast again, so the suspect is forgotten; the pause of
    /// "a" stays in place.
    #[test]
    fn the_pause_covers_only_the_client_that_went() {
        let mut watchdog = Watchdog::default();
        let start = Instant::now();
        assert_eq!(
            slow_for(&mut watchdog, start, 4100, Some("a")),
            [Action::Blame, Action::Disconnect("a".into())]
        );
        let later = start + Duration::from_millis(4200);
        assert_eq!(
            slow_for(&mut watchdog, later, 4100, Some("a")),
            [Action::Blame]
        );
        let calm = later + Duration::from_secs(15);
        for i in 0..1000 {
            watchdog.note(
                "out",
                REFRESH,
                (Duration::from_millis(1), Duration::ZERO),
                calm + Duration::from_millis(i),
            );
        }
        assert_eq!(
            slow_for(
                &mut watchdog,
                calm + Duration::from_millis(1000),
                4100,
                Some("b")
            ),
            [Action::Blame, Action::Disconnect("b".into())]
        );
    }

    #[test]
    fn without_a_suspect_slow_frames_never_disconnect() {
        let mut watchdog = Watchdog::default();
        let actions = slow_for(&mut watchdog, Instant::now(), 20_000, None);
        assert!(actions.iter().all(|a| *a == Action::Blame));
    }

    #[test]
    fn a_fast_frame_starts_the_time_again() {
        let mut watchdog = Watchdog::default();
        let start = Instant::now();
        assert_eq!(slow_for(&mut watchdog, start, 1900, Some("a")), []);
        let later = start + Duration::from_millis(1950);
        assert_eq!(
            watchdog.note(
                "out",
                REFRESH,
                (Duration::from_millis(5), Duration::ZERO),
                later
            ),
            None
        );
        assert_eq!(slow_for(&mut watchdog, later, 1900, Some("a")), []);
    }

    /// Notes frames at 60 Hz for a time that each took 60 ms, of which
    /// the thread waited some for a CPU; returns the actions.
    fn waiting_frames(watchdog: &mut Watchdog, ms: u32, waited: u64) -> Vec<Action> {
        let start = Instant::now();
        let times = (Duration::from_millis(60), Duration::from_millis(waited));
        (0..ms / 16)
            .filter_map(|i| watchdog.note("out", REFRESH, times, start + REFRESH * i))
            .collect()
    }

    #[test]
    fn a_frame_that_waited_for_a_cpu_blames_nobody() {
        let mut watchdog = Watchdog::default();
        let actions = waiting_frames(&mut watchdog, 70_000, 50);
        let busy = Action::Busy {
            took: Duration::from_millis(60),
            waited: Duration::from_millis(50),
        };
        assert_eq!(actions, [busy.clone(), busy], "one note a minute");
    }

    #[test]
    fn a_short_wait_is_no_busy_host() {
        let mut watchdog = Watchdog::default();
        let times = (Duration::from_millis(17), Duration::from_millis(2));
        assert_eq!(watchdog.note("out", REFRESH, times, Instant::now()), None);
    }

    #[test]
    fn a_costly_frame_on_a_busy_host_still_blames() {
        let mut watchdog = Watchdog::default();
        let actions = waiting_frames(&mut watchdog, 2100, 30);
        assert_eq!(actions, [Action::Blame]);
    }

    #[test]
    fn a_busy_host_is_no_calm_time_for_a_suspect() {
        let mut watchdog = Watchdog::default();
        let start = Instant::now();
        assert_eq!(
            slow_for(&mut watchdog, start, 2100, Some("a")),
            [Action::Blame]
        );
        let busy = (Duration::from_millis(60), Duration::from_millis(50));
        for i in 0..1000 {
            watchdog.note("out", REFRESH, busy, start + REFRESH * (140 + i));
        }
        assert_eq!(watchdog.suspect.as_deref(), Some("a"));
    }

    #[test]
    fn the_wait_is_the_second_field_of_schedstat() {
        assert_eq!(
            times_of("3759000000 7000000 1234\n").map(|t| t.waited),
            Some(Duration::from_millis(7))
        );
        assert_eq!(times_of(""), None);
        let Some(before) = times_in(Path::new(PROC_TASKS)) else {
            return;
        };
        assert!(before.contains_key(std::ffi::OsStr::new(&std::process::id().to_string())));
    }

    /// Writes the `schedstat` of the thread `id` under a `/proc/self/task`.
    fn schedstat(tasks: &Path, id: &str, line: &str) {
        let dir = tasks.join(id);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("schedstat"), line).unwrap();
    }

    #[test]
    fn the_waits_of_the_threads_come_from_their_schedstat() {
        let tasks = crate::testing::TempDir::unmade("chora-waits");
        schedstat(&tasks, "1", "3759000000 7000000 1234\n");
        schedstat(&tasks, "2", "100 0 1\n");
        let waits = times_in(&tasks).unwrap();
        assert_eq!(waits.len(), 2);
        let waited = |id: &str| waits[std::ffi::OsStr::new(id)].waited;
        assert_eq!(waited("1"), Duration::from_millis(7));
        assert_eq!(waited("2"), Duration::ZERO);
    }

    #[test]
    fn a_malformed_schedstat_gives_no_wait_and_a_missing_folder_no_waits() {
        for line in ["", "3759000000\n", "3759000000 soon 1234\n"] {
            assert_eq!(times_of(line), None, "{line:?}");
        }
        let tasks = crate::testing::TempDir::unmade("chora-malformed");
        schedstat(&tasks, "1", "3759000000 7000000 1234\n");
        schedstat(&tasks, "2", "3759000000 soon 1234\n");
        let waits = times_in(&tasks).unwrap();
        assert_eq!(waits.len(), 1, "the thread that cannot be read is left out");
        let missing = crate::testing::TempDir::unmade("chora-no-such-folder");
        assert_eq!(times_in(&missing), None);
    }

    #[test]
    fn the_wait_of_a_frame_is_the_growth_of_the_waits_between_its_reads() {
        let tasks = crate::testing::TempDir::unmade("chora-growth");
        schedstat(&tasks, "1", "1 10000000 1\n");
        schedstat(&tasks, "2", "1 5000000 1\n");
        let clock = FrameClock::start_in(&tasks);
        std::thread::sleep(Duration::from_millis(40));
        schedstat(&tasks, "1", "1 25000000 1\n");
        schedstat(&tasks, "2", "1 6000000 1\n");
        let (took, waited) = clock.stop_in(&tasks);
        assert!(took >= Duration::from_millis(40), "{took:?}");
        assert_eq!(
            waited,
            Duration::from_millis(15),
            "the longest growth: thread 1 waited 15 ms more, thread 2 1 ms"
        );
    }

    #[test]
    fn a_thread_that_appears_mid_frame_is_not_credited_its_whole_wait() {
        let tasks = crate::testing::TempDir::unmade("chora-new-thread");
        schedstat(&tasks, "1", "1 0 1\n");
        let clock = FrameClock::start_in(&tasks);
        std::thread::sleep(Duration::from_millis(40));
        schedstat(&tasks, "1", "1 0 1\n");
        schedstat(&tasks, "2", "1 400000000 1\n");
        let (_, waited) = clock.stop_in(&tasks);
        assert_eq!(waited, Duration::ZERO, "a thread the first read missed");
    }

    /// The part of a frame of 40 ms that the process waited, from the work
    /// and the wait in milliseconds of the main thread, thread 1, and of
    /// others with a name.
    fn waited_of_40(main: (u64, u64), name: &str, others: &[(u64, u64)]) -> u128 {
        let tasks = crate::testing::TempDir::unmade("chora-steps");
        let main_id = std::ffi::OsString::from("1");
        let threads = std::iter::once((&main, "chora")).chain(others.iter().map(|t| (t, name)));
        for (id, ((ran, waited), name)) in (1..).zip(threads) {
            let line = format!("{} {} 9\n", ran * 1_000_000, waited * 1_000_000);
            schedstat(&tasks, &format!("{id}"), &line);
            std::fs::write(tasks.join(format!("{id}/comm")), format!("{name}\n")).unwrap();
        }
        let frame = times_in(&tasks).unwrap();
        wait_of(Duration::from_millis(40), &main_id, &frame).as_millis()
    }

    /// Measured beside 16 busy loops on 4 CPUs: a frame of 41 ms in which
    /// the longest thread ran 5 ms and waited 20 passed as 21 ms of work,
    /// and one run in 58 of the CI blamed chora-mc for it.
    #[test]
    fn the_software_renderer_waits_for_one_thread_after_the_other() {
        let waited = waited_of_40((2, 10), "llvmpipe-0", &[(3, 12), (3, 12), (1, 0)]);
        assert_eq!(waited, 34, "10 ms, then 12 and 12");
        let side_by_side = waited_of_40((2, 10), "llvmpipe-0", &[(3, 20), (3, 20), (3, 20)]);
        assert_eq!(side_by_side, 35, "never the 5 ms that the frame worked");
    }

    /// The work of a costly scene stays, however long its threads waited.
    #[test]
    fn the_software_renderer_pays_for_its_work_on_a_busy_host() {
        let waited = waited_of_40((5, 10), "llvmpipe-0", &[(25, 15), (24, 16), (25, 15)]);
        assert_eq!(waited, 16, "the longest wait, as the rest is 10 ms");
    }

    /// Threads that sleep while the GPU draws leave the time to the scene.
    #[test]
    fn a_frame_of_a_gpu_waited_as_long_as_its_longest_thread() {
        let waited = waited_of_40((2, 5), "chora:gdrv0", &[(1, 6), (1, 5)]);
        assert_eq!(waited, 6);
    }

    /// A `/proc/self/task` of the main thread and four renderer threads,
    /// each with a wait in milliseconds.
    struct Tasks(crate::testing::TempDir);

    impl Tasks {
        fn new(name: &str) -> Self {
            Self(crate::testing::TempDir::unmade(&format!("chora-{name}")))
        }

        fn wait(&self, main_ms: u64, renderer_ms: u64) {
            let main = std::process::id().to_string();
            let threads = [(main.as_str(), main_ms)]
                .into_iter()
                .chain(["r0", "r1", "r2", "r3"].map(|id| (id, renderer_ms)));
            for (id, ms) in threads {
                let dir = self.0.join(id);
                std::fs::create_dir_all(&dir).unwrap();
                std::fs::write(dir.join("schedstat"), format!("1 {} 1\n", ms * 1_000_000)).unwrap();
            }
        }

        /// A frame of 40 ms in which the main thread waited `main_ms`
        /// and each renderer thread `renderer_ms`.
        fn frame(&self, main_ms: u64, renderer_ms: u64) -> (Duration, Duration) {
            self.wait(0, 0);
            let clock = FrameClock::start_in(&self.0);
            std::thread::sleep(Duration::from_millis(40));
            self.wait(main_ms, renderer_ms);
            clock.stop_in(&self.0)
        }
    }

    #[test]
    fn a_frame_the_renderer_threads_waited_for_blames_nobody() {
        let tasks = Tasks::new("starved");
        let times = tasks.frame(1, 400);
        let mut watchdog = Watchdog::default();
        let start = Instant::now();
        let actions: Vec<Action> = (0..2100 / 16)
            .filter_map(|i| watchdog.note("out", REFRESH, times, start + REFRESH * i))
            .collect();
        assert!(
            !actions.contains(&Action::Blame),
            "{actions:?} for {times:?}"
        );
    }

    #[test]
    fn a_costly_scene_beside_idle_threads_still_blames() {
        let tasks = Tasks::new("costly");
        let times = tasks.frame(0, 0);
        let mut watchdog = Watchdog::default();
        let start = Instant::now();
        let actions: Vec<Action> = (0..2100 / 16)
            .filter_map(|i| watchdog.note("out", REFRESH, times, start + REFRESH * i))
            .collect();
        assert_eq!(actions, [Action::Blame], "{times:?}");
    }

    #[test]
    fn a_costly_scene_beside_threads_that_waited_in_parallel_still_blames() {
        let tasks = Tasks::new("parallel");
        let times = tasks.frame(0, 10);
        let mut watchdog = Watchdog::default();
        let start = Instant::now();
        let actions: Vec<Action> = (0..2100 / 16)
            .filter_map(|i| watchdog.note("out", REFRESH, times, start + REFRESH * i))
            .collect();
        assert_eq!(actions, [Action::Blame], "{times:?}");
    }

    fn reads() -> usize {
        READS.with(std::cell::Cell::get)
    }

    #[test]
    fn calm_frames_read_no_threads() {
        let tasks = Tasks::new("calm");
        tasks.wait(0, 0);
        let mut watchdog = Watchdog::default();
        let start = Instant::now();
        let before = reads();
        for i in 0..100 {
            let clock = watchdog.clock_in("out", &tasks.0);
            let times = clock.stop_in(&tasks.0);
            assert_eq!(
                watchdog.note("out", REFRESH, times, start + REFRESH * i),
                None
            );
        }
        assert_eq!(
            reads() - before,
            0,
            "reads of /proc/self/task in 100 calm frames"
        );
    }

    #[test]
    fn slow_frames_read_the_threads_twice_each() {
        let tasks = Tasks::new("slow-reads");
        tasks.wait(0, 0);
        let mut watchdog = Watchdog::default();
        let start = Instant::now();
        watchdog.note("out", REFRESH, (SLOW, Duration::ZERO), start);
        let before = reads();
        for i in 1..=10 {
            let clock = watchdog.clock_in("out", &tasks.0);
            let times = (SLOW, clock.stop_in(&tasks.0).1);
            watchdog.note("out", REFRESH, times, start + REFRESH * i);
        }
        assert_eq!(reads() - before, 20, "start and stop of 10 slow frames");
    }

    #[test]
    fn a_starved_frame_after_a_slow_one_is_measured_and_blames_nobody() {
        let tasks = Tasks::new("primed");
        tasks.wait(0, 0);
        let mut watchdog = Watchdog::default();
        let start = Instant::now();
        watchdog.note("out", REFRESH, (SLOW, Duration::ZERO), start);
        let clock = watchdog.clock_in("out", &tasks.0);
        std::thread::sleep(Duration::from_millis(40));
        tasks.wait(1, 400);
        let times = clock.stop_in(&tasks.0);
        assert!(times.1 >= times.0 / 2, "{times:?}");
        let actions: Vec<Action> = (1..2100 / 16)
            .filter_map(|i| watchdog.note("out", REFRESH, times, start + REFRESH * i))
            .collect();
        assert!(
            !actions.contains(&Action::Blame),
            "{actions:?} for {times:?}"
        );
    }

    /// After a blame the load comes in single starved frames, a few
    /// seconds apart, with fast frames between: each is the first of its
    /// run, so nothing measured it and nothing proves a slow client. The
    /// suspect clears after `CALM_FOR` of such frames.
    #[test]
    fn an_unmeasured_slow_frame_is_no_sign_that_a_suspect_stays_guilty() {
        let mut watchdog = Watchdog::default();
        let start = Instant::now();
        assert_eq!(
            slow_for(&mut watchdog, start, 2100, Some("a")),
            [Action::Blame]
        );
        let slow = (SLOW, Duration::ZERO);
        let fast = (Duration::from_millis(1), Duration::ZERO);
        let begin = start + Duration::from_millis(2100);
        for i in 0..2000u32 {
            let times = if i % 300 == 0 { slow } else { fast };
            watchdog.note("out", REFRESH, times, begin + REFRESH * i);
        }
        assert_eq!(watchdog.suspect, None, "32 s of single starved frames");
    }

    #[test]
    fn an_output_that_went_starts_a_new_run_when_it_returns() {
        let mut core = Core::new();
        let output = core.add_output("HDMI-1", (800, 600));
        for _ in 0..60 {
            core.state.time.advance(REFRESH);
            core.state
                .frame_took("HDMI-1", REFRESH, (SLOW, Duration::ZERO));
        }
        assert!(core.state.watchdog.slow("HDMI-1"), "a run of slow frames");
        core.state.remove_output(&output);
        core.state.time.advance(Duration::from_secs(5));
        core.add_output("HDMI-1", (800, 600));
        assert!(
            !core.state.watchdog.slow("HDMI-1"),
            "the run of the plug before is not forgotten"
        );
    }

    #[test]
    fn a_frame_clock_never_waits_longer_than_it_took() {
        let (took, waited) = Watchdog::default().clock("out").stop();
        assert!(waited <= took);
    }

    /// Renders slow frames for a time on the clock of the core.
    fn slow_frames(core: &mut Core, ms: u64) {
        for _ in 0..ms / 16 {
            core.state.time.advance(REFRESH);
            core.state
                .frame_took("out", REFRESH, (SLOW, Duration::ZERO));
        }
        core.dispatch();
    }

    fn effect(id: &str) -> Value {
        json!({"create": {"id": id, "kind": "group", "parent": "root",
            "props": {"size": [10, 10], "effects": [{"shader": "/e.frag"}]}}})
    }

    fn effects(core: &Core, id: &str) -> usize {
        core.state.scene.node(id).unwrap().props.effects.len()
    }

    /// A core with a window manager that listens, a loader with one effect,
    /// and a client with `keep_nodes` and 80 effects (load 4080, over the
    /// default owner budget).
    fn three_clients() -> (Core, Client, Client, Client) {
        three_clients_with(&json!({"name": "heavy", "keep_nodes": true}))
    }

    /// `three_clients` with another `hello` of the heavy client.
    fn three_clients_with(hello: &Value) -> (Core, Client, Client, Client) {
        let mut core = Core::new();
        let mut wm = core.named("wm");
        wm.ok(
            &mut core,
            "events.subscribe",
            json!({"events": ["effects.dropped"]}),
        );
        let mut loader = core.named("loader");
        let glass = json!({"commands": [effect("glass")]});
        loader.ok(&mut core, "scene.apply", glass);
        let mut heavy = core.connect();
        heavy.ok(&mut core, "hello", hello.clone());
        let commands: Vec<Value> = (0..80).map(|i| effect(&format!("h{i}"))).collect();
        heavy.ok(&mut core, "scene.apply", json!({"commands": commands}));
        wm.take_events();
        (core, wm, loader, heavy)
    }

    /// A named client with `effects` effect nodes and `plain` plain ones:
    /// a load of 51 * effects + plain, as `Scene::load_by_owner` counts.
    fn stress_client(core: &mut Core, name: &str, effects: u32, plain: u32) -> Client {
        let mut client = core.named(name);
        let mut commands: Vec<Value> = (0..effects)
            .map(|i| effect(&format!("{name}e{i}")))
            .collect();
        commands.extend((0..plain).map(|i| {
            json!({"create": {"id": format!("{name}p{i}"), "kind": "group",
                "parent": "root", "props": {"size": [10, 10]}}})
        }));
        client.ok(core, "scene.apply", json!({"commands": commands}));
        client
    }

    /// The battle finding: two stress clients make the frames slow
    /// together. Neither alone reaches the owner budget (4000), so the
    /// watchdog drops effects and disconnects neither (D57). The snake
    /// client carries a load of 3000, the budget client one of 2500.
    #[test]
    fn a_shared_slowdown_disconnects_neither_owner() {
        let mut core = Core::new();
        let mut wm = core.named("wm");
        wm.ok(
            &mut core,
            "events.subscribe",
            json!({"events": ["effects.dropped"]}),
        );
        let mut snake = stress_client(&mut core, "snake", 50, 450);
        let mut budget = stress_client(&mut core, "budget", 40, 460);
        let loads: Vec<u64> = core
            .state
            .scene
            .load_by_owner("out")
            .values()
            .copied()
            .collect();
        assert_eq!(loads, [2500, 3000], "alphabetical owners");
        wm.take_events();
        slow_frames(&mut core, 8000);
        assert!(!snake.closed(&mut core), "3000 is under the budget");
        assert!(!budget.closed(&mut core), "2500 is under the budget");
        assert_eq!(effects(&core, "snakee0"), 0);
        assert_eq!(effects(&core, "budgete0"), 0);
        let events = wm.events_now(&mut core);
        let clients: Vec<&str> = events
            .iter()
            .map(|e| e["params"]["client"].as_str().unwrap())
            .collect();
        assert_eq!(clients, ["budget", "snake"], "{events:?}");
    }

    #[test]
    fn the_watchdog_drops_the_effects_of_the_client_that_costs_the_most() {
        let (mut core, mut wm, _loader, _heavy) = three_clients();
        slow_frames(&mut core, 2100);
        let events = wm.events_now(&mut core);
        assert_eq!(events.len(), 1, "{events:?}");
        assert_eq!(events[0]["params"]["event"], "effects.dropped");
        assert_eq!(events[0]["params"]["client"], "heavy");
        assert_eq!(effects(&core, "h0"), 0);
        assert_eq!(effects(&core, "glass"), 1, "other clients keep theirs");
    }

    /// Battle W12: the client reads why, then the end of the stream.
    #[test]
    fn frames_that_stay_slow_disconnect_only_that_client() {
        let (mut core, mut wm, mut loader, mut heavy) = three_clients();
        slow_frames(&mut core, 4200);
        let said = heavy.responses();
        assert_eq!(said.len(), 1, "{said:?}");
        assert_eq!(said[0]["error"]["code"], RpcError::LIMIT_REACHED);
        assert!(heavy.closed(&mut core));
        let gone = core.state.scene.node("h0").is_none();
        assert!(gone, "its nodes go, also with keep_nodes");
        assert!(!loader.closed(&mut core));
        assert!(!wm.closed(&mut core));
        assert_eq!(effects(&core, "glass"), 1);
    }

    #[test]
    fn the_watchdog_ends_the_grace_time_of_a_client() {
        let hello = json!({"name": "heavy", "resume": true});
        let (mut core, _wm, _loader, mut heavy) = three_clients_with(&hello);
        slow_frames(&mut core, 4200);
        assert_eq!(heavy.responses().len(), 1, "the error");
        assert!(heavy.closed(&mut core));
        assert!(core.state.scene.node("h0").is_none(), "no grace time");
    }

    /// Slow frames of 16 ms on each of these outputs, by turns.
    fn slow_outputs(core: &mut Core, outputs: &[&str], ms: u64) {
        for _ in 0..ms / 16 {
            core.state.time.advance(REFRESH);
            for output in outputs {
                core.state
                    .frame_took(output, REFRESH, (SLOW, Duration::ZERO));
            }
        }
        core.dispatch();
    }

    /// A frame shows one screen: a client that draws a load of 2550 on each
    /// of two is under the owner budget (4000) on both.
    #[test]
    fn the_nodes_of_another_output_are_no_load_of_a_slow_one() {
        let mut core = Core::new();
        let mut wm = core.named("wm");
        for output in ["out", "side"] {
            core.state.scene.add_overlay(output);
            let commands: Vec<Value> = (0..50)
                .map(|i| {
                    let mut node = effect(&format!("{output}{i}"));
                    node["create"]["parent"] = json!(chora_scene::overlay_id(output));
                    node
                })
                .collect();
            wm.ok(&mut core, "scene.apply", json!({"commands": commands}));
        }
        slow_outputs(&mut core, &["out"], 8000);
        let node = core.state.scene.node("side0");
        assert_eq!(node.map(|n| n.props.effects.len()), Some(0));
    }

    /// Two slow outputs do not shorten the time that a client has after its
    /// effects went.
    #[test]
    fn a_second_slow_output_disconnects_no_client_early() {
        let (mut core, _wm, _loader, _heavy) = three_clients();
        slow_outputs(&mut core, &["out", "side"], 3600);
        let node = core.state.scene.node("h0");
        assert_eq!(node.map(|n| n.props.effects.len()), Some(0));
        slow_outputs(&mut core, &["out", "side"], 600);
        assert!(core.state.scene.node("h0").is_none(), "it goes");
    }
}
