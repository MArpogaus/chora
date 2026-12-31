//! The settings dialogs belong to the desktop where they opened, as the
//! windows do: they stay behind when another one shows, among its windows.

use super::{Command, Panel, Rect, Wm, desktops::desk_id};

/// A dialog on a desktop that does not show.
pub(super) struct Away {
    desktop: usize,
    /// It had the keyboard when the desktop went, and gets it again.
    active: bool,
    panel: Panel,
}

impl Wm {
    /// The dialogs of the desktop that goes stay on it, and those of the one
    /// that comes are there again. Whether one of them had the keyboard.
    pub(super) fn swap_panels(&mut self, target: usize) -> (bool, Vec<Command>) {
        let keyboard = self.panel_active();
        while !self.panels.is_empty() {
            let panel = self.take_panel(0);
            self.away.push(Away {
                desktop: self.desktop,
                active: keyboard && self.panels.is_empty(),
                panel,
            });
        }
        let (here, away) = (self.away.drain(..)).partition(|a| a.desktop == target);
        self.away = away;
        let over = self.over_dialogs.clone();
        let set_down = self.set_down(here);
        self.over_dialogs = over;
        set_down
    }

    /// An open dialog of a kind on another desktop comes to this one, still
    /// under its old group; whoever asks for it raises it.
    pub(super) fn fetch_panel(&mut self, kind: impl Fn(&Panel) -> bool) -> Vec<Command> {
        let (here, away) = (self.away.drain(..)).partition(|a| kind(&a.panel));
        self.away = away;
        self.set_down(here).1
    }

    /// The dialogs of a desktop by their groups, bottom first.
    pub(super) fn dialogs_of(&self, desktop: usize) -> Vec<String> {
        let away = (self.away.iter()).filter(|a| a.desktop == desktop);
        let here = (self.panels.iter()).filter(|_| desktop == self.desktop);
        (here.chain(away.map(|a| &a.panel)))
            .map(|panel| panel.window_ref().group())
            .collect()
    }

    /// The dialogs of every desktop, by their groups, that an output shows
    /// most of.
    pub(super) fn dialogs_on(&self, output: &str) -> Vec<String> {
        let away = self.away.iter().map(|a| &a.panel);
        let dialogs = self.panels.iter().chain(away).map(Panel::window_ref);
        let on = |frame| (self.screens.at(frame)).is_some_and(|s| s.output == output);
        dialogs
            .filter(|d| on(d.frame()))
            .map(crate::dialog::Dialog::group)
            .collect()
    }

    /// Moves dialogs by an offset, and into the new area of their output,
    /// to which Help fits its height.
    pub(super) fn keep_dialogs_inside(
        &mut self,
        groups: &[String],
        area: Rect,
        by: [i32; 2],
    ) -> Vec<Command> {
        let zoom = self.zoom();
        let away = self.away.iter_mut().map(|a| &mut a.panel);
        let mut commands = Vec::new();
        for panel in self.panels.iter_mut().chain(away) {
            if !groups.contains(&panel.window_ref().group()) {
                continue;
            }
            if let Panel::Help(help) = panel {
                commands.extend(help.refit(&mut self.theme, zoom, area));
            }
            commands.extend(panel.window().keep_inside(area, by));
        }
        commands
    }

    /// Puts dialogs on the desktop that shows, as they are now: the time, the
    /// volume and the settings went on without them.
    fn set_down(&mut self, dialogs: Vec<Away>) -> (bool, Vec<Command>) {
        let (mut keyboard, mut commands) = (false, Vec::new());
        for Away {
            active, mut panel, ..
        } in dialogs
        {
            match &mut panel {
                Panel::Taskbar(dialog) => dialog.changed(self.taskbar),
                Panel::Clock(dialog) => {
                    (dialog.hours).clone_from(&self.settings.value.common.system.clock);
                }
                Panel::Sound(dialog) => {
                    self.volume.map(|reading| dialog.told(reading));
                }
                _ => {}
            }
            keyboard = active;
            self.push_panel(panel);
            commands.extend(self.redraw_panel(self.panels.len() - 1));
        }
        (keyboard, commands)
    }

    /// The group in which the dialogs and the windows of the desktop that
    /// shows lie, the topmost last.
    pub(super) fn here(&self) -> String {
        desk_id(self.desktop)
    }
}

#[cfg(test)]
mod tests {
    use super::super::HELP_TASK;
    use super::super::tests::wm_on_kit_core;
    use super::*;

    /// The scale of the output grows while Help is open: all of Help stays
    /// above the taskbar, and has its height again when the scale goes back.
    #[test]
    fn help_fits_its_height_to_an_output_that_changes() {
        let core = chora_kit::testing::FakeCore::start().selecting();
        let mut output = crate::wm::tests_moved::fake_output();
        output.size = [1920, 1200];
        output.work_area = [0, 0, 1920, 1200];
        output.default_work_area = output.work_area;
        core.outputs(serde_json::json!([output]));
        let mut wm = wm_on_kit_core(&core, "help-scale");
        let commands = wm.open_help(crate::help::KEYBOARD, None);
        wm.apply(commands).unwrap();
        let tall = wm.panels[0].window_ref().frame()[3];
        assert!(tall > 770, "{tall}");
        for (size, fits) in [([1280, 800], 770), ([1920, 1200], tall)] {
            output.size = size;
            output.work_area = [0, 0, size[0], size[1]];
            output.default_work_area = output.work_area;
            let commands = wm.output_changed(&output);
            wm.apply(commands).unwrap();
            let [_, y, _, h] = wm.panels[0].window_ref().frame();
            assert!(y >= 0 && y + h <= size[1] - 30, "{size:?}: {y} {h}");
            assert!(h <= fits && h > 600, "{size:?}: {h}");
        }
        assert_eq!(wm.panels[0].window_ref().frame()[3], tall);
    }

    /// The round of simulated users of 12-25: Taskbar Properties followed to
    /// another desktop and lay over the window that opened there, with no
    /// button to put it away.
    #[test]
    fn a_dialog_stays_on_its_desktop_among_the_windows() {
        let core = chora_kit::testing::FakeCore::start().selecting();
        core.outputs(
            serde_json::json!([{"name": "X", "position": [0, 0], "size": [1280, 800],
            "scale": 1.0, "camera": chora_scene::Transform::default(),
            "work_area": [0, 0, 1280, 800], "default_work_area": [0, 0, 1280, 800]}]),
        );
        let mut wm = wm_on_kit_core(&core, "away");
        let area = [0, 0, 1280, 770];
        let apply = |wm: &mut Wm, commands| wm.apply(commands).unwrap();
        let commands = wm.open_taskbar_dialog(area, 0);
        apply(&mut wm, commands);
        let group = wm.panels[0].window_ref().group();
        let parent = || {
            let model = core.model();
            let model = model.lock().unwrap();
            let node = model.scene.node(&group).expect("the dialog");
            node.parent.clone()
        };
        assert_eq!(parent().as_deref(), Some("xp-desk-0"));
        assert!(wm.panel_active());
        let commands = wm.turn_to(1);
        apply(&mut wm, commands);
        assert!(wm.panels.is_empty() && !wm.panel_active());
        assert!(wm.escape_target().is_none(), "Escape does not reach it");
        let commands = wm.open_help(0, None);
        apply(&mut wm, commands);
        let tasks = |wm: &mut Wm| wm.bars()[0].tasks.len();
        assert_eq!(tasks(&mut wm), 1, "{HELP_TASK} is here");
        let commands = wm.turn_to(0);
        apply(&mut wm, commands);
        assert_eq!(tasks(&mut wm), 0, "and not there");
        assert!(wm.panel_active(), "the dialog has the keyboard again");
        let commands = wm.turn_to(2);
        apply(&mut wm, commands);
        let commands = wm.open_taskbar_dialog(area, 1);
        apply(&mut wm, commands);
        assert_eq!(
            parent().as_deref(),
            Some("xp-desk-2"),
            "it comes when asked"
        );
        assert_eq!(wm.panels.len(), 1);
    }

    /// The key that carries a window to the next desktop with Help in front
    /// showed an empty desktop and left Help behind. Help goes along with
    /// the keyboard; without a window or a dialog in use only the desktop
    /// turns.
    #[test]
    fn the_dialog_in_use_is_carried_to_the_next_desktop() {
        let core = chora_kit::testing::FakeCore::start().selecting();
        let mut wm = wm_on_kit_core(&core, "away-carry");
        let commands = wm.open_taskbar_dialog([0, 0, 1280, 770], 0);
        wm.apply(commands).unwrap();
        let commands = wm.open_help(0, None);
        wm.apply(commands).unwrap();
        let help = wm.panels[1].window_ref().group();
        let commands = wm.carry(1);
        wm.apply(commands).unwrap();
        let parent = {
            let model = core.model();
            let model = model.lock().unwrap();
            model.scene.node(&help).expect("Help").parent.clone()
        };
        assert_eq!(parent.as_deref(), Some("xp-desk-1"));
        assert_eq!((wm.desktop, wm.panels.len(), wm.away.len()), (1, 1, 1));
        assert!(wm.panel_active(), "Help keeps the keyboard");
        let commands = wm.carry(-1);
        wm.apply(commands).unwrap();
        assert_eq!((wm.desktop, wm.panels.len(), wm.away.len()), (0, 2, 0));
        assert_eq!(wm.panels[1].window_ref().group(), help, "and is on top");
    }

    /// Properties of the desktop, asked for on a second desktop while the
    /// first one has it open: it comes, and there is only one.
    #[test]
    fn display_properties_comes_from_the_desktop_where_it_is_open() {
        let core = chora_kit::testing::FakeCore::start().selecting();
        let mut wm = wm_on_kit_core(&core, "away-display");
        let area = [0, 0, 1280, 770];
        let open = |wm: &mut Wm| {
            let commands = wm.open_display_dialog(area);
            wm.apply(commands).unwrap();
        };
        open(&mut wm);
        let commands = wm.turn_to(1);
        wm.apply(commands).unwrap();
        open(&mut wm);
        let model = core.model();
        let model = model.lock().unwrap();
        let node = model.scene.node("xp-dlg-display").expect("the dialog");
        assert_eq!(node.parent.as_deref(), Some("xp-desk-1"));
        assert_eq!((wm.panels.len(), wm.away.len()), (1, 0));
    }
}
