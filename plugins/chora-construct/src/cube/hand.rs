//! The drag with the modifier on the front face at 1:1: the construct
//! holds the drag of the turn on the faces, so the hand turns the cube in
//! use mode as the drag of a window manager turned its own cube, and the
//! window manager of the faces holds no such binding (`WM7b`).

use crate::view::Mode;

use super::{ClientError, Construct, Host};

impl Host {
    /// Whether a hand holds the cube.
    pub(crate) const fn is_held(&self) -> bool {
        self.press.is_some()
    }
}

impl Construct {
    /// A press with the modifier at a point of the screen: on the front
    /// face of a cube at rest in use mode, the hand takes the cube.
    pub(crate) fn hand_press(&mut self, at: [f64; 2]) -> bool {
        let outside = self.inside().is_none();
        let Some(host) = self.cube.as_mut().filter(|c| c.view.mode() == Mode::Use) else {
            return false;
        };
        if !outside || !host.rests() {
            return false;
        }
        host.press(host.front, None, at);
        host.press.is_some()
    }

    /// The pointer moved while the hand holds the cube: it follows.
    pub(crate) fn hand_moved(&mut self, at: [f64; 2]) -> Result<bool, ClientError> {
        let width = self.lens.w;
        let Some(host) = self.cube.as_mut().filter(|c| c.press.is_some()) else {
            return Ok(false);
        };
        match host.drag(at, width, super::input_time(0)) {
            super::Dragged::Yaw(_) => {
                self.frame()?;
                self.sync_float()?;
            }
            super::Dragged::Pull(window) => {
                host.forget_press(chora_kit::clock::now());
                self.pull_plane(&window, at)?;
            }
            super::Dragged::Nothing => {}
        }
        Ok(true)
    }

    /// The hand lets go: the cube settles on the nearest face, or goes on
    /// after a flick.
    pub(crate) fn hand_released(&mut self) -> Result<bool, ClientError> {
        let Some(host) = self.cube.as_mut().filter(|c| c.press.is_some()) else {
            return Ok(false);
        };
        host.release(chora_kit::clock::now(), super::input_time(0));
        self.frame()?;
        Ok(true)
    }
}
