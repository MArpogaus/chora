//! Panes beside a cube that stands back (co-21, co-54, design/beat3-cause.md
//! causes 2 and 3): one rule places them. A pane that the construct shows
//! while the cube stands back gets the nearest free slot, a box that holds
//! the pane and its label, clear of the cube and of every other pane with
//! its label, in the row beside the cube (`space::slot_beside`). It holds
//! for a new window, a manager pane, a pane of a construct file, a drop or
//! a `pane.move` that would cover the cube or another pane, and every pane
//! in front of a cube that opens or that the person steps back from. A pane
//! that has to move glides there once, over `LIFT_MS`, and stays: no pane
//! moves with the camera. No pane is ever hidden to make room.

use super::Host;
use crate::{ClientError, Command, Construct, PaneFile, Pose, space};

/// The gap between two boxes in the row beside the cube, and between a
/// box and the edge of the screen, in pixels.
pub(super) const ROW_GAP: f64 = 8.0;

/// The room kept clear on each side of the cube, in widths of its box on
/// the screen.
const CLEAR: f64 = 0.1;

/// The narrowest a pane in a slot shows, in pixels, or as wide as it is
/// there: a side with less room has no slot.
pub(super) const NARROWEST: f64 = 64.0;

/// The width of the label of a pane whose title is not known yet, in
/// pixels: the pane settles again once it shows (`make_room`).
const LABEL_GUESS: f64 = 160.0;

impl Host {
    /// The box that the cube covers on the screen from the overlook, at
    /// rest, with a margin of `CLEAR` of its width on each side; and its
    /// centre.
    fn stood_clear(&self, lens: &space::Lens) -> Option<([f64; 2], [f64; 4])> {
        let rest = self.rest_angle(self.front);
        let b = self.box_at(lens, &self.overlook(lens), rest)?;
        let margin = CLEAR * (b[2] - b[0]);
        Some((self.centre(), [b[0] - margin, b[1], b[2] + margin, b[3]]))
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
    /// Where the person looks from at the panes beside a cube: the overlook
    /// of the cube, wherever the camera is on its way or in a walk; else
    /// where the person stands.
    pub(crate) fn viewpoint(&self) -> Pose {
        match self.cube.as_ref() {
            Some(host) if self.cylinder_ahead().is_none() => host.overlook(&self.lens),
            _ => self.stand(),
        }
    }

    /// The box `[left, top, right, bottom]` that a pane covers on the
    /// screen from the viewpoint.
    fn laid_box(&self, k: usize) -> [f64; 4] {
        self.box_from(&self.viewpoint(), &self.panes[k])
    }

    /// The cube after a step back or during one: its centre, and the box
    /// that it covers on the screen from the overlook; none while the
    /// person looks past it.
    pub(crate) fn standing_cube(&self) -> Option<([f64; 2], [f64; 4])> {
        let host = (self.cube.as_ref()).filter(|h| !h.view().forwards())?;
        let looks = host.screen_box(&self.lens, &self.stand())?;
        let ahead = (0.0..=self.lens.w).contains(&f64::midpoint(looks[0], looks[2]));
        host.stood_clear(&self.lens).filter(|_| ahead)
    }

    /// The cube that stands back, for the panes that find their places
    /// beside it: none while the person looks at a cylinder.
    pub(super) fn cube_to_clear(&self) -> Option<([f64; 2], [f64; 4])> {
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
        let pose = self.viewpoint();
        let shown: Vec<usize> = (0..self.panes.len())
            .filter(|&k| Some(k) != skip && space::depth(&pose, self.panes[k].at) > 0.0)
            .collect();
        let mut boxes = Vec::new();
        for k in shown {
            let (b, label) = (self.laid_box(k), self.label_of(k));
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
        let (lens, pose) = (self.lens, self.viewpoint());
        let room = if left { limit } else { lens.w - limit } - 2.0 * ROW_GAP;
        let natural = size[0] * lens.focal / depth.max(lens.focal * 0.1);
        let mut wide = natural.min(room);
        let mut slots = Vec::new();
        let on_screen = |mine: [f64; 4]| mine[0] >= 0.0 && mine[2] <= lens.w;
        for _ in 0..4 {
            if wide < NARROWEST.min(natural) {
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
        let depth = space::depth(&self.viewpoint(), centre);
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
        let b = self.laid_box(i);
        let placed = self.placed_with(&self.panes[i], false);
        (placed, f64::midpoint(b[0], b[2]))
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
        let mine = self.with_label(self.laid_box(i), label);
        let others = self.labelled_boxes(Some(i));
        let from = self.viewpoint();
        let shown = space::depth(&from, self.panes[i].at) > 0.0;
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
            let to = (to, space::facing([from.x, from.z], to));
            if k != i {
                let (from, _) = self.shows_at(k);
                self.glide_pane(k, to, from)?;
            } else if let Some((from, _)) = glide.take() {
                self.glide_pane(k, to, from)?;
            } else {
                (self.panes[k].at, self.panes[k].yaw) = to;
                self.rt.conn.apply(self.placed(&self.panes[k]))?;
            }
        }
        Ok(true)
    }

    /// As a cube opens before the person, or as the person steps back from
    /// one: each pane, placed by the person or not, that would cover it from
    /// the overlook, or whose middle it would hide, glides once to the
    /// nearest free slot beside it and stays there, so that no window is
    /// lost behind the cube (co-54). The panes nearest the cube take the slots
    /// nearest it, and no slot crowds another pane or its label.
    pub(crate) fn make_way(&mut self) -> Result<(), ClientError> {
        let Some((centre, cube)) = self.standing_cube() else {
            return Ok(());
        };
        let from = self.viewpoint();
        let depth = space::depth(&from, centre);
        let middle = f64::midpoint(cube[0], cube[2]);
        let in_the_way = |i: usize, p: &crate::Pane| {
            let b = self.laid_box(i);
            let (x, y) = (f64::midpoint(b[0], b[2]), f64::midpoint(b[1], b[3]));
            let before = space::depth(&from, p.at) < depth;
            crate::frame::overlaps(cube, if before { b } else { [x, y, x, y] })
        };
        let mut covering: Vec<(usize, f64)> = (self.panes.iter().enumerate())
            .filter(|(i, p)| !self.seated(&p.name) && in_the_way(*i, p))
            .map(|(i, _)| (i, self.shows_at(i).1))
            .collect();
        covering.sort_by(|a, b| (a.1 - middle).abs().total_cmp(&(b.1 - middle).abs()));
        let mut pending: Vec<usize> = covering.iter().map(|(i, _)| *i).collect();
        let mut starts = std::collections::BTreeMap::new();
        for (i, near) in covering {
            pending.retain(|k| *k != i);
            let moves = self.lay(i, &pending, near);
            for (k, to) in moves.into_iter().flatten() {
                (starts.entry(k)).or_insert_with(|| self.shows_at(k).0);
                self.panes[k].put(to, [from.x, from.z]);
            }
        }
        starts.into_iter().try_for_each(|(k, start)| {
            let to = (self.panes[k].at, self.panes[k].yaw);
            self.glide_pane(k, to, start)
        })
    }

    /// As the cube steps in: each pane that the front face covers once
    /// the camera is home gives its window to the manager of the faces at
    /// once, where it shows and has its entry in the taskbar (co-83). The
    /// face shows at 1:1 from home, one focal length from the eye, so a
    /// pane farther than that, that shows on the screen then, would stand
    /// on no face and show nowhere. A pane in front of the face stays a
    /// pane, and so does one off the screen, and a window that opened by
    /// itself (dj2-20). The windows that the manager cannot take, or that no
    /// manager runs for, stay panes.
    pub(crate) fn give_covered_panes(&mut self) {
        let Some(host) = self.cube.as_ref().filter(|h| h.works()) else {
            return;
        };
        let (home, focal, output) = (host.home(), self.lens.focal, host.front_output());
        let screen = [0.0, 0.0, self.lens.w, self.lens.h];
        let covered: Vec<String> = (self.panes.iter())
            .filter(|p| !self.seated(&p.name))
            .filter(|p| {
                space::depth(&home, p.at) > focal
                    && space::screen_box(&self.lens, &home, p.at, p.size, p.yaw)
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
    /// (`make_room`), so that it shows where the person sees it. It stays
    /// there after a step in, and the way to it stays open (co-67). A
    /// window in the hand of the person moves nothing: its drop finds room.
    pub(crate) fn show_new_pane(&mut self, file: Option<&PaneFile>) -> Result<(), ClientError> {
        let held = file.is_some_and(PaneFile::in_the_hand);
        if let Some(i) = self.panes.len().checked_sub(1)
            && !self.seat_new(i, file)?
            && !held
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
}
