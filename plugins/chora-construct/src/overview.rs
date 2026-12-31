//! All windows at once (owner 12-30): one key and one door, and the camera
//! steps back until every window, the cube and the cylinders are in view.
//! The room does not move, only the camera does. A click on a window, or
//! Tab and Return, fly into it; the same key and Escape go back to where the
//! person was: the place in the walk, the window or the face.

use super::{
    BTN_LEFT, ClientError, Command, Construct, Event, FLY_MS, FLY_OUT_MS, LOOK, NodeKind, Pane,
    Pose, PropsUpdate, space,
};
use crate::{
    frame::overlaps,
    input::walk_key,
    labels::LARGE_ROOM,
    modes::By,
    panes::{create, update},
    view::{Act, Mode},
};
use chora_kit::wm::focus;
use chora_scene::InputMode;
use std::collections::BTreeMap;

/// The room around everything: at the sides, and at the top and the bottom,
/// where the bars and the names of the windows are, which grow with the text.
const ROOM: [f64; 2] = [48.0, 120.0];
/// Where a window is looked at, across and down, and at how many of these
/// points others may stand before it.
const GRID: [f64; 5] = [0.1, 0.3, 0.5, 0.7, 0.9];
const HIDDEN: usize = 5;
/// The directions that the camera may look in are this far apart, and so
/// far it looks down at most, in steps of the same size.
const TURN: f64 = std::f64::consts::PI / 18.0;
const DOWN: u8 = 5;
/// A window that turns its face this far aside shows no more than its edge.
const EDGE_ON: f64 = 0.3;

/// The sheet over the window of the pane with the node `pane`.
fn sheet_id(pane: &str) -> String {
    format!("{pane}-sheet")
}

/// What the person was in as the camera stepped back.
#[derive(Clone, Debug, PartialEq, Eq)]
enum From {
    Walk,
    /// A window that they typed into where it stands.
    Typed(String),
    /// The source of the pane that the camera was in.
    Pane(String),
    /// The face of the cube at the front.
    Face,
}

/// The camera stands back from everything.
#[derive(Debug)]
pub(crate) struct Overview {
    /// Where the person stood.
    pub(crate) back: Pose,
    from: From,
    /// The source of the pane that Return flies into.
    marked: Option<String>,
    /// What stood in the room, and the size of the output, as it was drawn.
    seen: (Vec<Solid>, [f64; 2]),
}

/// Something that has to be in view: its corners on the ground and half of
/// its height.
type Solid = (Vec<[f64; 2]>, f64);

/// The pose that looks along `yaw`, down by `pitch`, from as near as all
/// `solids` are in view with `room` around them, but no nearer than `stand`.
fn stands_back(
    lens: &space::Lens,
    stand: &Pose,
    (yaw, pitch): (f64, f64),
    room: [f64; 2],
    solids: &[Solid],
) -> Pose {
    let ((s, c), (sp, cp)) = (yaw.sin_cos(), pitch.sin_cos());
    let along = [s * cp, sp, c * cp];
    let sides = [
        ([c, 0.0, -s], (lens.w / 2.0 - room[0]) / lens.focal),
        (
            [-s * sp, cp, -c * sp],
            (lens.h / 2.0 - room[1]) / lens.focal,
        ),
    ];
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let corners: Vec<[f64; 3]> = (solids.iter())
        .flat_map(|(corners, half)| {
            (corners.iter()).flat_map(move |[x, z]| [[*x, *half, *z], [*x, -half, *z]])
        })
        .collect();
    let fits = sides.map(|(side, slope)| {
        let far = |sign: f64| {
            (corners.iter())
                .map(|p| sign * dot(*p, side) - slope * dot(*p, along))
                .fold(f64::MIN, f64::max)
        };
        let (one, other) = (far(1.0), far(-1.0));
        (
            f64::midpoint(one, -other),
            -f64::midpoint(one, other) / slope,
        )
    });
    let [(across, wide), (up, high)] = fits;
    let near = wide.min(high).min(dot([stand.x, 0.0, stand.z], along));
    let eye = |k: usize| across * sides[0].0[k] + up * sides[1].0[k] + near * along[k];
    Pose {
        x: eye(0),
        z: eye(2),
        yaw,
        pitch,
        y: eye(1),
    }
}

impl Construct {
    /// The two lower corners of a pane on the ground.
    fn corners_of(pane: &Pane) -> [[f64; 2]; 2] {
        let [rx, rz] = space::right(pane.yaw).map(|v| v * pane.size[0] / 2.0);
        let [x, z] = pane.at;
        [[x - rx, z - rz], [x + rx, z + rz]]
    }

    /// Everything that stands in the room.
    fn solids_of_the_room(&self) -> Vec<Solid> {
        let panes = (self.panes.iter()).map(|p| (Self::corners_of(p).to_vec(), p.size[1] / 2.0));
        let cylinders = self.cylinders.iter().map(crate::cylinder::Cylinder::solid);
        let cube = self.cube.as_ref().map(crate::cube::Host::solid);
        panes.chain(cylinders).chain(cube).collect()
    }

    /// Whether a pane that stands before the pane `k` shows at the point `p`
    /// of the screen, for a camera at `pose`.
    fn lies_before(&self, pose: &Pose, k: usize, p: [f64; 2]) -> bool {
        let far = space::depth(pose, self.panes[k].at);
        (self.panes.iter().enumerate()).any(|(i, other)| {
            let hit = space::hit(&self.lens, pose, p, other.at, other.size, other.yaw);
            i != k && hit.is_some() && space::depth(pose, other.at) < far
        })
    }

    /// Whether the name of the pane `k`, in the box `b`, lies on a pane that
    /// stands before it.
    pub(crate) fn lies_on_a_pane(&self, pose: &Pose, k: usize, b: [f64; 4]) -> bool {
        let across = [b[0], f64::midpoint(b[0], b[2]), b[2]];
        (across.iter()).any(|x| {
            [b[1], b[3]]
                .iter()
                .any(|y| self.lies_before(pose, k, [*x, *y]))
        })
    }

    /// Whether more than `HIDDEN` of the pane `k` lies behind others.
    fn lies_behind(&self, pose: &Pose, k: usize) -> bool {
        let pane = &self.panes[k];
        let matrix = space::pane_matrix(&self.lens, pose, pane.at, pane.size, pane.yaw);
        let points = GRID.iter().flat_map(|u| GRID.map(|v| [*u, v]));
        let behind = points
            .map(|[u, v]| space::project(&matrix, u * pane.size[0], v * pane.size[1]))
            .filter(|p| self.lies_before(pose, k, *p))
            .count();
        behind > HIDDEN
    }

    /// How many panes a camera at `pose` does not see well: their back or
    /// their edge shows, they lie behind others, or their name has no place.
    fn hidden_from(&self, pose: &Pose) -> usize {
        let aside = |p: &Pane| {
            let to = [p.at[0] - pose.x, p.at[1] - pose.z];
            let faces = to[0] * p.yaw.sin() + to[1] * p.yaw.cos();
            faces < EDGE_ON * to[0].hypot(to[1])
        };
        let names: Vec<[[f64; 4]; 2]> = (self.panes.iter())
            .map(|p| self.name_boxes(pose, p, LARGE_ROOM * self.zoom(), true))
            .collect();
        let nameless = |k: usize| {
            names[k].iter().all(|name| {
                let mut others = names.iter().enumerate().filter(|(i, _)| *i != k);
                others.any(|(_, [under, _])| overlaps(*name, *under))
                    || self.lies_on_a_pane(pose, k, *name)
            })
        };
        (self.panes.iter().enumerate())
            .filter(|(k, p)| aside(p) || self.lies_behind(pose, *k) || nameless(*k))
            .count()
    }

    /// Where the camera sees everything: it looks as the person does, or is
    /// turned and looks down as little as it takes to hide the fewest
    /// windows.
    fn sees_everything(&self, stand: &Pose) -> Pose {
        let solids = self.solids_of_the_room();
        let room = [ROOM[0], ROOM[1] * self.zoom()];
        let turns = (0..=18_u8).flat_map(|k| [f64::from(k), -f64::from(k)]);
        turns
            .flat_map(|turn| (0..=DOWN).map(move |down| (turn, -f64::from(down))))
            .map(|(turn, down)| (stand.yaw + turn * TURN, down * TURN))
            .map(|look| stands_back(&self.lens, stand, look, room, &solids))
            .min_by_key(|pose| self.hidden_from(pose))
            .unwrap_or(*stand)
    }

    /// The panes from left to right as they show.
    fn in_a_row(&self) -> Vec<usize> {
        let pose = self.target();
        let x = |i: &usize| {
            let b = self.box_from(&pose, &self.panes[*i]);
            f64::midpoint(b[0], b[2])
        };
        let mut row: Vec<usize> = (0..self.panes.len()).collect();
        row.sort_by(|a, b| x(a).total_cmp(&x(b)));
        row
    }

    /// The pane that Return flies into while the camera stands back.
    pub(crate) fn marked_pane(&self) -> Option<usize> {
        let marked = self.overview.as_ref()?.marked.as_ref()?;
        self.panes.iter().position(|p| p.source == *marked)
    }

    fn mark(&mut self, i: Option<usize>) -> Result<(), ClientError> {
        let source = i.and_then(|i| self.panes.get(i)).map(|p| p.source.clone());
        if let Some(overview) = self.overview.as_mut() {
            overview.marked = source;
        }
        self.frame()
    }

    /// The key and the door: the camera steps back from everything, or
    /// goes back to where the person was. An empty room stays as it is.
    pub(crate) fn toggle_overview(&mut self) -> Result<(), ClientError> {
        if self.overview.is_some() {
            return self.leave_overview();
        }
        if self.moving.is_some() {
            return Ok(());
        }
        self.drag = None;
        let _ = chora_kit::menu::dismiss();
        self.close_list()?;
        self.close_sheet()?;
        if !self.active || self.solids_of_the_room().is_empty() {
            return Ok(());
        }
        let back = self.stand();
        let window = self.window_in_use();
        let from = match (self.inside(), &window) {
            (Some(source), _) => From::Pane(source),
            (None, Some(window)) => From::Typed(window.clone()),
            (None, None) if self.cube_in_use() => From::Face,
            (None, None) => From::Walk,
        };
        if from == From::Face {
            self.mode_act(Act::StepBack, By::Person)?;
        } else if from == From::Walk {
            let walk = self.keys_to_the_walk();
            self.rt.conn.apply(vec![walk])?;
        } else {
            self.step_out()?;
        }
        let marked = (window.or_else(|| self.inside()))
            .and_then(|w| self.panes.iter().position(|p| p.source == w))
            .or_else(|| self.pane_ahead())
            .or_else(|| self.in_a_row().first().copied());
        self.look_at_everything(back, from);
        self.mark(marked)?;
        self.regrab()?;
        self.draw_hints()
    }

    /// The camera glides to where it sees everything.
    fn look_at_everything(&mut self, back: Pose, from: From) {
        self.stride = None;
        self.glide_to(self.sees_everything(&back), FLY_OUT_MS, None);
        if let Some(glide) = self.glide.as_mut() {
            glide.smooth = true;
        }
        self.overview = Some(Overview {
            back,
            from,
            marked: None,
            seen: self.seen_now(),
        });
    }

    fn seen_now(&self) -> (Vec<Solid>, [f64; 2]) {
        (self.solids_of_the_room(), [self.lens.w, self.lens.h])
    }

    /// The room or the output changed: the camera sees everything that is
    /// there now, or goes back from an empty room. It waits for the end of
    /// a drag.
    pub(crate) fn overview_follows(&mut self) -> Result<(), ClientError> {
        let Some(overview) = self.overview.as_ref() else {
            return Ok(());
        };
        if self.moving.is_some() || overview.seen == self.seen_now() {
            return Ok(());
        }
        if self.solids_of_the_room().is_empty() {
            return self.leave_overview();
        }
        let marked = self
            .marked_pane()
            .or_else(|| self.in_a_row().first().copied());
        if let Some(Overview { back, from, .. }) = self.overview.take() {
            self.look_at_everything(back, from);
        }
        self.mark(marked)
    }

    /// A clear sheet lies over each window while all show at once: a click
    /// chooses the window and presses nothing in its program.
    pub(crate) fn sheets_follow(&mut self) -> Result<(), ClientError> {
        let shows = |p: &&Pane| p.attached && self.rests.screen_with(&p.source).is_none();
        let wanted: BTreeMap<String, [f64; 2]> = (self.panes.iter())
            .filter(|p| self.overview.is_some() && shows(p))
            .map(|p| (p.node(), p.size))
            .collect();
        if wanted == self.sheets {
            return Ok(());
        }
        let before = std::mem::replace(&mut self.sheets, wanted);
        let stands = |node: &String| self.panes.iter().any(|p| p.node() == *node);
        let gone = (before.keys()).filter(|node| !self.sheets.contains_key(*node) && stands(node));
        let mut commands: Vec<Command> = gone
            .map(|node| Command::Remove {
                id: sheet_id(node),
                to: None,
            })
            .collect();
        commands.extend((self.sheets.iter()).map(|(node, size)| {
            let props = PropsUpdate {
                size: Some(*size),
                ..PropsUpdate::default()
            };
            if before.contains_key(node) {
                return update(&sheet_id(node), props);
            }
            create(
                &sheet_id(node),
                NodeKind::Rect,
                node,
                PropsUpdate {
                    color: Some([0.0; 4]),
                    input: Some(InputMode::Accept),
                    ..props
                },
            )
        }));
        self.rt.conn.try_apply(commands).map(drop)
    }

    /// The pane of a window or of the sheet over it.
    fn pane_under(&self, node: &str) -> Option<usize> {
        let sheet = |p: &Pane| node.strip_suffix("-sheet") == Some(&p.node());
        (self.panes.iter()).position(|p| p.window() == Some(node) || sheet(p))
    }

    /// Back to where the person was.
    pub(crate) fn leave_overview(&mut self) -> Result<(), ClientError> {
        let Some(Overview { back, from, .. }) = self.overview.take() else {
            return Ok(());
        };
        self.glide_to(back, FLY_MS, None);
        match from {
            From::Face if self.cube.is_some() => self.mode_act(Act::StepIn, By::Person)?,
            From::Walk | From::Face => {}
            From::Typed(window) => {
                if self.own_window(&window) {
                    self.walk_keys = false;
                    self.rt.conn.apply(vec![focus::give(window)])?;
                }
            }
            From::Pane(source) => {
                if let Some(i) = self.panes.iter().position(|p| p.source == source) {
                    self.fly_in(i)?;
                }
            }
        }
        self.regrab()?;
        self.frame()?;
        self.draw_hints()
    }

    /// Flies into the pane `i` out of the overview; the step out of it goes
    /// to where the person stood, or before the pane when it does not show
    /// from there.
    fn fly_in_from_everything(&mut self, i: usize) -> Result<(), ClientError> {
        self.fly_in(i)?;
        self.step_back_before_it();
        Ok(())
    }

    /// The keys and the pointer while the camera stands back; whether it
    /// took the event. A key with a modifier goes on to its action, any
    /// other one does nothing here.
    pub(crate) fn overview_input(&mut self, event: &Event) -> Result<bool, ClientError> {
        if self.overview.is_none() {
            return Ok(false);
        }
        let accepts = self.rt.accepts_injected();
        if let Some((key, modifiers, _)) = walk_key(event, accepts) {
            return self.overview_key(key, modifiers);
        }
        match event {
            Event::PointerEntered { node, moved, .. } => { // injected: Construct::event drops an injected pointer event first
                let over = self.pane_under(node);
                if let Some(i) = over.filter(|_| *moved) {
                    self.mark(Some(i))?;
                }
                Ok(false)
            }
            Event::PointerPressed { button, .. } if *button != BTN_LEFT => Ok(true), // injected: no act
            Event::PointerScroll { .. } => Ok(true), // injected: no act
            Event::PointerPressed { node, position, .. } // injected: look_pointer in the guard drops an injected press
                if crate::input::look_pointer(event, accepts) =>
            {
                self.overview_press(node, *position)
            }
            Event::PointerMoved { node, .. } | Event::PointerReleased { node, .. } => Ok(node == LOOK), // injected: no act
            _ => Ok(false),
        }
    }

    pub(crate) fn overview_key(
        &mut self,
        key: &str,
        modifiers: &[String],
    ) -> Result<bool, ClientError> {
        if modifiers.iter().any(|m| m != "Shift") {
            return Ok(false);
        }
        let row = self.in_a_row();
        let at = (self.marked_pane()).and_then(|i| row.iter().position(|k| *k == i));
        let next = at.map_or(0, |at| (at + 1) % row.len());
        let previous = at.map_or(0, |at| (at + row.len() - 1) % row.len());
        let to = match key {
            "Tab" if modifiers.is_empty() => next,
            "Right" | "Down" => next,
            "Tab" | "ISO_Left_Tab" | "Left" | "Up" => previous,
            "Return" | "KP_Enter" => {
                if let Some(i) = self.marked_pane() {
                    self.fly_in_from_everything(i)?;
                }
                return Ok(true);
            }
            "Escape" => return self.leave_overview().map(|()| true),
            _ => return Ok(key != "F1" && !key.starts_with("XF86") && key != "Print"),
        };
        self.mark(row.get(to).copied()).map(|()| true)
    }

    /// A press on a window flies into it, one on a face of the cube steps
    /// into that face; the doors, the hints and the empty space keep theirs.
    fn overview_press(&mut self, node: &str, at: [f64; 2]) -> Result<bool, ClientError> {
        let window = self.pane_under(node);
        let face = crate::cube::face_of(node);
        let pane = match (window, face) {
            (Some(i), _) => Some(i),
            (None, Some(_)) => self.pane_before_cube(at),
            (None, None)
                if node == LOOK || self.is_card(node) || self.texture_pane(node).is_some() =>
            {
                self.name_at(at).or_else(|| self.pane_at(at))
            }
            (None, None) => return Ok(false),
        };
        if let Some(i) = pane {
            self.fly_in_from_everything(i)?;
        } else if let Some(face) = face
            && (self.cube.as_ref()).is_some_and(|c| c.view().mode() == Mode::Navigate)
        {
            self.step_into(face)?;
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests;
