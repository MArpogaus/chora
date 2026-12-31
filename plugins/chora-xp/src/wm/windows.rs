//! The windows of the look: adopting, focusing, minimizing, forgetting, requests, tasks and hover.

use super::{
    ClientError, Command, Decoration, Dialog, MENUS, NAME, Part, PropsUpdate, Rect, RpcError,
    Screen, SurfaceRequest, Value, Window, Wm, change_keys, close, context, decoration, desk_id,
    dropped_at, reachable, restart, screen, window, window_icon,
};
use super::{dialogs::Tasked, lifecycle::Comes};
use chora_kit::wm::focus;

impl Wm {
    pub(super) fn index(&self, surface: &str) -> Option<usize> {
        self.windows.iter().position(|w| w.surface == surface)
    }

    pub(super) fn is_active(&self, surface: &str) -> bool {
        self.focused.as_deref() == Some(surface)
    }

    /// Takes a surface that the book proposes into a hidden group with
    /// its decoration and focuses it as `comes` says (D119: not a window
    /// given in while another look holds the keyboard). It shows once it has a size. True when the window is xp's now;
    /// false when the core refused it.
    pub(super) fn adopt(
        &mut self,
        surface: &str,
        (app_id, title): (Option<String>, Option<&str>),
        parent: Option<String>,
        comes: Comes,
    ) -> Result<bool, ClientError> {
        let previous = self.focused.clone();
        let mut window = Window::new(surface, app_id, title);
        window.percent = self.percent();
        window.parent = parent;
        window.icon = window_icon(&mut self.icons, window.app_id.as_deref());
        window.desktop = self.kept.get(surface).map_or(self.desktop, |k| k.desktop);
        if !self.kept.contains_key(surface) {
            window.turn = self.places.turn();
        }
        let desk = desk_id(window.desktop);
        self.push_window(window);
        self.opened.push(surface.into());
        let mut commands = decoration::create(surface, &desk, false);
        if let Some(look) = self.kept.get(surface).map(|k| k.look.clone()) {
            if let Some(opacity) = look.opacity {
                self.floats.seed(surface, opacity);
            }
            commands.push(Command::Update {
                id: decoration::group_id(surface),
                props: look,
            });
        }
        if comes != Comes::Aside {
            let popup = (self.context).take_if(|_| comes == Comes::UnderAMenu);
            commands.extend(self.focus(Some(surface)));
            if popup.is_some() {
                self.context = popup;
                commands.extend(self.keys_of_the_menu());
            }
        }
        if let Some(err) = self.try_apply(commands)? {
            crate::log::log_error!("{surface}: {err}");
            self.windows.retain(|w| w.surface != surface);
            self.opened.retain(|s| s != surface);
            self.focused = previous;
            return Ok(false);
        }
        if comes == Comes::OnTop {
            let shut = self.shut_surfaces();
            if !shut.is_empty() {
                self.apply(shut)?;
            }
        }
        let Some(node) = self.rt.conn.query(&format!("id:{surface}"))?.pop() else {
            return Ok(true);
        };
        let info = node.surface.unwrap_or_default();
        let mut commands = self.redecorate(surface, info.decoration);
        commands.extend(self.retitle(surface, info.app_id, info.title.as_deref()));
        if let Some(size) = info.size.filter(|[w, h]| *w > 0 && *h > 0) {
            commands.extend(self.resized(surface, size));
        }
        self.apply(commands)?;
        Ok(true)
    }

    /// The commands for a new client size: a new window shows, and the
    /// frame follows a client that resized itself.
    pub(super) fn resized(&mut self, surface: &str, size: [i32; 2]) -> Vec<Command> {
        let Some(i) = self.index(surface) else {
            return Vec::new();
        };
        if self.windows[i].size == Some(size) && self.windows[i].shown {
            return Vec::new();
        }
        let first = !self.windows[i].shown;
        let unplaced = std::mem::take(&mut self.windows[i].placeless) || first;
        self.windows[i].commit(size);
        self.anchor(i);
        let kept = first.then(|| self.kept.remove(surface)).flatten();
        let opener = self.opener(i).filter(|_| unplaced);
        let area = match (&kept, opener) {
            (Some(k), _) => screen::usable(self.screens.at(k.fullscreen.unwrap_or(k.frame))),
            (None, Some(opener)) => screen::usable(self.screens.at(opener)),
            (None, None) if first => self.home(),
            (None, None) => screen::usable(self.screens.at(self.windows[i].rect())),
        };
        let active = self.is_active(surface);
        let mut commands = Vec::new();
        if let Some(kept) = kept {
            commands.extend(self.put_back(i, kept, area));
        } else if unplaced && !self.windows[i].fills() {
            let (turn, outer) = (self.windows[i].turn, self.windows[i].outer());
            self.windows[i].pos = if let Some(opener) = opener {
                window::amid(outer, opener, area)
            } else {
                let icons = self.icon_strip(area);
                let step = self.windows[i].frame().title();
                let place = self.places.place(turn, outer, area, [icons, step]);
                self.windows[i].cascaded = Some(place);
                place
            };
        }
        self.windows[i].shown = true;
        if self.windows[i].minimized {
            commands.push(self.windows[i].place());
        }
        commands.extend(self.windows[i].style(&mut self.theme, active));
        commands
    }

    /// Puts a window back as it was before a restart, on a screen with `area`
    /// for windows.
    fn put_back(&mut self, i: usize, k: restart::KeptWindow, area: Rect) -> Vec<Command> {
        let whole = self.screens.at(area).map_or(area, Screen::whole);
        let active = self.is_active(&self.windows[i].surface);
        let mut commands = Vec::new();
        let w = &mut self.windows[i];
        w.pos = [k.frame[0], k.frame[1]];
        w.restore = k.restore;
        if k.fullscreen.is_some() {
            w.size = Some([k.frame[2], k.frame[3]]).filter(|size| *size != [0, 0]);
            w.fill(whole);
            commands.push(w.configure(active));
        } else if w.maximized() {
            w.maximize(area);
            commands.push(w.configure(active));
        } else {
            w.given = w.size;
        }
        w.minimized = k.minimized;
        w.away = k.away;
        if k.put_away {
            self.hidden.push(w.surface.clone());
        }
        if self
            .screens
            .iter()
            .all(|s| s.shows(k.fullscreen.unwrap_or(k.frame)) == 0)
        {
            commands.extend(self.keep_inside(&[i], area));
        }
        commands
    }

    /// The frame of the window that opened the one at `i`, while it shows on
    /// the same desktop.
    fn opener(&self, i: usize) -> Option<Rect> {
        let opener = &self.windows[self.index(self.windows[i].parent.as_deref()?)?];
        let shows = opener.shown && !opener.minimized;
        (shows && opener.desktop == self.windows[i].desktop).then(|| opener.rect())
    }

    /// Moves the focus: the old and the new window change their look.
    pub(super) fn focus(&mut self, target: Option<&str>) -> Vec<Command> {
        let previous = std::mem::replace(&mut self.focused, target.map(String::from));
        if let Some(i) = target.and_then(|surface| self.index(surface)) {
            self.windows[i].wants = false;
        }
        self.arrival = super::Arrival::Settled;
        self.grab_system_key(target.is_some());
        let mut commands = self.close_context();
        self.desk.focused = target.is_none();
        let foreign = (self.focus.core()).filter(|_| target.is_none() && self.focus_away());
        self.desk.let_go = foreign.map(String::from);
        if previous.as_deref() != target {
            for surface in [previous.as_deref(), target].into_iter().flatten() {
                commands.extend(self.restyle(surface));
            }
        }
        commands.extend(self.light_panels());
        commands.push(target.map_or_else(focus::release, focus::give));
        let keys = self.keys_of_the_menu();
        commands.push(keys.unwrap_or_else(|| self.desktop_keys()));
        commands
    }

    /// Only the dialog on top looks active, and only while no window has
    /// the focus.
    fn light_panels(&mut self) -> Vec<Command> {
        let top = self
            .panels
            .len()
            .checked_sub(1)
            .filter(|_| self.focused.is_none());
        let theme = &mut self.theme;
        (self.panels.iter_mut().enumerate())
            .flat_map(|(i, panel)| panel.window().set_active(theme, Some(i) == top))
            .collect()
    }

    /// The configure and the decoration of a window in its current state.
    pub(super) fn restyle(&mut self, surface: &str) -> Vec<Command> {
        let active = self.is_active(surface);
        let Some(i) = self.index(surface) else {
            return Vec::new();
        };
        let mut commands = vec![self.windows[i].configure(active)];
        commands.extend(self.windows[i].style(&mut self.theme, active));
        commands
    }

    /// Raises, restores and focuses a window, under the dialogs that it
    /// opened; a window of another desktop turns the cube to it.
    pub(super) fn activate(&mut self, surface: &str) -> Vec<Command> {
        if let Some(kind) = Tasked::of(surface) {
            return self.focus_dialog(kind);
        }
        let Some(i) = self.index(surface) else {
            return Vec::new();
        };
        let (desktop, minimized) = (self.windows[i].desktop, self.windows[i].minimized);
        let mut raised = self.raise_late_opener(i);
        let i = self.index(surface).unwrap_or(i);
        raised.extend(self.raise(i));
        let mut commands = if desktop == self.desktop {
            Vec::new()
        } else {
            self.turn_to(desktop)
        };
        commands.extend(self.keep_title(surface));
        if minimized {
            let button = self.task_button(surface);
            commands.extend(self.lamp_in(surface, button));
        }
        commands.extend(Self::on_top(&raised));
        commands.extend(self.focus(Some(surface)));
        commands
    }

    /// A window that came late opens behind the one that the person works
    /// in and lights its task button.
    pub(super) fn behind_the_focused(&mut self, surface: &str) -> Vec<Command> {
        let raised = (self.focused.as_deref())
            .and_then(|focused| self.index(focused))
            .map_or_else(Vec::new, |i| self.raise(i));
        self.wants(surface);
        Self::on_top(&raised)
    }

    /// Moves the groups of windows to the top, the last one highest.
    fn on_top(surfaces: &[String]) -> Vec<Command> {
        let group = |surface: &String| Command::Move {
            id: decoration::group_id(surface),
            parent: None,
            index: None,
        };
        surfaces.iter().map(group).collect()
    }

    /// Puts a window on top, and over it the dialogs that it opened with
    /// those of theirs: the windows raised, the lowest first. In
    /// `windows`, the order of use, only the window itself moves.
    fn raise(&mut self, i: usize) -> Vec<String> {
        let window = self.windows.remove(i);
        self.push_window(window);
        let mut raised = Vec::new();
        self.with_dialogs(self.windows.len() - 1, &mut raised);
        let raised: Vec<String> = (raised.into_iter())
            .map(|i| self.windows[i].surface.clone())
            .collect();
        self.over_dialogs.extend_from_slice(&raised);
        raised
    }

    /// The window that opened the one at `i` comes along on top when it came
    /// late and nobody went to it yet: the person goes to that program, and
    /// its window gets the keyboard as the dialog closes.
    fn raise_late_opener(&mut self, i: usize) -> Vec<String> {
        let opener = self.windows[i].parent.as_deref();
        let opener = opener.and_then(|opener| self.index(opener));
        let late = opener.filter(|&i| self.windows[i].wants && !self.windows[i].minimized);
        late.map_or_else(Vec::new, |i| self.raise(i))
    }

    /// Lists a window and then the dialogs that it opened and that were
    /// used before it: they lie above it all the same.
    fn with_dialogs(&self, i: usize, list: &mut Vec<usize>) {
        list.push(i);
        for (j, dialog) in self.windows[..i].iter().enumerate() {
            if dialog.parent.as_ref() == Some(&self.windows[i].surface) {
                self.with_dialogs(j, list);
            }
        }
    }

    /// A window names the one that opened it, or another one, after it came:
    /// it lies above that window from now on, and goes to the middle of it
    /// from the place that the cascade gave it.
    pub(super) fn reparent(&mut self, surface: &str, parent: Option<String>) -> Vec<Command> {
        let Some(i) = self
            .index(surface)
            .filter(|&i| self.windows[i].parent != parent)
        else {
            return Vec::new();
        };
        if parent
            .as_ref()
            .is_some_and(|p| self.over_dialogs.contains(p))
        {
            self.over_dialogs.push(surface.into());
        }
        self.windows[i].parent = parent;
        let mut commands = self.center_on_opener(i);
        let desktop = self.windows[i].desktop;
        let here = self.stacked().into_iter().map(|i| &self.windows[i]);
        let (over, under): (Vec<_>, Vec<_>) = (here.filter(|w| w.desktop == desktop))
            .partition(|w| self.over_dialogs.contains(&w.surface));
        let group = |w: &&Window| decoration::group_id(&w.surface);
        let ids = (under.iter().map(group))
            .chain(self.dialogs_of(desktop))
            .chain(over.iter().map(group));
        commands.extend(ids.map(|id| Command::Move {
            id,
            parent: None,
            index: None,
        }));
        commands
    }

    /// Moves a window that stands where the cascade put it to the middle of
    /// the one that opened it.
    fn center_on_opener(&mut self, i: usize) -> Vec<Command> {
        let Some(opener) = self.opener(i) else {
            return Vec::new();
        };
        let area = screen::usable(self.screens.at(opener));
        let w = &mut self.windows[i];
        if w.cascaded.take() != Some(w.pos) || w.fills() {
            return Vec::new();
        }
        w.pos = window::amid(w.outer(), opener, area);
        vec![w.place()]
    }

    /// The windows as they lie in the scene, the lowest first.
    pub(super) fn stacked(&self) -> Vec<usize> {
        let mut list = Vec::new();
        for (i, window) in self.windows.iter().enumerate() {
            let parent = window.parent.as_deref().and_then(|p| self.index(p));
            if parent.is_none_or(|parent| parent < i) {
                self.with_dialogs(i, &mut list);
            }
        }
        list
    }

    /// Moves a window whose title bar lies out of reach, as one dropped on
    /// the taskbar or left behind by an output, to where its title bar
    /// shows above the taskbar of its output.
    pub(super) fn keep_title(&mut self, surface: &str) -> Vec<Command> {
        let Some(i) = self.index(surface) else {
            return Vec::new();
        };
        let [x, y, width, _] = self.windows[i].rect();
        let Some(bar) = self.screens.at(self.windows[i].rect()) else {
            return Vec::new();
        };
        let at = reachable(
            [x, y],
            [width, self.windows[i].frame().title()],
            bar.usable(),
        );
        if self.windows[i].fills() || at == [x, y] {
            return Vec::new();
        }
        self.windows[i].pos = at;
        vec![self.windows[i].place()]
    }

    /// The topmost window of the desktop that shows, other than one; on
    /// the faces of a host, of the face at the front.
    pub(super) fn topmost_except(&self, surface: &str) -> Option<String> {
        self.windows
            .iter()
            .rev()
            .find(|w| {
                w.surface != surface
                    && w.shown
                    && !w.minimized
                    && !self.floats.vanished(&w.surface)
                    && w.desktop == self.desktop
                    && self.on_front(&w.surface)
            })
            .map(|w| w.surface.clone())
    }

    /// The active window leaves: what lies on top next gets the focus, a
    /// dialog of xp or a window that was raised over the dialogs.
    pub(super) fn focus_after(&mut self, surface: &str) -> Vec<Command> {
        let next = self.topmost_except(surface);
        let over = |next: &String| self.over_dialogs.contains(next);
        if self.panels.is_empty() || next.as_ref().is_some_and(over) {
            return self.focus(next.as_deref());
        }
        self.keys_to_panel()
    }

    /// Puts a window on top of the others and of the dialogs.
    fn push_window(&mut self, window: Window) {
        self.over_dialogs.push(window.surface.clone());
        self.windows.push(window);
    }

    /// The task button of a window in scene coordinates.
    pub(super) fn task_button(&mut self, surface: &str) -> [f64; 4] {
        let on = |i: usize| self.screens.most_of(self.windows[i].rect());
        self.index(surface)
            .map(on)
            .and_then(|screen| self.bars().get(screen)?.task_target(surface))
            .map_or([0.0, 0.0, 160.0, 25.0], |rect| {
                rect.map(|side| side * self.zoom())
            })
    }

    pub(super) fn minimize(&mut self, surface: &str) -> Vec<Command> {
        let Some(i) = self.index(surface) else {
            return Vec::new();
        };
        if self.windows[i].minimized || !self.windows[i].shown {
            return Vec::new();
        }
        let button = self.task_button(surface);
        let mut commands = self.lamp_out(surface, button);
        if self.is_active(surface) {
            commands.extend(self.focus_after(surface));
        }
        commands
    }

    pub(super) fn toggle_maximize(&mut self, surface: &str) -> Vec<Command> {
        let Some(i) = self.index(surface) else {
            return Vec::new();
        };
        let active = self.is_active(surface);
        let mut commands = Vec::new();
        if self.windows[i].maximized() {
            commands.extend(self.windows[i].unmaximize(active));
        } else {
            self.start_at_home(i);
            let area = screen::usable(self.screens.at(self.windows[i].rect()));
            self.windows[i].maximize(area);
            commands.push(self.windows[i].configure(active));
        }
        if self.windows[i].size.is_some() {
            commands.extend(self.windows[i].style(&mut self.theme, active));
        }
        commands
    }

    /// Puts a window that does not show yet on the output for a new window,
    /// for a client that asks to fill it before its first size.
    pub(super) fn start_at_home(&mut self, i: usize) {
        if !self.windows[i].shown {
            let [x, y, ..] = self.home();
            self.windows[i].pos = [x, y];
        }
    }

    /// Forgets a window that closed or that another client took.
    pub(super) fn forget(&mut self, surface: &str) -> Vec<Command> {
        let Some(i) = self.index(surface) else {
            return Vec::new();
        };
        let mut commands = self.drop_from_switcher(surface);
        self.floats.forget(surface);
        self.windows.remove(i);
        self.opened.retain(|s| s != surface);
        self.over_dialogs.retain(|s| s != surface);
        if self.drag.as_ref().is_some_and(|d| d.surface == surface) {
            self.drag = None;
        }
        if self.resize.as_ref().is_some_and(|r| r.surface == surface) {
            self.resize = None;
        }
        self.effects.driver.cancel(surface);
        commands.push(Command::Remove {
            id: decoration::group_id(surface),
            to: None,
        });
        if self.is_active(surface) || self.dropped_by_its_close(surface) {
            commands.extend(self.focus_after(surface));
        }
        commands
    }

    /// Whether the core stopped focusing the window `surface` as it closed:
    /// it focuses nothing since and no node of another client took the
    /// keys, so the keys would go nowhere (co-51).
    fn dropped_by_its_close(&mut self, surface: &str) -> bool {
        self.dropped.take_if(|d| d == surface).is_some()
            && self.focused.is_none()
            && self.focus.core().is_none()
            && !self.node_away()
    }

    pub(super) fn retitle(
        &mut self,
        surface: &str,
        app_id: Option<String>,
        title: Option<&str>,
    ) -> Vec<Command> {
        let Some(i) = self.index(surface) else {
            return Vec::new();
        };
        let title = window::title_of(title, app_id.as_deref());
        if self.windows[i].title == title && self.windows[i].app_id == app_id {
            return Vec::new();
        }
        self.windows[i].title = title;
        self.windows[i].icon = window_icon(&mut self.icons, app_id.as_deref());
        self.windows[i].app_id = app_id;
        let active = self.is_active(surface);
        self.windows[i].style(&mut self.theme, active)
    }

    /// Who draws the frame: the XP frame shows only for clients that ask
    /// for one; a client that draws its own, as GTK programs do, gets none.
    pub(super) fn redecorate(
        &mut self,
        surface: &str,
        decoration: Option<Decoration>,
    ) -> Vec<Command> {
        let (Some(i), Some(decoration)) = (self.index(surface), decoration) else {
            return Vec::new();
        };
        let framed = decoration != Decoration::Client;
        if self.windows[i].framed == framed {
            return Vec::new();
        }
        self.windows[i].framed = framed;
        let active = self.is_active(surface);
        self.windows[i].style(&mut self.theme, active)
    }

    /// A window that asks for the person without a press of theirs lights
    /// its task button, unless it has the focus: they may type elsewhere.
    pub(super) fn wants(&mut self, surface: &str) -> Vec<Command> {
        if self.focused.as_deref() != Some(surface)
            && let Some(i) = self.index(surface)
        {
            self.windows[i].wants = true;
        }
        Vec::new()
    }

    pub(super) fn request(&mut self, surface: &str, request: SurfaceRequest) -> Vec<Command> {
        let state = |w: &Window| (w.maximized(), w.fullscreen.is_some());
        let (maximized, fullscreen) =
            (self.index(surface)).map_or((false, false), |i| state(&self.windows[i]));
        match request {
            SurfaceRequest::Fullscreen => self.fullscreen(surface, None),
            SurfaceRequest::Unfullscreen => self.end_fullscreen(surface),
            SurfaceRequest::Activate => self.activate(surface),
            SurfaceRequest::Close => close(surface),
            SurfaceRequest::Minimize => self.minimize(surface),
            SurfaceRequest::Maximize | SurfaceRequest::Unmaximize if fullscreen => {
                self.maximize_later(surface, request == SurfaceRequest::Maximize)
            }
            SurfaceRequest::Maximize if !maximized => self.toggle_maximize(surface),
            SurfaceRequest::Unmaximize if maximized => self.toggle_maximize(surface),
            _ => Vec::new(),
        }
    }

    /// Applies the look that another client asks for a window or its
    /// group (D58): opacity and effects on the group, so that the frame
    /// looks the same, and meta on the asked node without the key of
    /// chora-xp. The plugin sends no opacity or effects to the groups
    /// otherwise, so the look stays; a restart keeps it too.
    pub(super) fn requested_look(&mut self, node: &str, args: &Value) -> Vec<Command> {
        let surface = decoration::surface_of(node).unwrap_or(node);
        let Ok(asked) = serde_json::from_value::<PropsUpdate>(args.clone()) else {
            return Vec::new();
        };
        if self.index(surface).is_none() {
            return Vec::new();
        }
        let mut commands = Vec::new();
        let opacity = asked.opacity.filter(|o| self.floats.ask(surface, *o));
        if opacity.is_some() || asked.effects.is_some() {
            commands.push(Command::Update {
                id: decoration::group_id(surface),
                props: PropsUpdate {
                    opacity,
                    effects: asked.effects,
                    ..PropsUpdate::default()
                },
            });
        }
        if self.floats.vanished(surface) && self.is_active(surface) {
            commands.extend(self.focus_after(surface));
        }
        let meta = asked.meta.map(|mut meta| {
            meta.retain(|key, _| ![restart::KEY, restart::OLD_KEY].contains(&key.as_str()));
            meta
        });
        if let Some(meta) = meta.filter(|m| !m.is_empty()) {
            commands.push(Command::Update {
                id: node.into(),
                props: PropsUpdate {
                    meta: Some(meta),
                    ..PropsUpdate::default()
                },
            });
        }
        commands
    }

    /// Whether the plugin has no desktops of its own: all its outputs are
    /// virtual ones, which a construct shows on its cube.
    pub(crate) fn cube_off(&self) -> bool {
        cube_off_of(self.screens.iter().map(Screen::is_virtual))
    }

    /// Grabs or lets go the bindings of the cube after the outputs
    /// changed: all with a screen, none on virtual outputs alone or on the
    /// faces of a hosted cube.
    pub(super) fn sync_cube_keys(&mut self) {
        self.find_host();
        let cube = self.wanted_keys();
        if self.cube_keys == cube {
            return;
        }
        self.cube_keys = cube;
        let grabbed = change_keys(&mut self.rt, &self.settings.value.common.bindings, cube)
            .and_then(|()| self.rt.grab_give_keys());
        if let Err(err) = grabbed {
            chora_kit::runtime::report(crate::wm::NAME, &err);
        }
    }

    /// The output of a node of an output, as its wallpaper or its taskbar,
    /// or of a window.
    pub(super) fn output_of(&self, node: &str) -> Option<String> {
        let named = |s: &&Screen| node.ends_with(&format!("-{}", s.output));
        let window = || {
            self.index(node)
                .and_then(|i| self.screens.at(self.windows[i].rect()))
        };
        let screen = self.screens.iter().find(named).or_else(window)?;
        Some(screen.output.clone())
    }

    /// The work area for a new window: on the face at the front of the cube
    /// of a host, else on the output that the pointer entered last or
    /// dropped a window on, else on the first one.
    pub(super) fn home(&self) -> Rect {
        let output = self.front_face().or(self.pointer_output.as_deref());
        screen::usable(self.screens.home(output))
    }

    /// Moves a window to another output of the plugin, to the same place
    /// there, as far as it fits, and raises it. With `at`, a point of
    /// that output, the middle of its title bar goes there instead, as
    /// after a drop, but the frame stays right of the column of desktop
    /// icons, so the title bar never lands over an icon label.
    pub(super) fn move_to_output(
        &mut self,
        surface: &str,
        output: &str,
        at: Option<[i32; 2]>,
    ) -> Result<Vec<Command>, RpcError> {
        let unknown = |what: &str| RpcError::rejected(format!("xp has no {what}"));
        let i = self.index(surface).ok_or_else(|| unknown(surface))?;
        let target = self.screens.named(output);
        let target = target.map(Screen::usable).ok_or_else(|| unknown(output))?;
        let from = self
            .screens
            .at(self.windows[i].rect())
            .map_or(target, Screen::usable);
        let mut commands = self.move_window(i, from, target);
        if let Some(at) = at.filter(|_| !self.windows[i].fills()) {
            let [.., w, _] = self.windows[i].rect();
            let icons = self.icon_strip(target);
            let title = self.windows[i].frame().title();
            self.windows[i].pos = dropped_at(target, [w, title], at, icons);
            commands.push(self.windows[i].place());
        }
        commands.extend(self.activate(surface));
        Ok(commands)
    }

    /// The windows of an output, the lowest first: those that it shows most
    /// of.
    pub(super) fn windows_on(&self, output: &str) -> Vec<usize> {
        let screen = self.screens.index(output);
        let on = |i: &usize| Some(self.screens.most_of(self.windows[*i].rect())) == screen;
        self.stacked().into_iter().filter(on).collect()
    }

    /// The pointer entered or left a node: buttons light up under it.
    pub(super) fn hovered(&mut self, node: &str, on: bool) -> Vec<Command> {
        if on {
            self.hover = Some(node.into());
            self.pointer_output = self.output_of(node).or(self.pointer_output.take());
        } else if self.hover.as_deref() == Some(node) {
            self.hover = None;
        }
        self.auto_hide();
        let parent = self.context.as_ref().map(|(_, area)| self.popups_of(*area));
        if let Some((popup, _)) = self.context.as_mut().filter(|_| context::Menu::owns(node)) {
            let parent = parent.as_deref().unwrap_or(MENUS);
            return popup.hover(&mut self.theme, parent, node, on);
        }
        if let Some(panel) = self.panels.iter_mut().find(|p| p.window_ref().owns(node)) {
            return panel.window().hover(&mut self.theme, node, on);
        }
        self.hovered_node(node, on)
    }

    pub(super) fn hovered_node(&mut self, node: &str, on: bool) -> Vec<Command> {
        if let Some(dialog) = self.dialog.as_mut().filter(|_| Dialog::owns(node)) {
            return dialog.hover(&mut self.theme, node, on);
        }
        if let Some(Part::Button(surface, button)) = Part::of(node) {
            let Some(i) = self.index(&surface) else {
                return Vec::new();
            };
            self.windows[i].hovered = on.then_some(button);
            let active = self.is_active(&surface);
            return self.windows[i].style(&mut self.theme, active);
        }
        Vec::new()
    }

    /// The claim of the plugin on its root group: the box around the work
    /// areas of its outputs, where new windows come to it (D55).
    pub(super) fn claim(&self) -> Option<Command> {
        let bounds = self.screens.bounds()?;
        Some(Command::Update {
            id: NAME.into(),
            props: PropsUpdate {
                claim: Some(Some(bounds.map(f64::from))),
                ..PropsUpdate::default()
            },
        })
    }
}

/// Whether there are no desktops of xp for outputs, given for each whether it
/// is a virtual one: they are all virtual, and there is one. The one rule
/// of the early grab (`grab_without_claim`) and of the late one.
pub(super) fn cube_off_of(virtuals: impl IntoIterator<Item = bool>) -> bool {
    let mut any = false;
    for is_virtual in virtuals {
        if !is_virtual {
            return false;
        }
        any = true;
    }
    any
}
