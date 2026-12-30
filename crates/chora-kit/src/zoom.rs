//! The text size of a person on what a look draws itself. A look lays a
//! sheet, a card or a bar out as ever, in an output of `1 / zoom` of its
//! size, and [`enlarge`] scales the group that holds it, so that the text
//! and the boxes around it grow together. The core draws the text of the
//! group sharp, and gives the places of the pointer in its own units; only
//! the rects of a query are in those of the output.

use chora_scene::{Command, OutputInfo, Transform};

/// The zoom of a sheet that needs `need` of an `output`: the `wanted` one,
/// or the largest at which it fits, but no less than 1.
#[must_use]
pub fn fitting(wanted: f64, need: [f64; 2], output: [f64; 2]) -> f64 {
    let most = f64::min(output[0] / need[0], output[1] / need[1]);
    wanted.min(most).max(1.0)
}

/// The zoom of a sheet whose size changes with the room that it gets: the
/// largest one at which it `fits`, from the `wanted` one down in steps of
/// 5 percent, but no less than 1.
#[must_use]
pub fn largest(wanted: f64, mut fits: impl FnMut(f64) -> bool) -> f64 {
    let steps = (0..20).map(|step| f64::from(step).mul_add(-0.05, wanted));
    let mut above = steps.take_while(|zoom| *zoom > 1.0);
    above.find(|zoom| fits(*zoom)).unwrap_or(1.0)
}

/// An output in the units of what shows `zoom` times as large on it: its
/// size and its work areas are smaller and its scale is larger, so that a
/// picture that is drawn for it is sharp.
#[must_use]
pub fn within(output: &OutputInfo, zoom: f64) -> OutputInfo {
    let mut within = output.clone();
    if (zoom - 1.0).abs() < f64::EPSILON {
        return within;
    }
    within.scale *= zoom;
    within.size = output.size.map(|side| units(side, zoom));
    let [left, top] = output.position;
    for area in [&mut within.work_area, &mut within.default_work_area] {
        let [x, y, w, h] = *area;
        if *area == [0; 4] {
            continue;
        }
        let [x, y] = [units(x - left, zoom) + left, units(y - top, zoom) + top];
        *area = [x, y, units(w, zoom), units(h, zoom)];
    }
    within
}

/// A length of an output in the units of what shows `zoom` times as large
/// on it, in whole ones.
#[must_use]
#[expect(clippy::cast_possible_truncation, reason = "a length on an output")]
pub fn units(length: i32, zoom: f64) -> i32 {
    (f64::from(length) / zoom).floor() as i32
}

/// The box in the pixels of an output that stands for one in the units of
/// what shows `zoom` times as large on it.
#[must_use]
#[expect(clippy::cast_possible_truncation, reason = "a box on an output")]
pub fn pixels(rect: [i32; 4], zoom: f64) -> [i32; 4] {
    rect.map(|side| (f64::from(side) * zoom).round() as i32)
}

/// Draws the group `id` that the commands create or place on an output
/// `zoom` times as large, with its place in the units of [`within`].
pub fn enlarge(commands: &mut [Command], id: &str, zoom: f64) {
    if (zoom - 1.0).abs() < f64::EPSILON {
        return;
    }
    for command in commands {
        let (props, place) = match command {
            Command::Create {
                id: node, props, ..
            } if node == id => {
                let place = props.transform.unwrap_or(Transform::IDENTITY);
                (props, Some(place))
            }
            Command::Update { id: node, props }
            | Command::Animate {
                id: node, props, ..
            } if node == id => {
                let place = props.transform;
                (props, place)
            }
            _ => continue,
        };
        props.transform = place.map(|place| Transform::scale(zoom, zoom, 1.0).then(&place));
    }
}

#[cfg(test)]
mod tests;
