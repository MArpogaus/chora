//! How the cube stands, noted on its node. The core keeps the node for a
//! moment when the construct goes, so that one that starts again has the
//! cube where it stood, with the same face at the front, and the person
//! before it or in it as they were.

use super::{CUBE, ClientError, Command, Construct, Host, PropsUpdate, update};
use crate::Pose;
use crate::view::{Act, Mode};

use serde::{Deserialize, Serialize};

/// The key of the note in the `meta` of the cube.
const STOOD: &str = "stood";

/// Where the cube stands, how large its faces are, which a change of the
/// screen leaves alone, its front face, and whether the person stepped back
/// from it, and how far that is.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Stood {
    at: [f64; 2],
    yaw: f64,
    front: usize,
    home: Pose,
    back: bool,
    size: [f64; 2],
    far: f64,
}

impl Host {
    /// How the cube stands, or will at the end of a turn or a step.
    fn stood(&self) -> Stood {
        Stood {
            at: self.at,
            yaw: self.yaw,
            front: self.front,
            home: self.home,
            back: self.view.mode() == Mode::Navigate,
            size: self.shape.size,
            far: self.far,
        }
    }

    /// The note of how the cube stands, when that changed.
    pub(super) fn note_stood(&mut self) -> Option<Command> {
        let now = self.stood();
        if self.noted.replace(now) == Some(now) {
            return None;
        }
        let text = serde_json::to_string(&now).ok()?;
        let meta = Some([(STOOD.to_owned(), text)].into());
        let props = PropsUpdate {
            meta,
            ..PropsUpdate::default()
        };
        Some(update(CUBE, props))
    }

    /// The cube stands as the one of an earlier construct did.
    pub(super) fn stand_as(&mut self, stood: &Stood) {
        (self.at, self.yaw, self.home) = (stood.at, stood.yaw, stood.home);
        (self.shape.size, self.far) = (stood.size, stood.far);
        if stood.front < self.outputs.len() {
            self.front = stood.front;
            self.angle = Host::rest_angle(stood.front);
        }
        if stood.back {
            self.view.act(Act::StepBack);
            self.stand = 1.0;
        }
    }
}

impl Construct {
    /// How the cube of an earlier construct stood, while the core keeps it.
    pub(crate) fn cube_before(&mut self) -> Result<Option<Stood>, ClientError> {
        let cube = self.rt.conn.query(&format!("id:{CUBE}"))?.pop();
        let note = cube.and_then(|node| node.props.meta.get(STOOD).cloned());
        Ok(note.and_then(|text| serde_json::from_str(&text).ok()))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::host_of;
    use super::*;

    #[test]
    fn a_cube_notes_how_it_stands_once_for_each_change() {
        let mut host = host_of(4);
        assert!(host.note_stood().is_some());
        assert!(host.note_stood().is_none(), "nothing changed");
        host.view.act(Act::StepBack);
        assert!(host.note_stood().is_some(), "the person stepped back");
        host.front = 2;
        assert!(host.note_stood().is_some(), "another face");
        let _ = host.child.as_mut().map(std::process::Child::wait);
    }

    /// Walk of 12-31: the scale of the screen changed, which leaves the faces
    /// as they are, and the construct started again: the person stepped in and
    /// stood far from a face of another size.
    #[test]
    fn a_cube_keeps_its_size_when_the_screen_has_another_one() {
        let mut was = host_of(4);
        (was.shape.size, was.far) = ([640.0, 360.0], 500.0);
        let mut now = host_of(4);
        now.stand_as(&was.stood());
        assert!((now.shape.size[0] - 640.0).abs() < 1e-9);
        assert!((now.far - 500.0).abs() < 1e-9);
        for host in [&mut was, &mut now] {
            let _ = host.child.as_mut().map(std::process::Child::wait);
        }
    }

    #[test]
    fn a_cube_stands_as_the_one_before() {
        let mut was = host_of(4);
        (was.at, was.yaw, was.front) = ([300.0, 900.0], 0.7, 2);
        was.view.act(Act::StepBack);
        let text = serde_json::to_string(&was.stood()).unwrap();
        let mut now = host_of(4);
        now.stand_as(&serde_json::from_str(&text).unwrap());
        assert_eq!(now.stood(), was.stood());
        assert!((now.stand - 1.0).abs() < 1e-9, "no step is under way");
        assert!((now.angle - Host::rest_angle(2)).abs() < 1e-9);
        let mut fewer = host_of(2);
        fewer.stand_as(&was.stood());
        assert_eq!(fewer.front, 0, "a face that is not there");
        for host in [&mut was, &mut now, &mut fewer] {
            let _ = host.child.as_mut().map(std::process::Child::wait);
        }
    }
}
