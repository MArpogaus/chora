//! The text size of a person on what a look draws itself. A look lays a
//! sheet, a card or a bar out as ever, in an output of `1 / zoom` of its
//! size, and [`enlarge`] scales the group that holds it, so that the text
//! and the boxes around it grow together. The core draws the text of the
//! group sharp, and gives the places of the pointer in its own units; only
//! the rects of a query are in those of the output.

use chora_scene::{Command, Transform};

/// The zoom of a sheet that needs `need` of an `output`: the `wanted` one,
/// or the largest at which it fits, but no less than 1.
#[must_use]
pub fn fitting(wanted: f64, need: [f64; 2], output: [f64; 2]) -> f64 {
    let most = f64::min(output[0] / need[0], output[1] / need[1]);
    wanted.min(most).max(1.0)
}

/// Draws the group `id` that the commands create `zoom` times as large,
/// from its own place.
pub fn enlarge(commands: &mut [Command], id: &str, zoom: f64) {
    if (zoom - 1.0).abs() < f64::EPSILON {
        return;
    }
    for command in commands {
        if let Command::Create {
            id: node, props, ..
        } = command
            && node == id
        {
            let place = props.transform.unwrap_or(Transform::IDENTITY);
            props.transform = Some(place.then(&Transform::scale(zoom, zoom, 1.0)));
        }
    }
}

#[cfg(test)]
mod tests;
