//! Menus, dialogs and panels: opening, drawing, clicking and closing them, and the taskbar and icons.

use super::dialogs::Tasked;
use super::{
    Action, Bar, Change, Choices, Command, DateDialog, DisplayDialog, EffectsDialog, HelpDialog,
    Hit, Mode, NAME, Panel, Rect, Setting, Store, TaskbarDialog, Value, Wm, apps, context, display,
    help, json, screen, taskbar, volume, wallpaper,
};
use crate::defaults::DefaultsDialog;
use crate::dialog::Click;
use crate::taskbar_dialog;
use crate::theme::pixel;

use crate::popup::Volume;
use crate::sound::{self, Sound};
use crate::sound_dialog::{self, SoundDialog};
use crate::start_dialog::StartDialog;
use crate::startmenu::Menu;

use chora_kit::{
    launcher::HELPER_PROGRAM,
    notice::{self, Notice, Urgency},
    rows::Terminals,
    words::{Language, Word, say},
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

    /// Does what an entry of the start menu says; its program gets the token.
    pub(super) fn run(
        &mut self,
        action: &Action,
        token: Option<String>,
        output: Option<&str>,
    ) -> Vec<Command> {
        self.run_named(action, None, token, output)
    }

    /// The same for an entry with the name of its program.
    pub(super) fn run_named(
        &mut self,
        action: &Action,
        name: Option<String>,
        token: Option<String>,
        output: Option<&str>,
    ) -> Vec<Command> {
        match action {
            Action::Run(command) => {
                if super::press::opens_missing_manager(command, &self.settings.value.file_manager) {
                    self.no_file_manager_notice();
                    return Vec::new();
                }
                self.start_as(command, name, token);
                Vec::new()
            }
            Action::LogOff => self.open_dialog(Mode::LogOff, output),
            Action::TurnOff => self.open_dialog(Mode::TurnOff, output),
            Action::Set(setting) => self.set(setting, output),
            Action::Help => self.open_help(0, output),
        }
    }

    /// Raises an open dialog of a kind on the desktop that shows; `None` if
    /// none is open.
    pub(super) fn raise_panel(&mut self, kind: impl Fn(&Panel) -> bool) -> Option<Vec<Command>> {
        let mut commands = self.fetch_panel(&kind);
        let i = self.panels.iter().position(kind)?;
        let panel = self.take_panel(i);
        let id = panel.window_ref().group();
        self.push_panel(panel);
        commands.push(Command::Move {
            id,
            parent: Some(self.here()),
            index: None,
        });
        Some(commands)
    }

    /// The open dialog of a kind on top, as it is now and with the keyboard;
    /// `None` if none is open.
    pub(super) fn reopen(&mut self, kind: impl Fn(&Panel) -> bool) -> Option<Vec<Command>> {
        let mut commands = self.raise_panel(kind)?;
        commands.extend(self.redraw_panel(self.panels.len() - 1));
        commands.extend(self.keys_to_panel());
        Some(commands)
    }

    /// Opens a new dialog, which gets the keyboard, so that Escape closes
    /// it.
    pub(super) fn open_panel(&mut self, mut panel: Panel) -> Vec<Command> {
        let page = panel.page(&mut self.theme, &self.clock);
        let frame = panel.window_ref().frame();
        let area = screen::usable(self.screens.at(frame));
        panel.window().open_at(self.zoom(), area);
        let desk = self.here();
        let mut commands = panel.window().create(&mut self.theme, &desk, page);
        self.push_panel(panel);
        commands.extend(self.keys_to_panel());
        commands
    }

    /// The desktop of a screen with the start menu open, as a small one of
    /// 900 by 540 pixels.
    fn desktop_with_menu(&mut self, screen: [i32; 2]) -> crate::theme::Picture {
        let size = [900, 540];
        let start = self.settings.value.start();
        let apps = apps::load(&start.terminal, start.editor.as_deref());
        let menu = Menu::new(&start, apps, &self.theme, &mut self.icons, screen[1]);
        let menu = menu.picture(&self.theme);
        let top = size[1] - taskbar::HEIGHT - menu.size[1];
        let style = &self.settings.value.wallpaper;
        let desktop = wallpaper::picture(&self.theme, style, screen, size);
        taskbar::preview(&self.theme, desktop, &[], [false, true], None).layers_of(menu, [0, top])
    }

    /// Taskbar and Start Menu Properties in the middle of a work area, or
    /// the open one on top.
    pub(super) fn open_taskbar_dialog(&mut self, area: Rect, tab: usize) -> Vec<Command> {
        let is_open = |p: &Panel| matches!(p, Panel::Taskbar(_));
        self.fetch_panel(is_open);
        for panel in self.panels.iter_mut().filter_map(Panel::taskbar) {
            panel.show_tab(tab);
        }
        self.reopen(is_open).unwrap_or_else(|| {
            let desktop = self.desktop_with_menu([area[2], area[3]]);
            let panel = TaskbarDialog::new(self.taskbar, tab, area, desktop);
            self.open_panel(Panel::Taskbar(panel))
        })
    }

    /// The output that the person works on, for what a key opens.
    fn output_in_use(&mut self) -> Option<String> {
        let first = self.rt.outputs_in_use_first().ok()?.into_iter().next();
        first.map(|output| output.name)
    }

    /// Help and Support on a topic, in the middle of the work area of an
    /// output, without one of the one in use, or the open one on top,
    /// showing that topic.
    pub(super) fn open_help(&mut self, topic: usize, output: Option<&str>) -> Vec<Command> {
        let is_open = |p: &Panel| matches!(p, Panel::Help(_));
        self.fetch_panel(is_open);
        for panel in &mut self.panels {
            if let Panel::Help(panel) = panel {
                panel.show_topic(topic);
            }
        }
        self.reopen(is_open).unwrap_or_else(|| {
            let rows = help::rows(&self.settings.value.common.bindings, |binding| {
                self.rt.holds(binding)
            });
            let output = output.map(String::from).or_else(|| self.output_in_use());
            let [x, y, w, h] = screen::usable(self.screens.on(output.as_deref()));
            let [w, h] = Self::unit([w, h], self.zoom());
            let panel = HelpDialog::new(topic, rows, [x, y, w, h]);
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
                let reading = self.volume.unwrap_or(volume::Reading::NoAnswer);
                let mut panel = SoundDialog::new(choice, reading, (icon, playable), area);
                panel.listens(self.helper.hears());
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
            sound_dialog::Ask::Listen(on) => {
                if let Err(err) = chora_kit::rows::hear(&mut self.rt.conn, on) {
                    crate::log::log_warn!("the microphone of the helper: {err}");
                }
                self.redraw_panel(i)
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

    /// Shows in the open dialog whether the helper listens, which its own
    /// box, the microphone key or the mark of the helper may have changed.
    pub(super) fn show_microphone(&mut self) -> Vec<Command> {
        let hears = self.helper.hears();
        let mut dialogs = self.panels.iter_mut().filter_map(Panel::sound);
        if !dialogs.any(|dialog| dialog.listens(hears)) {
            return Vec::new();
        }
        self.with_panel(Panel::sound, |_| {})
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
        let mut commands = self.fetch_panel(|p| Tasked::Display.covers(p));
        if self.has_dialog(Tasked::Display) {
            commands.extend(self.focus_dialog(Tasked::Display));
            return commands;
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
        let mut panel = DisplayDialog::new(style, screen, self.display_tab, area, art);
        panel.set_text(self.settings.value.common.system.appearance.percent());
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

    /// What Display Properties asks for: its Effects, or the background, the
    /// font size of every look and the scale of its output. The font size
    /// comes first, since xp follows it at once and draws itself anew.
    fn display_asks(&mut self, i: usize, ask: display::Ask) -> Vec<Command> {
        let display::Ask::Apply {
            output,
            style,
            scale,
            text,
            close,
        } = ask
        else {
            return self.open_effects();
        };
        if let Some(percent) = text {
            self.take_shared("appearance.text_size", json!(percent));
        }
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
    /// own ones of xp, motion and dark mode settings of every look. Those
    /// come first, since xp follows them at once and draws itself anew.
    fn take_effects(&mut self, i: usize, mut choices: Choices) -> Vec<Command> {
        choices.toggles.sounds = self.effects.toggles.sounds;
        let held = self.effect_choices();
        if choices.motion != held.motion {
            self.take_shared("effects.motion", json!(choices.motion));
        }
        if choices.dark != held.dark {
            self.take_shared("appearance.dark", json!(choices.dark));
        }
        let mut commands = self.close_panel(i);
        if choices.toggles != held.toggles {
            commands.extend(self.change(json!({ "effects": choices.toggles })));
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

    /// Changes a setting that every look follows, xp as well. The kit tells
    /// the person of one that is not saved.
    pub(super) fn take_shared(&mut self, key: &'static str, value: Value) {
        let change = chora_kit::rows::Change::Setting(key, value);
        if let Err(err) = change.apply(self, |wm| &wm.mixer) {
            crate::log::log_error!("{key}: {err}");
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
        let point = self.panels[i].window_ref().point([x, y + height]);
        let area = screen::area(self.screens.near(point));
        let (at, units) = (Self::unit(point, self.zoom()), self.units(area));
        let menu = context::Menu::list(&self.theme, entries, at, units, width);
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
    /// time, and the Control Panel its view. If it had the keyboard, the next dialog gets it, or else the
    /// topmost window of the desktop, as in XP.
    pub(super) fn close_panel(&mut self, i: usize) -> Vec<Command> {
        let panel = self.take_panel(i);
        if let Panel::Display(display) = &panel {
            self.display_tab = display.tab;
        }
        if let Panel::Control(control) = &panel {
            self.control_view = control.kept();
        }
        let mut commands = vec![panel.window_ref().remove()];
        if self.panel_active() {
            commands.extend(self.keys_to_panel());
        } else if self.focused.is_none() {
            let top = self.topmost_except("");
            commands.extend(self.focus(top.as_deref()));
        }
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
            self.tell_not_saved();
        }
        commands
    }

    /// Tells the person that a setting ends with the session.
    fn tell_not_saved(&mut self) {
        let word = |word, file: &str| say(Language::of_session(), word, &[("file", file)]);
        let file = self.settings.file().file_name().unwrap_or_default();
        let body = word(Word::NotSavedFile, &file.to_string_lossy());
        self.notice(None, &word(Word::NotSaved, ""), &body, -1);
    }

    /// Applies the settings; the desktop and the panel follow with their
    /// states.
    pub(super) fn configure(&mut self) -> Vec<Command> {
        let config = self.settings.value.clone();
        let captions = self.windows.iter().any(|w| w.percent != self.percent());
        let mut commands = self.follow_size();
        commands.extend(self.set_taskbar(config.taskbar));
        if captions {
            commands.extend(self.grow_captions());
        }
        (self.effects).set_toggles(config.effects, config.common.system.effects);
        self.notepad = apps::system_editors(config.editor.as_deref());
        for panel in &mut self.panels {
            if let Panel::Clock(dialog) = panel {
                dialog.hours.clone_from(&config.common.system.clock);
            }
        }
        commands.extend(self.close_menu());
        commands
    }

    /// A click on the speaker of a taskbar opens the volume popup above
    /// it, and a click on the clock opens Date and Time (XP opens it on a double
    /// click; the second click of one raises the open dialog).
    pub(super) fn press_tray(&mut self, position: [f64; 2]) -> Vec<Command> {
        let [x, y] = pixel(position.map(|side| side / self.zoom()));
        let on = |[cx, cy, cw, ch]: Rect| (cx..cx + cw).contains(&x) && (cy..cy + ch).contains(&y);
        let bars: Vec<Bar> = self.screens.iter().map(|s| self.bar(s)).collect();
        let speaker = |b: &Bar| b.speaker_rect().filter(|rect| on(*rect));
        let found = bars.iter().find_map(|b| Some((b, speaker(b)?)));
        if let Some((bar, [sx, sy, ..])) = found {
            let screen = self.screens.named(&bar.output);
            let (area, usable) = (screen::area(screen), screen::usable(screen));
            let Some(reading) = self.volume else {
                self.speaker_waits = Some(position);
                return Vec::new();
            };
            if let volume::Reading::Level(level) = reading {
                let [_, top, _, height] = bar.usable();
                let corner = [sx + POPUP_OVERLAP, top + height];
                let sheet = Volume::new(level, corner, self.units(area));
                return self.show_context(sheet, usable);
            }
            let rows = context::no_volume(reading);
            let menu = context::Menu::new(&self.theme, rows, [sx, sy], self.units(area), 0);
            return self.show_context(menu, usable);
        }
        let Some(bar) = bars.iter().find(|b| b.clock_rect().is_some_and(on)) else {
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
            Panel::Control(panel) => {
                let click = panel.click(hit, std::time::Instant::now());
                self.clicked(i, click, Self::control_asks)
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

    /// The maximized windows of an old work area fill the new one.
    pub(super) fn refit(&mut self, old: Rect, area: Rect) -> Vec<Command> {
        let mut commands = Vec::new();
        if old == area {
            return commands;
        }
        for w in self
            .windows
            .iter_mut()
            .filter(|w| w.maximized() && w.fullscreen.is_none() && w.pos == [old[0], old[1]])
        {
            w.maximize(area);
            let active = self.focused.as_deref() == Some(w.surface.as_str());
            commands.push(w.configure(active));
            commands.extend(w.style(&mut self.theme, active));
        }
        commands
    }
}

#[cfg(test)]
mod tests;
