//! The desktop, a program of its own (`chora-desk`): what xp tells it, and
//! what xp does when the person acts there. xp keeps the keyboard, the
//! menus and the programs that start; the desktop draws the wallpaper and
//! the icons and knows how they stand.

use chora_desk::{
    icons::{self, Item, Open},
    talk::{Layout, Order, Output, Say, State, TOPIC},
};
use chora_kit::{part::Host, zoom};
use chora_scene::{Command, ipc::RpcError};
use serde_json::{Value, json};

use super::{LEFT_BUTTON, RIGHT_BUTTON, Screen, Target, Wm, context, screen};
use crate::theme::{Rect, pixel};

/// The desktop of a theme: its topic and its program.
pub(super) const PROGRAM: (&str, &str) = (TOPIC, "chora-desk");

/// The desktop as xp knows it.
pub(super) struct Desktop {
    host: Host<State>,
    /// The taskbars wait for the desktop, so that both show at once and no
    /// taskbar stands on black.
    pub(super) awaited: bool,
    /// How its icons stand.
    pub(super) layout: Layout,
    /// The desktop has the focus: no window has it.
    pub(super) focused: bool,
    /// The last press was for the desktop while a node of another client
    /// had the keyboard in the events so far.
    wants_keys: bool,
    /// The window of another look that xp took the focus from, for the
    /// desktop.
    pub(super) let_go: Option<String>,
}

impl Desktop {
    pub(super) fn of(host: Host<State>) -> Self {
        Self {
            awaited: host.runs(),
            host,
            layout: Layout::default(),
            focused: true,
            wants_keys: false,
            let_go: None,
        }
    }
}

impl Wm {
    /// Starts the desktop, at first and when it ended.
    pub(super) fn watch_desktop(&mut self) {
        if self.desk.host.watch() {
            self.desk.awaited = false;
        }
    }

    /// Ends the desktop. With `leave` its nodes go too; else they stay for
    /// the next one, as over a restart of xp.
    pub(super) fn end_desktop(&mut self, leave: bool) {
        let last = leave.then_some(Order::Leave);
        self.desk.host.end(&mut self.rt.conn, last.as_ref());
    }

    /// Tells the desktop its state when it changed.
    pub(super) fn tell_desktop(&mut self) {
        let state = self.desktop_state();
        let show = |state| Order::Show(Box::new(state));
        self.desk.host.tell(&mut self.rt.conn, state, show);
    }

    /// Whether the desktop waits for a change that the core refused.
    pub(super) fn desktop_behind(&self) -> bool {
        self.desk.host.behind()
    }

    /// Tells the desktop what to do with its icons.
    pub(super) fn order(&mut self, order: &Order) {
        self.desk.host.order(&mut self.rt.conn, order);
    }

    /// How far the icons of the desktop reach into a work area. The
    /// desktop tells it once it stands; a window that comes before, as at
    /// a login or when xp starts again, keeps clear of them too.
    pub(super) fn icon_strip(&mut self, area: Rect) -> i32 {
        let told = self.desk.layout.area != Rect::default();
        let front = self.front_screen().map(Screen::usable);
        if told || !self.desk.host.runs() || front != Some(area) {
            return self.desk.layout.strip(area);
        }
        let units = self.units(area);
        let reach = icons::reach(&self.settings.value.terminal(), &mut self.icons, units);
        zoom::pixels([reach, 0, 0, 0], self.zoom())[0]
    }

    /// What the desktop shows: the wallpaper on every output, the icons on
    /// the work area of the face at the front of a hosted cube, else of the
    /// first output.
    pub(super) fn desktop_state(&self) -> State {
        let config = &self.settings.value;
        let output = |s: &Screen| Output {
            name: s.output.clone(),
            area: s.area(),
        };
        State {
            outputs: self.screens.iter().map(output).collect(),
            icons: self.front_screen().map(Screen::usable),
            scale: self.theme.scale(),
            zoom: self.zoom(),
            wallpaper: config.wallpaper.clone(),
            terminal: config.terminal(),
            focused: self.desk.focused,
            gray: self.fade.on(),
            injected: self.rt.accepts_injected(),
        }
    }

    /// Answers a call of the desktop.
    pub(super) fn desktop_says(&mut self, say: Say) -> Result<Value, RpcError> {
        self.desk.host.is_caller(&self.rt.caller)?;
        let (answer, commands) = match say {
            Say::Ready => {
                let state = self.desktop_state();
                return self.desk.host.asked(state);
            }
            Say::Press { button, at, icon } => {
                let (takes, commands) = self.desktop_pressed(button, at, icon.as_deref());
                (json!(takes), commands)
            }
            Say::Drop { at } => (json!(!self.window_covers(pixel(at))), Vec::new()),
            Say::Open { icon, token } => (Value::Null, self.open_icon(&icon, token)),
            Say::Icons(layout) => {
                (self.desk.layout, self.desk.awaited) = (layout, false);
                (Value::Null, Vec::new())
            }
        };
        self.apply(commands).map_err(RpcError::rejected)?;
        Ok(answer)
    }

    /// A button went down on the desktop: whether the desktop acts on it
    /// too, and what xp does. A click takes the focus from the windows.
    /// The menus are shut by then: xp hears the press itself first.
    /// While xp has had no keys since it joined beside another look, a
    /// click on the wallpaper in a smaller claim of that look does nothing:
    /// the core chose that look for the press (D55), and the keys stay with
    /// it (ti-38).
    pub(super) fn desktop_pressed(
        &mut self,
        button: u32,
        at: [f64; 2],
        icon: Option<&str>,
    ) -> (bool, Vec<Command>) {
        if button == RIGHT_BUTTON {
            return (true, self.desktop_menu(icon, pixel(at)));
        }
        let kept = icon.is_none() && self.joined() && self.claim_of_another_look(at);
        if button != LEFT_BUTTON || kept {
            return (false, Vec::new());
        }
        self.desk.wants_keys = self.node_away();
        (true, self.focus(None))
    }

    /// A button went down on a screen of xp. While the desktop does not
    /// stand yet, as in a face that has just opened, the press meets no
    /// node: the core took the keyboard for xp from the node that had it,
    /// so xp takes it, unless somebody has it. The core tells the press
    /// before it tells that the node let go.
    pub(super) fn pressed_before_the_desktop(&mut self) -> Vec<Command> {
        let no_window = self.focused.is_none() && !self.focus_away() && !self.own_node();
        let takes = self.desk.awaited && no_window && !self.joined();
        self.desk.wants_keys = takes && self.node_away();
        if takes && !self.node_away() {
            self.focus(None)
        } else {
            Vec::new()
        }
    }

    /// The core told which node has the keyboard: when it is none, the
    /// desktop gets the keys that the last press could not give it.
    pub(super) fn keys_for_the_desktop(&mut self, node: Option<&str>) -> Vec<Command> {
        let wanted = std::mem::take(&mut self.desk.wants_keys);
        if wanted && node.is_none() && self.focused.is_none() && !self.focus_away() {
            vec![self.desktop_keys()]
        } else {
            Vec::new()
        }
    }

    /// The menu of an icon, or of the desktop.
    fn desktop_menu(&mut self, icon: Option<&str>, point: [i32; 2]) -> Vec<Command> {
        let Some(item) = icon.and_then(|key| self.icon(key)) else {
            return self.show_menu(context::desktop(), point);
        };
        let kind = match &item.open {
            Open::Folder(_) => context::Target::Folder,
            Open::Computer => context::Target::Computer,
            Open::Trash => context::Target::Trash,
            Open::Run(_) | Open::File(_) => context::Target::File,
        };
        let mut commands = self.focus(None);
        let area = screen::area(self.screens.near(point));
        let menu = self.menu_at(context::item(kind), point, area);
        commands.extend(self.show_context(menu, area));
        self.item = Some(Target::Icon(item.key));
        commands
    }

    /// Shift+F10 or the Menu key while the desktop has the keyboard: the
    /// menu of the selected icon, or of the desktop, with its access keys.
    pub(super) fn desktop_menu_key(&mut self) -> Vec<Command> {
        let middle = || {
            let [x, y, w, h] = screen::usable(self.screens.first());
            [x + w / 2, y + h / 2]
        };
        let (icon, point) = match self.desk.layout.selected.clone() {
            Some((key, at)) => (Some(key), at),
            None => (None, middle()),
        };
        let mut commands = self.desktop_menu(icon.as_deref(), point);
        if let Some((popup, _)) = &mut self.context {
            commands.extend(popup.show_cues(&mut self.theme));
        }
        commands
    }

    fn icon(&mut self, key: &str) -> Option<Item> {
        icons::find(key, &self.settings.value.terminal(), &mut self.icons)
    }

    /// Whether a window that shows lies at a point of the scene.
    fn window_covers(&self, [x, y]: [i32; 2]) -> bool {
        let covers =
            |[wx, wy, ww, wh]: Rect| (wx..wx + ww).contains(&x) && (wy..wy + wh).contains(&y);
        (self.windows.iter())
            .filter(|w| w.desktop == self.desktop && w.shown && !w.minimized)
            .any(|w| covers(w.rect()))
    }

    /// Opens what an icon stands for: a folder in the file manager, a
    /// program or a file with the program of its type.
    pub(super) fn open_icon(&mut self, key: &str, token: Option<String>) -> Vec<Command> {
        let Some(item) = self.icon(key) else {
            return Vec::new();
        };
        let fm = self.settings.value.file_manager.clone();
        let folder = |path: &std::path::Path| chora_kit::shared::open_with(&fm, path);
        let (mut name, mut program) = (None, None);
        let command = match item.open {
            Open::Folder(path) => folder(&path),
            Open::Computer => folder(std::path::Path::new("/")),
            Open::Trash => folder(&icons::trash_to_open()),
            Open::Run(command) => {
                program = Some(item.title);
                command
            }
            Open::File(path) => {
                name = path.file_name().map(|n| n.to_string_lossy().into_owned());
                chora_kit::shared::xdg_open(&path)
            }
        };
        if super::press::opens_missing_manager(&command, &fm) {
            self.no_file_manager_notice();
        } else if let Some(name) = name {
            self.start_named(&command, name, token);
        } else {
            self.start_as(&command, program, token);
        }
        Vec::new()
    }
}

#[cfg(test)]
mod tests;
