//! The Control Panel window: the way in, and what its icons, tasks and
//! menus do.

use std::path::Path;

use super::{Action, Command, Panel, Rect, Setting, Wm, dialogs::Tasked, screen};
use crate::control_panel::{Ask, ControlPanel, Row};

impl Wm {
    /// The Control Panel in the middle of a work area on the view that it
    /// had last, or the open one on top.
    pub(super) fn open_control_panel(&mut self, area: Rect) -> Vec<Command> {
        self.reopen(|p| matches!(p, Panel::Control(_)))
            .unwrap_or_else(|| {
                let panel = ControlPanel::new(self.control_view, &mut self.icons, area);
                self.open_panel(Panel::Control(panel))
            })
    }

    /// What the window asks for, on its output.
    pub(super) fn control_asks(&mut self, ask: Ask) -> Vec<Command> {
        let output = self.control_output();
        let manager = self.settings.value.file_manager.clone();
        let open = |dir: &Path| Action::Run(chora_kit::shared::open_with(&manager, dir));
        match ask {
            Ask::Open(setting, tab) => {
                let mut commands = self.set(&setting, output.as_deref());
                if let Some(tab) = tab {
                    commands.extend(self.show_tab(&setting, tab));
                }
                commands
            }
            Ask::Help => self.open_help(0, output.as_deref()),
            Ask::Computer => self.run(&open(Path::new("/")), None, output.as_deref()),
            Ask::Search => {
                let home = chora_scene::paths::home().unwrap_or_else(|| "/".into());
                self.run(&open(&home), None, output.as_deref())
            }
        }
    }

    /// Shows a tab of an open dialog of the Control Panel.
    fn show_tab(&mut self, setting: &Setting, tab: usize) -> Vec<Command> {
        match setting {
            Setting::Display => self.with_panel(Panel::display, |d| d.tab = tab),
            Setting::Sounds => self.with_panel(Panel::sound, |d| d.tab = tab),
            _ => Vec::new(),
        }
    }

    /// The output that the window stands on.
    fn control_output(&self) -> Option<String> {
        let kind = |p: &&Panel| Tasked::Control.is(p);
        let [x, y, w, h] = self.panels.iter().find(kind)?.window_ref().frame();
        let screen = self.screens.near([x + w / 2, y + h / 2])?;
        Some(screen.output.clone())
    }

    /// A row of the menus of the window.
    pub(super) fn act_control(&mut self, row: Row) -> Vec<Command> {
        match row {
            Row::Close => self.close_control_panel(),
            Row::Categories => self.with_panel(Panel::control, |p| p.switch(false)),
            Row::Classic => self.with_panel(Panel::control, |p| p.switch(true)),
            Row::Help => {
                let output = self.control_output();
                self.open_help(0, output.as_deref())
            }
        }
    }

    fn close_control_panel(&mut self) -> Vec<Command> {
        let at = self.panels.iter().position(|p| Tasked::Control.is(p));
        at.map_or_else(Vec::new, |i| self.close_panel(i))
    }

    /// The key of the settings: opens the Control Panel, or closes it when
    /// it has the keyboard.
    pub(super) fn toggle_control_panel(&mut self) -> Vec<Command> {
        if self.dialog_active(Tasked::Control) {
            return self.close_control_panel();
        }
        let output = self.menu_output().map(String::from);
        let mut commands = self.close_menu();
        let area = screen::usable(self.screens.on(output.as_deref()));
        commands.extend(self.open_control_panel(area));
        commands
    }
}

#[cfg(test)]
mod tests;
