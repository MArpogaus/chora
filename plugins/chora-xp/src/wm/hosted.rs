//! The faces of a cube that another client hosts (D71, `chora_kit::cube`):
//! when all outputs of `chora-xp` are virtual ones of a client that
//! exports the cube role, the pager of each face turns that cube, and the
//! client holds the keys and the drag of the turn. When the host goes,
//! `chora-xp` goes flat on the screens with the windows of face `i` on
//! desktop `i`; when the host lists the same faces again, the windows go
//! back to their faces. Without a host there is no desk switch.

use std::time::{Duration, Instant};

use chora_kit::cube;
use chora_scene::{Command, OutputInfo};

use super::{EVENTS, Screen, Wm, desk_id};
use crate::decoration;

/// How long a host may take to start again before xp takes the keyboard
/// that nobody has: the core keeps the outputs of a client that went for
/// 10 s.
const AWAY: Duration = Duration::from_secs(11);

/// How long xp leaves a host alone that did not say which faces it has.
const ASK_AGAIN: Duration = Duration::from_secs(1);

/// The client that hosts the faces, and the virtual outputs of its faces
/// in turn order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Host {
    pub client: String,
    pub faces: Vec<String>,
}

/// The bindings of the cube that `chora-xp` holds: all with its own cube
/// on a screen, none on virtual outputs without a host and none when a
/// host turns the cube.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CubeKeys {
    Own,
    Flat,
    Hosted,
}

impl Host {
    /// The host of `outputs`: the exporter of the cube role, when its
    /// faces hold every output.
    fn of(listing: &cube::Listing, client: &str, outputs: &[&str]) -> Option<Self> {
        let faces: Vec<String> = listing.faces.iter().map(|f| f.output.clone()).collect();
        let held = !outputs.is_empty() && outputs.iter().all(|o| faces.iter().any(|f| f == o));
        held.then(|| Self {
            client: client.to_owned(),
            faces,
        })
    }

    /// The face of an output.
    pub fn face(&self, output: &str) -> Option<usize> {
        self.faces.iter().position(|f| f == output)
    }
}

impl Wm {
    /// The bindings of the cube that the outputs and the host ask for.
    pub(super) fn wanted_keys(&self) -> CubeKeys {
        match (self.cube_off(), &self.host) {
            (false, _) => CubeKeys::Own,
            (true, Some(_)) => CubeKeys::Hosted,
            (true, None) => CubeKeys::Flat,
        }
    }

    /// Looks for the host of the faces after the outputs changed, and
    /// hears its event, which tells when it came back after it went. A
    /// host that removes its faces one by one stays the host until the
    /// last one went. The face at the front is the listing's, also when
    /// xp starts again on a cube that turned before (rcf-4).
    pub(super) fn find_host(&mut self) {
        let outputs = self.screens.names();
        let outputs: Vec<&str> = outputs.iter().map(String::as_str).collect();
        let found = if self.cube_off() {
            self.listing()
                .and_then(|(client, l)| Host::of(&l, &client, &outputs).map(|h| (h, l.front)))
        } else {
            None
        };
        let closing = found.is_none()
            && (self.host.as_ref()).is_some_and(|h| outputs.iter().all(|o| h.face(o).is_some()));
        if !closing && (found.is_some() || self.left.is_none()) {
            if let Some((_, front)) = &found {
                self.front = *front;
            }
            self.host = found.map(|(h, _)| h);
        }
        let heard = self.host.as_ref().or(self.left.as_ref());
        let mut events: Vec<String> = EVENTS.iter().map(|e| (*e).to_owned()).collect();
        events.extend(heard.map(|h| cube::event(&h.client)));
        if let Err(err) = self.rt.subscribe(&events) {
            crate::log::log_warn!("events.subscribe: {err}");
        }
    }

    /// The exporter of the cube role and its listing.
    fn listing(&mut self) -> Option<(String, cube::Listing)> {
        let conn = &mut self.rt.conn;
        let listed = cube::exporter(conn).and_then(|client| {
            client
                .map(|client| cube::list(conn, &client).map(|faces| (client, faces)))
                .transpose()
        });
        self.ask_again = listed.is_err().then(|| Instant::now() + ASK_AGAIN);
        listed.ok().flatten()
    }

    /// The desktop that the pager of a taskbar lights: the face of its
    /// output on a hosted cube, else the desktop that shows.
    pub(super) fn desk_of(&self, screen: &Screen) -> usize {
        (self.host.as_ref())
            .and_then(|h| h.face(&screen.output))
            .unwrap_or(self.desktop)
    }

    /// A desk chosen in a pager: the host turns its cube to the face; else
    /// `chora-xp` turns its own cube or switches flat.
    pub(super) fn go_to_desk(&mut self, desktop: usize) -> Vec<Command> {
        if self.host.is_none() && self.cube_off() {
            self.find_host();
        }
        let Some(host) = self.host.clone() else {
            return self.turn_to(desktop);
        };
        let turn = cube::Turn {
            to: Some(desktop),
            ..cube::Turn::default()
        };
        if let Err(err) = cube::turn(&mut self.rt.conn, &host.client, turn) {
            crate::log::log_warn!("{} {}: {err}", host.client, cube::TURN);
        }
        Vec::new()
    }

    /// Whether `event` is the event of the cube of the host of the faces.
    pub(super) fn is_host_event(&self, event: &str) -> bool {
        (self.host.as_ref()).is_some_and(|h| event == cube::event(&h.client))
    }

    /// The output of the face at the front of the cube of the host; none
    /// without a host.
    pub(super) fn front_face(&self) -> Option<&str> {
        (self.host.as_ref())
            .and_then(|h| h.faces.get(self.front))
            .map(String::as_str)
    }

    /// The screen of the face at the front of the cube of the host; the
    /// first one without a host.
    pub(super) fn front_screen(&self) -> Option<&Screen> {
        self.screens.on(self.front_face())
    }

    /// Whether the window `surface` lies on the face at the front of the
    /// cube of the host; every window does without a host.
    pub(super) fn on_front(&self, surface: &str) -> bool {
        (self.front_face()).is_none_or(|output| self.output_of(surface).as_deref() == Some(output))
    }

    /// The host turned its cube (`NAME.cube`). At rest on a face, the
    /// Start menu and a context menu of another face shut (rcf-3). Keys
    /// that xp holds on a window of another face, which does not show,
    /// or on its own nodes, go to the topmost window of the front face,
    /// else to its icons (co-50); keys on the icons go to the topmost
    /// window of the face. Keys that another client holds stay there, also
    /// when a menu shuts (rcf-9). The desktop hears where its icons lie now
    /// (rcf-8).
    pub(super) fn host_turned(&mut self, turned: cube::Turned) -> Vec<Command> {
        if turned.turning {
            return Vec::new();
        }
        self.front = turned.front;
        let mut commands = self.shut_menus_off_front();
        if self.own_node() && (self.panel.menu.is_some() || self.context.is_some()) {
            return commands;
        }
        let window =
            (self.focused.clone()).filter(|s| !self.node_away() && self.focus.core() == Some(s));
        if window.is_none() && !self.own_node() {
            return commands;
        }
        if window.as_deref().is_some_and(|s| self.on_front(s)) {
            return commands;
        }
        let next = self.topmost_except("");
        commands.extend(self.focus(next.as_deref()));
        commands
    }

    /// Shuts the Start menu and a context menu that are open on a face out
    /// of sight: the keys that they hold would go there.
    fn shut_menus_off_front(&mut self) -> Vec<Command> {
        let Some(front) = self.front_face().map(String::from) else {
            return Vec::new();
        };
        let mut commands = Vec::new();
        if self.menu_output().is_some_and(|o| o != front) {
            commands.extend(self.close_menu());
        }
        let context = (self.context.as_ref())
            .and_then(|(_, area)| self.screens.at(*area))
            .map(|b| b.output.clone());
        if context.is_some_and(|o| o != front) {
            commands.extend(self.close_context());
        }
        commands
    }

    /// A client went: when it hosted the faces, `chora-xp` goes flat on
    /// the screens, and the windows of face `i` go to desktop `i`. It notes
    /// the cube first: each change of the outputs subscribes the events
    /// again, and the host may be back before the last one.
    pub(super) fn host_gone(&mut self, name: &str) -> Vec<Command> {
        let known = self.host.take_if(|h| h.client == name);
        let silent = self.host.is_none() && self.ask_again.is_some();
        if known.is_none() && !silent {
            return Vec::new();
        }
        let (faces, screens): (Vec<OutputInfo>, Vec<OutputInfo>) =
            (self.rt.all_outputs().unwrap_or_default().into_iter())
                .partition(|o| o.is_virtual == Some(true));
        let Some(host) = known.or_else(|| self.silent_host(name, &faces)) else {
            return Vec::new();
        };
        self.ask_again = None;
        if screens.is_empty() {
            self.host = Some(host);
            return Vec::new();
        }
        let faces = host.faces.clone();
        self.left = Some(host);
        self.rt
            .set_outputs(screens.iter().map(|o| o.name.clone()).collect());
        let mut commands = Vec::new();
        for screen in &screens {
            commands.extend(self.output_changed(screen));
        }
        let screen = screens[0].name.clone();
        for (face, output) in faces.iter().enumerate() {
            commands.extend(self.leave_output(output, Some((&screen, face))));
        }
        let shown = (self.focused.as_deref())
            .and_then(|s| self.index(s))
            .map_or(0, |i| self.windows[i].desktop);
        self.keys_wait = Some(Instant::now() + AWAY);
        commands.extend(self.after_move(shown));
        commands
    }

    /// The event of the cube of a host that went: when its faces are the
    /// same again, the windows go back to them.
    pub(super) fn host_back(&mut self, event: &str) -> Vec<Command> {
        let Some(left) = self.left.clone() else {
            return Vec::new();
        };
        if event != cube::event(&left.client) {
            return Vec::new();
        }
        let listed = (self.listing())
            .filter(|(client, _)| *client == left.client)
            .map(|(_, listing)| listing);
        let front = listed.as_ref().map_or(0, |l| l.front);
        let faces: Option<Vec<String>> =
            listed.map(|l| l.faces.into_iter().map(|f| f.output).collect());
        if faces.as_ref() != Some(&left.faces) {
            return Vec::new();
        }
        let outputs = self.rt.all_outputs().unwrap_or_default();
        let face_infos: Vec<OutputInfo> = (left.faces.iter())
            .filter_map(|f| outputs.iter().find(|o| &o.name == f).cloned())
            .collect();
        if face_infos.len() != left.faces.len() {
            return Vec::new();
        }
        let screens = self.screens.names();
        self.rt.set_outputs(left.faces.clone());
        let mut commands = Vec::new();
        for face in &face_infos {
            commands.extend(self.output_changed(face));
        }
        for i in 0..self.windows.len() {
            let face = self.windows[i].desktop.min(left.faces.len() - 1);
            commands.extend(self.carry_to(i, &left.faces[face]));
        }
        for screen in &screens {
            commands.extend(self.leave_output(screen, None));
        }
        self.left = None;
        self.keys_wait = None;
        self.host = Some(left);
        self.front = front;
        commands.extend(self.after_move(0));
        commands
    }

    /// The host that ended before it said which faces it has: its virtual
    /// outputs are the faces, when xp shows on no other output.
    fn silent_host(&self, name: &str, virtuals: &[OutputInfo]) -> Option<Host> {
        let of_it = |o: &&OutputInfo| o.owner.as_deref() == Some(name);
        let faces: Vec<String> = (virtuals.iter().filter(of_it))
            .map(|o| o.name.clone())
            .collect();
        let screens = self.screens.names();
        let held = !screens.is_empty() && screens.iter().all(|s| faces.contains(s));
        held.then(|| Host {
            client: name.to_owned(),
            faces,
        })
    }

    /// Asks the host again that gave no answer, because it was busy as its
    /// cube opened: without its faces xp would stay on them when it ends, or
    /// on the screens when it is back.
    pub(super) fn ask_the_host_again(&mut self, now: Instant) -> Vec<Command> {
        if self.ask_again.take_if(|at| *at <= now).is_none() {
            return Vec::new();
        }
        if let Some(left) = &self.left {
            return self.host_back(&cube::event(&left.client.clone()));
        }
        self.sync_cube_keys();
        Vec::new()
    }

    /// The commands for the keyboard once the host stays away: the window
    /// that shows, or the desktop, gets it as at the start of xp, unless
    /// somebody has it. [`Self::look_gone`] gives it for a look that ended
    /// too, but not while a third look still holds a claim.
    pub(super) fn keys_without_the_host(&mut self, now: Instant) -> Vec<Command> {
        if self.keys_wait.take_if(|end| *end <= now).is_none()
            || self.holds_keys()
            || self.focus_away()
            || self.node_away()
        {
            return Vec::new();
        }
        let top = self.topmost_except("");
        self.focus(top.as_deref())
    }

    /// Whether a window or a node of xp has the keyboard.
    fn holds_keys(&self) -> bool {
        self.focused.is_some() || self.own_node()
    }

    /// Moves window `i` to the work area of `output`, on desktop 0.
    fn carry_to(&mut self, i: usize, output: &str) -> Vec<Command> {
        let from = self.screens.at(self.windows[i].rect()).map(Screen::usable);
        let to = self.screens.named(output).map(Screen::usable);
        let mut commands = Vec::new();
        if let (Some(from), Some(to)) = (from, to) {
            commands.extend(self.move_window(i, from, to));
        }
        commands.extend(self.put_on_desk(i, 0));
        commands
    }

    /// Puts window `i` on a desktop.
    fn put_on_desk(&mut self, i: usize, desktop: usize) -> Vec<Command> {
        self.windows[i].desktop = desktop;
        vec![Command::Move {
            id: decoration::group_id(&self.windows[i].surface),
            parent: Some(desk_id(desktop)),
            index: None,
        }]
    }

    /// Forgets an output and moves its windows to the first other one, or to
    /// the output `to` onto its desktop when it is given.
    fn leave_output(&mut self, output: &str, to: Option<(&str, usize)>) -> Vec<Command> {
        let mine = self.windows_on(output);
        let dialogs = self.dialogs_on(output);
        let Some(left) = self.screens.remove(output) else {
            return Vec::new();
        };
        let mut commands = Vec::new();
        let target = match to {
            Some((to, _)) => self.screens.named(to),
            None => self.screens.first(),
        };
        let Some(target) = target.map(Screen::usable) else {
            return commands;
        };
        let from = left.usable();
        for i in mine {
            commands.extend(self.move_window(i, from, target));
            commands.extend(to.map(|(_, d)| self.put_on_desk(i, d)).unwrap_or_default());
        }
        commands.extend(self.keep_dialogs_inside(&dialogs, target, [0, 0]));
        commands
    }

    /// The scene after the windows moved between faces and screens: the
    /// desktop `shown` shows, the grabs, the claim and the taskbars follow.
    /// The keyboard follows only when xp has it: nobody asked for the move,
    /// and a host that starts again takes it for its walk meanwhile.
    fn after_move(&mut self, shown: usize) -> Vec<Command> {
        let mut commands = if self.holds_keys() {
            self.show_desktop(shown)
        } else {
            self.lay_desktop(shown).1
        };
        commands.extend(self.claim());
        self.sync_cube_keys();
        self.find_host();
        self.reserve_bars();
        commands
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::window::Window;

    /// A virtual output of a face, far from the screen as the construct
    /// places them.
    fn face_output(name: &str, i: i32) -> OutputInfo {
        OutputInfo {
            name: name.into(),
            position: [-262_144 * (i + 1), -262_144],
            size: [1280, 800],
            scale: 1.0,
            camera: chora_scene::Transform::default(),
            work_area: [-262_144 * (i + 1), -262_144, 1280, 800],
            default_work_area: [-262_144 * (i + 1), -262_144, 1280, 800],
            is_virtual: Some(true),
            owner: Some("construct".into()),
        }
    }

    /// A node of the client `owner` takes the keyboard.
    fn keys_with(wm: &mut super::super::Wm, owner: &str) {
        wm.focus.hear(&chora_scene::Event::FocusNode {
            node: Some(format!("{owner}-keys")),
            owner: Some(owner.into()),
        });
    }

    /// The host goes: the window of face `i` lands on desktop `i` of the
    /// screen, and the desktop of the focused window shows.
    #[test]
    fn the_window_of_face_i_goes_to_desktop_i_when_the_host_goes() {
        let (mut wm, _methods) = super::super::tests::wm_on_fake_core("host-gone");
        let faces: Vec<String> = (1..=4).map(|i| format!("V-{i}")).collect();
        for (i, face) in (0..).zip(&faces) {
            let _ = wm.output_changed(&face_output(face, i));
        }
        let _ = wm.leave_output("X", None);
        for (i, face) in faces.iter().enumerate() {
            let usable = wm.screens.named(face).unwrap().usable();
            let mut w = Window::new(&format!("s{i}"), None, None);
            w.size = Some([200, 100]);
            w.shown = true;
            w.pos = [usable[0] + 40, usable[1] + 40];
            wm.windows.push(w);
        }
        wm.focused = Some("s0".into());
        wm.host = Some(Host {
            client: "construct".into(),
            faces,
        });
        let _ = wm.host_gone("construct");
        let desks: Vec<usize> = wm.windows.iter().map(|w| w.desktop).collect();
        assert_eq!(desks, [0, 1, 2, 3]);
        assert_eq!(wm.desktop, 0, "the desktop of the focused window shows");
        let on_screen = |w: &Window| wm.screens.first().unwrap().contains(w.pos);
        assert!(wm.windows.iter().all(on_screen));
        let state = chora_kit::runtime::Plugin::state(&wm).expect("xp has a state");
        let faces = ["V-1", "V-2", "V-3", "V-4"];
        assert_eq!(
            state[cube::LEFT],
            serde_json::json!({"client": "construct", "faces": faces}),
            "a host that starts again learns which faces xp waits for"
        );
    }

    fn listing(faces: &[&str]) -> cube::Listing {
        cube::Listing {
            faces: (faces.iter())
                .map(|o| cube::Face {
                    output: (*o).into(),
                    manager: "xp".into(),
                    health: "up".into(),
                })
                .collect(),
            front: 0,
            turning: false,
            mode: "use".into(),
            turn_ms: None,
        }
    }

    /// The host closes its cube: its faces go one by one, and xp ends
    /// with the last one, also when the host listed no faces between.
    #[test]
    fn xp_ends_when_the_host_removes_the_last_face() {
        let (mut wm, _methods) = super::super::tests::wm_on_fake_core("host-closes");
        let faces: Vec<String> = (1..=4).map(|i| format!("V-{i}")).collect();
        for (i, face) in (0..).zip(&faces) {
            let _ = wm.output_changed(&face_output(face, i));
        }
        let _ = wm.leave_output("X", None);
        wm.host = Some(Host {
            client: "construct".into(),
            faces: faces.clone(),
        });
        for face in &faces {
            assert!(!wm.done, "xp ends only with the last face");
            let _ = wm.output_removed(face);
        }
        assert!(wm.done);
    }

    /// xp on the four faces of a construct, with the window `s0` on face 0
    /// and `s2` on face 2, `s0` focused, as the core says.
    fn hosted(tag: &str) -> Wm {
        hosted_logging(tag, |method, _| Some(method.to_owned())).0
    }

    fn hosted_logging(
        tag: &str,
        line: impl Fn(&str, &serde_json::Value) -> Option<String> + Send + Sync + 'static,
    ) -> (Wm, chora_kit::testing::Log) {
        let (mut wm, log) = super::super::tests::wm_on_fake_core_logging(tag, line);
        let faces: Vec<String> = (1..=4).map(|i| format!("V-{i}")).collect();
        for (i, face) in (0..).zip(&faces) {
            let _ = wm.output_changed(&face_output(face, i));
        }
        let _ = wm.leave_output("X", None);
        for (i, face) in [(0, &faces[0]), (2, &faces[2])] {
            let usable = wm.screens.named(face).unwrap().usable();
            let mut w = Window::new(&format!("s{i}"), None, None);
            w.size = Some([200, 100]);
            w.shown = true;
            w.pos = [usable[0] + 40, usable[1] + 40];
            wm.windows.push(w);
        }
        wm.host = Some(Host {
            client: "construct".into(),
            faces,
        });
        wm.focused = Some("s0".into());
        wm.focus.moved(Some("s0"));
        (wm, log)
    }

    fn turned(front: usize) -> cube::Turned {
        cube::Turned {
            front,
            turning: false,
        }
    }

    fn icons() -> Command {
        Command::FocusNode {
            node: Some(super::super::KEYS.into()),
        }
    }

    /// co-50: the host turns its cube away from the face of the focused
    /// window. That window shows no more, so it must not keep the keys:
    /// they go to the icons of the front face, which has no window, and to
    /// `s2` once the cube is at its face.
    #[test]
    fn a_turn_of_the_host_takes_the_keys_to_the_front_face() {
        let mut wm = hosted("host-turn-keys");
        let commands = wm.host_turned(turned(1));
        assert_eq!(
            wm.focused, None,
            "s0 of face 0 keeps the keys: {commands:?}"
        );
        assert!(
            commands.contains(&chora_kit::wm::focus::release()),
            "{commands:?}"
        );
        assert!(
            commands.contains(&icons()),
            "the icons get no keys: {commands:?}"
        );
        wm.focus.moved(None);
        keys_with(&mut wm, super::super::NAME);
        let commands = wm.host_turned(turned(2));
        assert_eq!(wm.focused.as_deref(), Some("s2"), "{commands:?}");
        assert!(
            commands.contains(&chora_kit::wm::focus::give("s2")),
            "{commands:?}"
        );
    }

    /// Whether the commands give the keyboard to the window `s0` or to a
    /// node of xp.
    fn takes_keys(commands: &[Command]) -> bool {
        let node = |c: &Command| matches!(c, Command::FocusNode { node: Some(_) });
        commands.contains(&chora_kit::wm::focus::give("s0")) || commands.iter().any(node)
    }

    /// An xp that the construct started on its faces beside the screen `X`.
    fn on_faces(tag: &str) -> Wm {
        let mut wm = on_faces_asked(tag, false);
        assert!(wm.host.is_some(), "xp finds no host");
        window_on(&mut wm, "s0", "V-1", 0);
        wm
    }

    /// The same, before its first window; a `busy` construct does not say
    /// which faces it has.
    fn on_faces_asked(tag: &str, busy: bool) -> Wm {
        on_faces_of(&construct_core(0, true), tag, busy)
    }

    fn on_faces_of(core: &chora_kit::testing::FakeCore, tag: &str, busy: bool) -> Wm {
        let mut wm = super::super::tests::wm_on_kit_core(core, tag);
        wm.rt
            .set_outputs((1..=4).map(|i| format!("V-{i}")).collect());
        let _ = wm.leave_output("X", None);
        if busy {
            core.refuse_next("methods.call");
        }
        wm.find_host();
        wm
    }

    /// xp on the faces of a construct that was busy as they came and did
    /// not say which it has.
    fn on_faces_of_a_busy_host(tag: &str) -> Wm {
        let mut wm = on_faces_asked(tag, true);
        assert!(wm.host.is_none(), "the host said nothing");
        window_on(&mut wm, "s0", "V-1", 0);
        wm
    }

    #[test]
    fn a_host_that_was_busy_is_asked_again() {
        let mut wm = on_faces_of_a_busy_host("host-busy");
        let now = std::time::Instant::now();
        let _ = wm.ask_the_host_again(now);
        assert!(wm.host.is_none(), "too early");
        let _ = wm.ask_the_host_again(now + 2 * super::ASK_AGAIN);
        assert_eq!(wm.host.map(|h| h.faces.len()), Some(4));
    }

    /// Walk of 1-1: the construct started again and was busy right then. xp
    /// stayed on the screens with the windows of the faces, and the faces
    /// stayed empty.
    #[test]
    fn a_host_that_is_back_and_busy_is_asked_again() {
        let core = construct_core(0, true);
        let mut wm = on_faces_of(&core, "host-back-busy", false);
        let _ = wm.host_gone("construct");
        assert_eq!(wm.screens.names(), ["X"]);
        core.refuse_next("methods.call");
        assert!(wm.host_back(&cube::event("construct")).is_empty(), "busy");
        let later = std::time::Instant::now() + 2 * super::ASK_AGAIN;
        let _ = wm.ask_the_host_again(later);
        assert_eq!(wm.screens.names(), ["V-1", "V-2", "V-3", "V-4"]);
        assert!(wm.host.is_some() && wm.left.is_none());
    }

    /// Walk of 1-1: xp stood still for 2 s right as the construct started
    /// again. It had stopped listening for the cube while it went to the
    /// screens, missed the word that the cube was back, and stayed on the
    /// screens over the windows of the room.
    #[test]
    fn xp_listens_for_the_cube_all_the_way_to_the_screens() {
        let core = construct_core(0, true);
        let mut wm = on_faces_of(&core, "host-gone-listens", false);
        let heard = core
            .record(|method, params| (method == "events.subscribe").then(|| params.to_string()));
        let _ = wm.host_gone("construct");
        assert_eq!(wm.screens.names(), ["X"]);
        let heard = heard.lock().unwrap().clone();
        let listens = |told: &String| told.contains(&cube::event("construct"));
        assert!(!heard.is_empty() && heard.iter().all(listens), "{heard:?}");
    }

    /// The construct was busy as its cube opened, and died later. xp stayed
    /// on faces that were gone, and the person saw a black screen.
    #[test]
    fn a_host_that_ends_before_it_answered_leaves_the_windows_on_the_screen() {
        let mut wm = on_faces_of_a_busy_host("host-busy-gone");
        assert!(wm.host_gone("chat").is_empty(), "another client");
        let _ = wm.host_gone("construct");
        assert_eq!(wm.screens.names(), ["X"]);
        let screen = wm.screens.first().unwrap();
        assert!(screen.contains(wm.windows[0].pos));
        assert_eq!(wm.left.map(|h| h.faces.len()), Some(4));
    }

    /// Walk of 12-31: the construct started again while the person walked,
    /// and xp, which went flat a moment too late, took the keyboard from the
    /// new walk for icons that nobody saw. An xp that the construct started
    /// never heard who has the keyboard.
    #[test]
    fn a_host_that_starts_again_leaves_the_keys_where_they_are() {
        let mut wm = on_faces("host-again-keys");
        let gone = wm.host_gone("construct");
        assert!(!takes_keys(&gone), "the host went: {gone:?}");
        let back = wm.host_back(&cube::event("construct"));
        assert!(wm.host.is_some(), "the host is back");
        assert!(!takes_keys(&back), "the host is back: {back:?}");
        let lets_go = |c: &Command| {
            *c == chora_kit::wm::focus::release() || matches!(c, Command::FocusNode { .. })
        };
        assert!(!back.iter().any(lets_go), "xp lets nothing go: {back:?}");
    }

    /// Walk of 12-31: the person was in a program of the room when the
    /// construct died. The new one let the window go for a moment; xp took
    /// the keyboard for its icons, and then from the window again.
    #[test]
    fn a_window_of_the_room_that_the_host_lets_go_gives_xp_no_keys() {
        for gone in [false, true] {
            let mut wm = on_faces(&format!("host-room-window-{gone}"));
            wm.windows.clear();
            let _ = wm.focus_moved(Some("t1"));
            if gone {
                let _ = wm.host_gone("construct");
            }
            let commands = wm.focus_moved(None);
            assert!(!takes_keys(&commands), "gone: {gone}: {commands:?}");
        }
    }

    /// A click on the desktop of a face while a window of the room has the
    /// keyboard: the icons get it once the window lost it.
    #[test]
    fn a_click_on_a_face_takes_the_keys_from_a_window_of_the_room() {
        let mut wm = on_faces("host-room-click");
        wm.windows.clear();
        let _ = wm.focus_moved(Some("t1"));
        let _ = wm.focus(None);
        let commands = wm.focus_moved(None);
        assert!(commands.contains(&icons()), "{commands:?}");
        let _ = wm.focus_moved(Some("t1"));
        assert!(!takes_keys(&wm.focus_moved(None)), "once for a click");
    }

    #[test]
    fn a_window_of_a_face_keeps_the_keys_while_the_host_starts_again() {
        let mut wm = on_faces("host-again-window");
        wm.focused = Some("s0".into());
        wm.focus.moved(Some("s0"));
        let _ = wm.host_gone("construct");
        assert_eq!(wm.focused.as_deref(), Some("s0"));
        let _ = wm.host_back(&cube::event("construct"));
        assert_eq!(wm.focused.as_deref(), Some("s0"));
    }

    /// The construct is gone for good: the window that shows gets the
    /// keyboard, as when xp starts, unless somebody has it.
    #[test]
    fn a_host_that_stays_away_leaves_the_keys_to_xp() {
        for (by, takes) in [(None, true), (Some("chat"), false)] {
            let mut wm = on_faces("host-stays-away");
            let _ = wm.host_gone("construct");
            if let Some(owner) = by {
                keys_with(&mut wm, owner);
            }
            let soon = std::time::Instant::now();
            assert!(wm.keys_without_the_host(soon).is_empty(), "too early");
            let later = wm.keys_without_the_host(soon + 2 * super::AWAY);
            assert_eq!(takes_keys(&later), takes, "{by:?}: {later:?}");
            let again = wm.keys_without_the_host(soon + 3 * super::AWAY);
            assert!(again.is_empty(), "once: {again:?}");
        }
    }

    /// Walk of 12-31: the person turned the cube with the keys and opened a
    /// program. Its window came on the first face, where the pointer had
    /// been, and took the keyboard out of sight.
    #[test]
    fn a_new_window_opens_on_the_face_at_the_front() {
        let mut wm = hosted("host-new-window");
        wm.pointer_output = Some("V-1".into());
        let _ = wm.host_turned(turned(2));
        let front = wm.screens.named("V-3").unwrap().usable();
        assert_eq!(wm.home(), front);
        wm.host = None;
        let pointed = wm.screens.named("V-1").unwrap().usable();
        assert_eq!(wm.home(), pointed, "without a cube the pointer tells");
    }

    /// A turn while another client holds the keys, as the walk of the
    /// construct in navigate mode, leaves them there.
    #[test]
    fn a_turn_of_the_host_leaves_the_keys_of_another_client() {
        let mut wm = hosted("host-turn-other");
        wm.focused = None;
        wm.focus.moved(None);
        keys_with(&mut wm, "construct");
        let commands = wm.host_turned(turned(2));
        assert!(
            !commands
                .iter()
                .any(|c| matches!(c, Command::FocusNode { .. })),
            "xp takes the keys of another client: {commands:?}"
        );
        assert_eq!(wm.focused, None);
    }

    /// rcf-9: the Start menu is still open on face 0 while another client
    /// holds the keys (the construct's walk took them) and xp has no
    /// focused window. A turn at rest to face 1 shuts the menu out of
    /// sight, but sends no node: the keys stay with the other client.
    #[test]
    fn a_turn_that_shuts_a_menu_leaves_the_keys_of_another_client() {
        let mut wm = hosted("host-turn-menu-other");
        wm.focused = None;
        wm.focus.moved(None);
        let _ = wm.press_taskbar(crate::taskbar::Part::Start("V-1".into()));
        keys_with(&mut wm, "construct");
        let commands = wm.host_turned(turned(1));
        assert_eq!(wm.menu_output(), None, "the menu stays open: {commands:?}");
        assert!(
            !commands
                .iter()
                .any(|c| matches!(c, Command::FocusNode { node: Some(_) })),
            "xp takes the keys of another client: {commands:?}"
        );
        assert_eq!(wm.focused, None, "{commands:?}");
    }

    /// A dialog that opens on a face has its button on the taskbar of that
    /// face, as a window has.
    #[test]
    fn a_dialog_has_its_button_on_the_taskbar_of_its_face() {
        let mut wm = hosted("host-dialog-button");
        wm.set(&chora_panel::control::Setting::Display, Some("V-3"));
        let listed = |bar: &crate::taskbar::Bar| {
            (bar.tasks.iter()).any(|t| t.surface == super::super::DISPLAY_TASK)
        };
        let bars: Vec<bool> = wm.bars().iter().map(listed).collect();
        assert_eq!(bars, [false, false, true, false]);
    }

    /// rcf-7: face 2 is at the front of a hosted cube. Ctrl+Escape and
    /// Super alone open the Start menu on the bar of face 2 and give it
    /// the keys there, not on face 0 out of sight. Without a host, the
    /// first bar as before.
    #[test]
    fn the_start_key_opens_the_menu_on_the_front_face() {
        let start_focus = Command::FocusNode {
            node: Some(super::super::KEYS.into()),
        };
        let mut wm = hosted("host-start-key");
        wm.front = 2;
        let commands = wm.key("Ctrl+Escape");
        assert_eq!(wm.menu_output(), Some("V-3"), "Ctrl+Escape: {commands:?}");
        assert!(commands.contains(&start_focus), "{commands:?}");
        let _ = wm.close_menu();
        wm.key("Super+Super_L");
        let commands = wm.key_released("Super+Super_L");
        assert_eq!(wm.menu_output(), Some("V-3"), "Super alone: {commands:?}");
        assert!(commands.contains(&start_focus), "{commands:?}");
        let _ = wm.close_menu();
        wm.host = None;
        let commands = wm.key("Ctrl+Escape");
        assert_eq!(wm.menu_output(), Some("V-1"), "flat: {commands:?}");
        assert!(commands.contains(&start_focus), "{commands:?}");
    }

    /// rcf-8: after a turn to face 2 at rest, the icons belong to the work
    /// area of the front face, not to face 0 out of sight, so the keys to
    /// the icons of the front face go to icons that show. Back on face 0
    /// they return; without a host they stay on the first output.
    #[test]
    fn the_icons_follow_the_front_face_of_a_hosted_cube() {
        let on = |wm: &Wm, output: &str| {
            let area = wm.screens.named(output).map(super::super::Screen::usable);
            area.is_some() && wm.desktop_state().icons == area
        };
        let mut wm = hosted("host-icons-front");
        assert!(on(&wm, "V-1"), "at rest on face 0");
        let _ = wm.host_turned(turned(2));
        assert!(on(&wm, "V-3"), "face 2 at rest");
        let _ = wm.host_turned(turned(0));
        assert!(on(&wm, "V-1"), "face 0 again");
        wm.host = None;
        let _ = wm.host_turned(turned(2));
        assert!(on(&wm, "V-1"), "flat");
    }

    /// rcf-10: the exported `start_menu` call opens the menu on the face
    /// at the front of a hosted cube, as the key does (rcf-7).
    #[test]
    fn the_start_menu_call_opens_on_the_front_face() {
        let mut wm = hosted("host-start-call");
        wm.front = 2;
        let _ = wm.call(super::super::Call::StartMenu { open: true });
        assert_eq!(wm.menu_output(), Some("V-3"));
        let _ = wm.close_menu();
        wm.host = None;
        let _ = wm.call(super::super::Call::StartMenu { open: true });
        assert_eq!(wm.menu_output(), Some("V-1"), "flat");
    }

    /// co-51: the focused window of the front face closes (the window of
    /// the lock). The core first focuses nothing and then destroys it: the
    /// keys go to the icons of the front face, never to nobody and never
    /// to `s0` of a face that does not show.
    #[test]
    fn the_keys_stay_on_the_front_face_when_its_focused_window_closes() {
        let mut wm = hosted("host-close-keys");
        let _ = wm.host_turned(turned(1));
        let usable = wm.screens.named("V-2").unwrap().usable();
        let mut lock = Window::new("s9", None, None);
        lock.size = Some([200, 100]);
        lock.shown = true;
        lock.pos = [usable[0] + 40, usable[1] + 40];
        wm.windows.push(lock);
        wm.focused = Some("s9".into());
        wm.focus.moved(Some("s9"));
        let _ = wm.focus_moved(None);
        let commands = wm.forget("s9");
        assert_eq!(wm.focused, None, "{commands:?}");
        assert!(
            !commands.contains(&chora_kit::wm::focus::give("s0")),
            "{commands:?}"
        );
        assert!(
            commands.contains(&icons()),
            "the keys go nowhere: {commands:?}"
        );
    }

    /// rcf-3: the Start menu is open on face 0 and holds the keys when the
    /// host turns to face 2: the menu shuts, out of sight it takes no
    /// keys, and the keys go to `s2` of the front face.
    #[test]
    fn a_turn_at_rest_shuts_the_start_menu_of_a_face_out_of_sight() {
        let mut wm = hosted("host-turn-menu");
        let _ = wm.press_taskbar(crate::taskbar::Part::Start("V-1".into()));
        assert_eq!(wm.menu_output(), Some("V-1"), "the menu opens on face 0");
        keys_with(&mut wm, super::super::NAME);
        let commands = wm.host_turned(turned(2));
        assert_eq!(wm.menu_output(), None, "the menu stays open: {commands:?}");
        assert!(
            commands.contains(&chora_kit::wm::focus::give("s2")),
            "{commands:?}"
        );
    }

    /// rcf-3: the Start menu that the icons opened on face 0 holds the
    /// keys when the host turns to face 1, which has no window: the menu
    /// shuts and the keys go to the icons, not to the menu out of sight.
    #[test]
    fn a_turn_at_rest_to_a_face_without_windows_takes_the_keys_off_the_menu() {
        let mut wm = hosted("host-turn-menu-icons");
        wm.focused = None;
        wm.focus.moved(None);
        let _ = wm.press_taskbar(crate::taskbar::Part::Start("V-1".into()));
        keys_with(&mut wm, super::super::NAME);
        let commands = wm.host_turned(turned(1));
        assert_eq!(wm.menu_output(), None, "the menu stays open: {commands:?}");
        assert!(
            commands.contains(&icons()),
            "the icons get no keys: {commands:?}"
        );
    }

    /// A cube event at rest on the face of an open Start menu leaves the
    /// menu open with the keys.
    #[test]
    fn a_turn_at_rest_keeps_the_start_menu_of_the_front_face() {
        let mut wm = hosted("host-turn-menu-front");
        let _ = wm.press_taskbar(crate::taskbar::Part::Start("V-2".into()));
        keys_with(&mut wm, super::super::NAME);
        let commands = wm.host_turned(turned(1));
        assert_eq!(wm.menu_output(), Some("V-2"), "{commands:?}");
        assert!(
            !commands
                .iter()
                .any(|c| matches!(c, Command::FocusNode { .. })),
            "{commands:?}"
        );
    }

    /// A fake core with the four faces of a construct whose front is
    /// `front`, as `cube.list` tells, and with `screen` besides them.
    fn construct_core(front: usize, screen: bool) -> chora_kit::testing::FakeCore {
        let core = chora_kit::testing::FakeCore::start();
        let mut outputs: Vec<OutputInfo> = (0..4)
            .map(|i| face_output(&format!("V-{}", i + 1), i))
            .collect();
        if screen {
            let mut x = face_output("X", 0);
            x.position = [0, 0];
            x.work_area = [0, 0, 1280, 800];
            x.default_work_area = [0, 0, 1280, 800];
            x.is_virtual = None;
            x.owner = None;
            outputs.insert(0, x);
        }
        core.outputs(serde_json::json!(outputs));
        let mut faces = listing(&["V-1", "V-2", "V-3", "V-4"]);
        faces.front = front;
        let faces = serde_json::to_value(faces).unwrap();
        core.respond(move |method, params| match method {
            "methods.list" => Some(serde_json::json!([
                {"name": cube::LIST, "client": "construct"}
            ])),
            "methods.call" if params["method"] == cube::LIST => Some(faces.clone()),
            _ => None,
        });
        core
    }

    /// A window `surface` on the work area of `output`.
    fn window_on(wm: &mut Wm, surface: &str, output: &str, desktop: usize) {
        let usable = wm.screens.named(output).unwrap().usable();
        let mut w = Window::new(surface, None, None);
        w.size = Some([200, 100]);
        w.shown = true;
        w.desktop = desktop;
        w.pos = [usable[0] + 40, usable[1] + 40];
        wm.windows.push(w);
    }

    /// rcf-4: the construct starts xp again on its faces (its retry) while
    /// face 1 is at the front. xp reads the front from the listing: when
    /// the focused window of face 1 closes, the keys go to the icons, not
    /// to `s0` of face 0, which does not show.
    #[test]
    fn xp_started_on_a_hosted_cube_reads_its_front_from_the_listing() {
        let core = construct_core(1, false);
        let mut wm = super::super::tests::wm_on_kit_core(&core, "host-retry-front");
        assert!(wm.host.is_some(), "xp finds no host");
        assert_eq!(wm.front, 1, "the front is not the listing's");
        window_on(&mut wm, "s1", "V-2", 0);
        window_on(&mut wm, "s0", "V-1", 0);
        wm.focused = Some("s1".into());
        wm.focus.moved(Some("s1"));
        let commands = wm.forget("s1");
        assert!(
            !commands.contains(&chora_kit::wm::focus::give("s0")),
            "{commands:?}"
        );
    }

    /// rcf-4: the host comes back with face 1 at the front: xp reads the
    /// front from the listing, and a close of the focused window of face
    /// 1 gives no keys to `s0` of face 0.
    #[test]
    fn a_host_that_comes_back_gives_xp_its_front() {
        let core = construct_core(1, true);
        let mut wm = super::super::tests::wm_on_kit_core(&core, "host-back-front");
        for face in ["V-1", "V-2", "V-3", "V-4"] {
            let _ = wm.leave_output(face, None);
        }
        wm.host = None;
        wm.front = 0;
        wm.left = Some(Host {
            client: "construct".into(),
            faces: (1..=4).map(|i| format!("V-{i}")).collect(),
        });
        window_on(&mut wm, "s1", "X", 1);
        window_on(&mut wm, "s0", "X", 0);
        let _ = wm.host_back(&cube::event("construct"));
        assert!(wm.host.is_some(), "the host is not back");
        assert_eq!(wm.front, 1, "the front is not the listing's");
        assert_eq!(wm.output_of("s1").as_deref(), Some("V-2"));
        wm.focused = Some("s1".into());
        wm.focus.moved(Some("s1"));
        let commands = wm.forget("s1");
        assert!(
            !commands.contains(&chora_kit::wm::focus::give("s0")),
            "{commands:?}"
        );
    }

    /// The construct ends with the Control Panel of xp open on a face: the
    /// dialog goes to the output that is left, as the windows do.
    #[test]
    fn a_dialog_of_a_face_goes_with_its_windows() {
        let core = construct_core(1, true);
        let mut wm = super::super::tests::wm_on_kit_core(&core, "host-dialog");
        let face = wm.screens.named("V-1").unwrap().usable();
        wm.open_control_panel(face);
        let _ = wm.leave_output("V-1", None);
        let left = wm.screens.first().unwrap().usable();
        let frame = wm.panels[0].window_ref().frame();
        assert_eq!(crate::window::inside(frame, left), frame, "in {left:?}");
    }

    #[test]
    fn a_host_lists_every_output_as_a_face() {
        let faces = listing(&["V-1", "V-2", "V-3", "V-4"]);
        let host = Host::of(&faces, "construct", &["V-2", "V-1"]).expect("a host");
        assert_eq!(host.face("V-3"), Some(2));
        assert_eq!(host.client, "construct");
        assert!(Host::of(&faces, "construct", &["V-1", "HEADLESS-1"]).is_none());
        assert!(Host::of(&faces, "construct", &[]).is_none());
    }
}
