//! Adoption of windows as panes: place, hide, launcher start, a window
//! found, resize and forget, and the launcher pid check.

use super::{
    ClientError, Command, Construct, Content, Hold, Instant, Kind, LAUNCHED, NAME, NO_ROOM, Pane,
    PaneFile, PropsUpdate, Transform, WINDOWS, Waiting, configure, update,
};
use chora_kit::wm::focus;

/// A window that waits for its first buffer: its adoption waits until the
/// buffer arrives, so no pane and no placeholder card shows before it.
pub(crate) struct Pending {
    pub(crate) surface: String,
    pub(crate) label: String,
    pub(crate) hold: Hold,
    pub(crate) force: bool,
    pub(crate) file: Option<PaneFile>,
}

/// Whether a window with the token of the launcher is the launcher's own:
/// a launcher without a window, such as fuzzel, may pass its token on to
/// the program that it starts, another process. The launcher runs under
/// `sh -c`, which does not always exec its last command, so the pid of the
/// launcher may be that of the shell and the window the shell's child.
/// Without both pids, the window is the launcher's.
pub(crate) fn launchers_own(window: Option<u32>, launcher: Option<u32>) -> bool {
    launchers_own_by(window, launcher, process)
}

pub(crate) fn launchers_own_by(
    window: Option<u32>,
    launcher: Option<u32>,
    process: impl Fn(u32) -> Option<(u32, String)>,
) -> bool {
    let Some((window, launcher)) = window.zip(launcher) else {
        return true;
    };
    window == launcher
        || (process(launcher).is_some_and(|(_, comm)| SHELLS.contains(&comm.as_str()))
            && process(window).is_some_and(|(parent, _)| parent == launcher))
}

/// The size that a pane takes from a window whose buffer is now `buffer`:
/// the size of the buffer, so that the frame of the pane is never larger
/// or smaller than what the window shows. None while the window has no
/// buffer, and for a change of less than half a pixel.
#[must_use]
pub(crate) fn follows_buffer(pane: [f64; 2], buffer: [f64; 2]) -> Option<[f64; 2]> {
    let has_buffer = buffer[0] > 0.0 && buffer[1] > 0.0;
    let same = pane.iter().zip(buffer).all(|(a, b)| (a - b).abs() < 0.5);
    (has_buffer && !same).then_some(buffer)
}

/// How many terminals that a face started wait for their window.
const FACE_TOKENS: usize = 8;

/// The names of the shells that wrap a launcher.
pub(crate) const SHELLS: [&str; 3] = ["sh", "dash", "bash"];

/// The parent pid and the command name of a process, from `/proc`.
pub(crate) fn process(pid: u32) -> Option<(u32, String)> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let (comm, rest) = stat.get(stat.find('(')? + 1..)?.rsplit_once(')')?;
    let parent = rest.split_whitespace().nth(1)?.parse().ok()?;
    Some((parent, comm.into()))
}

impl Construct {
    /// Attaches a window under the construct, hidden, with no pane.
    pub(crate) fn attach_hidden(&mut self, surface: &str) -> Result<(), ClientError> {
        let hidden = PropsUpdate {
            opacity: Some(0.0),
            ..PropsUpdate::default()
        };
        let attach = Command::Attach {
            surface: surface.into(),
            parent: WINDOWS.into(),
        };
        if let Some(err) = self
            .rt
            .conn
            .try_apply(vec![attach, update(surface, hidden)])?
        {
            crate::log::log_warn!("chora-construct: {surface}: {err}");
        } else {
            self.hidden.push(surface.into());
        }
        Ok(())
    }

    /// A new window becomes a pane, ahead of the camera or where its file
    /// puts it. The construct puts its own window into the pane, where it
    /// takes the input through the ray of the core; the pane shows the
    /// window of another owner through a node texture.
    #[allow(clippy::too_many_arguments, reason = "the window and how it comes")]
    pub(crate) fn adopt(
        &mut self,
        surface: &str,
        label: &str,
        file: Option<&PaneFile>,
        hold: Hold,
        force: bool,
    ) -> Result<(), ClientError> {
        if !self.active || self.panes.iter().any(|p| p.window() == Some(surface)) {
            return Ok(());
        }
        if self.pending.iter().any(|p| p.surface == surface) {
            return Ok(());
        }
        if self.no_buffer(surface) {
            self.book.keep(surface);
            self.pending.push(Pending {
                surface: surface.into(),
                label: label.into(),
                hold,
                force,
                file: file.cloned(),
            });
            return Ok(());
        }
        self.admit(surface, label, file, hold, force)
    }

    /// The pane of a window whose first buffer has arrived: the place, the
    /// nodes and the commands that put it on the screen.
    #[allow(clippy::too_many_arguments, reason = "the window and how it comes")]
    fn admit(
        &mut self,
        surface: &str,
        label: &str,
        file: Option<&PaneFile>,
        hold: Hold,
        force: bool,
    ) -> Result<(), ClientError> {
        let size = (file.and_then(|f| f.size)).unwrap_or([self.lens.w, self.lens.h]);
        let Some(at) = self.place(file.and_then(|f| f.at), size, force) else {
            self.tell(NO_ROOM);
            if hold == Hold::Own {
                self.attach_hidden(surface)?;
            }
            return Ok(());
        };
        let pane = Pane {
            name: self.label(label),
            source: surface.into(),
            content: Content::Window {
                command: file.and_then(|f| f.command.clone()),
            },
            at,
            yaw: self.yaw_at(file, at),
            size,
            taken: hold == Hold::Taken,
            attached: hold == Hold::Own,
            placed: file.is_some_and(|f| f.placed),
        };
        let mut commands = self.pane_nodes(&pane);
        self.add_placeholder(&mut commands, &pane)?;
        if pane.attached {
            let fresh = !self.hidden.contains(&surface.to_string());
            self.hidden.retain(|s| s != surface);
            commands.extend([
                if fresh {
                    Command::Attach {
                        surface: surface.into(),
                        parent: pane.node(),
                    }
                } else {
                    Command::Move {
                        id: surface.into(),
                        parent: Some(pane.node()),
                        index: None,
                    }
                },
                update(
                    surface,
                    PropsUpdate {
                        opacity: Some(1.0),
                        transform: Some(Transform::translate(0.0, 0.0, 0.0)),
                        ..PropsUpdate::default()
                    },
                ),
                configure(surface, size),
            ]);
        }
        if let Some(err) = self.rt.conn.try_apply(commands)? {
            crate::log::log_warn!("chora-construct: {surface}: {err}");
            return Ok(());
        }
        self.panes.push(pane);
        self.show_new_pane()
    }

    /// Whether the window has no buffer yet: the core knows no size of it.
    fn no_buffer(&mut self, surface: &str) -> bool {
        let size = (self.rt.conn.query(&format!("id:{surface}")).ok())
            .and_then(|nodes| nodes.into_iter().next()?.surface?.size);
        size.is_none_or(|[w, h]| w <= 0 || h <= 0)
    }

    /// Puts the placeholder of the pane into its commands, right after
    /// the node of the pane, so that it lies under the window, unless the
    /// window has its first buffer.
    fn add_placeholder(
        &mut self,
        commands: &mut Vec<Command>,
        pane: &Pane,
    ) -> Result<(), ClientError> {
        if !self.no_buffer(&pane.source) {
            return Ok(());
        }
        self.unfilled.push(pane.source.clone());
        let command = match &pane.content {
            Content::Window { command } => command.clone(),
            _ => None,
        };
        let name = self.window_label(&pane.source, command.as_deref());
        let node = pane.node();
        let wait = self.fitted(|s| {
            crate::placeholder::draw(&s.styled(), pane.size, &node, &pane.source, &name)
        })?;
        let after = (commands.iter())
            .position(|c| matches!(c, Command::Create { id, .. } if *id == node))
            .map_or(commands.len(), |at| at + 1);
        for (k, command) in wait.into_iter().enumerate() {
            commands.insert(after + k, command);
        }
        Ok(())
    }

    /// A new window: the launcher's own window, a pane of the construct,
    /// the program of the launcher, or, for the flavor, a free window.
    /// `free` is the claim of the book: no other window manager has the
    /// surface reserved and the construct has not claimed it yet; the
    /// construct adopts no window without it, so that every pane is a
    /// window of the book; the one exception is the window of an own
    /// program of an overlay (a token waited for), which the overlay only
    /// shows, so that the reservation of the manager below keeps no pane
    /// from it (D66).
    pub(crate) fn created(
        &mut self,
        window: &chora_kit::wm::Created,
        free: bool,
    ) -> Result<(), ClientError> {
        let (surface, label) = (window.surface.as_str(), window.label());
        let label = label.as_str();
        let (pid, token) = (window.pid, window.token.as_deref());
        self.waiting.retain(|w| !w.stale());
        let started = (self.launcher.as_ref()).filter(|(t, _)| token == Some(t.as_str()));
        if let Some(&(_, launcher_pid)) = started {
            self.launcher = None;
            if !launchers_own(pid, launcher_pid) {
                self.launched = None;
                if !free {
                    return Ok(());
                }
                self.adopt(surface, label, None, self.started(), true)?;
                if self.stood_back_at_a_cube() {
                    return self.launch_onto_the_face(surface);
                }
                return self.fly_into_window(surface);
            }
            if free && !self.overlay {
                return self.show_launcher(surface);
            }
            return Ok(());
        }
        if let Some(at) = (self.face_tokens.iter()).position(|t| Some(t.as_str()) == token) {
            self.face_tokens.remove(at);
            return if free {
                self.hand_to_the_faces(surface)
            } else {
                Ok(())
            };
        }
        let i = (self.waiting.iter()).position(|w| token.is_some() && w.token.as_deref() == token);
        let waited = i.map(|i| self.waiting.remove(i));
        let by_key = waited.as_ref().is_some_and(|w| w.key);
        let pane = waited.map(|w| w.pane);
        let launched =
            pane.is_none() && (self.launched.take()).is_some_and(|t| t.elapsed() < LAUNCHED);
        let force = pane.is_some() || launched;
        let shown_not_owned = self.overlay && pane.is_some();
        if shown_not_owned || free && (pane.is_some() || launched || !self.overlay) {
            self.adopt(surface, label, pane.as_ref(), self.started(), force)?;
            if pane.is_none() && !launched && self.panes.iter().any(|p| p.window() == Some(surface))
            {
                self.spawned.push(surface.to_owned());
            }
            if launched && self.stood_back_at_a_cube() {
                return self.launch_onto_the_face(surface);
            }
            if by_key || launched {
                return self.fly_into_window(surface);
            }
            if self.flown.is_some() || self.in_a_face() {
                self.opened_aside = Some((surface.to_owned(), Instant::now()));
            }
        }
        Ok(())
    }

    /// Whether a cube stands back with its face manager up: a program
    /// started there goes onto the desktop ahead (co-80c).
    fn stood_back_at_a_cube(&self) -> bool {
        (self.cube.as_ref()).is_some_and(|host| {
            host.view().mode() == chora_kit::modes::Mode::Navigate && host.works()
        })
    }

    /// A program that the person started from `Programs` or the launcher
    /// while the cube stands back (co-80c): its window goes onto the
    /// desktop of the face ahead, the person steps into that face, and
    /// the window has the keyboard there, as the give key puts the
    /// window of a pane in (`put_pane`); the bar then tells
    /// `Super Alt 4 Pull out` at once. It is no move of the person, so no
    /// `Put back` is told.
    fn launch_onto_the_face(&mut self, surface: &str) -> Result<(), ClientError> {
        self.put_pane(surface)?;
        if let Some(put) = (self.cube.as_mut()).and_then(|host| host.put_later.as_mut()) {
            put.launched = true;
        }
        if self.put_waiting().is_none() {
            self.put_back = None;
        }
        Ok(())
    }

    /// Flies into the pane of a window that the person just opened, so
    /// that it shows at 1:1 and has the keyboard.
    fn fly_into_window(&mut self, surface: &str) -> Result<(), ClientError> {
        match (self.panes.iter()).position(|p| p.window() == Some(surface)) {
            Some(i) => self.fly_in(i),
            None => Ok(()),
        }
    }

    /// The window of a launcher shows over the space, in the middle of
    /// the output once its size comes, with the keyboard; its close gives
    /// the keyboard back to the walk.
    pub(crate) fn show_launcher(&mut self, surface: &str) -> Result<(), ClientError> {
        self.launcher_window = Some(surface.into());
        let commands = vec![
            Command::Attach {
                surface: surface.into(),
                parent: NAME.into(),
            },
            focus::give(surface),
        ];
        if let Some(err) = self.rt.conn.try_apply(commands)? {
            crate::log::log_warn!("chora-construct: launcher {surface}: {err}");
        }
        Ok(())
    }

    /// Starts the program of the key `terminal`; its window becomes a
    /// pane ahead, as a program pane of a construct.
    pub(crate) fn start_terminal(&mut self) {
        let spot = (!self.panes.is_empty()).then(|| self.beside_spot(self.target()));
        self.start_terminal_at(spot);
    }

    /// Starts the terminal; its pane stands at the place and yaw `spot`,
    /// or where a new pane goes.
    pub(crate) fn start_terminal_at(&mut self, spot: Option<([f64; 2], f64)>) {
        self.waiting.retain(|w| !w.stale());
        let command = self.settings.value.terminal.clone();
        let mint = self.rt.conn.activation_token();
        let token = chora_kit::launch::start(&command, mint.as_deref()).map(|(t, _)| t);
        let pane = PaneFile {
            kind: Kind::Program,
            command: Some(command),
            plugin: None,
            scene: None,
            manager: None,
            at: spot.map(|(at, _)| at),
            yaw: spot.map(|(_, yaw)| yaw),
            size: None,
            placed: false,
        };
        self.waiting.push(Waiting {
            key: true,
            ..Waiting::new(token, pane)
        });
    }

    /// Starts the terminal for the face in front. The core gives a new
    /// window to the holder of the keyboard, which is the construct while
    /// the key sheet is open, so the window goes on to the manager of the
    /// faces when it comes (`hand_to_the_faces`) and no pane is made
    /// (rcr1-1).
    pub(crate) fn start_terminal_in_face(&mut self) {
        let command = self.settings.value.terminal.clone();
        let mint = self.rt.conn.activation_token();
        if let Some((token, _)) = chora_kit::launch::start(&command, mint.as_deref()) {
            self.face_tokens.push(token);
            let kept = self.face_tokens.len().saturating_sub(FACE_TOKENS);
            self.face_tokens.drain(..kept);
        }
    }

    /// The window of a terminal that a face started goes to the manager
    /// of the faces: the construct takes the window the core gave it
    /// and lets it go to that manager at once.
    fn hand_to_the_faces(&mut self, surface: &str) -> Result<(), ClientError> {
        let commands = vec![
            Command::Attach {
                surface: surface.into(),
                parent: WINDOWS.into(),
            },
            Command::Remove {
                id: surface.into(),
                to: Some(self.face_manager()),
            },
        ];
        if let Some(err) = self.rt.conn.try_apply(commands)? {
            crate::log::log_warn!("chora-construct: {surface} to the faces: {err}");
        }
        Ok(())
    }

    /// Starts the launcher. Its own window, if it has one and the
    /// token, is no pane; the next window after it is.
    pub(crate) fn start_launcher(&mut self) {
        let mint = self.rt.conn.activation_token();
        let command = chora_kit::shared::launcher(&self.settings.value.launcher);
        self.launcher = chora_kit::launch::start(&command, mint.as_deref());
        self.launched = Some(Instant::now());
    }

    /// Asks the window that the person sees focused to close, as a close
    /// button does (co-75): in a face of the cube the window of the face
    /// with the keyboard, else the pane with the focus ring (`focus`); a
    /// pane flown into always closes. A window out of view never closes,
    /// so in a face no pane does, and with no window focused nothing does. A pane goes when its window
    /// does; a plugin pane goes at once.
    pub(crate) fn close_focused(&mut self) -> Result<(), ClientError> {
        if self.in_a_face() {
            let Some(surface) = (self.core_focus.clone())
                .filter(|s| !(self.panes.iter()).any(|p| p.window() == Some(s)))
            else {
                return Ok(());
            };
            if let Some(err) = self.rt.conn.try_apply(vec![Command::Close { surface }])? {
                crate::log::log_warn!("chora-construct: close: {err}");
            }
            return Ok(());
        }
        match self.focus() {
            Some(i) => self.remove_pane(i),
            None => Ok(()),
        }
    }

    pub(crate) fn resize(&mut self, surface: &str, size: [f64; 2]) -> Result<(), ClientError> {
        if self.launcher_window.as_deref() == Some(surface) {
            return self.rt.conn.apply(vec![self.snap_place(size, surface)]);
        }
        if size[0] > 0.0 && size[1] > 0.0 && self.unfilled.iter().any(|s| s == surface) {
            self.unfilled.retain(|s| s != surface);
            let gone = Command::Remove {
                id: crate::placeholder::id(surface),
                to: None,
            };
            self.rt.conn.try_apply(vec![gone])?;
        }
        if let Some(pos) = (self.pending.iter()).position(|p| p.surface == surface) {
            let entry = self.pending.remove(pos);
            return self.admit(
                &entry.surface,
                &entry.label,
                entry.file.as_ref(),
                entry.hold,
                entry.force,
            );
        }
        let Some(i) = (self.panes.iter()).position(|p| p.window() == Some(surface)) else {
            return Ok(());
        };
        let pane = &mut self.panes[i];
        let Some(size) = follows_buffer(pane.size, size) else {
            return Ok(());
        };
        pane.size = size;
        let pane = &self.panes[i];
        let mut commands = self.placed(pane);
        if (self.flown.as_ref()).is_some_and(|f| f.surface == surface && f.attached) {
            commands.push(self.snap_place(size, surface));
        }
        self.rt.conn.apply(commands)?;
        self.frame()
    }

    /// A window closed or left: its pane goes. A pane that the camera
    /// is in flies back out first.
    pub(crate) fn forget(&mut self, surface: &str) -> Result<(), ClientError> {
        self.forget_with(surface, true)
    }

    /// Removes the pane of a window; the camera in it goes back, and the
    /// keyboard to the walk when `walk` is set. A window given away
    /// leaves the keyboard to its new owner.
    pub(crate) fn forget_with(&mut self, surface: &str, walk: bool) -> Result<(), ClientError> {
        let Some(i) = (self.panes.iter()).position(|p| p.window() == Some(surface)) else {
            return Ok(());
        };
        let pane = self.panes.remove(i);
        self.unfilled.retain(|s| s != surface);
        self.pending.retain(|p| p.surface != surface);
        self.spawned.retain(|s| s != surface);
        self.rt.conn.apply(pane.remove().into())?;
        if let Some(flown) = self.flown.take_if(|f| f.surface == surface) {
            self.unsnap(None, walk)?;
            self.pose = flown.back;
        }
        if let Some(into) = (self
            .glide
            .take_if(|g| g.into.as_ref().is_some_and(|f| f.surface == surface)))
        .and_then(|g| g.into)
        {
            self.pose = into.back;
        }
        self.frame()
    }
}
