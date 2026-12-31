//! Outputs coming, changing and going, and the windows that follow them.

use super::{Command, OutputInfo, Rect, Screen, Wm, decoration::Frame, moved, screen, window};

/// The place and the client size that a window takes later, moved into an
/// area as [`window::inside`] moves a frame. A size of 0 is the client's
/// choice and stays.
fn inside_later([x, y, w, h]: Rect, framed: bool, area: Rect) -> Rect {
    let of = |size: [i32; 2]| -> [i32; 2] {
        if framed {
            Frame::Window.outer(size)
        } else {
            size
        }
    };
    let [fw, fh] = of([w, h]);
    let [x, y, fw, fh] = window::inside([x, y, fw, fh], area);
    let [edges, bars] = of([0, 0]);
    let size = |frame: i32, edge: i32, size: i32| (frame - edge).max(1).min(size);
    [x, y, size(fw, edges, w), size(fh, bars, h)]
}

impl Wm {
    /// The work area of the first output.
    pub(super) fn work_area(&self) -> Rect {
        screen::usable(self.screens.first())
    }

    pub(super) fn output_changed(&mut self, output: &OutputInfo) -> Vec<Command> {
        let mut commands = self.follow_layout();
        let mine = self.windows_on(&output.name);
        let edge = self.bar_edge(output.layout_area());
        let dialogs = self.dialogs_on(&output.name);
        let Some(screen) = self.screens.named_mut(&output.name) else {
            self.add_output(output);
            self.sync_cube_keys();
            self.reserve_bars();
            commands.extend(self.claim());
            return commands;
        };
        let before = screen.clone();
        screen.resize(output);
        screen.set_bottom(edge);
        let (same, area) = (*screen == before, screen.usable());
        if !same {
            commands.extend(self.keep_inside(&mine, area));
            commands.extend(self.keep_dialogs_inside(&dialogs, area, [0, 0]));
        }
        commands.extend(self.claim());
        commands
    }

    /// The screens that have another area take their windows and dialogs
    /// along, to the same place on them. A neighbour that grew or shrank
    /// moves them, and the core tells of one screen after the other: all
    /// change at once, while each window still lies on one screen only.
    fn follow_layout(&mut self) -> Vec<Command> {
        let changed: Vec<_> = (self.outputs().into_iter())
            .filter(|o| self.screens.iter().any(|s| s.is_stale(o)))
            .map(|o| (self.windows_on(&o.name), self.dialogs_on(&o.name), o))
            .collect();
        let mut commands = Vec::new();
        for (windows, dialogs, output) in changed {
            let Some(screen) = self.screens.named_mut(&output.name) else {
                continue;
            };
            let from = screen.usable();
            screen.resize(&output);
            let to = screen.usable();
            let by = [to[0] - from[0], to[1] - from[1]];
            if by != [0, 0] {
                commands.extend(self.move_windows(&windows, from, to));
            }
            commands.extend(self.keep_inside(&windows, to));
            commands.extend(self.keep_dialogs_inside(&dialogs, to, by));
        }
        commands
    }

    /// Moves windows into the new area of their output: a maximized one
    /// fills it, one on the full screen the whole output, another keeps its size where it fits, else it shrinks
    /// to the area. A minimized one only moves.
    pub(super) fn keep_inside(&mut self, windows: &[usize], area: Rect) -> Vec<Command> {
        let mut commands = Vec::new();
        for &i in windows {
            let active = self.focused.as_deref() == Some(self.windows[i].surface.as_str());
            let whole = self.screens.at(area).map_or(area, Screen::whole);
            let w = &mut self.windows[i];
            let restore = w.restore;
            w.restore = restore.map(|to| inside_later(to, w.framed, area));
            if let Some(full) = &mut w.fullscreen {
                full.back = inside_later(full.back, w.framed, area);
                w.fill(whole);
                commands.push(w.configure(active));
                commands.extend(w.style(&mut self.theme, active));
                continue;
            }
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

    /// An output went: its menus and its Turn Off dialog shut, and its windows
    /// and dialogs move to another one. When the last
    /// face of a hosted cube goes, its host closed the cube: the plugin ends.
    pub(super) fn output_removed(&mut self, name: &str) -> Vec<Command> {
        let mut commands = Vec::new();
        if self.menu_output() == Some(name) {
            commands.extend(self.close_menu());
        }
        let on = |area| (self.screens.at(area)).is_some_and(|s| s.output == name);
        if self.context.as_ref().is_some_and(|(_, area)| on(*area)) {
            commands.extend(self.close_context());
        }
        if self.dialog.as_ref().is_some_and(|d| d.output == name) {
            commands.extend(self.close_dialog());
        }
        let mine = self.windows_on(name);
        let dialogs = self.dialogs_on(name);
        if let Some(screen) = self.screens.remove(name) {
            if let Some(target) = self.screens.first().map(Screen::usable) {
                commands.extend(self.move_windows(&mine, screen.usable(), target));
                commands.extend(self.keep_inside(&mine, target));
                commands.extend(self.keep_dialogs_inside(&dialogs, target, [0, 0]));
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
        let whole = self.screens.at(target).map_or(target, Screen::whole);
        let w = &mut self.windows[i];
        w.restore = w.restore.map(|[x, y, rw, rh]| {
            let [x, y] = moved([x, y], from, target);
            [x, y, rw, rh]
        });
        if let Some(full) = &mut w.fullscreen {
            let [x, y, bw, bh] = full.back;
            let [x, y] = moved([x, y], from, target);
            full.back = [x, y, bw, bh];
            w.fill(whole);
            commands.push(w.configure(active));
            commands.extend(w.style(&mut self.theme, active));
        } else if w.maximized() {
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
