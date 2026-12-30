//! Outputs coming, changing and going, and the windows that follow them.

use super::{Command, OutputInfo, Rect, Screen, Wm, moved, screen, window};

impl Wm {
    /// The work area of the first output.
    pub(super) fn work_area(&self) -> Rect {
        screen::usable(self.screens.first())
    }

    pub(super) fn output_changed(&mut self, output: &OutputInfo) -> Vec<Command> {
        let mine = self.windows_on(&output.name);
        let edge = self.bar_edge(output.layout_area());
        let Some(screen) = self.screens.named_mut(&output.name) else {
            self.add_output(output);
            self.sync_cube_keys();
            self.reserve_bars();
            return Vec::from_iter(self.claim());
        };
        screen.resize(output);
        screen.set_bottom(edge);
        let area = screen.usable();
        let mut commands = self.keep_inside(&mine, area);
        commands.extend(self.claim());
        commands
    }

    /// Moves windows into the new area of their output: a maximized one
    /// fills it, another keeps its size where it fits, else it shrinks
    /// to the area. A minimized one only moves.
    pub(super) fn keep_inside(&mut self, windows: &[usize], area: Rect) -> Vec<Command> {
        let mut commands = Vec::new();
        for &i in windows {
            let active = self.focused.as_deref() == Some(self.windows[i].surface.as_str());
            let w = &mut self.windows[i];
            if w.maximized() {
                w.maximize(area);
                commands.push(w.configure(active));
                commands.extend(w.style(&mut self.theme, active));
                continue;
            }
            let [x, y, fw, fh] = window::inside(w.rect(), area);
            if w.shown && [fw, fh] != w.outer() {
                commands.push(w.fit([x, y, fw, fh], active));
                commands.extend(w.style(&mut self.theme, active));
            } else if [x, y] != w.pos {
                w.pos = [x, y];
            } else {
                continue;
            }
            commands.push(w.place());
        }
        commands
    }

    /// An output went, and its windows move to another one. When the last
    /// face of a hosted cube goes, its host closed the cube: the plugin ends.
    pub(super) fn output_removed(&mut self, name: &str) -> Vec<Command> {
        let mut commands = Vec::new();
        if self.menu_output() == Some(name) {
            commands.extend(self.close_menu());
        }
        let mine = self.windows_on(name);
        if let Some(screen) = self.screens.remove(name) {
            if let Some(target) = self.screens.first().map(Screen::usable) {
                commands.extend(self.move_windows(&mine, screen.usable(), target));
                commands.extend(self.keep_inside(&mine, target));
            }
            commands.extend(self.claim());
            if self.screens.is_empty() && self.host.is_some() {
                self.done = true;
            }
            self.sync_cube_keys();
        }
        commands
    }

    /// Moves the windows of a removed output to the area of another one, to
    /// the same place, as far as their title bars fit.
    fn move_windows(&mut self, windows: &[usize], from: Rect, target: Rect) -> Vec<Command> {
        (windows.iter())
            .flat_map(|&i| self.move_window(i, from, target))
            .collect()
    }

    /// Moves one window from the area of an output to that of another.
    pub(super) fn move_window(&mut self, i: usize, from: Rect, target: Rect) -> Vec<Command> {
        let mut commands = Vec::new();
        let active = self.focused.as_deref() == Some(self.windows[i].surface.as_str());
        let w = &mut self.windows[i];
        w.restore = w.restore.map(|[x, y, rw, rh]| {
            let [x, y] = moved([x, y], from, target);
            [x, y, rw, rh]
        });
        if w.maximized() {
            w.maximize(target);
            commands.push(w.configure(active));
            commands.extend(w.style(&mut self.theme, active));
        } else {
            w.pos = moved(w.pos, from, target);
        }
        commands.push(w.place());
        commands
    }
}
