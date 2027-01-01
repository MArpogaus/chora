//! Outputs coming, changing and going, and the windows that follow them.

use chora_kit::wm::{focus::withdrawn, lodging::Lodging};

use super::{
    Command, NAME, OutputInfo, Rect, Screen, Window, Wm, decoration::Frame, moved, screen, window,
};
use chora_scene::Event;

/// The place and the client size that a window takes later, moved into an
/// area as [`window::inside`] moves a frame. `percent` is the size of its
/// caption, if xp draws its frame. A size of 0 is the client's choice and
/// stays.
fn inside_later([x, y, w, h]: Rect, percent: Option<i32>, area: Rect) -> Rect {
    let of = |size: [i32; 2]| -> [i32; 2] {
        percent.map_or(size, |percent| Frame::Window.sized(percent).outer(size))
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
        let mut commands = self.with_lodgers(Self::follow_layout);
        let mine = self.windows_on(&output.name);
        let edge = self.bar_edge(output.layout_area());
        let dialogs = self.dialogs_on(&output.name);
        let Some(screen) = self.screens.named_mut(&output.name) else {
            self.meet_monitors();
            self.book.set_output(&output.name);
            self.add_output(output);
            commands.extend(self.take_in_all());
            commands.extend(self.bring_home(&output.name));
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
            commands.extend(self.with_lodgers(|wm| wm.keep_inside(&mine, area)));
            commands.extend(self.keep_dialogs_inside(&dialogs, area, [0, 0]));
        }
        commands.extend(self.claim());
        commands
    }

    /// Moves windows without the person: one that lodges on a screen goes on
    /// doing so.
    fn with_lodgers(&mut self, act: impl FnOnce(&mut Self) -> Vec<Command>) -> Vec<Command> {
        let before: Vec<_> = self.windows.iter().map(Window::spot).collect();
        let commands = act(self);
        for (w, before) in self.windows.iter_mut().zip(before) {
            let now = w.spot();
            Lodging::follow(&mut w.away, &before, now);
        }
        commands
    }

    /// Knows a monitor again that comes back on another connector.
    pub(super) fn meet_monitors(&mut self) {
        let outputs = self.rt.listed_outputs().unwrap_or_else(|err| {
            chora_kit::runtime::report(crate::wm::NAME, &err);
            Vec::new()
        });
        for (from, to) in self.monitors.meet(&outputs) {
            let homes = self.windows.iter_mut().filter_map(|w| w.away.as_mut());
            for away in homes.filter(|away| away.home.screen == from) {
                away.home.screen.clone_from(&to);
            }
        }
    }

    /// The first screen after none, as the panel of a laptop for the
    /// monitor of a closed lid: every window and dialog goes to it.
    fn take_in_all(&mut self) -> Vec<Command> {
        let Some(from) = self.last_area.take() else {
            return Vec::new();
        };
        let area = self.work_area();
        let all: Vec<usize> = (0..self.windows.len()).collect();
        let dialogs = self.dialogs_on(
            &self
                .screens
                .first()
                .map_or_else(String::new, |s| s.output.clone()),
        );
        let mut commands = self.with_lodgers(|wm| {
            let mut commands = wm.move_windows(&all, from, area);
            commands.extend(wm.keep_inside(&all, area));
            commands
        });
        commands.extend(self.keep_dialogs_inside(&dialogs, area, [0, 0]));
        commands
    }

    /// The windows of a screen that is there again go back to their seats.
    pub(super) fn bring_home(&mut self, name: &str) -> Vec<Command> {
        let Some(area) = self.screens.named(name).map(Screen::usable) else {
            return Vec::new();
        };
        let mut commands = Vec::new();
        for i in 0..self.windows.len() {
            let active = self.focused.as_deref() == Some(self.windows[i].surface.as_str());
            let w = &mut self.windows[i];
            let now = w.spot();
            let Some(seat) = Lodging::go_home(&mut w.away, &now, |seat| seat.screen == name) else {
                continue;
            };
            let size = w.outer();
            w.sit(&seat, [area[0] - seat.area[0], area[1] - seat.area[1]]);
            if w.shown && w.outer() != size {
                w.given = w.given.or(w.size);
                commands.push(w.configure(active));
                commands.extend(w.style(&mut self.theme, active));
            }
            commands.push(w.place());
            if seat.area[2..] != area[2..] {
                commands.extend(self.keep_inside(&[i], area));
            }
        }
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
            let percent = w.framed.then_some(w.percent);
            let restore = w.restore;
            w.restore = restore.map(|to| inside_later(to, percent, area));
            if let Some(full) = &mut w.fullscreen {
                full.back = inside_later(full.back, percent, area);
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
            let from = screen.usable();
            let left: Vec<_> = (mine.iter())
                .map(|&i| (i, self.windows[i].seat(name, from), self.windows[i].spot()))
                .collect();
            if let Some(target) = self.screens.first().map(Screen::usable) {
                commands.extend(self.move_windows(&mine, from, target));
                commands.extend(self.keep_inside(&mine, target));
                commands.extend(self.keep_dialogs_inside(&dialogs, target, [0, 0]));
            } else {
                self.last_area = Some(from);
            }
            for (i, seat, now) in left {
                let w = &mut self.windows[i];
                let spot = w.spot();
                Lodging::lodge(&mut w.away, seat, &now, spot);
            }
            commands.extend(self.claim());
            commands.extend(self.leave_the_last_screen(name));
            if self.screens.is_empty() && self.host.is_some() {
                self.done = true;
            }
            self.sync_cube_keys();
        }
        commands
    }

    /// An xp of certain screens has none any more: it lets its windows go, so
    /// that another look shows them, and holds neither a claim nor the
    /// keyboard.
    fn leave_the_last_screen(&mut self, gone: &str) -> Vec<Command> {
        let name = gone.to_owned();
        let left = self.window_left(&Event::OutputRemoved { name });
        if let Err(err) = left {
            crate::log::log_warn!("the windows of {gone}: {err}");
        }
        if !self.book.released() {
            return Vec::new();
        }
        self.focused = None;
        self.desk.focused = false;
        withdrawn(NAME)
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A maximized window that is restored on a smaller screen stood under
    /// the taskbar by what its title bar grows in a large text size.
    #[test]
    fn a_window_restored_later_fits_with_a_large_caption() {
        let area = [0, 0, 1000, 700];
        for percent in [100, 150] {
            let frame = Frame::Window.sized(percent);
            let [x, y, w, h] = inside_later([500, 500, 900, 900], Some(percent), area);
            let [fw, fh] = frame.outer([w, h]);
            assert_eq!([x + fw, y + fh], [1000, 700], "{percent}");
        }
        let own = [10, 20, 300, 200];
        assert_eq!(inside_later(own, None, area), own);
    }
}
