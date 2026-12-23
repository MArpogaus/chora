//! Where a window stands on a face of the cube (co-drop r1): a window that
//! the person drops onto a face lands at the drop point, also when the face
//! manager is still starting and answers late (`LateDrop`, rcrr11-1), and a
//! window put back into its face returns to where it stood before it was
//! pulled out (`Stand`).

use std::time::Instant;

use crate::put::Put;

/// The middle of the title bar of a framed window lies this far above the
/// top of its client area: the title bar is 25 px high, its middle 12 px
/// from the frame, and the client area starts under it.
pub(crate) const MIDDLE_ABOVE_CLIENT: f64 = 13.0;

/// How many windows keep the place the construct put them at.
const KEPT: usize = 16;

/// A window that the construct put on a face with `window.move`: the point
/// `at` it asked for, the middle of the title bar, and where the top left
/// of the window showed right after, so a later look at the window tells
/// what the person moved since, whatever its frame is.
#[derive(Debug, Clone)]
pub(crate) struct Stand {
    pub(crate) surface: String,
    pub(crate) output: String,
    pub(crate) at: [i32; 2],
    pub(crate) seen: Option<[f64; 2]>,
}

/// Where the window of a pane goes when it comes back into the face it was
/// pulled out of: the face and the point for `window.move`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Way {
    pub(crate) surface: String,
    pub(crate) output: String,
    pub(crate) at: [i32; 2],
}

/// The stands that the construct keeps: the last ones it made.
#[derive(Debug, Default)]
pub(crate) struct Stands(Vec<Stand>);

impl Stands {
    /// Keeps the stand of a window, as the newest.
    pub(crate) fn keep(&mut self, stand: Stand) {
        self.forget(&stand.surface);
        self.0.push(stand);
        if self.0.len() > KEPT {
            self.0.remove(0);
        }
    }

    /// The window was put with no point of the construct, or it is gone.
    pub(crate) fn forget(&mut self, surface: &str) {
        self.0.retain(|s| s.surface != surface);
    }

    /// The stand of `surface` on `output`.
    pub(crate) fn of(&self, surface: &str, output: &str) -> Option<&Stand> {
        self.0
            .iter()
            .find(|s| s.surface == surface && s.output == output)
    }
}

/// The way back of a window now at `now`, the top left and the size of its
/// client area on its face: its stand moved by what the person moved it
/// since; with no stand the point that fits a framed window there.
pub(crate) fn way_back(stand: Option<&Stand>, now: Option<[f64; 4]>) -> Option<[f64; 2]> {
    match (stand, now) {
        (Some(stand), Some(now)) => {
            let [sx, sy] = stand.seen.unwrap_or([now[0], now[1]]);
            let [ax, ay] = stand.at.map(f64::from);
            Some([ax + now[0] - sx, ay + now[1] - sy])
        }
        (Some(stand), None) => Some(stand.at.map(f64::from)),
        (None, Some([x, y, w, _])) => Some([x + w / 2.0, y - MIDDLE_ABOVE_CLIENT]),
        (None, None) => None,
    }
}

/// A drop of a pane onto a face whose face manager was given the window
/// but cannot place it yet: it waits, like the put of the give key, until
/// the manager lists `window.move` and answers a call, and the window then
/// goes to `at` on `output`; the wait ends told when it runs out.
pub(crate) struct LateDrop {
    pub(crate) surface: String,
    pub(crate) to: String,
    pub(crate) output: String,
    /// The drop point in the face, the size of the pane the window came
    /// from and the size of the face: the window goes where it fits whole
    /// (`whole_on_face`) at the size that it takes on the way.
    pub(crate) point: [f64; 2],
    pub(crate) pane: [f64; 2],
    pub(crate) face: [f64; 2],
    /// Where the drag took the pane, its centre and its yaw: it goes back
    /// there when the manager does not take the window.
    pub(crate) home: ([f64; 2], f64),
    /// The cube stood back at the drop, so the window comes with a step in.
    pub(crate) stood_back: bool,
    /// The manager answered: it places the window once that has landed.
    pub(crate) ready: bool,
    pub(crate) wait: Put,
}

impl LateDrop {
    pub(crate) fn new(
        (surface, to, output): (&str, &str, &str),
        (point, pane, face): ([f64; 2], [f64; 2], [f64; 2]),
        (home, stood_back): (([f64; 2], f64), bool),
        limit: std::time::Duration,
    ) -> Self {
        Self {
            surface: surface.to_owned(),
            to: to.to_owned(),
            output: output.to_owned(),
            point,
            pane,
            face,
            home,
            stood_back,
            ready: false,
            wait: Put::new(surface, Instant::now(), limit),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Stand, Stands, way_back};

    fn stand(at: [i32; 2], seen: Option<[f64; 2]>) -> Stand {
        Stand {
            surface: "s1".into(),
            output: "VIRTUAL-1".into(),
            at,
            seen,
        }
    }

    /// The way back is the point the construct asked for, moved by what
    /// the person moved the window since, whatever its frame is.
    #[test]
    fn the_way_back_follows_a_window_the_person_moved() {
        let kept = stand([640, 200], Some([540.0, 188.0]));
        let unmoved = Some([540.0, 188.0, 200.0, 200.0]);
        assert_eq!(way_back(Some(&kept), unmoved), Some([640.0, 200.0]));
        let moved = Some([600.0, 150.0, 200.0, 200.0]);
        assert_eq!(way_back(Some(&kept), moved), Some([700.0, 162.0]));
        assert_eq!(
            way_back(Some(&kept), None),
            Some([640.0, 200.0]),
            "pulled out"
        );
    }

    /// With no stand a framed window goes back by the middle of its
    /// width and 13 px above its client area; with neither, nowhere.
    #[test]
    fn a_window_without_a_stand_goes_back_where_its_frame_fits() {
        let now = Some([100.0, 100.0, 200.0, 100.0]);
        assert_eq!(way_back(None, now), Some([200.0, 87.0]));
        assert_eq!(way_back(None, None), None);
    }

    /// The newest stands are kept, one for each window.
    #[test]
    fn a_window_has_one_stand_and_the_oldest_go() {
        let mut stands = Stands::default();
        stands.keep(stand([1, 1], None));
        stands.keep(stand([2, 2], None));
        assert_eq!(stands.of("s1", "VIRTUAL-1").map(|s| s.at), Some([2, 2]));
        stands.forget("s1");
        assert!(stands.of("s1", "VIRTUAL-1").is_none());
        for i in 0..40 {
            let surface = format!("w{i}");
            let mut kept = stand([i, i], None);
            kept.surface = surface;
            stands.keep(kept);
        }
        assert!(stands.of("w0", "VIRTUAL-1").is_none() && stands.of("w39", "VIRTUAL-1").is_some());
    }
}
