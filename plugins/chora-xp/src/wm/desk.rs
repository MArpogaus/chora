//! The desktop, a program of its own (`chora-desk`): what xp tells it, and
//! what xp does when the person acts there. xp keeps the keyboard, the
//! menus and the programs that start; the desktop draws the wallpaper and
//! the icons and knows how they stand.

use std::time::{Duration, Instant};

use chora_desk::{
    icons::{self, Item, Open},
    talk::{self, Layout, Order, Output, Say, State, TOPIC},
};
use chora_kit::{
    clock,
    part::{self, Found, Part},
};
use chora_scene::{Command, ipc::RpcError};
use serde::Serialize;
use serde_json::{Value, json};

use super::{
    BARS, LEFT_BUTTON, NAME, RIGHT_BUTTON, Screen, Target, Wm, context, desktops::visible, screen,
};
use crate::theme::{Rect, Theme, pixel};

/// How long the desktop has to take its nodes away when xp ends.
const GOODBYE: Duration = Duration::from_millis(500);

/// The desktop as xp knows it.
pub(super) struct Desktop {
    /// The program; none in a test of xp alone.
    part: Option<Part>,
    /// The taskbars wait for the desktop, so that both show at once and no
    /// taskbar stands on black.
    pub(super) awaited: bool,
    /// The state that the desktop was told last.
    told: Option<State>,
    /// How its icons stand.
    pub(super) layout: Layout,
    /// The desktop has the focus: no window has it.
    pub(super) focused: bool,
}

impl Default for Desktop {
    fn default() -> Self {
        Self {
            part: None,
            awaited: false,
            told: None,
            layout: Layout::default(),
            focused: true,
        }
    }
}

fn answer(value: impl Serialize) -> Result<Value, RpcError> {
    serde_json::to_value(value).map_err(RpcError::rejected)
}

impl Desktop {
    /// The program with the pictures of a theme. It starts with
    /// [`Wm::watch_desktop`].
    pub(super) fn of(theme: &Theme) -> Self {
        let theme = theme.path("").to_string_lossy().into_owned();
        let args = ["--manager", NAME, "--theme", &theme];
        let mut args: Vec<String> = args.map(String::from).into();
        args.extend(["--family".into(), crate::sheets::FAMILY.into()]);
        let program = part::beside("chora-desk");
        Self {
            part: Some(Part::new(program, args, Instant::now())),
            awaited: true,
            ..Self::default()
        }
    }
}

impl Wm {
    /// Starts the desktop, at first and when it ended.
    pub(super) fn watch_desktop(&mut self) -> Vec<Command> {
        let Some(part) = &mut self.desk.part else {
            return Vec::new();
        };
        match part.watch(Instant::now()) {
            Found::Fine => return Vec::new(),
            Found::Again(why) => crate::log::log_warn!("{why}; it starts again"),
            Found::Lost(why) => crate::log::log_error!("{why}; xp has no desktop"),
        }
        self.show_bars()
    }

    /// The taskbars wait for the desktop no longer.
    fn show_bars(&mut self) -> Vec<Command> {
        let waited = std::mem::take(&mut self.desk.awaited);
        Vec::from_iter(waited.then(|| visible(BARS, true)))
    }

    /// Ends the desktop. With `leave` its nodes go too; else they stay for
    /// the next one, as over a restart of xp.
    pub fn end_desktop(&mut self, leave: bool) {
        let Some(mut part) = self.desk.part.take() else {
            return;
        };
        let told = leave && self.order(&Order::Leave);
        part.end(if told { GOODBYE } else { Duration::ZERO });
    }

    /// Tells the desktop something; whether the core took it.
    pub(super) fn order(&mut self, order: &Order) -> bool {
        let emit = json!({"event": talk::event(NAME), "data": order});
        match self.rt.conn.call::<_, Value>("events.emit", emit) {
            Ok(_) => true,
            Err(err) => {
                crate::log::log_warn!("{}: {err}", talk::event(NAME));
                false
            }
        }
    }

    /// Tells the desktop its state when it changed.
    pub(super) fn tell_desktop(&mut self) {
        if self.desk.told.is_none() {
            return;
        }
        let state = self.desktop_state();
        if self.desk.told.as_ref() != Some(&state)
            && self.order(&Order::Show(Box::new(state.clone())))
        {
            self.desk.told = Some(state);
        }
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
            wallpaper: config.wallpaper.clone(),
            terminal: config.terminal(),
            focused: self.desk.focused,
            gray: self.fade.on(),
            injected: self.rt.accepts_injected(),
        }
    }

    /// Answers a call of the desktop.
    pub(super) fn desktop_says(&mut self, say: Say) -> Result<Value, RpcError> {
        if self.rt.caller != TOPIC {
            let text = format!("only {TOPIC} calls this");
            return Err(RpcError::rejected(text));
        }
        let (answer, commands) = match say {
            Say::Ready => {
                let state = self.desktop_state();
                self.desk.told = Some(state.clone());
                (answer(state)?, Vec::new())
            }
            Say::Press { button, at, icon } => {
                let (takes, commands) = self.desktop_pressed(button, at, icon.as_deref());
                (json!(takes), commands)
            }
            Say::Drop { at } => (json!(!self.window_covers(pixel(at))), Vec::new()),
            Say::Open { icon, token } => (Value::Null, self.open_icon(&icon, token)),
            Say::Icons(layout) => {
                self.desk.layout = layout;
                (Value::Null, self.show_bars())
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
        let mut commands = self.focus(None);
        commands.extend(self.sync_tasks());
        (true, commands)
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
        let menu = context::Menu::new(&self.theme, context::item(kind), point, area, 0);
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
        let mut name = None;
        let command = match item.open {
            Open::Folder(path) => folder(&path),
            Open::Computer => folder(std::path::Path::new("/")),
            Open::Trash => folder(&icons::trash_to_open()),
            Open::Run(command) => command,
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
            self.start_with(&command, token);
        }
        Vec::new()
    }

    /// The gray of the windows and the taskbars, which the desktop shows
    /// on its own nodes at the same time.
    pub(crate) fn fade_frame(&self, now: Instant) -> Vec<Command> {
        let areas: Vec<Rect> = self.screens.iter().map(Screen::area).collect();
        self.fade.frame(&[NAME], &areas, now)
    }

    /// Whether the desktop still fades.
    pub fn fading(&self) -> bool {
        self.fade.runs(clock::now())
    }
}

#[cfg(test)]
mod tests;
