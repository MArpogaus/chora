//! Menus, dialogs and panels: opening, drawing, clicking and closing them, and the taskbar and icons.

use super::dialogs::Tasked;
use super::{
    Action, BARS, Bar, Change, Click, Command, DIALOGS, DateDialog, DisplayDialog, EffectsDialog,
    HIDE_DELAY, HelpDialog, Hit, Instant, Mode, NAME, Outcome, Panel, Path, Rect, Setting, Store,
    TaskbarDialog, Value, Wm, apps, context, desktop_icons, display, help, json, taskbar, volume,
    wallpaper,
};
use crate::window::pixel;

use crate::popup::Volume;
use crate::sound::{self, Sound};
use crate::sound_dialog::{self, SoundDialog};
use crate::start_dialog::{self, StartDialog};
use crate::startmenu::{self, Menu};

use chora_kit::{
    clock,
    launcher::HELPER_PROGRAM,
    notice::{self, Notice, Urgency},
};

/// How far the right edge of the volume popup reaches past the left edge
/// of the speaker: the popup stands left of the helper, which sits at
/// the right edge of the screen above the tray, and does not hide under it.
const POPUP_OVERLAP: i32 = 6;

impl Wm {
    /// Shows a notice of chora-xp, or replaces the one `replaces` names.
    pub(super) fn notice(
        &mut self,
        replaces: Option<u32>,
        summary: &str,
        body: &str,
        expire_ms: i32,
    ) -> Option<u32> {
        let notice = Notice {
            app: NAME,
            icon: "",
            summary,
            body,
            expire_ms,
            urgency: Urgency::Normal,
        };
        notice::show_or_log(&mut self.rt.conn, replaces, &notice)
    }

    /// Dismisses a notice of chora-xp; a server that is gone is logged.
    pub(super) fn dismiss_notice(&mut self, id: u32) {
        if let Err(err) = notice::dismiss(&mut self.rt.conn, id) {
            crate::log::log_info!("notice {id}: {err}");
        }
    }

    /// Tells the user that a program starts or did not open.
    pub(super) fn tell(&mut self, change: &Change) {
        if let Change::Done { note: Some(note) } = change {
            self.dismiss_notice(*note);
        }
        if matches!(change, Change::Done { .. }) {
            return;
        }
        let (summary, body) = change.text();
        let (replaces, expire_ms) = match change {
            Change::Starting { .. } => (None, 0),
            Change::Failed { note, .. } | Change::Fallback { note, .. } => (*note, -1),
            Change::Done { .. } => return,
        };
        let id = self.notice(replaces, &summary, &body, expire_ms);
        if let (Change::Starting { token, .. }, Some(id)) = (change, id) {
            self.launches.noted(token, id);
        }
    }

    pub(super) fn close_menu(&mut self) -> Vec<Command> {
        self.open.shut(super::surfaces::MENU);
        let output = self.menu.output().map(String::from);
        let mut commands = self.menu.close(&mut self.theme);
        if let Some(output) = output {
            commands.push(self.desktop_keys());
            commands.extend(self.start_look(&output));
        }
        commands
    }

    pub(super) fn run(&mut self, action: &Action, output: Option<&str>) -> Vec<Command> {
        match action {
            Action::Run(command) => {
                if super::press::opens_missing_manager(command, &self.settings.value.file_manager) {
                    self.no_file_manager_notice();
                    return Vec::new();
                }
                self.start_program(command);
                Vec::new()
            }
            Action::LogOff => self.open_dialog(Mode::LogOff, output),
            Action::TurnOff => self.open_dialog(Mode::TurnOff, output),
            Action::Set(setting) => self.set(setting, output),
            Action::Help => self.open_help(0),
        }
    }

    /// Raises an open dialog of a kind; `None` if none is open.
    pub(super) fn raise_panel(&mut self, kind: impl Fn(&Panel) -> bool) -> Option<Vec<Command>> {
        let i = self.panels.iter().position(kind)?;
        let panel = self.take_panel(i);
        let id = panel.window_ref().group();
        self.push_panel(panel);
        Some(vec![Command::Move {
            id,
            parent: None,
            index: None,
        }])
    }

    /// The open dialog of a kind on top, as it is now and with the keyboard;
    /// `None` if none is open.
    fn reopen(&mut self, kind: impl Fn(&Panel) -> bool) -> Option<Vec<Command>> {
        let mut commands = self.raise_panel(kind)?;
        commands.extend(self.redraw_panel(self.panels.len() - 1));
        commands.extend(self.keys_to_panel());
        Some(commands)
    }

    /// Opens a new dialog, which gets the keyboard, so that Escape closes
    /// it.
    fn open_panel(&mut self, mut panel: Panel) -> Vec<Command> {
        let page = panel.page(&mut self.theme, &self.clock);
        let mut commands = panel.window().create(&mut self.theme, DIALOGS, page);
        self.push_panel(panel);
        commands.extend(self.keys_to_panel());
        commands
    }

    /// Taskbar and Start Menu Properties in the middle of a work area, or
    /// the open one on top.
    pub(super) fn open_taskbar_dialog(&mut self, area: Rect, tab: usize) -> Vec<Command> {
        for panel in self.panels.iter_mut().filter_map(Panel::taskbar) {
            panel.show_tab(tab);
        }
        self.reopen(|p| matches!(p, Panel::Taskbar(_)))
            .unwrap_or_else(|| {
                let panel = TaskbarDialog::new(self.taskbar, tab, area);
                self.open_panel(Panel::Taskbar(panel))
            })
    }

    /// Help and Support on a topic, in the middle of the work area, or the
    /// open one on top, showing that topic.
    pub(super) fn open_help(&mut self, topic: usize) -> Vec<Command> {
        for panel in &mut self.panels {
            if let Panel::Help(panel) = panel {
                panel.show_topic(topic);
            }
        }
        self.reopen(|p| matches!(p, Panel::Help(_)))
            .unwrap_or_else(|| {
                let rows = help::rows(&self.settings.value.common.bindings, |binding| {
                    self.rt.holds(binding)
                });
                let panel = HelpDialog::new(topic, rows, self.work_area());
                self.open_panel(Panel::Help(panel))
            })
    }

    /// Date and Time Properties in the middle of a work area, or the open
    /// one on top.
    pub(super) fn open_date_dialog(&mut self, area: Rect) -> Vec<Command> {
        self.reopen(|p| matches!(p, Panel::Clock(_)))
            .unwrap_or_else(|| {
                let now = crate::datetime::now().naive_local();
                self.open_panel(Panel::Clock(DateDialog::new(now, area)))
            })
    }

    /// Sounds and Audio Devices Properties in the middle of a work area, or
    /// the open one on top.
    pub(super) fn open_sound_dialog(&mut self, area: Rect) -> Vec<Command> {
        self.reopen(|p| matches!(p, Panel::Sound(_)))
            .unwrap_or_else(|| {
                let choice = sound_dialog::Choice {
                    sounds: self.effects.toggles.sounds,
                    speaker: self.taskbar.speaker,
                };
                let icon = self.icons.find_sized("audio-volume-medium", 32);
                let mut playable = Sound::ALL.to_vec();
                playable.retain(|event| sound::found(*event).is_some());
                let reading = self.volume.unwrap_or(volume::Reading::Failed);
                let panel = SoundDialog::new(choice, reading, (icon, playable), area);
                self.open_panel(Panel::Sound(panel))
            })
    }

    /// A click on Sounds and Audio Devices Properties.
    fn click_sound(&mut self, i: usize, hit: &Hit) -> Vec<Command> {
        let Some(outcome) = self.panels[i].sound().map(|panel| panel.click(hit)) else {
            return Vec::new();
        };
        match outcome {
            sound_dialog::Outcome::Redraw => self.redraw_panel(i),
            sound_dialog::Outcome::Close => self.close_panel(i),
            sound_dialog::Outcome::Volume(change) => {
                self.change_volume(change, false);
                self.redraw_panel(i)
            }
            sound_dialog::Outcome::Play(event) => {
                sound::play(event);
                Vec::new()
            }
            sound_dialog::Outcome::List(rect, entries) => self.open_list(i, rect, entries),
            sound_dialog::Outcome::Apply(choice, close) => {
                let mut commands = if close {
                    self.close_panel(i)
                } else {
                    self.with_panel(Panel::sound, SoundDialog::applied)
                };
                commands.extend(self.take_sounds(choice));
                commands
            }
        }
    }

    /// Takes the sound scheme and the speaker of the taskbar.
    fn take_sounds(&mut self, choice: sound_dialog::Choice) -> Vec<Command> {
        let mut effects = self.settings.value.effects;
        let mut taskbar = self.settings.value.taskbar;
        if (effects.sounds, taskbar.speaker) == (choice.sounds, choice.speaker) {
            return Vec::new();
        }
        effects.sounds = choice.sounds;
        taskbar.speaker = choice.speaker;
        self.change(json!({ "effects": effects, "taskbar": taskbar }))
    }

    /// Display Properties for the output of a work area, or the open one
    /// on top.
    pub(super) fn open_display_dialog(&mut self, area: Rect) -> Vec<Command> {
        if self.has_dialog(Tasked::Display) {
            return self.focus_dialog(Tasked::Display);
        }
        let center = [area[0] + area[2] / 2, area[1] + area[3] / 2];
        let name = self
            .bar_near(center)
            .map(|b| b.output.clone())
            .unwrap_or_default();
        let screen = self
            .outputs()
            .into_iter()
            .find(|o| o.name == name)
            .map_or_else(
                || display::Screen {
                    output: name.clone(),
                    physical: [area[2], area[3]],
                    scale: 100,
                },
                |o| {
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "a rounded physical output size in pixels"
                    )]
                    display::Screen {
                        output: o.name.clone(),
                        physical: o.size.map(|n| (f64::from(n) * o.scale).round() as i32),
                        scale: (o.scale * 100.0).round() as u32,
                    }
                },
            );
        let walls = wallpaper::files(&wallpaper::dirs(&self.theme));
        let art = display::Art {
            picture: self.icons.find_sized("image-x-generic", 16),
            bin: self
                .icons
                .first_sized(&["user-trash-full", "user-trash"], 32),
            walls,
        };
        let style = self.settings.value.wallpaper.resolved(&self.theme);
        let panel = DisplayDialog::new(style, screen, self.display_tab, area, art);
        self.open_panel(Panel::Display(panel))
    }

    /// Changes the open dialog of a kind and shows it again; without one
    /// nothing happens.
    pub(super) fn with_panel<T>(
        &mut self,
        kind: fn(&mut Panel) -> Option<&mut T>,
        change: impl FnOnce(&mut T),
    ) -> Vec<Command> {
        let found = (self.panels.iter_mut().enumerate()).find_map(|(i, p)| Some((i, kind(p)?)));
        let Some((i, panel)) = found else {
            return Vec::new();
        };
        change(panel);
        self.redraw_panel(i)
    }

    /// A click on Display Properties or its Effects.
    pub(super) fn click_display(&mut self, i: usize, hit: &Hit) -> Vec<Command> {
        let click = match &mut self.panels[i] {
            Panel::Effects(panel) => {
                match panel.click(hit) {
                    display::Effects::Redraw => return self.redraw_panel(i),
                    display::Effects::Take(mut toggles, dark) => {
                        toggles.sounds = self.effects.toggles.sounds;
                        let mut commands = self.close_panel(i);
                        commands.extend(self.change(json!({ "effects": toggles })));
                        self.take_dark(dark);
                        return commands;
                    }
                    display::Effects::Close => {}
                }
                return self.close_panel(i);
            }
            Panel::Display(panel) => panel.click(hit),
            _ => return Vec::new(),
        };
        match click {
            display::Click::Redraw => self.redraw_panel(i),
            display::Click::Close => self.close_panel(i),
            display::Click::Apply {
                style,
                scale,
                close,
            } => {
                let output = match &self.panels[i] {
                    Panel::Display(panel) => panel.output().to_string(),
                    _ => String::new(),
                };
                let mut commands = if close {
                    self.close_panel(i)
                } else {
                    self.redraw_panel(i)
                };
                if style != self.settings.value.wallpaper.resolved(&self.theme) {
                    commands.extend(self.change(json!({ "wallpaper": style })));
                }
                let current = self
                    .outputs()
                    .into_iter()
                    .find(|o| o.name == output)
                    .map(|o| o.scale);
                if current.is_some_and(|c| (c * 100.0 - f64::from(scale)).abs() >= 0.5) {
                    commands.extend(self.set(&Setting::Scale(scale), Some(&output)));
                }
                commands
            }
            display::Click::List(rect, entries) => self.open_list(i, rect, entries),
            display::Click::Effects => self.open_effects(),
        }
    }

    /// A drop-down list of a dialog below a rectangle of its client area.
    pub(super) fn open_list(
        &mut self,
        i: usize,
        [x, y, width, height]: Rect,
        entries: Vec<context::Entry>,
    ) -> Vec<Command> {
        let [left, top] = self.panels[i].window_ref().client();
        let point = [left + x, top + y + height];
        let area = taskbar::area(self.bar_near(point));
        let menu = context::Menu::list(&self.theme, entries, point, area, width);
        self.show_context(menu, area)
    }

    /// Effects of Appearance, or the open one on top.
    pub(super) fn open_effects(&mut self) -> Vec<Command> {
        self.reopen(|p| matches!(p, Panel::Effects(_)))
            .unwrap_or_else(|| {
                let dark = chora_kit::system::load().appearance.dark.unwrap_or(false);
                let panel = EffectsDialog::new(self.effects.toggles, dark, self.work_area());
                self.open_panel(Panel::Effects(panel))
            })
    }

    /// Customize Start Menu, or the open one on top.
    fn open_customize(&mut self) -> Vec<Command> {
        self.reopen(|p| matches!(p, Panel::Start(_)))
            .unwrap_or_else(|| {
                let settings = self.settings.value.start_menu.clone();
                let sample = self.icons.program("utilities-terminal");
                let panel = StartDialog::new(settings, sample, self.work_area());
                self.open_panel(Panel::Start(panel))
            })
    }

    /// Takes dark mode from Effects: the one setting of the system that
    /// every look follows (the helper, the notices and the apps; Luna
    /// stays). Nothing happens when it is the value already.
    fn take_dark(&mut self, dark: bool) {
        if chora_kit::system::load().appearance.dark == Some(dark) {
            return;
        }
        match chora_kit::system::set("appearance.dark", json!(dark)) {
            Ok(value) => self.tell_setting(&value),
            Err(err) => {
                self.notice(None, "Effects", &err, -1);
            }
        }
    }

    /// Tells the looks that dark mode changed.
    fn tell_setting(&mut self, value: &Value) {
        let emit = chora_kit::system::changed_event("appearance.dark", value);
        if let Err(err) = self.rt.conn.call::<_, Value>("events.emit", emit) {
            crate::log::log_warn!("xp.dark: {err}");
        }
    }

    /// Closes a dialog. Display Properties keeps its tab for the next
    /// time. If it had the keyboard, the next dialog gets it, or else the
    /// topmost window of the desktop, as in XP.
    pub(super) fn close_panel(&mut self, i: usize) -> Vec<Command> {
        let panel = self.take_panel(i);
        if let Panel::Display(display) = &panel {
            self.display_tab = display.tab;
        }
        let mut commands = vec![panel.window_ref().remove()];
        if self.panel_active() {
            commands.extend(self.keys_to_panel());
        } else if self.focused.is_none() {
            let top = self.topmost_except("");
            commands.extend(self.focus(top.as_deref()));
        }
        commands.extend(self.sync_tasks());
        commands
    }

    /// Changes settings as `settings.set` does: checks them, applies them
    /// and saves the file. A change that cannot be saved stays applied,
    /// with a warning.
    pub(super) fn change(&mut self, changes: Value) -> Vec<Command> {
        if let Err(err) = self.settings.set(changes) {
            chora_kit::runtime::report(crate::wm::NAME, &err);
            return Vec::new();
        }
        let commands = self.configure();
        if let Err(err) = self.settings.save() {
            crate::log::log_error!("the change applies but is not saved: {err}");
        }
        commands
    }

    /// Applies the settings: draws the wallpaper, the taskbar and the
    /// menu again.
    pub(super) fn configure(&mut self) -> Vec<Command> {
        let config = self.settings.value.clone();
        let mut commands: Vec<Command> = self
            .outputs()
            .iter()
            .map(|o| wallpaper::update(&mut self.theme, &config.wallpaper, o))
            .collect();
        commands.extend(self.set_taskbar(config.taskbar));
        self.effects.set_toggles(config.effects);
        self.desk.terminal.clone_from(&config.terminal);
        self.notepad = apps::system_editors(config.editor.as_deref());
        commands.extend(self.close_menu());
        commands.extend(self.build_menu(self.work_area()));
        commands
    }

    /// Makes the start menu again with the programs that fit above the
    /// taskbar of a work area.
    fn build_menu(&mut self, area: Rect) -> Vec<Command> {
        let config = self.settings.value.clone();
        let apps = apps::load(&config.terminal, config.editor.as_deref());
        let menu = Menu::new(&config, apps, &self.theme, &mut self.icons, area[3]);
        self.menu.replace(menu, &mut self.theme)
    }

    /// Makes the start menu again when a work area has room for another
    /// number of programs.
    pub(super) fn fit_menu(&mut self, area: Rect) -> Vec<Command> {
        let count = startmenu::room(&self.settings.value.start_menu, area[3]);
        if count == self.menu.count() {
            return Vec::new();
        }
        self.build_menu(area)
    }

    /// A click on the speaker of a taskbar opens the volume popup above
    /// it, and a click on the clock opens Date and Time (XP opens it on a double
    /// click; the second click of one raises the open dialog).
    pub(super) fn press_tray(&mut self, position: [f64; 2]) -> Vec<Command> {
        let [x, y] = pixel(position);
        let on = |[cx, cy, cw, ch]: Rect| (cx..cx + cw).contains(&x) && (cy..cy + ch).contains(&y);
        let speaker = |b: &Bar| b.speaker_rect().filter(|rect| on(*rect));
        let found = self.bars.iter().find_map(|b| Some((b, speaker(b)?)));
        if let Some((bar, [sx, sy, ..])) = found {
            let (area, usable) = (bar.area(), bar.usable());
            let Some(reading) = self.volume else {
                self.speaker_waits = Some(position);
                return Vec::new();
            };
            if let volume::Reading::Level(level) = reading {
                let corner = [sx + POPUP_OVERLAP, usable[1] + usable[3]];
                return self.show_context(Volume::new(level, corner, area), usable);
            }
            let rows = context::no_volume(reading);
            let menu = context::Menu::new(&self.theme, rows, [sx, sy], area, 0);
            return self.show_context(menu, usable);
        }
        let Some(bar) = self.bars.iter().find(|b| b.clock_rect().is_some_and(on)) else {
            return Vec::new();
        };
        let area = bar.usable();
        self.open_date_dialog(area)
    }

    /// The release of the button after a press on a dialog: a click on a
    /// control or on the close button.
    pub(super) fn release_panel(&mut self, position: [f64; 2]) -> Vec<Command> {
        let mut commands = Vec::new();
        let mut hit = None;
        for (i, panel) in self.panels.iter_mut().enumerate() {
            let (more, h) = panel.window().release(&mut self.theme, position);
            commands.extend(more);
            if let Some(h) = h {
                hit = Some((i, h));
            }
        }
        if let Some((i, hit)) = hit {
            commands.extend(self.click_panel(i, &hit));
        }
        commands
    }

    /// A click on a control of a dialog, by the pointer or the keyboard.
    pub(super) fn click_panel(&mut self, i: usize, hit: &Hit) -> Vec<Command> {
        let mut commands = Vec::new();
        if matches!(self.panels[i], Panel::Display(_) | Panel::Effects(_)) {
            return self.click_display(i, hit);
        }
        if matches!(self.panels[i], Panel::Sound(_)) {
            return self.click_sound(i, hit);
        }
        if let Panel::Help(panel) = &mut self.panels[i] {
            match panel.click(hit) {
                help::Click::Redraw => commands.extend(self.redraw_panel(i)),
                help::Click::Close => commands.extend(self.close_panel(i)),
                help::Click::Helper => {
                    commands.extend(self.close_panel(i));
                    self.start_program(HELPER_PROGRAM);
                }
            }
            return commands;
        }
        let outcome = match (&mut self.panels[i], hit) {
            (Panel::Start(panel), hit) => match panel.click(hit) {
                start_dialog::Outcome::Redraw => Outcome::Redraw,
                start_dialog::Outcome::Close => Outcome::Close,
                start_dialog::Outcome::Take(settings) => {
                    commands.extend(self.close_panel(i));
                    commands.extend(self.change(json!({ "start_menu": settings })));
                    return commands;
                }
            },
            (_, Hit::Close)
            | (Panel::Display(_) | Panel::Effects(_) | Panel::Sound(_) | Panel::Help(_), _) => {
                Outcome::Close
            }
            (Panel::Taskbar(panel), hit) => panel.click(hit),
            (Panel::Clock(panel), hit) => match panel.click(hit) {
                Click::Redraw => Outcome::Redraw,
                Click::Close => Outcome::Close,
                Click::Months(rect, entries) => {
                    commands.extend(self.open_list(i, rect, entries));
                    return commands;
                }
            },
        };
        match outcome {
            Outcome::Redraw => commands.extend(self.redraw_panel(i)),
            Outcome::Close => commands.extend(self.close_panel(i)),
            Outcome::Customize => commands.extend(self.open_customize()),
            Outcome::Apply(settings, close) => {
                if close {
                    commands.extend(self.close_panel(i));
                }
                commands.extend(self.change(json!({ "taskbar": settings })));
            }
        }
        commands
    }

    /// The wheel over a node: the table of keys of Help and Support
    /// scrolls.
    pub(super) fn scrolled(&mut self, node: &str, dy: f64) -> Vec<Command> {
        let Some(i) = self.panels.iter().position(|p| p.window_ref().owns(node)) else {
            return Vec::new();
        };
        let moved = match &mut self.panels[i] {
            Panel::Help(panel) => panel.wheel(dy),
            _ => false,
        };
        if moved {
            self.redraw_panel(i)
        } else {
            Vec::new()
        }
    }

    /// Shows the page of a dialog again.
    pub(super) fn redraw_panel(&mut self, i: usize) -> Vec<Command> {
        let page = self.panels[i].page(&mut self.theme, &self.clock);
        self.panels[i].window().show(&mut self.theme, page)
    }

    /// Takes the settings of the taskbar: every taskbar shows or hides
    /// its clock and hides itself or not, the maximized windows fill the
    /// new work area, and the taskbars stay above the windows or not.
    pub(super) fn set_taskbar(&mut self, settings: taskbar::Settings) -> Vec<Command> {
        let old = std::mem::replace(&mut self.taskbar, settings);
        let mut commands = Vec::new();
        for i in 0..self.bars.len() {
            let before = self.bars[i].usable();
            self.bars[i].configure(settings);
            let icons = self.icons();
            commands.extend(self.bars[i].tray(&mut self.theme, &self.clock, icons));
            commands.extend(self.refit(before, self.bars[i].usable()));
        }
        if old.on_top != settings.on_top {
            let index = if settings.on_top { 3 } else { 2 };
            commands.push(Command::Move {
                id: BARS.into(),
                parent: Some(NAME.into()),
                index: Some(index),
            });
        }
        self.reserve_bars();
        commands.extend(self.pagers());
        commands.extend(self.sync_tasks());
        commands.extend(self.refresh_icons());
        for i in 0..self.panels.len() {
            if let Some(panel) = self.panels[i].taskbar() {
                panel.changed(settings);
                commands.extend(self.redraw_panel(i));
            }
        }
        commands
    }

    /// The maximized windows of an old work area fill the new one.
    pub(super) fn refit(&mut self, old: Rect, area: Rect) -> Vec<Command> {
        let mut commands = Vec::new();
        if old == area {
            return commands;
        }
        for w in self
            .windows
            .iter_mut()
            .filter(|w| w.maximized() && w.pos == [old[0], old[1]])
        {
            w.maximize(area);
            let active = self.focused.as_deref() == Some(w.surface.as_str());
            commands.push(w.configure(active));
            commands.extend(w.style(&mut self.theme, active));
        }
        commands
    }

    /// A taskbar that hides itself comes back while the pointer is on it,
    /// and slides away a moment after the pointer left it.
    pub(super) fn auto_hide(&mut self) -> Vec<Command> {
        if !self.taskbar.auto_hide {
            return Vec::new();
        }
        let hover = self.hover.clone().unwrap_or_default();
        let on = self.bars.iter().position(|b| b.owns(&hover));
        if let Some(i) = on {
            self.bars[i].hide(false);
            self.hide_at = None;
        } else if self.hide_at.is_none() {
            self.hide_at = Some(clock::now() + HIDE_DELAY);
        }
        Vec::new()
    }

    /// The slides of the taskbars, in a frame of the effects. A taskbar
    /// stays while its start menu or a context menu is open.
    pub(crate) fn slide_frame(&mut self, now: Instant, dt: f64) -> Vec<Command> {
        if self.hide_at.is_some_and(|at| now >= at) {
            if self.menu.is_open() || self.context.is_some() {
                self.hide_at = Some(now + HIDE_DELAY);
            } else {
                self.hide_at = None;
                let hover = self.hover.clone().unwrap_or_default();
                for bar in self.bars.iter_mut().filter(|b| !b.owns(&hover)) {
                    bar.hide(true);
                }
            }
        }
        self.bars
            .iter_mut()
            .filter_map(|b| b.slide(dt.min(0.05)))
            .collect()
    }

    /// Whether a taskbar slides or waits to.
    pub(crate) fn sliding(&self) -> bool {
        self.hide_at.is_some() || self.bars.iter().any(Bar::sliding)
    }

    /// Looks at the Desktop folder and the trash, and shows the icons on
    /// the work area of the face at the front of a hosted cube, else of
    /// the first output.
    pub(super) fn refresh_icons(&mut self) -> Vec<Command> {
        let Some(area) = self.front_bar().map(Bar::usable) else {
            return Vec::new();
        };
        self.desk.refresh(&mut self.theme, &mut self.icons, area)
    }

    /// A click on the desktop takes the focus from the windows and the
    /// selection from the icons; a drag draws the selection rectangle.
    /// While xp has had no keys since it joined beside another look, a
    /// click on the wallpaper in a smaller claim of that look does nothing:
    /// the core chose that look for the press (D55), and the keys stay
    /// with it (ti-38).
    pub(super) fn press_wallpaper(&mut self, position: [f64; 2]) -> Vec<Command> {
        if self.joined() && self.claim_of_another_look(position) {
            return Vec::new();
        }
        let mut commands = self.focus(None);
        commands.extend(self.sync_tasks());
        commands.extend(
            self.desk
                .press_empty(&mut self.theme, &mut self.icons, position),
        );
        commands
    }

    /// A click on an icon gives the desktop the focus and selects the
    /// icon; a double click opens it.
    pub(super) fn press_icon(&mut self, node: &str, position: [f64; 2]) -> Vec<Command> {
        let mut commands = self.focus(None);
        commands.extend(self.sync_tasks());
        let (more, open) = self
            .desk
            .press(&mut self.theme, &mut self.icons, node, position);
        commands.extend(more);
        if let Some(open) = open {
            commands.extend(self.open_icon(open));
        }
        commands
    }

    /// Opens what an icon stands for: a folder in the file manager, a
    /// program or a file with the program of its type.
    pub(super) fn open_icon(&mut self, open: desktop_icons::Open) -> Vec<Command> {
        let fm = &self.settings.value.file_manager;
        let mut name = None;
        let command = match open {
            desktop_icons::Open::Folder(path) => desktop_icons::open_with(fm, &path),
            desktop_icons::Open::Computer => desktop_icons::open_with(fm, Path::new("/")),
            desktop_icons::Open::Trash => {
                desktop_icons::open_with(fm, &desktop_icons::trash_to_open())
            }
            desktop_icons::Open::Run(command) => command,
            desktop_icons::Open::File(path) => {
                name = path.file_name().map(|n| n.to_string_lossy().into_owned());
                desktop_icons::xdg_open(&path)
            }
        };
        if super::press::opens_missing_manager(&command, &self.settings.value.file_manager) {
            self.no_file_manager_notice();
            return Vec::new();
        }
        match name {
            Some(name) => self.start_named(&command, name),
            None => self.start_program(&command),
        }
        Vec::new()
    }
}

#[cfg(test)]
mod tests;
