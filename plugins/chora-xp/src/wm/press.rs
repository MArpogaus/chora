//! Presses on nodes: the context menus, window actions and arranging.

use super::surfaces::Escape;
use chora_kit::zoom;

use super::{
    Act, Command, KEYS, LEFT_BUTTON, MENU_KEY, MENUS, Menu, NodeKind, POPUPS, Panel, Part, Plan,
    PropsUpdate, RIGHT_BUTTON, Rect, Wm, close, context, desktop_plan, taskbar, window,
};
use crate::theme::pixel;
use chora_desk::talk::Order;

use crate::popup::{Done, Popup};

impl Wm {
    /// A press on a context menu goes to it; one elsewhere closes it and
    /// goes on.
    pub(super) fn pressed(&mut self, node: &str, button: u32, position: [f64; 2]) -> Vec<Command> {
        if let Some((area, position)) = self.popup_point(position)
            && let Some((popup, _)) = self.context.as_mut().filter(|_| context::Menu::owns(node))
        {
            let done = popup.press(&mut self.theme, node, position);
            return self.popup_done(done, area);
        }
        self.resize = None;
        self.speaker_waits = None;
        if let Some(used) = &mut self.tap {
            *used = true;
        }
        let mut commands = self.close_context();
        commands.extend(self.press_node(node, button, position));
        commands
    }

    pub(super) fn press_node(
        &mut self,
        node: &str,
        button: u32,
        position: [f64; 2],
    ) -> Vec<Command> {
        if self.dialog.is_some() {
            return self.press_dialog(node);
        }
        if let Some(i) = self.panels.iter().position(|p| p.window_ref().owns(node)) {
            return self.press_panel(i, node, position);
        }
        let start = matches!(taskbar::Part::of(node), Some(taskbar::Part::Start(_)));
        let mut commands = Vec::new();
        if self.panel.menu.is_some() && !Menu::owns(node) && !start {
            commands.extend(self.close_menu());
        }
        if self.index(node).is_some() {
            commands.extend(self.activate(node));
        } else if let Some(part) = Part::of(node) {
            commands.extend(self.press_decoration(&part, button, position));
        } else if button == LEFT_BUTTON {
            commands.extend(self.press_left(node, position));
        } else if button == RIGHT_BUTTON {
            commands.extend(self.press_right(node, position));
        }
        commands
    }

    /// A press on a dialog raises it; its title bar starts a drag, its
    /// controls go down.
    pub(super) fn press_panel(&mut self, i: usize, node: &str, position: [f64; 2]) -> Vec<Command> {
        let mut panel = self.take_panel(i);
        let mut commands = vec![Command::Move {
            id: panel.window().group(),
            parent: None,
            index: None,
        }];
        commands.extend(panel.window().press(&mut self.theme, node, position));
        if let Panel::Help(help) = &mut panel {
            help.hold();
        }
        let dragging = panel
            .window_ref()
            .dragging()
            .then(|| panel.window_ref().group());
        self.push_panel(panel);
        if let Some(group) = dragging {
            self.start_wobble(&group, position);
        }
        commands.extend(self.keys_to_panel());
        commands.extend(self.slide_panel(position));
        commands
    }

    /// The right button opens the menu of the clock, of the taskbar or of
    /// the desktop.
    pub(super) fn press_right(&mut self, node: &str, position: [f64; 2]) -> Vec<Command> {
        let point = pixel(position);
        if let Some(taskbar::Part::Task(surface)) = taskbar::Part::of(node) {
            return self.open_system(&surface, point);
        }
        let entries = if node.starts_with("xp-speaker-") {
            context::speaker()
        } else if node.starts_with("xp-tray-") {
            context::clock(self.taskbar.locked)
        } else if node.starts_with("xp-start-") {
            context::start()
        } else if node.starts_with("xp-panel-") || node.starts_with("xp-pager-") {
            context::taskbar(self.taskbar.locked)
        } else {
            return Vec::new();
        };
        self.show_menu(entries, point)
    }

    /// Shows a context menu at a point, on the output there.
    pub(super) fn show_menu(
        &mut self,
        entries: Vec<context::Entry>,
        point: [i32; 2],
    ) -> Vec<Command> {
        let Some(screen) = self.screens.near(point) else {
            return Vec::new();
        };
        let (area, usable) = (screen.area(), screen.usable());
        let menu = self.menu_at(entries, point, area);
        self.show_context(menu, usable)
    }

    /// A context menu at a point of an area, in the text size of the
    /// person.
    pub(super) fn menu_at(
        &self,
        entries: Vec<context::Entry>,
        point: [i32; 2],
        area: Rect,
    ) -> context::Menu {
        let point = Self::unit(point, self.zoom());
        context::Menu::new(&self.theme, entries, point, self.units(area), 0)
    }

    /// XP's system menu of a window at a point.
    pub(super) fn open_system(&mut self, surface: &str, point: [i32; 2]) -> Vec<Command> {
        let Some(i) = self.index(surface) else {
            return Vec::new();
        };
        let w = &self.windows[i];
        let (fills, minimized) = (w.fills(), w.minimized);
        if self.looks.is_empty() {
            self.refresh_looks();
        }
        let entries = context::system(fills, minimized, &self.looks);
        let commands = self.show_menu(entries, point);
        self.sys_window = Some(surface.into());
        self.context_opened(Some(surface));
        commands
    }

    /// Asks the core for the client names of the other looks that can take
    /// a window, and keeps them for the system menu. Called at a start,
    /// at a client event and at a menu open with no look known (once per
    /// open), never at a press while the cache is filled. A failure leaves one line per
    /// streak in the log and the rows gray (no look is known to run).
    pub(super) fn refresh_looks(&mut self) {
        #[derive(serde::Deserialize)]
        struct Client {
            name: String,
            methods: Vec<String>,
        }
        let list: Result<Vec<Client>, _> =
            self.rt.conn.call("clients.list", serde_json::Value::Null);
        self.looks = match list {
            Ok(list) => {
                self.looks_failed = false;
                (list.into_iter())
                    .filter(|c| c.methods.iter().any(|m| m == chora_kit::give::METHOD))
                    .map(|c| c.name)
                    .collect()
            }
            Err(err) => {
                if !self.looks_failed {
                    crate::log::log_warn!("clients.list: {err}");
                }
                self.looks_failed = true;
                Vec::new()
            }
        };
    }

    /// Gives the window of the Send To menu to a look.
    pub(super) fn act_give(&mut self, to: &str) -> Vec<Command> {
        let Some(surface) = self.sys_window.take() else {
            return Vec::new();
        };
        if let Err(err) = chora_kit::give::Windows::hand(self, &surface, to) {
            self.notice(None, "Send To", &err.message, -1);
        }
        Vec::new()
    }

    /// Does what a row of the system menu says to its window.
    pub(super) fn act_window(&mut self, sys: context::Sys) -> Vec<Command> {
        let Some(surface) = self.sys_window.take() else {
            return Vec::new();
        };
        let Some(i) = self.index(&surface) else {
            return Vec::new();
        };
        let (maximized, minimized) = (self.windows[i].maximized(), self.windows[i].minimized);
        match sys {
            context::Sys::Restore if minimized => self.activate(&surface),
            context::Sys::Restore if self.windows[i].fullscreen.is_some() => {
                let mut commands = self.activate(&surface);
                commands.extend(self.end_fullscreen(&surface));
                commands
            }
            context::Sys::Restore | context::Sys::Maximize => {
                let mut commands = self.activate(&surface);
                if maximized == (sys == context::Sys::Restore) {
                    commands.extend(self.toggle_maximize(&surface));
                }
                commands
            }
            context::Sys::Minimize => self.minimize(&surface),
            context::Sys::Close => close(&surface),
        }
    }

    /// The group of the context menus on the output of a work area: one
    /// under the screen root, where they draw above the helper bubble
    /// (xp-52); the menus on the face of a cube stay in the menu group.
    pub(super) fn popups_of(&self, area: Rect) -> String {
        let center = [area[0] + area[2] / 2, area[1] + area[3] / 2];
        let bar = self.screens.near(center);
        match bar {
            Some(bar) if !bar.is_virtual() => format!("{POPUPS}{}", bar.output),
            _ => MENUS.into(),
        }
    }

    /// The area of the open popup, and the pointer in the coordinates of
    /// the scene, in the units of the popup. The core tells it in those of the output for a node under
    /// a screen root, see [`Self::popups_of`].
    pub(super) fn popup_point(&self, [x, y]: [f64; 2]) -> Option<(Rect, [f64; 2])> {
        let area = self.context.as_ref()?.1;
        let [left, top] = match self.popups_of(area).strip_prefix(POPUPS) {
            Some(_) => [area[0], area[1]],
            None => [0, 0],
        };
        let at = [x + f64::from(left), y + f64::from(top)];
        Some((area, at.map(|side| side / self.zoom())))
    }

    /// Shows a context menu, which takes the keyboard.
    pub(super) fn show_context(&mut self, popup: impl Into<Popup>, area: Rect) -> Vec<Command> {
        let popup = popup.into();
        let mut commands = self.close_context();
        let parent = self.popups_of(area);
        if let Some(output) = parent.strip_prefix(POPUPS) {
            let [x, y] = (self.outputs().into_iter())
                .find(|o| o.name == output)
                .map_or([0, 0], |o| o.position);
            commands.push(Command::Create {
                id: parent.clone(),
                kind: NodeKind::Group,
                parent: format!("screen:{output}"),
                props: PropsUpdate {
                    transform: Some(zoom::at([-f64::from(x), -f64::from(y)], self.zoom())),
                    ..PropsUpdate::default()
                },
            });
        } else {
            commands.push(Command::Move {
                id: MENUS.into(),
                parent: None,
                index: None,
            });
        }
        commands.extend(popup.create(&mut self.theme, &parent));
        commands.push(Command::FocusNode {
            node: Some(context::FOCUS.into()),
        });
        self.context = Some((popup, area));
        self.context_opened(None);
        commands
    }

    /// A key while a node of the plugin has the keyboard: a context menu
    /// or the start menu.
    pub(super) fn node_key(&mut self, key: &str) -> Vec<Command> {
        if key == "Escape" {
            match self.escape_target() {
                Some(Escape::Dialog) => return self.close_dialog(),
                Some(Escape::Panel(i)) => return self.close_panel(i),
                Some(Escape::Menu) | None => {}
            }
        }
        if let Some(dialog) = &mut self.dialog {
            let (mut commands, choice) = dialog.key(&mut self.theme, key);
            if let Some(choice) = choice {
                commands.extend(self.choose(choice));
            }
            return commands;
        }
        let parent = self.context.as_ref().map(|(_, area)| self.popups_of(*area));
        if let Some((popup, area)) = &mut self.context {
            let area = *area;
            let done = popup.key(&mut self.theme, parent.as_deref().unwrap_or(MENUS), key);
            return self.popup_done(done, area);
        }
        if self.panel.menu.is_some() {
            self.menu_key(key);
            Vec::new()
        } else if self.panel_active() {
            self.panel_key(key)
        } else if key == MENU_KEY {
            self.desktop_menu_key()
        } else {
            Vec::new()
        }
    }

    /// Gives the keyboard back to the menu or popup that is open.
    pub(super) fn keys_of_the_menu(&self) -> Option<Command> {
        let popup = self.context.as_ref().map(|_| context::FOCUS);
        let node = popup.or(self.panel.menu.as_ref().map(|_| KEYS))?;
        Some(Command::FocusNode {
            node: Some(node.into()),
        })
    }

    /// The keyboard of the plugin's nodes: that of the dialog on top, or
    /// the desktop's, while no window
    /// has the focus, for Shift+F10 and the Menu key; else none, so that
    /// the focused window gets it. A window of another window manager
    /// with the focus keeps it, so that one look holds the keys (I3), and
    /// so does a node of another client (rcf-9): xp's none releases only
    /// a node of xp. Without a screen of its own xp takes none.
    pub(super) fn desktop_keys(&self) -> Command {
        let away = self.focus_away() || self.node_away() || self.book.released();
        let desktop = self.focused.is_none() && !away;
        Command::FocusNode {
            node: desktop.then(|| {
                (self.panels.last()).map_or_else(|| KEYS.into(), |panel| panel.window_ref().group())
            }),
        }
    }

    /// What the pointer or a key did to the open popup: it closes before
    /// its row acts, and the volume control stays while it acts.
    pub(super) fn popup_done(&mut self, done: Done, area: Rect) -> Vec<Command> {
        let mut commands = done.commands;
        if done.closes {
            commands.extend(self.close_context());
        }
        if let Some(act) = done.act {
            commands.extend(self.act(act, area));
        }
        commands
    }

    pub(super) fn close_context(&mut self) -> Vec<Command> {
        let Some((popup, area)) = self.context.take() else {
            return Vec::new();
        };
        self.open.shut(super::surfaces::CONTEXT);
        let mut commands = popup.remove();
        let parent = self.popups_of(area);
        if parent != MENUS {
            commands.push(Command::Remove {
                id: parent,
                to: None,
            });
        }
        if let Some(menu) = &mut self.panel.menu {
            menu.held = None;
        }
        commands.push(self.desktop_keys());
        commands
    }

    /// Show the desktop: puts the windows of the desktop away, or brings
    /// back the same windows when it did that and they are still away.
    pub(super) fn toggle_desktop(&mut self) -> Vec<Command> {
        let shown: Vec<String> = self
            .windows
            .iter()
            .filter(|w| w.shown && !w.minimized && w.desktop == self.desktop)
            .map(|w| w.surface.clone())
            .collect();
        let away: Vec<(&str, bool)> = self
            .windows
            .iter()
            .filter(|w| w.desktop == self.desktop)
            .map(|w| (w.surface.as_str(), w.minimized))
            .collect();
        let plan = desktop_plan(&self.hidden, &shown, &away);
        let elsewhere = |w: &window::Window| w.desktop != self.desktop;
        let windows = &self.windows;
        (self.hidden).retain(|h| windows.iter().any(|w| w.surface == *h && elsewhere(w)));
        match plan {
            Plan::Away(surfaces) => {
                self.hidden.extend_from_slice(&surfaces);
                surfaces.iter().flat_map(|s| self.minimize(s)).collect()
            }
            Plan::Back(surfaces) => surfaces.iter().flat_map(|s| self.activate(s)).collect(),
        }
    }

    /// Super+e: opens the home folder in the file manager, or tells the
    /// person that none is installed and which setting names one.
    pub(super) fn open_files(&mut self) -> Vec<Command> {
        let manager = self.settings.value.file_manager.clone();
        let installed = manager
            .split_whitespace()
            .next()
            .is_some_and(chora_kit::desktop_entry::on_path);
        if installed {
            let home = chora_scene::paths::home().unwrap_or_else(|| "/".into());
            self.start_program(&chora_kit::shared::open_with(&manager, &home));
        } else {
            self.no_file_manager_notice();
        }
        Vec::new()
    }

    /// Tells the person that no file manager is installed.
    pub(super) fn no_file_manager_notice(&mut self) {
        self.notice(None, "No file manager", &no_file_manager(), 10_000);
    }

    /// Does what a row of a context menu says, on the output of the menu.
    pub(super) fn act(&mut self, act: Act, area: Rect) -> Vec<Command> {
        match act {
            Act::Cascade => self.arrange_windows(area, None),
            Act::TileRows => self.arrange_windows(area, Some(false)),
            Act::TileColumns => self.arrange_windows(area, Some(true)),
            Act::ShowDesktop => self.toggle_desktop(),
            Act::ArrangeByName | Act::ArrangeByType => {
                self.order(&Order::Arrange {
                    by_type: act == Act::ArrangeByType,
                });
                Vec::new()
            }
            Act::Refresh => {
                self.order(&Order::Refresh);
                Vec::new()
            }
            Act::DesktopProperties => self.open_display_dialog(area),
            Act::TaskbarProperties => {
                self.open_taskbar_dialog(area, crate::taskbar_dialog::TASKBAR)
            }
            Act::StartProperties => {
                self.open_taskbar_dialog(area, crate::taskbar_dialog::START_MENU)
            }
            Act::DateTime => self.open_date_dialog(area),
            Act::Window(sys) => self.act_window(sys),
            Act::Give(to) => self.act_give(to),
            Act::Item(item) => self.act_item(item),
            Act::Volume(change) => self.change_volume(change, false),
            Act::SoundProperties => self.open_sound_dialog(area),
            Act::Scheme(sounds) => self.with_panel(Panel::sound, |d| d.set_scheme(sounds)),
            Act::Position(index) => self.with_panel(Panel::display, |d| d.set_position(index)),
            Act::FontSize(index) => self.with_panel(Panel::display, |d| d.set_font_size(index)),
            Act::Color(color) => self.with_panel(Panel::display, |d| d.set_color(color)),
            Act::Control(row) => self.act_control(row),
            Act::Month(month) => self.with_panel(Panel::date, |d| d.set_month(month)),
        }
    }

    /// Cascades the windows of the current desktop on an output, from the
    /// bottom one, or tiles them in rows or columns.
    pub(super) fn arrange_windows(&mut self, area: Rect, columns: Option<bool>) -> Vec<Command> {
        let center = [area[0] + area[2] / 2, area[1] + area[3] / 2];
        let output = self.screens.near(center).map(|s| s.output.clone());
        let mut chosen = self.windows_on(&output.unwrap_or_default());
        chosen.retain(|&i| {
            let w = &self.windows[i];
            w.shown && !w.minimized && w.desktop == self.desktop && w.fullscreen.is_none()
        });
        let tiles = columns.map(|c| window::tile(chosen.len(), area, c));
        let icons = self.icon_strip(area);
        let mut places = window::Places::default();
        let mut commands = Vec::new();
        for (n, i) in chosen.into_iter().enumerate() {
            let active = self.is_active(&self.windows[i].surface);
            let w = &mut self.windows[i];
            w.away = None;
            if let Some(tiles) = &tiles {
                commands.push(w.fit(tiles[n], active));
            } else {
                commands.extend(w.unmaximize(active));
                let turn = places.turn();
                let step = w.frame().title();
                w.pos = places.place(turn, w.outer(), area, [icons, step]);
            }
            commands.extend(w.style(&mut self.theme, active));
        }
        commands
    }
}

/// Whether a command opens a folder with a file manager that is not
/// installed.
pub(super) fn opens_missing_manager(command: &str, manager: &str) -> bool {
    let Some(exe) = manager.split_whitespace().next() else {
        return false;
    };
    command.starts_with(manager) && !chora_kit::desktop_entry::on_path(exe)
}

/// The words of the notice that no file manager is installed.
pub(super) fn no_file_manager() -> String {
    "No program that opens folders is installed. Install one, such as Thunar.".into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_command_of_a_missing_file_manager_is_told_not_started() {
        let missing = "chora-no-such-manager";
        assert!(opens_missing_manager(
            &format!("{missing} '/home'"),
            missing
        ));
        assert!(!opens_missing_manager("true '/home'", "true"));
        assert!(!opens_missing_manager("chora-other 'x'", missing));
        assert!(!opens_missing_manager("anything", ""));
    }

    /// One text for every way to open a folder: what to do, in plain words.
    #[test]
    fn the_notice_without_a_file_manager_says_what_to_do() {
        assert_eq!(
            no_file_manager(),
            "No program that opens folders is installed. Install one, such as Thunar."
        );
    }
}
