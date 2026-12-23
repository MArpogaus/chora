//! Panes beside a cube that stands back (co-21, co-54, design/beat3-cause.md
//! causes 2 and 3): one rule places them. A pane that the construct shows
//! while the cube stands back gets the nearest free slot, a box that holds
//! the pane and its label, clear of the cube and of every other pane with
//! its label, in the row beside the cube (`space::slot_beside`). It holds
//! for a new window, a manager pane, a pane of a construct file, a drop or
//! a `pane.move` that would cover the cube or another pane, and every pane
//! at the step back. A pane that has to move glides there over `LIFT_MS`;
//! no pane is ever hidden to make room. A pane that gave way at the step
//! back goes home when the cube steps in or closes; one that the person
//! moves meanwhile stays where they put it.

use super::Host;
use crate::{ClientError, Command, Construct, PaneFile, Pose, space};

/// The gap between two boxes in the row beside the cube, and between a
/// box and the edge of the screen, in pixels.
pub(super) const ROW_GAP: f64 = 8.0;

/// The room kept clear on each side of the cube, in widths of its box on
/// the screen: the cube shifts a little as it settles where it stands.
const CLEAR: f64 = 0.1;

/// The narrowest a pane in a slot shows, in pixels: a side with less room
/// has no slot.
pub(super) const NARROWEST: f64 = 64.0;

/// The width of the label of a pane whose title is not known yet, in
/// pixels: the pane settles again once it shows (`make_room`).
const LABEL_GUESS: f64 = 160.0;

/// A pane that gave way: its centre and yaw at home and beside the cube.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Aside {
    home: ([f64; 2], f64),
    pub(crate) beside: ([f64; 2], f64),
}

impl Aside {
    /// The centre and the yaw at `stand`, from home at 0 to beside the
    /// cube at 1.
    fn at(&self, stand: f64) -> ([f64; 2], f64) {
        let k = stand.clamp(0.0, 1.0);
        let ((home, home_yaw), (beside, beside_yaw)) = (self.home, self.beside);
        (
            [
                home[0] + (beside[0] - home[0]) * k,
                home[1] + (beside[1] - home[1]) * k,
            ],
            home_yaw + (beside_yaw - home_yaw) * k,
        )
    }
}

impl Host {
    /// The centre of the cube once it stands back, and the box that it
    /// covers on the screen of `lens` and `pose` then.
    fn stood(&mut self, lens: &space::Lens, pose: &Pose) -> ([f64; 2], Option<[f64; 4]>) {
        let now = (self.stand, self.shift, self.lean);
        self.stand = 1.0;
        self.aim(lens, pose);
        let stood = (self.centre(), self.screen_box(lens, pose));
        (self.stand, self.shift, self.lean) = now;
        stood
    }

    /// The box that the cube covers on the screen of `lens` and `pose`
    /// once it stands back, at rest, with a margin of `CLEAR` of its width
    /// on each side; and its centre then.
    fn stood_clear(&mut self, lens: &space::Lens, pose: &Pose) -> Option<([f64; 2], [f64; 4])> {
        let (centre, b) = self.stood(lens, pose);
        let b = b?;
        let margin = CLEAR * (b[2] - b[0]);
        Some((centre, [b[0] - margin, b[1], b[2] + margin, b[3]]))
    }

    /// How far `at` lies to the right of `centre`, across the view of the
    /// cube.
    fn across(&self, centre: [f64; 2], at: [f64; 2]) -> f64 {
        let (s, c) = self.yaw.sin_cos();
        (at[0] - centre[0]) * c - (at[1] - centre[1]) * s
    }
}

/// How much of the box `b` lies over the `cube` and the `others`, with `ROW_GAP` of margin on each.
pub(super) fn overlap_area(b: [f64; 4], cube: [f64; 4], others: &[[f64; 4]]) -> f64 {
    (others.iter().chain([&cube]))
        .map(|o| {
            let w = (b[2].min(o[2]) - b[0].max(o[0]) + ROW_GAP).max(0.0);
            let h = (b[3].min(o[3]) - b[1].max(o[1]) + ROW_GAP).max(0.0);
            w * h
        })
        .sum()
}

/// Whether the boxes `a` and `b` come nearer than `ROW_GAP`.
fn crowds(a: [f64; 4], b: [f64; 4]) -> bool {
    crate::frame::overlaps(
        a,
        [
            b[0] - ROW_GAP,
            b[1] - ROW_GAP,
            b[2] + ROW_GAP,
            b[3] + ROW_GAP,
        ],
    )
}

/// The free slot of a pane: its place, and its box with its label.
type Slot = ([f64; 2], [f64; 4]);

impl Construct {
    /// The cube while it stands back or steps back: its centre once it
    /// stands back, and the box that it covers on the screen then; none
    /// while the person looks past it.
    pub(crate) fn standing_cube(&mut self) -> Option<([f64; 2], [f64; 4])> {
        let (lens, pose) = (self.lens, self.pose);
        let host = (self.cube.as_mut()).filter(|h| !h.view().forwards())?;
        (host.stood_clear(&lens, &pose))
            .filter(|(_, b)| (0.0..=lens.w).contains(&f64::midpoint(b[0], b[2])))
    }

    /// The cube that stands back, for the panes that find their places
    /// beside it: none while the person looks at a cylinder.
    pub(super) fn cube_to_clear(&mut self) -> Option<([f64; 2], [f64; 4])> {
        (self.standing_cube()).filter(|_| self.cylinder_ahead().is_none())
    }

    /// The box of a pane whose box on the screen is `b` together with its
    /// label `label` wide, cut to the width of the pane (sh-89): the pill
    /// hangs a unit below the middle of its bottom edge, inside the output
    /// (`place_neighbour`).
    pub(crate) fn with_label(&self, b: [f64; 4], label: f64) -> [f64; 4] {
        let label = label.min(b[2] - b[0]);
        let unit = self.settings.value.style.unit;
        let x = (f64::midpoint(b[0], b[2]) - label / 2.0)
            .clamp(ROW_GAP, (self.lens.w - label - ROW_GAP).max(ROW_GAP));
        [
            b[0].min(x),
            b[1],
            b[2].max(x + label),
            b[3] + unit + chora_kit::glass::LABEL_CAPSULE,
        ]
    }

    /// The width of the label of the pane `i`.
    pub(super) fn label_of(&mut self, i: usize) -> f64 {
        let title = self.pane_title(i);
        self.styled().label_width(&title)
    }

    /// The boxes with their labels of the panes in front of the eye other
    /// than `skip`.
    fn labelled_boxes(&mut self, skip: Option<usize>) -> Vec<[f64; 4]> {
        let pose = self.pose;
        let shown: Vec<usize> = (0..self.panes.len())
            .filter(|&k| Some(k) != skip && space::depth(&pose, self.panes[k].at) > 0.0)
            .collect();
        let mut boxes = Vec::new();
        for k in shown {
            let (b, label) = (self.screen_box_of(&self.panes[k]), self.label_of(k));
            boxes.push(self.with_label(b, label));
        }
        boxes
    }

    /// The slots on one side of the shape, on the left for `left`, for a
    /// pane of `size` with a label `label` wide: its box with its label
    /// ends `ROW_GAP` short of `limit`, toward the shape, in the row of
    /// `space::slot_beside`. The pane shows at the depth of the shape, as
    /// wide as the room on its side lets it; outside the leash (C4), where
    /// the fog hides it, the slot also comes nearer, as far as the room
    /// lets it, and shows larger. The label is as wide as the pane at most.
    /// None when the box does not fit between `limit` and the edge of the
    /// screen.
    fn slots_at(
        &self,
        (size, label): ([f64; 2], f64),
        depth: f64,
        (limit, left): (f64, bool),
    ) -> Vec<Slot> {
        let (lens, pose) = (self.lens, self.pose);
        let room = if left { limit } else { lens.w - limit } - 2.0 * ROW_GAP;
        let natural = size[0] * lens.focal / depth.max(lens.focal * 0.1);
        let mut wide = natural.min(room);
        let mut slots = Vec::new();
        let on_screen = |mine: [f64; 4]| mine[0] >= 0.0 && mine[2] <= lens.w;
        for _ in 0..4 {
            if wide < NARROWEST {
                break;
            }
            let edge = if left {
                limit - ROW_GAP
            } else {
                limit + ROW_GAP
            };
            let Some((at, b)) = space::slot_beside(&lens, &pose, size, (edge, 0.0, wide), left)
            else {
                break;
            };
            let mine = self.with_label(b, label);
            if on_screen(mine) {
                slots.push((at, mine));
            }
            let far = at[0].hypot(at[1]) / self.radius();
            if far <= 1.0 || wide * far * 1.01 > room {
                break;
            }
            wide *= far * 1.01;
        }
        slots
    }

    /// The nearest slot to the screen point `near_x` for a `pane` (its
    /// size and the width of its label) beside the `cube` box of a cube at
    /// `depth` that crowds none of the boxes `others`, nor the cube: next
    /// to the cube, or past one of the others, on the side `side` (the left
    /// for true) or on either, inside the leash where one is free. With no
    /// free slot, the one that overlaps the cube and the others least: no
    /// pane is lost.
    pub(super) fn free_slot_among(
        &self,
        pane: ([f64; 2], f64),
        (cube, depth): ([f64; 4], f64),
        others: &[[f64; 4]],
        (near_x, side): (f64, Option<bool>),
    ) -> Option<Slot> {
        let limits = (others.iter())
            .flat_map(|o| [(o[0], true), (o[2], false)])
            .filter(|&(x, left)| if left { x <= cube[0] } else { x >= cube[2] })
            .chain([(cube[0], true), (cube[2], false)])
            .filter(|&(_, left)| side.is_none_or(|s| s == left));
        let radius = self.radius();
        let score = |(at, b): &Slot| {
            let past = (at[0].hypot(at[1]) - radius).max(0.0);
            let middle = f64::midpoint(b[0], b[2]);
            (
                overlap_area(*b, cube, others),
                past,
                (middle - near_x).abs(),
            )
        };
        limits
            .flat_map(|limit| self.slots_at(pane, depth, limit))
            .min_by(|a, b| {
                let (a, b) = (score(a), score(b));
                (a.0.total_cmp(&b.0))
                    .then(a.1.total_cmp(&b.1))
                    .then(a.2.total_cmp(&b.2))
            })
    }

    /// The nearest free slot to the screen point `near_x` for a pane of
    /// `size` with a label `label` wide, clear of the panes other than
    /// `skip`, while a cube stands back.
    pub(crate) fn free_slot(
        &mut self,
        skip: Option<usize>,
        pane: ([f64; 2], f64),
        near_x: f64,
    ) -> Option<[f64; 2]> {
        let (centre, cube) = self.cube_to_clear()?;
        let depth = space::depth(&self.pose, centre);
        let others = self.labelled_boxes(skip);
        self.free_slot_among(pane, (cube, depth), &others, (near_x, None))
            .map(|(at, _)| at)
    }

    /// The place of a new pane of `size` while a cube stands back: the
    /// nearest free slot to the middle of the screen.
    pub(crate) fn new_slot(&mut self, size: [f64; 2]) -> Option<[f64; 2]> {
        let middle = self.lens.w / 2.0;
        self.free_slot(None, (size, LABEL_GUESS), middle)
    }

    /// The commands of the place of the pane `i` now and the middle of its
    /// box on the screen, across: where a glide of it starts.
    pub(crate) fn shows_at(&self, i: usize) -> (Vec<Command>, f64) {
        let pane = &self.panes[i];
        let b = self.screen_box_of(pane);
        (self.placed_with(pane, false), f64::midpoint(b[0], b[2]))
    }

    /// While a cube stands back: the pane `i`, with its label, that covers
    /// the cube or another pane with its label goes to the nearest free
    /// slot, between where it is and the screen point `glide.1` where it
    /// showed before, gliding there over `LIFT_MS` from the place that the
    /// commands `glide.0` put it; else at once (a pane that just opened).
    /// The panes that make room for it glide too. Whether it moved.
    pub(crate) fn make_room(
        &mut self,
        i: usize,
        glide: Option<(Vec<Command>, f64)>,
    ) -> Result<bool, ClientError> {
        if self.seated(&self.panes[i].name) {
            return Ok(false);
        }
        let Some((_, cube)) = self.cube_to_clear() else {
            return Ok(false);
        };
        let label = self.label_of(i);
        let mine = self.with_label(self.screen_box_of(&self.panes[i]), label);
        let others = self.labelled_boxes(Some(i));
        let shown = space::depth(&self.pose, self.panes[i].at) > 0.0;
        let cut = mine[0] < 0.0 || mine[2] > self.lens.w;
        if shown && !cut && !crowds(mine, cube) && !others.iter().any(|o| crowds(mine, *o)) {
            return Ok(false);
        }
        let here = f64::midpoint(mine[0], mine[2]);
        let near_x = glide
            .as_ref()
            .map_or(here, |(_, was)| f64::midpoint(here, *was));
        let Some(moves) = self.lay(i, &[], near_x) else {
            return Ok(false);
        };
        let mut glide = glide;
        for (k, to) in moves {
            let to = (to, space::facing([self.pose.x, self.pose.z], to));
            if k != i {
                self.relay(k, to)?;
            } else if let Some((from, _)) = glide.take() {
                self.asides.remove(&self.panes[k].name);
                self.glide_pane(k, to, from)?;
            } else {
                (self.panes[k].at, self.panes[k].yaw) = to;
                self.rt.conn.apply(self.placed(&self.panes[k]))?;
            }
        }
        Ok(true)
    }

    /// The pane `k` glides to `to` to make room for another. One that gave
    /// way keeps its home and gets the new place beside the cube; while the
    /// cube steps, the step takes it there (`step_asides`).
    fn relay(&mut self, k: usize, to: ([f64; 2], f64)) -> Result<(), ClientError> {
        let steps = self.cube.as_ref().is_some_and(super::Host::steps);
        if let Some(aside) = self.asides.get_mut(&self.panes[k].name) {
            aside.beside = to;
            if steps {
                (self.panes[k].at, self.panes[k].yaw) = to;
                return Ok(());
            }
        }
        let (from, _) = self.shows_at(k);
        self.glide_pane(k, to, from)
    }

    /// While a cube stands back and the pose has changed (a glide of the
    /// camera ended, as at the fly-out) or as it steps back: each pane
    /// that now lies over the cube, over another pane with its label, or
    /// past the edge of the screen glides to its free slot by `make_room`,
    /// the one rule. A pane placed again leaves its aside, so it
    /// does not snap back; with `all` false the panes that gave way at
    /// this step back keep their asides and count at their slots.
    pub(crate) fn make_rooms(&mut self, all: bool) -> Result<(), ClientError> {
        let mut held = Vec::new();
        if !all {
            for (i, pane) in self.panes.iter_mut().enumerate() {
                if let Some(aside) = self.asides.get(&pane.name) {
                    held.push((i, pane.at, pane.yaw));
                    (pane.at, pane.yaw) = aside.beside;
                }
            }
        }
        let placed = (0..self.panes.len())
            .filter(|&i| held.iter().all(|h| h.0 != i))
            .try_for_each(|i| {
                let from = self.shows_at(i);
                self.make_room(i, Some(from)).map(drop)
            });
        for (i, at, yaw) in held {
            (self.panes[i].at, self.panes[i].yaw) = (at, yaw);
        }
        placed
    }

    /// As the cube starts to step back: each pane in front of it, placed
    /// by the person or not, that would cover it once it stands back, gets
    /// the nearest free slot beside it, so that no window is lost behind
    /// the cube (co-54). The panes nearest the cube take the slots
    /// nearest it, and no slot crowds another pane or its label.
    pub(crate) fn make_way(&mut self) {
        let Some((centre, cube)) = self.standing_cube() else {
            return;
        };
        let pose = self.pose;
        let depth = space::depth(&pose, centre);
        let eye = [pose.x, pose.z];
        let Some(host) = self.cube.as_ref() else {
            return;
        };
        let mut covering: Vec<(usize, f64)> = (self.panes.iter().enumerate())
            .filter(|(_, p)| !self.asides.contains_key(&p.name) && !self.seated(&p.name))
            .filter(|(_, p)| space::depth(&pose, p.at) < depth)
            .filter(|(_, p)| crate::frame::overlaps(cube, self.screen_box_of(p)))
            .map(|(i, p)| (i, host.across(centre, p.at)))
            .collect();
        covering.sort_by(|a, b| a.1.abs().total_cmp(&b.1.abs()));
        let mut pending: Vec<usize> = covering.iter().map(|(i, _)| *i).collect();
        for (i, across) in covering {
            pending.retain(|k| *k != i);
            let b = self.screen_box_of(&self.panes[i]);
            let near_x = f64::midpoint(b[0], b[2]) + across.signum();
            let Some(moves) = self.lay(i, &pending, near_x) else {
                continue;
            };
            for (k, to) in moves {
                let beside = (to, space::facing(eye, to));
                let pane = &self.panes[k];
                let home = (pane.at, pane.yaw);
                (self.asides.entry(pane.name.clone()))
                    .and_modify(|aside| aside.beside = beside)
                    .or_insert(Aside { home, beside });
            }
        }
    }

    /// As the cube steps in: each pane that the front face covers once
    /// the camera is home gives its window to the manager of the faces at
    /// once, where it shows and has its entry in the taskbar (co-83). The
    /// face shows at 1:1 from home, one focal length from the eye, so a
    /// pane farther than that, at home for a pane that gave way, that
    /// shows on the screen then, would stand on no face and show nowhere.
    /// A pane in front of the face stays a pane and goes home, and so does
    /// one off the screen, and a window that opened by itself (dj2-20). The windows that the manager cannot take, or
    /// that no manager runs for, stay panes.
    pub(crate) fn give_covered_asides(&mut self) {
        let Some(host) = self.cube.as_ref().filter(|h| h.works()) else {
            return;
        };
        let (home, focal, output) = (host.home(), self.lens.focal, host.front_output());
        let screen = [0.0, 0.0, self.lens.w, self.lens.h];
        let covered: Vec<String> = (self.panes.iter())
            .filter(|p| !self.seated(&p.name))
            .filter(|p| {
                let (at, yaw) = (self.asides.get(&p.name)).map_or((p.at, p.yaw), |a| a.home);
                space::depth(&home, at) > focal
                    && space::screen_box(&self.lens, &home, at, p.size, yaw)
                        .is_some_and(|b| crate::frame::overlaps(screen, b))
            })
            .filter_map(|p| p.window().map(str::to_owned))
            .filter(|surface| !self.spawned.contains(surface))
            .filter(|surface| !host.drops_later.iter().any(|d| d.surface == *surface))
            .collect();
        let to = self.face_manager();
        for surface in covered {
            if let Err(err) = self.give(&surface, &to) {
                crate::log::log_warn!("chora-construct: {surface} stays a pane: {err}");
                continue;
            }
            if let Err(err) = self.place_on(&surface, &to, &output, None) {
                crate::log::log_warn!("chora-construct: {surface} not placed on {output}: {err}");
            }
        }
    }

    /// Shows the pane that just opened, the last one. It takes a free seat
    /// of the cylinder ahead (`seat_new`). While the cube
    /// stands back, a pane that lands where the cube covers it, or where
    /// it covers another pane, goes to the nearest free slot first
    /// (`make_room`), so that it shows where the person sees it. It has no
    /// home to go back to: it stays there after a step in, and the way to
    /// it stays open (co-67).
    pub(crate) fn show_new_pane(&mut self, file: Option<&PaneFile>) -> Result<(), ClientError> {
        if let Some(i) = self.panes.len().checked_sub(1)
            && !self.seat_new(i, file)?
        {
            self.make_room(i, None)?;
        }
        self.frame()
    }

    /// The pane that shows beside the cube that stands back: in front of
    /// the camera, on the screen and clear of the cube (co-64).
    pub(crate) fn beside_cube(&self) -> Option<usize> {
        let host = self.cube.as_ref().filter(|h| !h.view().forwards())?;
        let cube = host.screen_box(&self.lens, &self.pose)?;
        let screen = [0.0, 0.0, self.lens.w, self.lens.h];
        self.panes.iter().position(|p| {
            let at = self.screen_box_of(p);
            space::depth(&self.pose, p.at) > 0.0
                && crate::frame::overlaps(screen, at)
                && !crate::frame::overlaps(cube, at)
        })
    }

    /// Whether a pane shows beside the cube that stands back.
    pub(crate) fn pane_beside(&self) -> bool {
        self.beside_cube().is_some()
    }

    /// A click on the hint `Click Fly in` flies into the pane beside the
    /// cube, as a click on the pane does.
    pub(crate) fn fly_in_beside(&mut self) -> Result<(), ClientError> {
        match self.beside_cube() {
            Some(i) => self.fly_in(i),
            None => Ok(()),
        }
    }

    /// Moves the panes that gave way with the stand of the cube now; at
    /// the end of a step in, or without a cube, they are home and no
    /// longer aside.
    pub(crate) fn step_asides(&mut self) -> Vec<Command> {
        let now = chora_kit::clock::now();
        let stand = self.cube.as_ref().map_or(0.0, |h| h.gave_way(now));
        let home = self
            .cube
            .as_ref()
            .is_none_or(|h| h.step.is_none() && h.stand <= 0.0);
        let panes = &self.panes;
        self.asides
            .retain(|name, _| panes.iter().any(|p| p.name == *name));
        let mut commands = Vec::new();
        for (name, aside) in self.asides.clone() {
            let Some(i) = self.panes.iter().position(|p| p.name == name) else {
                continue;
            };
            (self.panes[i].at, self.panes[i].yaw) = aside.at(stand);
            commands.extend(self.placed(&self.panes[i]));
        }
        if home {
            self.asides.clear();
        }
        commands
    }

    /// Sends the panes that gave way to their places for the stand now.
    pub(crate) fn move_asides(&mut self) -> Result<(), ClientError> {
        let commands = self.step_asides();
        if commands.is_empty() {
            return Ok(());
        }
        self.rt.conn.apply(commands)
    }
}

#[cfg(test)]
mod tests {
    use super::Aside;

    #[test]
    fn a_pane_aside_goes_from_home_to_beside_the_cube_with_the_stand() {
        let aside = Aside {
            home: ([0.0, 900.0], 0.0),
            beside: ([2000.0, 3000.0], 0.5),
        };
        assert_eq!(aside.at(0.0), ([0.0, 900.0], 0.0));
        assert_eq!(aside.at(1.0), ([2000.0, 3000.0], 0.5));
        assert_eq!(aside.at(0.5), ([1000.0, 1950.0], 0.25));
        assert_eq!(aside.at(2.0), aside.at(1.0), "no further than beside");
    }
}
