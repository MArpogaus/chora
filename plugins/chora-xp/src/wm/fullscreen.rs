//! The full screen: a window over its whole output. It lies over the
//! taskbar of that output, which goes while the window is the top one there
//! and comes back with the start menu, or with what is raised over the
//! window.

use super::{Command, Screen, Window, Wm, screen};

impl Wm {
    /// A window goes over its whole output and to the top; one that has no
    /// size yet starts there, on the output for a new window. The program
    /// can name another `output`, as for a presentation. One whose task
    /// button asks for attention stays behind the window in use until the
    /// person comes to it.
    pub(super) fn fullscreen(&mut self, surface: &str, output: Option<&str>) -> Vec<Command> {
        let mut commands = Vec::new();
        let shows = |w: &Window| w.shown && !w.minimized && !w.wants && w.desktop == self.desktop;
        if self.index(surface).is_some_and(|i| shows(&self.windows[i])) {
            commands.extend(self.activate(surface));
        }
        let Some(i) = self.index(surface) else {
            return commands;
        };
        if self.windows[i].fullscreen.is_none() {
            self.start_at_home(i);
        }
        let active = self.is_active(surface);
        let w = &mut self.windows[i];
        let named = output.and_then(|name| self.screens.named(name));
        if let Some(screen) = named.or_else(|| self.screens.at(w.rect())) {
            w.fill(screen.whole());
            commands.push(w.configure(active));
            commands.extend(w.style(&mut self.theme, active));
        }
        commands
    }

    /// A window leaves the full screen for its place of before. One that
    /// never had a size chooses it now, and [`Self::resized`] places it.
    pub(super) fn end_fullscreen(&mut self, surface: &str) -> Vec<Command> {
        let Some(i) = self.index(surface) else {
            return Vec::new();
        };
        let active = self.is_active(surface);
        let w = &mut self.windows[i];
        let back = w.fullscreen.map_or_else(|| w.rect(), |full| full.back);
        let usable = screen::usable(self.screens.at(back));
        let mut commands = Vec::from_iter(w.end_fullscreen(usable, active));
        if w.size.is_some() {
            commands.extend(w.style(&mut self.theme, active));
        }
        commands
    }

    /// A program on the full screen maximizes its window, or ends that: the
    /// window is so once the full screen ends.
    pub(super) fn maximize_later(&mut self, surface: &str, maximized: bool) -> Vec<Command> {
        let Some(i) = self.index(surface) else {
            return Vec::new();
        };
        let w = &mut self.windows[i];
        if let Some(full) = &mut w.fullscreen {
            if maximized {
                w.restore.get_or_insert(full.back);
            } else if let Some(back) = w.restore.take() {
                full.back = back;
            }
        }
        let active = self.is_active(surface);
        vec![self.windows[i].configure(active)]
    }

    /// Whether a window on the full screen lies over the taskbar of a
    /// screen: it is the top one there, no dialog lies over it, and the
    /// start menu of that taskbar is shut.
    pub(super) fn covered(&self, screen: &Screen) -> bool {
        let here = |rect| {
            let at = self.screens.at(rect);
            at.is_some_and(|s| s.output == screen.output)
        };
        let shows = |w: &&Window| {
            w.shown
                && !w.minimized
                && w.desktop == self.desktop
                && !self.floats.vanished(&w.surface)
                && here(w.rect())
        };
        let top = self.windows.iter().rev().find(shows);
        let under_a_dialog = |w: &Window| {
            !self.over_dialogs.contains(&w.surface)
                && (self.panels.iter()).any(|p| here(p.window_ref().frame()))
        };
        self.menu_output() != Some(screen.output.as_str())
            && top.is_some_and(|w| w.fullscreen.is_some() && !under_a_dialog(w))
    }

    /// Tells the HUD host which screens a window on the full screen covers,
    /// when that changed, so that its figure does not lie over a film.
    pub(super) fn tell_covered(&mut self) {
        let covered: Vec<String> = (self.screens.iter())
            .filter(|screen| self.covered(screen))
            .map(|screen| screen.output.clone())
            .collect();
        if self.panel.covered_told.as_ref() == Some(&covered) {
            return;
        }
        let event = chora_kit::hud::look_covered_event(&covered);
        self.panel.covered_told = match self
            .rt
            .conn
            .call::<_, serde_json::Value>("events.emit", event)
        {
            Ok(_) => Some(covered),
            Err(err) => {
                chora_kit::runtime::report(super::NAME, &err);
                None
            }
        };
    }
}

#[cfg(test)]
mod tests;
