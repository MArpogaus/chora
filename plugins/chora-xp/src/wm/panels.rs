//! Menus, dialogs and panels: opening, drawing, clicking and closing them, and the taskbar and icons.

use super::dialogs::Tasked;
use super::{
    Action, BARS, Bar, Change, Choices, Command, DIALOGS, DateDialog, DisplayDialog, EffectsDialog,
    HIDE_DELAY, HelpDialog, Hit, Instant, Mode, NAME, Panel, Path, Rect, Screen, Setting, Store,
    TaskbarDialog, Value, Wm, apps, context, desktop_icons, display, help, json, screen, taskbar,
    volume, wallpaper,
};
use crate::defaults::DefaultsDialog;
use crate::dialog::Click;
use crate::taskbar_dialog;
use crate::theme::pixel;

use crate::popup::Volume;
use crate::sound::{self, Sound};
use crate::sound_dialog::{self, SoundDialog};
use crate::start_dialog::StartDialog;
use crate::startmenu::{self, Menu};

use chora_kit::{
    clock,
    launcher::HELPER_PROGRAM,
    notice::{self, Notice, Urgency},
    rows::Terminals,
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

    /// The desktop of a screen with the start menu open, as a small one of
    /// 900 by 540 pixels.
    fn desktop_with_menu(&self, screen: [i32; 2]) -> crate::theme::Picture {
        let size = [900, 540];
        let menu = self.menu.picture(&self.theme);
        let top = size[1] - taskbar::HEIGHT - menu.size[1];
        let style = &self.settings.value.wallpaper;
        let desktop = wallpaper::picture(&self.theme, style, screen, size);
        taskbar::preview(&self.theme, desktop, &[], [false, true], None).layers_of(menu, [0, top])
    }

    /// Taskbar and Start Menu Properties in the middle of a work area, or
    /// the open one on top.
    pub(super) fn open_taskbar_dialog(&mut self, area: Rect, tab: usize) -> Vec<Command> {
        for panel in self.panels.iter_mut().filter_map(Panel::taskbar) {
            panel.show_tab(tab);
        }
        self.reopen(|p| matches!(p, Panel::Taskbar(_)))
            .unwrap_or_else(|| {
                let desktop = self.desktop_with_menu([area[2], area[3]]);
                let panel = TaskbarDialog::new(self.taskbar, tab, area, desktop);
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
                let mut dialog = DateDialog::new(now, area);
                dialog.hours = self.settings.value.common.system.clock.clone();
                self.open_panel(Panel::Clock(dialog))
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

    /// What Sounds and Audio Devices Properties asks for.
    fn sound_asks(&mut self, i: usize, ask: sound_dialog::Ask) -> Vec<Command> {
        match ask {
            sound_dialog::Ask::Volume(change) => {
                self.change_volume(change, false);
                self.redraw_panel(i)
            }
            sound_dialog::Ask::Play(event) => {
                sound::play(event);
                Vec::new()
            }
            sound_dialog::Ask::Apply(choice, close) => {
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
            .screens
            .near(center)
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

    /// What Display Properties asks for: its Effects, or the background and
    /// the scale of its output.
    fn display_asks(&mut self, i: usize, ask: display::Ask) -> Vec<Command> {
        let display::Ask::Apply {
            output,
            style,
            scale,
            close,
        } = ask
        else {
            return self.open_effects();
        };
        let mut commands = if close {
            self.close_panel(i)
        } else {
            self.redraw_panel(i)
        };
        if style != self.settings.value.wallpaper.resolved(&self.theme) {
            commands.extend(self.change(json!({ "wallpaper": style })));
        }
        let current = (self.outputs().into_iter())
            .find(|o| o.name == output)
            .map(|o| o.scale);
        if current.is_some_and(|c| (c * 100.0 - f64::from(scale)).abs() >= 0.5) {
            commands.extend(self.set(&Setting::Scale(scale), Some(&output)));
        }
        commands
    }

    /// Takes the choices of Effects, and closes it: the effects are the
    /// own ones of xp, motion and dark mode settings of every look.
    fn take_effects(&mut self, i: usize, mut choices: Choices) -> Vec<Command> {
        choices.toggles.sounds = self.effects.toggles.sounds;
        let mut commands = self.close_panel(i);
        commands.extend(self.change(json!({ "effects": choices.toggles })));
        let held = self.effect_choices();
        if choices.motion != held.motion {
            self.take_shared("effects.motion", json!(choices.motion));
        }
        if choices.dark != held.dark {
            self.take_shared("appearance.dark", json!(choices.dark));
        }
        commands
    }

    /// What Effects shows: the effects of xp and the settings of every look.
    fn effect_choices(&self) -> Choices {
        let system = &self.settings.value.common.system;
        Choices {
            toggles: self.effects.toggles,
            motion: system.effects.moves(),
            dark: system.appearance.dark.unwrap_or(false),
        }
    }

    /// Changes a setting that every look follows, xp as well.
    fn take_shared(&mut self, key: &'static str, value: Value) {
        let file = self.settings.file().to_owned();
        let change = chora_kit::rows::Change::Setting(key, value);
        if let Err(err) = change.apply(&file, &mut self.rt.conn, &self.mixer) {
            self.notice(None, "Control Panel", &err, -1);
        }
    }

    /// What Taskbar and Start Menu Properties asks for.
    fn taskbar_asks(&mut self, i: usize, ask: taskbar_dialog::Ask) -> Vec<Command> {
        let taskbar_dialog::Ask::Apply(settings, close) = ask else {
            return self.open_customize();
        };
        let mut commands = Vec::new();
        if close {
            commands.extend(self.close_panel(i));
        }
        commands.extend(self.change(json!({ "taskbar": settings })));
        commands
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
        let area = screen::area(self.screens.near(point));
        let menu = context::Menu::list(&self.theme, entries, point, area, width);
        self.show_context(menu, area)
    }

    /// Effects of Appearance, or the open one on top.
    pub(super) fn open_effects(&mut self) -> Vec<Command> {
        self.reopen(|p| matches!(p, Panel::Effects(_)))
            .unwrap_or_else(|| {
                let panel = EffectsDialog::new(self.effect_choices(), self.work_area());
                self.open_panel(Panel::Effects(panel))
            })
    }

    /// Set Program Access and Defaults, or the open one on top.
    pub(super) fn open_defaults(&mut self, area: Rect) -> Vec<Command> {
        self.reopen(|p| matches!(p, Panel::Defaults(_)))
            .unwrap_or_else(|| {
                let terminals = Terminals::of(&self.settings.value.terminal());
                self.open_panel(Panel::Defaults(DefaultsDialog::new(terminals, area)))
            })
    }

    /// Takes the chosen terminal for every look, if it is another one, and
    /// closes the dialog.
    fn take_defaults(&mut self, i: usize, program: &str) -> Vec<Command> {
        if Terminals::of(&self.settings.value.terminal()).program != program {
            self.take_shared("programs.terminal", json!(program));
        }
        self.close_panel(i)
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
        (self.effects).set_toggles(config.effects, config.common.system.effects);
        self.desk.terminal = config.terminal();
        self.notepad = apps::system_editors(config.editor.as_deref());
        for panel in &mut self.panels {
            if let Panel::Clock(dialog) = panel {
                dialog.hours.clone_from(&config.common.system.clock);
            }
        }
        commands.extend(self.close_menu());
        commands.extend(self.build_menu(self.work_area()));
        commands
    }

    /// Makes the start menu again with the programs that fit above the
    /// taskbar of a work area.
    fn build_menu(&mut self, area: Rect) -> Vec<Command> {
        let config = self.settings.value.clone();
        let apps = apps::load(&config.terminal(), config.editor.as_deref());
        let menu = Menu::new(&config.start(), apps, &self.theme, &mut self.icons, area[3]);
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
            let screen = self.screens.named(&bar.output);
            let (area, usable) = (screen::area(screen), screen::usable(screen));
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
        let area = screen::usable(self.screens.named(&bar.output));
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
        match &mut self.panels[i] {
            Panel::Taskbar(panel) => {
                let click = panel.click(hit);
                self.clicked(i, click, |wm, ask| wm.taskbar_asks(i, ask))
            }
            Panel::Clock(panel) => {
                let click = panel.click(hit);
                self.clicked(i, click, |_, never| match never {})
            }
            Panel::Display(panel) => {
                let click = panel.click(hit);
                self.clicked(i, click, |wm, ask| wm.display_asks(i, ask))
            }
            Panel::Effects(panel) => {
                let click = panel.click(hit);
                self.clicked(i, click, |wm, to| wm.take_effects(i, to))
            }
            Panel::Start(panel) => {
                let click = panel.click(hit);
                self.clicked(i, click, |wm, settings| {
                    let mut commands = wm.close_panel(i);
                    commands.extend(wm.change(json!({ "start_menu": settings })));
                    commands
                })
            }
            Panel::Sound(panel) => {
                let click = panel.click(hit);
                self.clicked(i, click, |wm, ask| wm.sound_asks(i, ask))
            }
            Panel::Defaults(panel) => {
                let click = panel.click(hit);
                self.clicked(i, click, |wm, program| wm.take_defaults(i, &program))
            }
            Panel::Help(panel) => {
                let click = panel.click(hit);
                self.clicked(i, click, |wm, ()| {
                    let commands = wm.close_panel(i);
                    wm.start_program(HELPER_PROGRAM);
                    commands
                })
            }
        }
    }

    /// Does what a click on a dialog asks: the same in every dialog, but
    /// for its `own`.
    fn clicked<T>(
        &mut self,
        i: usize,
        click: Click<T>,
        own: impl FnOnce(&mut Self, T) -> Vec<Command>,
    ) -> Vec<Command> {
        match click {
            Click::Redraw => self.redraw_panel(i),
            Click::Close => self.close_panel(i),
            Click::List(rect, entries) => self.open_list(i, rect, entries),
            Click::Own(ask) => own(self, ask),
        }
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

    /// The windows of the output of a taskbar go where it leaves room.
    fn take_edge(&mut self, bar: usize) -> Vec<Command> {
        let (output, edge) = (self.bars[bar].output.clone(), self.bars[bar].edge());
        let Some(screen) = self.screens.named_mut(&output) else {
            return Vec::new();
        };
        let before = screen.usable();
        screen.set_bottom(edge);
        let after = screen.usable();
        self.refit(before, after)
    }

    /// Takes the settings of the taskbar: every taskbar shows or hides
    /// its clock and hides itself or not, the maximized windows fill the
    /// new work area, and the taskbars stay above the windows or not.
    pub(super) fn set_taskbar(&mut self, settings: taskbar::Settings) -> Vec<Command> {
        let old = std::mem::replace(&mut self.taskbar, settings);
        let mut commands = Vec::new();
        for i in 0..self.bars.len() {
            self.bars[i].configure(settings);
            let icons = self.icons();
            commands.extend(self.bars[i].tray(&mut self.theme, &self.clock, icons));
            commands.extend(self.take_edge(i));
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
            self.reserve_bars();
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
                self.reserve_bars();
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
        let Some(area) = self.front_screen().map(Screen::usable) else {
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
            desktop_icons::Open::Folder(path) => chora_kit::shared::open_with(fm, &path),
            desktop_icons::Open::Computer => chora_kit::shared::open_with(fm, Path::new("/")),
            desktop_icons::Open::Trash => {
                chora_kit::shared::open_with(fm, &desktop_icons::trash_to_open())
            }
            desktop_icons::Open::Run(command) => command,
            desktop_icons::Open::File(path) => {
                name = path.file_name().map(|n| n.to_string_lossy().into_owned());
                chora_kit::shared::xdg_open(&path)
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
