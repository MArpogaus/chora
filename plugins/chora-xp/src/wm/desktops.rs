//! Four desktops. Each desktop is a group with its windows; one shows at
//! a time, flat. xp draws no cube of its own (DB12): the one cube is the
//! construct's, which xp drives through the cube role on its faces
//! (`super::hosted`); on a screen a turn key or a Super drag shows the
//! next or the previous desktop at once.

use chora_scene::{Command, PropsUpdate};

use super::{Wm, screen};
use crate::{decoration, taskbar::DESKTOPS};

/// The group of a desktop.
pub fn desk_id(desktop: usize) -> String {
    format!("xp-desk-{desktop}")
}

/// The desktop some steps away, around the four.
pub fn offset(desktop: usize, steps: i32) -> usize {
    let n = i32::try_from(DESKTOPS).unwrap_or(1);
    let at = i32::try_from(desktop).unwrap_or(0);
    usize::try_from((at + steps).rem_euclid(n)).unwrap_or(0)
}

/// The desktops that a Super drag of `dx` pixels to the right over a work
/// area `width` wide steps: a quarter of the width is one, and a drag to
/// the left shows the next desktop, as a turn of a cube would.
pub fn drag_steps(dx: f64, width: f64) -> i32 {
    if dx.abs() * 4.0 < width {
        0
    } else if dx < 0.0 {
        1
    } else {
        -1
    }
}

impl Wm {
    /// Shows a desktop the short way round.
    pub(super) fn turn_to(&mut self, desktop: usize) -> Vec<Command> {
        self.turn(chora_kit::cube::quarters_to(
            self.desktop,
            desktop,
            DESKTOPS,
        ))
    }

    /// Moves the focused window, or the dialog with the keyboard, to the
    /// desktop some steps away and shows that desktop with it.
    pub(super) fn carry(&mut self, steps: i32) -> Vec<Command> {
        if self.cube_off() {
            return Vec::new();
        }
        let target = offset(self.desktop, steps);
        let Some(i) = self.focused.as_deref().and_then(|s| self.index(s)) else {
            let front = (self.panels.last()).filter(|_| self.panel_active());
            let front = front.map(|panel| panel.window_ref().group());
            let mut commands = self.turn(steps);
            let of_it = |p: &super::Panel| Some(p.window_ref().group()) == front;
            if let Some(raised) = self.raise_panel(of_it) {
                commands.extend(raised);
                commands.extend(self.keys_to_panel());
            }
            return commands;
        };
        self.windows[i].desktop = target;
        let mut commands = vec![Command::Move {
            id: decoration::group_id(&self.windows[i].surface),
            parent: Some(desk_id(target)),
            index: None,
        }];
        commands.extend(self.turn(steps));
        commands
    }

    /// Shows the desktop some steps away, on a screen. On virtual outputs
    /// alone the desktops are the faces of the cube of their host.
    pub(super) fn turn(&mut self, steps: i32) -> Vec<Command> {
        if steps == 0 || self.cube_off() {
            return Vec::new();
        }
        self.show_desktop(offset(self.desktop, steps))
    }

    /// Super and the left button down on a screen: the drag starts at a
    /// point of the scene.
    pub(super) fn grab_cube(&mut self, [x, _]: [f64; 2]) -> Vec<Command> {
        if !self.cube_off() {
            self.cube_grab = Some((x, x));
        }
        Vec::new()
    }

    /// The pointer moved with Super and the left button down.
    pub(super) fn drag_cube(&mut self, [x, _]: [f64; 2]) -> Vec<Command> {
        if let Some((_, at)) = &mut self.cube_grab {
            *at = x;
        }
        Vec::new()
    }

    /// The left button went up: a drag over a quarter of the width shows
    /// the next desktop (to the left) or the previous one (to the right).
    pub(super) fn release_cube(&mut self) -> Vec<Command> {
        let Some((start, at)) = self.cube_grab.take() else {
            return Vec::new();
        };
        let width = f64::from(screen::area(self.screens.first())[2]);
        self.turn(drag_steps(at - start, width))
    }

    /// Shows a desktop flat, without a turn.
    pub(super) fn show_desktop(&mut self, target: usize) -> Vec<Command> {
        let (keyboard, mut commands) = self.lay_desktop(target);
        if keyboard {
            commands.extend(self.keys_to_panel());
            return commands;
        }
        let top = self.topmost_except("");
        commands.extend(self.focus(top.as_deref()));
        commands
    }

    /// Shows a desktop flat and leaves the keyboard where it is; also
    /// whether a dialog there had it.
    pub(super) fn lay_desktop(&mut self, target: usize) -> (bool, Vec<Command>) {
        let (keyboard, mut commands) = self.swap_panels(target);
        self.desktop = target;
        commands.extend((0..DESKTOPS).map(|d| visible(&desk_id(d), d == self.desktop)));
        for w in &mut self.windows {
            w.held = false;
            commands.push(w.place());
        }
        (keyboard, commands)
    }
}

pub(super) fn visible(id: &str, visible: bool) -> Command {
    Command::Update {
        id: id.into(),
        props: PropsUpdate {
            visible: Some(visible),
            ..PropsUpdate::default()
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_desktops_go_round() {
        assert_eq!(offset(3, 1), 0);
        assert_eq!(offset(0, -1), 3);
        assert_eq!(offset(1, 2), 3);
    }

    #[test]
    fn a_drag_over_a_quarter_of_the_width_steps_one_desktop() {
        assert_eq!(drag_steps(-400.0, 1280.0), 1, "to the left: the next");
        assert_eq!(drag_steps(400.0, 1280.0), -1, "to the right: the previous");
        assert_eq!(drag_steps(-200.0, 1280.0), 0, "a short drag stays");
        assert_eq!(drag_steps(0.0, 1280.0), 0, "a click stays");
    }
}
