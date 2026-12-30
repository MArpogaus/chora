//! The lock screen of `ext-session-lock`, part of the safety layer.
//!
//! While the session is locked, each output shows only its lock surface, or
//! black, and only the lock client gets input; plugin and popup grabs end
//! and pause. One lock client owns the lock. Other clients cannot lock or
//! unlock while it lives. When it dies, the session stays locked, and a new
//! lock client can take over.
//!
//! The core confirms a lock only after each output showed a frame that it
//! rendered under this lock, or after a second if an output shows nothing,
//! for example while the session is paused. Each lock has a generation, so
//! that a frame rendered before the lock, or under an earlier lock, does
//! not count.

use std::{
    collections::HashSet,
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

use crate::{output::output_area, state::State};

use smithay::{
    backend::input::InputTime,
    output::Output,
    reexports::{
        calloop::{
            RegistrationToken,
            timer::{TimeoutAction, Timer},
        },
        wayland_protocols::ext::session_lock::v1::server::ext_session_lock_v1::ExtSessionLockV1,
        wayland_server::{
            Resource,
            protocol::{wl_output::WlOutput, wl_surface::WlSurface},
        },
    },
    utils::SERIAL_COUNTER,
    wayland::session_lock::{
        LockSurface, SessionLockHandler, SessionLockManagerState, SessionLocker,
    },
};

/// The longest wait for locked frames before the core confirms a lock.
const CONFIRM_DEADLINE: Duration = Duration::from_secs(1);

/// The generation of the newest lock.
static GENERATION: AtomicU64 = AtomicU64::new(0);

/// A locked session.
pub struct Lock {
    /// The lock object of the client that owns the lock.
    owner: ExtSessionLockV1,
    /// The lock surfaces by output name.
    surfaces: Vec<(String, LockSurface)>,
    /// The confirmation, until each output showed a locked frame.
    pending: Option<SessionLocker>,
    /// The outputs that showed a frame of this lock.
    shown: HashSet<String>,
    /// Tells frames of this lock from earlier frames.
    generation: u64,
    /// The deadline timer of the confirmation.
    timer: Option<RegistrationToken>,
}

impl Lock {
    /// The lock surface of an output, while its client lives.
    pub fn surface(&self, output: &Output) -> Option<&WlSurface> {
        let name = output.name();
        self.surfaces
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, s)| s.wl_surface())
            .filter(|s| s.is_alive())
    }

    /// Whether a surface belongs to the client that owns the lock.
    pub fn owns(&self, surface: &WlSurface) -> bool {
        self.owner
            .client()
            .is_some_and(|c| surface.client().as_ref() == Some(&c))
    }
}

impl SessionLockHandler for State {
    fn lock_state(&mut self) -> &mut SessionLockManagerState {
        &mut self.lock_state
    }

    /// Takes the lock, unless a live client owns it. Dropping the
    /// confirmation tells a refused client that it failed.
    fn lock(&mut self, confirmation: SessionLocker) {
        if self.lock.as_ref().is_some_and(|l| l.owner.is_alive()) {
            refuse_lock();
            return;
        }
        self.drop_lock_timer();
        self.lock = Some(Lock {
            owner: confirmation.ext_session_lock().clone(),
            surfaces: Vec::new(),
            pending: Some(confirmation),
            shown: HashSet::new(),
            generation: GENERATION.fetch_add(1, Ordering::Relaxed) + 1,
            timer: None,
        });
        self.lock_changed();
        self.confirm_lock_later();
        tracing::info!("the session is locked");
    }

    fn unlock(&mut self) {
        self.drop_lock_timer();
        self.lock = None;
        self.lock_changed();
        tracing::info!("the session is unlocked");
    }

    /// The pointer enters the lock surface without a move.
    fn new_surface(&mut self, surface: LockSurface, output: WlOutput) {
        let Some(output) =
            Output::from_resource(&output).filter(|o| self.all_outputs().contains(o))
        else {
            return;
        };
        let Some(lock) = self
            .lock
            .as_mut()
            .filter(|l| l.owner == *surface.ext_session_lock())
        else {
            return;
        };
        let size = output_area(&output).size;
        if let (Ok(w), Ok(h)) = (u32::try_from(size.w), u32::try_from(size.h)) {
            surface.with_pending_state(|state| state.size = Some((w, h).into()));
        }
        surface.send_configure();
        lock.surfaces.retain(|(name, _)| *name != output.name());
        lock.surfaces.push((output.name(), surface));
        self.update_focus();
        self.refresh_pointer();
    }
}

impl State {
    /// The lock surface that gets the keyboard: the one of the first output
    /// that has one.
    pub fn lock_focus(&self) -> Option<WlSurface> {
        let lock = self.lock.as_ref()?;
        self.outputs.iter().find_map(|o| lock.surface(o)).cloned()
    }

    /// The generation of the lock, for the frames that render under it.
    pub fn lock_generation(&self) -> Option<u64> {
        self.lock.as_ref().map(|l| l.generation)
    }

    /// Notes that an output showed a frame that rendered under the lock of
    /// a generation. A pending lock is confirmed when every output showed a
    /// frame of it.
    pub fn frame_shown(&mut self, output: &Output, generation: Option<u64>) {
        let Some(lock) = self
            .lock
            .as_mut()
            .filter(|l| l.pending.is_some() && Some(l.generation) == generation)
        else {
            return;
        };
        lock.shown.insert(output.name());
        if self.outputs.iter().all(|o| lock.shown.contains(&o.name())) {
            self.confirm_lock();
        }
    }

    /// Confirms the lock at the deadline, if the frames take longer.
    fn confirm_lock_later(&mut self) {
        let deadline = Timer::from_duration(CONFIRM_DEADLINE);
        let timer = self.loop_handle.insert_source(deadline, |_, (), state| {
            if let Some(lock) = &mut state.lock {
                lock.timer = None;
            }
            state.confirm_lock();
            TimeoutAction::Drop
        });
        match (timer, &mut self.lock) {
            (Ok(token), Some(lock)) => lock.timer = Some(token),
            _ => self.confirm_lock(),
        }
    }

    /// Stops the deadline timer of the lock, so that it cannot confirm a
    /// later lock.
    fn drop_lock_timer(&mut self) {
        if let Some(timer) = self.lock.as_mut().and_then(|l| l.timer.take()) {
            self.loop_handle.remove(timer);
        }
    }

    /// Sends each lock surface the size of its output again, after an
    /// output changed, for example its mode, scale or transform.
    pub fn resize_lock_surfaces(&self) {
        let Some(lock) = &self.lock else { return };
        let all = self.all_outputs();
        for (name, surface) in &lock.surfaces {
            let Some(output) = all.iter().find(|o| o.name() == *name) else {
                continue;
            };
            let size = output_area(output).size;
            let (Ok(w), Ok(h)) = (u32::try_from(size.w), u32::try_from(size.h)) else {
                continue;
            };
            let changed = surface.with_pending_state(|state| {
                let size = Some((w, h).into());
                std::mem::replace(&mut state.size, size) != size
            });
            if changed {
                surface.send_configure();
            }
        }
    }

    fn confirm_lock(&mut self) {
        if let Some(pending) = self.lock.as_mut().and_then(|l| l.pending.take()) {
            pending.lock();
        }
    }

    /// Ends the grabs and moves the keyboard and the pointer after the
    /// session locked or unlocked.
    fn lock_changed(&mut self) {
        self.node_grab = None;
        self.press_via = None;
        self.button_grab = None;
        self.last_real_button = None;
        self.clipboard.lock(self.lock.is_some());
        let pointer = self.pointer();
        pointer.unset_grab(self, SERIAL_COUNTER.next_serial(), InputTime::now());
        self.update_focus();
        self.refresh_pointer();
    }
}

/// Dropping the confirmation of a refused lock tells its client that it
/// failed.
fn refuse_lock() {
    tracing::warn!("a second client tried to lock the session");
}

#[cfg(test)]
mod tests {
    use smithay::output::Scale;

    use smithay::{
        backend::input::{InputTime, KeyState},
        input::keyboard::Keycode,
    };

    use serde_json::json;

    use crate::testing::{
        Client, Core,
        wayland::{Popup, Toplevel, Wayland},
    };

    /// Gives the keyboard to a window and presses a key in it: the serial
    /// of the release, as a menu key sends it.
    fn key_in(core: &mut Core, wm: &mut Client, wayland: &mut Wayland, window: &str) -> u32 {
        let focus = json!({"commands": [
            {"attach": {"surface": window, "parent": "root"}},
            {"focus": {"surface": window}},
        ]});
        wm.ok(core, "scene.apply", focus);
        for state in [KeyState::Pressed, KeyState::Released] {
            let f10 = Keycode::new(76);
            crate::input::key(&mut core.state, f10, state, InputTime::now(), false);
        }
        wayland.roundtrip(core);
        *wayland.key_serials().last().expect("a key in the window")
    }

    /// Opens a menu by key in the first window, with a client that keeps
    /// it open when it loses the keyboard.
    fn open_menu() -> (Core, Client, Wayland, Toplevel, Popup) {
        let mut core = Core::new();
        core.add_output("HDMI-1", (800, 600));
        let mut wm = core.named("wm");
        let mut files = Wayland::connect(&mut core);
        let window = files.toplevel(&mut core, "files");
        let serial = key_in(&mut core, &mut wm, &mut files, "s1");
        let menu = files.popup(&mut core, &window, serial);
        assert!(!files.popup_done(&menu), "the menu is open");
        (core, wm, files, window, menu)
    }

    /// Opens a menu by key in a new window of another program, which must
    /// live on: a menu that another program left open is none of its
    /// faults.
    fn assert_editor_opens_a_menu(core: &mut Core, wm: &mut Client) {
        let mut editor = Wayland::connect(core);
        let window = editor.toplevel(core, "editor");
        let serial = key_in(core, wm, &mut editor, "s2");
        let menu = editor.popup(core, &window, serial);
        assert!(!editor.closed(core), "the core killed the editor");
        assert!(!editor.popup_done(&menu), "the menu of the editor is open");
    }

    /// A menu that is open when the session locks is closed, not only
    /// parted from the keyboard: else the next menu of another program
    /// is no child of the topmost popup, a protocol error that ends that
    /// program with its unsaved work.
    #[test]
    fn a_lock_closes_an_open_menu_and_the_next_program_with_a_menu_lives() {
        let (mut core, mut wm, mut files, _window, menu) = open_menu();
        let mut locker = Wayland::connect(&mut core);
        let _lock = locker.lock(&mut core);
        files.roundtrip(&mut core);
        assert!(files.popup_done(&menu), "the lock closes the menu");
        smithay::wayland::session_lock::SessionLockHandler::unlock(&mut core.state);
        assert_editor_opens_a_menu(&mut core, &mut wm);
    }

    /// A launcher ends the menu in the same way.
    #[test]
    fn a_launcher_closes_an_open_menu_and_the_next_program_with_a_menu_lives() {
        let (mut core, mut wm, mut files, _window, menu) = open_menu();
        let mut fuzzel = Wayland::connect(&mut core);
        let launcher = fuzzel.launcher(&mut core);
        files.roundtrip(&mut core);
        assert!(files.popup_done(&menu), "the launcher closes the menu");
        fuzzel.destroy_layer(&mut core, &launcher);
        assert_editor_opens_a_menu(&mut core, &mut wm);
    }

    /// Nobody at the lock screen ends or resets the session of the
    /// person: the chords of the safety layer wait for the unlock.
    #[test]
    fn the_safety_chords_do_nothing_while_the_session_is_locked() {
        let mut core = Core::new();
        core.add_output("HDMI-1", (800, 600));
        let mut plugin = core.named("wm");
        let mut wayland = Wayland::connect(&mut core);
        let lock = wayland.lock(&mut core);
        wayland.lock_surface(&mut core, &lock);
        let offset = 8;
        for (key, state) in [
            (29, KeyState::Pressed),
            (56, KeyState::Pressed),
            (1, KeyState::Pressed),
            (1, KeyState::Released),
        ] {
            let key = Keycode::new(key + offset);
            crate::input::key(&mut core.state, key, state, InputTime::now(), false);
        }
        assert!(
            !plugin.closed(&mut core),
            "the reset ran at the lock screen"
        );
    }

    #[test]
    fn a_lock_surface_follows_its_output_and_gets_the_pointer_at_once() {
        let mut core = Core::new();
        let output = core.add_output("HDMI-1", (800, 600));
        let mut wayland = Wayland::connect(&mut core);
        let lock = wayland.lock(&mut core);
        let surface = wayland.lock_surface(&mut core, &lock);
        assert_eq!(wayland.lock_configures(&surface).size, (800, 600));
        let pointer = core.state.seat.get_pointer().expect("a pointer");
        assert_eq!(
            pointer.current_focus().as_ref(),
            core.state.lock_focus().as_ref()
        );
        assert!(pointer.current_focus().is_some());
        output.change_current_state(None, None, Some(Scale::Fractional(2.0)), None);
        core.state.output_changed();
        wayland.roundtrip(&mut core);
        assert_eq!(wayland.lock_configures(&surface).size, (400, 300));
    }
}
