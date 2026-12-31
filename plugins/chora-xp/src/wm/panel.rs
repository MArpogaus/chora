//! The panel, a program of its own (`chora-panel`): what xp tells it, and
//! what xp does when the person acts there. The panel draws the taskbars,
//! the start menu and the tooltips; xp says which windows and desktops they
//! list, which taskbar is away and whether the menu is open, and it hears
//! the presses on the taskbars itself. Where a part of a taskbar lies, both
//! know from [`Bar`].

use std::collections::HashSet;

use chora_kit::{clock, launcher::HELPER_PROGRAM, part::Host};
use chora_panel::{
    startmenu::{Action, Item},
    talk::{Behind, Open, Order, Say, State, TOPIC, Tips},
};
use chora_scene::ipc::RpcError;
use serde_json::Value;

use super::{
    Bar, Command, HIDE_DELAY, Instant, KEYS, MENUS, NAME, NodeKind, PropsUpdate, ROOT, Rect,
    Screen, Target, Task, Wm, context, json, screen, taskbar,
};
use crate::theme::pixel;

/// The root groups that turn gray behind a dialog: the windows, and the
/// menus and the switcher.
const GRAY: [&str; 2] = [NAME, MENUS];
/// The most characters of a title that a task button gets: more than fit
/// on the widest one.
const TITLE: usize = 120;

/// The panel as xp knows it.
pub(super) struct Panel {
    host: Host<State>,
    /// The start menu, while it is open.
    pub(super) menu: Option<Open>,
    /// How many start menus opened so far.
    opened: u64,
    /// The outputs whose taskbar the pointer brought back, while the
    /// taskbars hide themselves.
    pub(super) back: HashSet<String>,
    /// The covered outputs that `look.view` last told.
    pub(super) covered_told: Option<Vec<String>>,
}

impl Panel {
    pub(super) fn of(host: Host<State>) -> Self {
        Self {
            host,
            menu: None,
            opened: 0,
            back: HashSet::new(),
            covered_told: Some(Vec::new()),
        }
    }
}

/// The root group of the menus on virtual outputs and of the switcher,
/// above the windows.
pub(super) fn menus() -> Command {
    Command::Create {
        id: MENUS.into(),
        kind: NodeKind::Group,
        parent: ROOT.into(),
        props: PropsUpdate {
            order: Some(chora_scene::Order::Overlay),
            ..PropsUpdate::default()
        },
    }
}

impl Wm {
    /// Starts the panel, at first and when it ended: the start menu went
    /// with it, and the keyboard goes back to the window.
    pub(super) fn watch_panel(&mut self) -> Vec<Command> {
        if self.panel.host.watch() {
            return self.close_menu();
        }
        Vec::new()
    }

    /// Ends the panel. With `leave` its nodes go too; else they stay for
    /// the next one, as over a restart of xp.
    pub(super) fn end_panel(&mut self, leave: bool) {
        let last = leave.then_some(Order::Leave);
        self.panel.host.end(&mut self.rt.conn, last.as_ref());
    }

    /// Tells the panel its state when it changed.
    pub(super) fn tell_panel(&mut self) {
        let state = self.panel_state();
        let show = |state| Order::Show(Box::new(state));
        self.panel.host.tell(&mut self.rt.conn, state, show);
    }

    /// Whether the panel waits for a change that the core refused.
    pub(super) fn panel_behind(&self) -> bool {
        self.panel.host.behind()
    }

    /// Tells the panel a key, while the start menu is open.
    pub(super) fn menu_key(&mut self, key: &str) {
        self.panel
            .host
            .order(&mut self.rt.conn, &Order::Key(key.into()));
    }

    /// What the panel shows.
    pub(super) fn panel_state(&mut self) -> State {
        State {
            bars: self.bars(),
            visible: !self.desk.awaited,
            on_top: self.taskbar.on_top,
            clock: self.clock.clone(),
            icons: self.icons(),
            tips: Tips {
                clock: crate::datetime::now().format("%A, %B %-d, %Y").to_string(),
                speaker: self.speaker_tip(),
                helper: self.helper_tip(),
            },
            start: self.settings.value.start(),
            menu: self.panel.menu.clone(),
            scale: self.theme.scale(),
            zoom: self.zoom(),
            behind: match (&self.dialog, self.fade.on()) {
                (_, true) => Behind::Gray,
                (Some(_), false) => Behind::Dialog,
                (None, false) => Behind::Nothing,
            },
            injected: self.rt.accepts_injected(),
        }
    }

    /// The taskbar of a screen, still without the windows that it lists. A
    /// face of a cube has the buttons of the desktops only when a client
    /// hosts the cube.
    pub(super) fn bar(&self, screen: &Screen) -> Bar {
        let settings = self.taskbar;
        Bar {
            output: screen.output.clone(),
            area: self.units(screen.area()),
            is_virtual: screen.is_virtual(),
            settings,
            pager: settings.pager && (self.host.is_some() || !screen.is_virtual()),
            desktop: self.desk_of(screen),
            tasks: Vec::new(),
            hidden: settings.auto_hide && !self.panel.back.contains(&screen.output),
            covered: self.covered(screen),
        }
    }

    /// The taskbars, in the order of the screens. The taskbar of a virtual
    /// output lists the windows of that output, as each face of a cube is a
    /// desktop of its own; the taskbar of a screen lists all windows, or
    /// with the setting `tasks_per_output` those of its screen. A window of
    /// another desktop has a button while it asks for the person. The dialogs
    /// follow the windows by the same rule.
    pub(super) fn bars(&mut self) -> Vec<Bar> {
        let mut bars: Vec<Bar> = self.screens.iter().map(|s| self.bar(s)).collect();
        let per_output = self.settings.value.tasks_per_output;
        let shown = (self.opened.iter())
            .filter_map(|surface| self.windows.iter().find(|w| w.surface == *surface))
            .filter(|w| w.shown && (w.desktop == self.desktop || w.wants));
        let windows = shown.map(|window| {
            let task = Task {
                surface: window.surface.clone(),
                title: window.title.chars().take(TITLE).collect(),
                icon: window.icon.clone(),
                active: self.is_active(&window.surface),
                minimized: window.minimized,
                wants: window.wants,
            };
            (task, window.rect())
        });
        let mut tasks: Vec<(Task, Rect)> = windows.collect();
        tasks.extend(self.panel_tasks());
        for (task, rect) in tasks {
            let at = self.screens.most_of(rect);
            for (i, bar) in bars.iter_mut().enumerate() {
                if i == at || !(per_output || bar.is_virtual) {
                    bar.tasks.push(task.clone());
                }
            }
        }
        bars
    }

    /// Answers a call of the panel.
    pub(super) fn panel_says(&mut self, say: Say) -> Result<Value, RpcError> {
        self.panel.host.is_caller(&self.rt.caller)?;
        let commands = match say {
            Say::Ready => {
                let state = self.panel_state();
                return self.panel.host.asked(state);
            }
            Say::Act { .. } | Say::Item { .. } if self.dialog.is_some() => Vec::new(),
            Say::Act {
                action,
                token,
                name,
            } => {
                let token = token.or_else(|| self.rt.conn.activation_token());
                self.close_and_run(&action, token, name)
            }
            Say::Item { node, item, at } => self.open_item_menu(node, item, pixel(at)),
            Say::Helper { token } => {
                self.start_with(HELPER_PROGRAM, token);
                Vec::new()
            }
            Say::Shut => self.close_menu(),
        };
        self.apply(commands).map_err(RpcError::rejected)?;
        Ok(Value::Null)
    }

    /// The output of the open start menu.
    pub(super) fn menu_output(&self) -> Option<&str> {
        self.panel.menu.as_ref().map(|menu| menu.output.as_str())
    }

    /// Opens the start menu above the taskbar of an output, or shuts the
    /// open one. The keyboard goes to xp, which tells the panel the keys.
    /// Nothing opens while the panel is gone: no one would draw the menu or
    /// hear the keys.
    pub(super) fn press_start(&mut self, output: &str) -> Vec<Command> {
        if self.panel.menu.is_some() {
            return self.close_menu();
        }
        if self.panel.host.is_lost() || self.screens.named(output).is_none() {
            return Vec::new();
        }
        self.panel.opened += 1;
        self.panel.menu = Some(Open {
            number: self.panel.opened,
            output: output.into(),
            held: None,
        });
        self.menu_opened();
        vec![Command::FocusNode {
            node: Some(KEYS.into()),
        }]
    }

    pub(super) fn close_menu(&mut self) -> Vec<Command> {
        self.open.shut(super::surfaces::MENU);
        let open = self.panel.menu.take();
        Vec::from_iter(open.map(|_| self.desktop_keys()))
    }

    /// An entry of the start menu acts on its output: the menu closes
    /// first.
    pub(super) fn close_and_run(
        &mut self,
        action: &Action,
        token: Option<String>,
        name: Option<String>,
    ) -> Vec<Command> {
        let output = self.menu_output().map(String::from);
        let mut commands = self.close_menu();
        commands.extend(self.run_named(action, name, token, output.as_deref()));
        commands
    }

    /// The key of the settings of every look: opens the Control Panel, or
    /// closes it: the window, or the menu beside the start menu when the
    /// settings show it as one.
    pub(super) fn toggle_control(&mut self) -> Vec<Command> {
        if !self.settings.value.start_menu.control_menu() {
            return self.toggle_control_panel();
        }
        let mut commands = Vec::new();
        if self.panel.menu.is_none() {
            commands.extend(self.toggle_start());
        }
        if self.panel.menu.is_some() {
            self.tell_panel();
            self.panel.host.order(&mut self.rt.conn, &Order::Control);
        }
        commands
    }

    /// The context menu of an entry of the start menu, which stays lit.
    fn open_item_menu(&mut self, node: String, item: Item, point: [i32; 2]) -> Vec<Command> {
        let kind = context::Target::Program(item.program.is_some());
        let area = screen::area(self.screens.near(point));
        let menu = self.menu_at(context::item(kind), point, area);
        let commands = self.show_context(menu, area);
        if let Some(open) = &mut self.panel.menu {
            open.held = Some(node);
        }
        self.item = Some(Target::Start(item));
        commands
    }

    /// Takes the settings of the taskbar: the maximized windows fill the new
    /// work area, and the open dialog shows them.
    pub(super) fn set_taskbar(&mut self, settings: taskbar::Settings) -> Vec<Command> {
        self.taskbar = settings;
        self.panel.back.clear();
        let mut commands = Vec::new();
        for output in self.screens.names() {
            let edge = self.screens.named(&output).map(|s| self.bar_edge(s.area()));
            let Some((screen, edge)) = self.screens.named_mut(&output).zip(edge) else {
                continue;
            };
            let before = screen.usable();
            screen.set_bottom(edge);
            let after = screen.usable();
            commands.extend(self.refit(before, after));
        }
        self.reserve_bars();
        for i in 0..self.panels.len() {
            if let Some(panel) = self.panels[i].taskbar() {
                panel.changed(settings);
                commands.extend(self.redraw_panel(i));
            }
        }
        commands
    }

    /// Reserves the height of each taskbar of a screen at the bottom of
    /// the work area of the core, so that the chat, the notifications and
    /// other clients keep clear of it.
    pub(super) fn reserve_bars(&mut self) {
        let wanted: Vec<(String, i32)> = (self.screens.iter())
            .map(|screen| {
                let height = self.bar(screen).reserve();
                let height = taskbar::covered(screen.area(), height, self.zoom());
                (screen.output.clone(), height)
            })
            .filter(|(output, height)| self.reserved.get(output).copied().unwrap_or(0) != *height)
            .collect();
        for (output, height) in wanted {
            self.reserved.insert(output.clone(), height);
            let edges = json!({"output": output, "edges": {"bottom": height}});
            if let Err(err) = self.rt.conn.call::<_, Value>("output.reserve", edges) {
                crate::log::log_warn!("output.reserve: {err}");
            }
        }
    }

    /// The output of the taskbar under the pointer.
    fn hovered_bar(&self) -> Option<String> {
        let node = self.hover.as_deref()?;
        let mut screens = self.screens.iter();
        let screen = screens.find(|screen| self.bar(screen).owns(node))?;
        Some(screen.output.clone())
    }

    /// A taskbar that hides itself comes back while the pointer is on it,
    /// and slides away a moment after the pointer left it.
    pub(super) fn auto_hide(&mut self) {
        if !self.taskbar.auto_hide {
            return;
        }
        if let Some(output) = self.hovered_bar() {
            self.panel.back.insert(output);
            self.hide_at = None;
            self.reserve_bars();
        } else if self.hide_at.is_none() {
            self.hide_at = Some(clock::now() + HIDE_DELAY);
        }
    }

    /// When the taskbars that hide themselves slide away.
    #[must_use]
    pub fn due(&self) -> Option<Instant> {
        self.hide_at
    }

    /// The taskbars slide away when it is time. They stay while the start
    /// menu or a context menu is open.
    pub fn rest(&mut self, now: Instant) {
        if self.hide_at.is_none_or(|at| now < at) {
            return;
        }
        if self.panel.menu.is_some() || self.context.is_some() {
            self.hide_at = Some(now + HIDE_DELAY);
            return;
        }
        self.hide_at = None;
        let hovered = self.hovered_bar();
        self.panel
            .back
            .retain(|output| hovered.as_ref() == Some(output));
        self.reserve_bars();
    }

    /// The gray behind a dialog, which the desktop and the panel show on
    /// their own nodes at the same time.
    pub(crate) fn fade_frame(&self, now: Instant) -> Vec<Command> {
        let areas: Vec<Rect> = self.screens.iter().map(Screen::area).collect();
        self.fade.frame(&GRAY, &areas, now)
    }

    /// The colors come back.
    pub(super) fn end_fade(&mut self) -> Vec<Command> {
        self.fade.end(&GRAY)
    }

    /// Whether the windows still fade.
    pub fn fading(&self) -> bool {
        self.fade.runs(clock::now())
    }
}

/// The panel of a theme: its topic and its program.
pub(super) const PROGRAM: (&str, &str) = (TOPIC, "chora-panel");

#[cfg(test)]
pub(super) mod tests;
