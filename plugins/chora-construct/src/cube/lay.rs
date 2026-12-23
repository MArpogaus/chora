//! Laying a side of panes beside the shape that stands back (sh-89, RC 11, F7, reports/beat4-cause.md): one
//! rule for every pane beside it. A pane that needs a place joins the side with fewer panes. If that side
//! has a free gap at the width the pane shows at, it takes the gap and nothing else moves. If not, the row
//! of the side is laid again: its panes in the order of their places, outward from the shape, at one width
//! that fits the strip of the screen beside the shape, each label as wide as its pane at most. A row that
//! would show its panes narrower than `NARROWEST` gives its outermost pane to the other side.

use std::cmp::Ordering;

use super::aside::{NARROWEST, ROW_GAP, overlap_area};
use crate::{Construct, space};

/// The panes that move for a pane that joins a side: the pane and its new place, the pane that joined
/// among them.
pub(crate) type Moves = Vec<(usize, [f64; 2])>;

/// The panes of a side of the shape, each with the centre across of its box on the screen.
type Members = Vec<(f64, usize)>;

/// The panes of the two sides of the shape, the left and the right, each nearest the shape first.
type Rows = (Vec<usize>, Vec<usize>);

/// A gap on the screen smaller than this, in square pixels, counts as clear.
const CLEAR_AREA: f64 = 100.0;

impl Construct {
    /// The place of the pane `k` that it keeps: beside the shape for a pane that gave way, else where it is.
    pub(super) fn resting(&self, k: usize) -> ([f64; 2], f64) {
        let pane = &self.panes[k];
        (self.asides.get(&pane.name)).map_or((pane.at, pane.yaw), |aside| aside.beside)
    }

    /// The panes that lie on a side of the `cube` box on the screen, other than `skip`, each with its
    /// centre across, and the boxes with their labels of all the panes that show, other than `skip`.
    /// A pane behind the cube is no member of a side.
    fn side_members(
        &mut self,
        cube: [f64; 4],
        skip: &[usize],
    ) -> (Members, Members, Vec<[f64; 4]>) {
        let (mut left, mut right, mut boxes) = (Vec::new(), Vec::new(), Vec::new());
        for k in (0..self.panes.len()).filter(|k| !skip.contains(k)) {
            let seated = self.seated(&self.panes[k].name);
            let (at, yaw) = self.resting(k);
            let size = self.panes[k].size;
            if space::depth(&self.pose, at) <= 0.0 {
                continue;
            }
            let Some(b) = space::screen_box(&self.lens, &self.pose, at, size, yaw) else {
                continue;
            };
            let label = self.label_of(k);
            boxes.push(self.with_label(b, label));
            let x = f64::midpoint(b[0], b[2]);
            if seated {
                continue;
            }
            if x < cube[0] {
                left.push((x, k));
            } else if x > cube[2] {
                right.push((x, k));
            }
        }
        (left, right, boxes)
    }

    /// The places of the panes that move while the pane `i` joins a side of the shape that stands back, as
    /// the rules of this file have it; `skip` are the panes that are not placed yet and count for nothing,
    /// `near_x` the screen point that `i` lies nearest to. None without a cube that stands back, or for
    /// no place at all.
    pub(crate) fn lay(&mut self, i: usize, skip: &[usize], near_x: f64) -> Option<Moves> {
        let (centre, cube) = self.cube_to_clear()?;
        let depth = space::depth(&self.pose, centre);
        let skipped: Vec<usize> = skip.iter().copied().chain([i]).collect();
        let (mut left, mut right, boxes) = self.side_members(cube, &skipped);
        let middle = f64::midpoint(cube[0], cube[2]);
        let on_left = match left.len().cmp(&right.len()) {
            Ordering::Less => true,
            Ordering::Greater => false,
            Ordering::Equal => near_x < middle,
        };
        let pane = (self.panes[i].size, self.label_of(i));
        let free = self
            .free_slot_among(pane, (cube, depth), &boxes, (near_x, Some(on_left)))
            .filter(|(_, b)| overlap_area(*b, cube, &boxes) < CLEAR_AREA);
        if let Some((at, _)) = free {
            return Some(vec![(i, at)]);
        }
        (if on_left { &mut left } else { &mut right }).push((near_x, i));
        left.sort_by(|a, b| b.0.total_cmp(&a.0));
        right.sort_by(|a, b| a.0.total_cmp(&b.0));
        let rows = (
            left.iter().map(|p| p.1).collect(),
            right.iter().map(|p| p.1).collect(),
        );
        if let Some(places) = self.lay_rows(cube, depth, rows) {
            return Some(self.changed(i, places));
        }
        let (at, _) = self.free_slot_among(pane, (cube, depth), &boxes, (near_x, None))?;
        Some(vec![(i, at)])
    }

    /// The places of the `rows` laid again beside the `cube` box at `depth`; a row that shows its panes
    /// narrower than `NARROWEST` gives its outermost pane to the other side, until both fit. None when
    /// no side fits.
    fn lay_rows(&self, cube: [f64; 4], depth: f64, rows: Rows) -> Option<Moves> {
        let (mut left, mut right) = rows;
        for _ in 0..=left.len() + right.len() {
            let both = (
                self.lay_row(cube, depth, (&left, true)),
                self.lay_row(cube, depth, (&right, false)),
            );
            if let (Some(a), Some(b)) = both {
                return Some(a.into_iter().chain(b).collect());
            }
            let (fuller, other) = if left.len() >= right.len() {
                (&mut left, &mut right)
            } else {
                (&mut right, &mut left)
            };
            if fuller.len() < 2 {
                return None;
            }
            other.push(fuller.pop()?);
        }
        None
    }

    /// The places of the panes of a side, `left` or not, nearest the shape first: outward from the edge of
    /// the `cube` box, each as wide as it shows at the depth of the cube, or as the strip of the screen
    /// lets the whole row be. None when a pane would show narrower than `NARROWEST`.
    fn lay_row(&self, cube: [f64; 4], depth: f64, (row, left): (&[usize], bool)) -> Option<Moves> {
        let lens = self.lens;
        let strip = (if left { cube[0] } else { lens.w - cube[2] }) - 2.0 * ROW_GAP;
        let n = f64::from(u32::try_from(row.len().max(1)).unwrap_or(u32::MAX));
        let share = (strip - (n - 1.0) * ROW_GAP) / n;
        let mut scale = 1.0;
        for _ in 0..6 {
            let (places, over) = self.row_at(cube, depth, (row, left), (share, scale))?;
            if over <= 0.0 {
                return Some(places);
            }
            scale *= ((strip - over - 1.0) / strip).max(0.5);
        }
        None
    }

    /// The places of the panes of a row, each `scale` of the `share` wide at most, and how far the row
    /// reaches past the edge of the screen, less `ROW_GAP`, in pixels; the places are as the pane shows
    /// at the depth of the cube, or narrower. None when a pane would show narrower than `NARROWEST`.
    fn row_at(
        &self,
        cube: [f64; 4],
        depth: f64,
        (row, left): (&[usize], bool),
        (share, scale): (f64, f64),
    ) -> Option<(Moves, f64)> {
        let lens = self.lens;
        let mut edge = if left {
            cube[0] - ROW_GAP
        } else {
            cube[2] + ROW_GAP
        };
        let mut places = Vec::new();
        for &k in row {
            let size = self.panes[k].size;
            let natural = size[0] * lens.focal / depth.max(lens.focal * 0.1);
            let wide = natural.min(share * scale);
            if wide < NARROWEST {
                return None;
            }
            let (at, b) = self.pinned(size, (edge, wide), left)?;
            places.push((k, at));
            edge = if left { b[0] - ROW_GAP } else { b[2] + ROW_GAP };
        }
        let over = if left {
            ROW_GAP - (edge + ROW_GAP)
        } else {
            edge - ROW_GAP - (lens.w - ROW_GAP)
        };
        Some((places, over))
    }

    /// The place of a pane of `size` that shows `wide` with its inner edge at `edge` on the screen, on
    /// the left for `left`, and its box: `space::slot_beside` again until the edge is at hand, which a
    /// pane far out to the side needs, as it shows at an angle.
    fn pinned(
        &self,
        size: [f64; 2],
        (edge, wide): (f64, f64),
        left: bool,
    ) -> Option<([f64; 2], [f64; 4])> {
        let mut aim = edge;
        let mut found = None;
        for _ in 0..6 {
            let (at, b) = space::slot_beside(&self.lens, &self.pose, size, (aim, 0.0, wide), left)?;
            let miss = edge - if left { b[2] } else { b[0] };
            found = Some((at, b));
            if miss.abs() < 0.25 {
                break;
            }
            aim += miss;
        }
        found
    }

    /// The `places` of a laid row, less the panes that stay where they are: the pane `i` always moves.
    fn changed(&self, i: usize, places: Moves) -> Moves {
        let stays = |k: usize, at: [f64; 2]| {
            let here = self.resting(k).0;
            k != i && (here[0] - at[0]).hypot(here[1] - at[1]) < 0.5
        };
        places
            .into_iter()
            .filter(|&(k, at)| !stays(k, at))
            .collect()
    }
}
