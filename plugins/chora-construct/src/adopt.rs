//! Adoption of windows as panes: place, hide, launcher start, a window
//! found, resize and forget, and the launcher pid check.

use super::{
    ClientError, Command, Construct, Content, Hold, Instant, LAUNCHED, NAME, Pane, PaneFile,
    PropsUpdate, Transform, WINDOWS, Waiting, update,
};
use crate::config::Own;
use chora_kit::{
    wm::focus,
    words::{Language, Word},
};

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

    /// Says that a new window waits in the window list, with the key of the
    /// list where that works: not in a face of the cube.
    pub(crate) fn tell_no_room(&mut self) {
        let list = (!self.in_a_face()).then_some(Own::Windows);
        self.tell_with_key(list, [Word::NoRoom, Word::NoRoomBare]);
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
        let size = (file.and_then(|f| f.size)).unwrap_or([self.lens.w, self.lens.h]);
        let Some(at) = self.place(file.and_then(|f| f.at), size, force) else {
            self.tell_no_room();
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
        self.expect_buffer(surface);
        let mut commands = self.pane_nodes(&pane);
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
                self.asks_to_fill(surface, size),
            ]);
        }
        if let Some(err) = self.rt.conn.try_apply(commands)? {
            crate::log::log_warn!("chora-construct: {surface}: {err}");
            self.unfilled.retain(|s| s != surface);
            return Ok(());
        }
        self.panes.push(pane);
        self.show_new_pane(file)
    }

    /// Notes a window without a buffer, whose pane is clear until it comes,
    /// and else the size that the window has of its own: its pane is about
    /// to be filled by it.
    fn expect_buffer(&mut self, surface: &str) {
        match self.buffer_size(surface) {
            Some(own) => _ = self.own_sizes.insert(surface.into(), own),
            None => self.unfilled.push(surface.into()),
        }
    }

    /// The size of the buffer of the window; none while it has no buffer.
    fn buffer_size(&mut self, surface: &str) -> Option<[f64; 2]> {
        let nodes = self.rt.conn.query(&format!("id:{surface}")).ok()?;
        let size = nodes.into_iter().next()?.surface?.size?;
        (size[0] > 0 && size[1] > 0).then(|| size.map(f64::from))
    }

    /// The first buffer of a window came: its pane and the mirror image,
    /// clear until now, fade in, unless another client hid them (D58). The
    /// buffer has the size that the program chose, and the one of the size
    /// of the pane follows, so the first does not show.
    fn fill(&mut self, surface: &str) -> Result<(), ClientError> {
        self.comes.insert(surface.into(), chora_kit::clock::now());
        self.step_comes()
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
        let token = window.token.as_deref();
        self.waiting.retain(|w| !w.stale());
        let started = (self.launcher.as_ref()).filter(|(t, _)| token == Some(t.as_str()));
        if let Some(&(_, launcher_pid)) = started {
            return self.of_the_launcher(window, free, launcher_pid);
        }
        if let Some(at) = (self.face_tokens.iter()).position(|(t, _)| Some(t.as_str()) == token) {
            let (_, output) = self.face_tokens.remove(at);
            return self.onto_the_face(surface, free, &output);
        }
        let i = (self.waiting.iter()).position(|w| token.is_some() && w.token.as_deref() == token);
        let waited = i.map(|i| self.waiting.remove(i));
        let told = self.start_of(token);
        let since = (waited.as_ref().map(|w| w.since))
            .or(told)
            .or(self.launched);
        let late = self.comes_late(window, since);
        let by_key = (waited.as_ref()).is_some_and(|w| w.key);
        let pane = waited.map(|w| w.pane);
        let parent = window.parent.as_deref().filter(|p| self.own_window(p));
        if let Some(parent) = parent.filter(|_| free && !self.overlay && pane.is_none()) {
            return self.adopt_dialog(window, parent);
        }
        let launched = pane.is_none()
            && window.parent.is_none()
            && (told.or(self.launched.take())).is_some_and(|t| t.elapsed() < LAUNCHED);
        let inherits = pane.is_none() && !launched && self.follows_a_splash(window);
        let asked = pane.is_none() && self.goes_along(window);
        let force = pane.is_some() || launched || inherits || asked;
        if free && !force && !self.overlay && self.face_takes() {
            return self.hand_to_the_faces(surface);
        }
        let shown_not_owned = self.overlay && pane.is_some();
        if shown_not_owned || free && (pane.is_some() || launched || !self.overlay) {
            let placed = force || !self.overlay;
            self.adopt(surface, label, pane.as_ref(), self.started(), placed)?;
            if launched || by_key && late {
                return self.launched_goes(window, late);
            }
            if by_key || inherits || asked {
                return self.fly_into_started(window);
            }
            if self.flown.is_some() || self.in_a_face() {
                self.opened_aside = Some((surface.to_owned(), Instant::now()));
            }
        }
        Ok(())
    }

    /// When the list started the program of the window with `token`, which
    /// comes once.
    fn start_of(&mut self, token: Option<&str>) -> Option<Instant> {
        self.starts.retain(|(_, at)| at.elapsed() < LAUNCHED);
        let i = (self.starts.iter()).position(|(t, _)| Some(t.as_str()) == token)?;
        Some(self.starts.remove(i).1)
    }

    /// Whether the window of a program that started at `since` comes to a
    /// person who went on with something else: they type into a window, are
    /// where no window takes them from, or look at a cube that stands back.
    /// Nothing tells the start of a window without a token.
    fn comes_late(&self, window: &chora_kit::wm::Created, since: Option<Instant>) -> bool {
        let busy =
            self.window_in_use().is_some() || self.is_elsewhere() || self.stood_back_at_a_cube();
        busy && window.token.is_some() && since.is_some_and(|since| window.late(since.elapsed()))
    }

    /// The person goes to the window of a program that they started: onto
    /// the face ahead of a cube that stands back, else into its pane. A
    /// `late` one takes neither the view nor the keyboard, and a notice
    /// names it.
    fn launched_goes(
        &mut self,
        window: &chora_kit::wm::Created,
        late: bool,
    ) -> Result<(), ClientError> {
        let surface = window.surface.as_str();
        if late {
            self.opened_aside = Some((surface.to_owned(), Instant::now()));
            self.calls_the_person(surface);
            return Ok(());
        }
        if self.stood_back_at_a_cube() {
            return self.launch_onto_the_face(surface);
        }
        self.fly_into_started(window)
    }

    /// A window with the token of the launcher: the launcher's own one shows
    /// over the space, any other one is of the program that it started.
    fn of_the_launcher(
        &mut self,
        window: &chora_kit::wm::Created,
        free: bool,
        launcher_pid: Option<u32>,
    ) -> Result<(), ClientError> {
        let (surface, label) = (window.surface.as_str(), window.label());
        self.launcher = None;
        if !launchers_own(window.pid, launcher_pid) {
            let late = self.comes_late(window, self.launched);
            self.launched = None;
            if !free {
                return Ok(());
            }
            self.adopt(surface, &label, None, self.started(), true)?;
            return self.launched_goes(window, late);
        }
        if free && !self.overlay {
            return self.show_launcher(surface);
        }
        Ok(())
    }

    /// Whether the person opened a window from another program, as with a
    /// double click on a file, and is not where no window takes them from.
    fn goes_along(&self, window: &chora_kit::wm::Created) -> bool {
        let new = window.asked && window.parent.is_none();
        new && self.moving.is_none() && !self.is_elsewhere()
    }

    /// Whether the person is in a face, or on the way there, and its
    /// manager works: a window that the core gave to nobody goes to it, as
    /// a pane would open out of sight.
    fn face_takes(&self) -> bool {
        self.in_a_face() && self.cube.as_ref().is_some_and(crate::cube::Host::works)
    }

    /// Whether the person looks at a cube that stands back: a program
    /// started there goes onto the desktop ahead (co-80c), when the face
    /// manager still starts as soon as it is up (`put_when_ready`), but not
    /// onto a face that failed.
    pub(crate) fn stood_back_at_a_cube(&self) -> bool {
        let ahead = self
            .cube
            .as_ref()
            .filter(|_| self.cylinder_ahead().is_none());
        ahead.is_some_and(|host| {
            host.view().mode() == crate::view::Mode::Navigate && !host.front_failed()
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
    pub(crate) fn fly_into_window(&mut self, surface: &str) -> Result<(), ClientError> {
        match (self.panes.iter()).position(|p| p.window() == Some(surface)) {
            Some(i) => {
                self.show_seat_of(i);
                self.fly_in(i)
            }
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

    /// The window of the launcher in the middle of the output.
    pub(crate) fn launcher_place(&mut self) -> Option<Command> {
        let surface = self.launcher_window.clone()?;
        let size = self.buffer_size(&surface)?;
        Some(self.snap_place(size, &surface))
    }

    /// Starts the program of the key `terminal`; its window becomes a
    /// pane ahead, as a program pane of a construct.
    pub(crate) fn start_terminal(&mut self) {
        let spot = (!self.panes.is_empty()).then(|| self.beside_spot(self.stand()));
        self.start_terminal_at(spot);
    }

    /// Starts the terminal; its pane stands at the place and yaw `spot`,
    /// or where a new pane goes.
    pub(crate) fn start_terminal_at(&mut self, spot: Option<([f64; 2], f64)>) {
        self.waiting.retain(|w| !w.stale());
        let command = self.settings.value.terminal();
        let mint = self.rt.conn.activation_token();
        let token = chora_kit::launch::start(&command, mint.as_deref()).map(|(t, _)| t);
        let pane = PaneFile {
            command: Some(command),
            at: spot.map(|(at, _)| at),
            yaw: spot.map(|(_, yaw)| yaw),
            ..PaneFile::default()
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
        let command = self.settings.value.terminal();
        let mint = self.rt.conn.activation_token();
        if let Some((token, _)) = chora_kit::launch::start(&command, mint.as_deref()) {
            self.face_waits_for(token);
        }
    }

    /// The window that comes with `token` belongs to the face at the front,
    /// which during a turn is the one that the cube turns to.
    pub(crate) fn face_waits_for(&mut self, token: String) {
        let output = (self.cube.as_ref()).map(crate::cube::Host::front_output);
        self.face_tokens.push((token, output.unwrap_or_default()));
        let kept = self.face_tokens.len().saturating_sub(FACE_TOKENS);
        self.face_tokens.drain(..kept);
    }

    /// The window of a terminal that a face started goes onto that face,
    /// `output`, also when the cube turned meanwhile or still turned to it
    /// at the key: its manager alone puts it where the person was last.
    fn onto_the_face(
        &mut self,
        surface: &str,
        free: bool,
        output: &str,
    ) -> Result<(), ClientError> {
        if free {
            self.hand_to_the_faces(surface)?;
        }
        let to = self.face_manager();
        if let Err(err) = self.place_on(surface, &to, output, None) {
            crate::log::log_warn!("chora-construct: {surface} on its face: {err}");
        }
        Ok(())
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
        let command = self.themed_menu(&self.settings.value.launcher);
        let command = chora_kit::shared::launcher(&command);
        self.launcher = chora_kit::launch::start(&command, mint.as_deref());
        self.launched = Some(Instant::now());
    }

    /// Asks the window that the person sees focused to close, as a close
    /// button does (co-75): in a face of the cube the window of the face
    /// with the keyboard, else the pane with the focus ring (`focus`); a
    /// pane flown into always closes. A window out of view never closes,
    /// so in a face no pane does, and with no window focused nothing does
    /// and a notice says so. A pane goes when its window does; a plugin
    /// pane goes at once.
    pub(crate) fn close_focused(&mut self) -> Result<(), ClientError> {
        if self.in_a_face() {
            let Some(surface) = (self.core_focus.clone())
                .filter(|s| !(self.panes.iter()).any(|p| p.window() == Some(s)))
            else {
                self.tell_nothing_to_close();
                return Ok(());
            };
            if let Some(err) = self.rt.conn.try_apply(vec![Command::Close { surface }])? {
                crate::log::log_warn!("chora-construct: close: {err}");
            }
            return Ok(());
        }
        let Some(i) = self.focus() else {
            self.tell_nothing_to_close();
            return Ok(());
        };
        self.remove_pane(i)
    }

    fn tell_nothing_to_close(&mut self) {
        self.tell(Word::NoWindowToClose.text(Language::of_session()));
    }

    pub(crate) fn resize(&mut self, surface: &str, size: [f64; 2]) -> Result<(), ClientError> {
        if self.launcher_window.as_deref() == Some(surface) {
            return self.rt.conn.apply(vec![self.snap_place(size, surface)]);
        }
        if size[0] > 0.0 && size[1] > 0.0 && self.unfilled.iter().any(|s| s == surface) {
            self.unfilled.retain(|s| s != surface);
            self.fill(surface)?;
        }
        let Some(i) = (self.panes.iter()).position(|p| p.window() == Some(surface)) else {
            return Ok(());
        };
        let Some(size) = follows_buffer(self.panes[i].size, size) else {
            return Ok(());
        };
        let [wide, high] = self.size_of_its_screen(surface);
        let most = [size[0].min(wide), size[1].min(high)];
        if follows_buffer(most, size).is_some() && self.loose.remove(surface) {
            return self.size_pane(i, most);
        }
        let lands = self.lands_now(i);
        self.panes[i].size = size;
        let mut commands = self.placed(&self.panes[i]);
        if let Some(shows) = lands {
            commands.extend(self.refit_landing(i, shows));
        }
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

    /// Removes the pane of a window; the camera in it, or on the way into
    /// it, goes back, and the keyboard to the walk when `walk` is set and
    /// nobody types into the chat. After a dialog the camera goes back into
    /// the window that opened it, unless another screen has that in full
    /// view, and after the close of any other window into the one used
    /// before; when another screen has that one in full view, only the
    /// keyboard goes there. A window given away leaves the keyboard to
    /// its new owner.
    pub(crate) fn forget_with(&mut self, surface: &str, walk: bool) -> Result<(), ClientError> {
        let Some(i) = (self.panes.iter()).position(|p| p.window() == Some(surface)) else {
            return Ok(());
        };
        let before = self.goes_on_in(surface).filter(|_| walk);
        let pane = self.panes.remove(i);
        self.unfilled.retain(|s| s != surface);
        self.comes.remove(surface);
        self.own_sizes.remove(surface);
        self.full.remove(surface);
        self.loose.remove(surface);
        self.asked_sizes.remove(surface);
        self.pulled.remove(surface);
        self.rt.conn.apply(pane.remove().into())?;
        let opener = (self.dialogs.remove(surface))
            .filter(|_| walk && !self.chat_types && self.inside().as_deref() == Some(surface))
            .or_else(|| before.clone())
            .filter(|next| self.rests.screen_with(next).is_none())
            .and_then(|next| self.panes.iter().position(|p| p.window() == Some(&next)));
        if let Some(i) = opener {
            return self.fly_in(i);
        }
        let flight = (self.glide)
            .take_if(|g| g.into.as_ref().is_some_and(|f| f.surface == surface))
            .and_then(|g| g.into);
        let flown = self.flown.take_if(|f| f.surface == surface);
        if let Some(left) = flown.or(flight) {
            self.unsnap(None, walk && !self.chat_types)?;
            self.pose = left.back;
        }
        if let Some(before) = before {
            self.goes_to_its_screen(&before)?;
        }
        self.frame()
    }
}
