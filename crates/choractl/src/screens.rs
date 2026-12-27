//! `choractl outputs --area` and `--screen`: the screens of a person, for
//! the scripts that take a picture or a film of them.
//!
//! A session has more outputs than screens: each face of the cube of the
//! construct is a virtual output, far away from the screens. `grim`
//! without an area copies all of them into one picture, which fails, and
//! `wf-recorder` without an output asks which one to record.

use crate::Client;
use chora_scene::{
    OutputInfo,
    ipc::{ClientError, Filter, Query},
};

use serde_json::Value;

/// What `choractl outputs` prints of the screens instead of the outputs.
#[derive(Debug, Clone, Copy, clap::Args)]
#[group(multiple = false)]
pub struct Screens {
    /// Print the box around all screens as `X,Y WxH`, for `grim -g`; the
    /// virtual outputs are no screens.
    #[arg(long)]
    area: bool,
    /// Print the name of the screen with the keyboard, or of the first one,
    /// for `wf-recorder -o`.
    #[arg(long)]
    screen: bool,
}

/// Prints the outputs, or the one word that `which` asks for.
pub fn print(client: &mut Client, which: Screens) -> Result<(), ClientError> {
    if !(which.area || which.screen) {
        return crate::show(client, "output.list", Value::Null);
    }
    let outputs: Vec<OutputInfo> = client.call("output.list", Value::Null)?;
    let word = if which.area {
        area(&outputs)
    } else {
        let query = Query {
            selector: "*".into(),
            filter: Some(Filter {
                focused: true,
                ..Filter::default()
            }),
        };
        let focused: Vec<Value> = client.call("scene.query", query)?;
        screen(&outputs, &focused)
    };
    println!("{}", word.unwrap_or_default());
    Ok(())
}

/// The screens: the outputs without the virtual ones, or all of them in a
/// session that has only virtual ones.
fn screens(outputs: &[OutputInfo]) -> Vec<&OutputInfo> {
    let real: Vec<_> = (outputs.iter())
        .filter(|o| o.is_virtual != Some(true))
        .collect();
    if real.is_empty() {
        outputs.iter().collect()
    } else {
        real
    }
}

/// The box around all screens as `X,Y WxH`, which `grim -g` takes.
fn area(outputs: &[OutputInfo]) -> Option<String> {
    let screens = screens(outputs);
    let ends = |o: &&OutputInfo| [0, 1].map(|i| o.position[i] + o.size[i]);
    let left = screens.iter().map(|o| o.position[0]).min()?;
    let top = screens.iter().map(|o| o.position[1]).min()?;
    let right = screens.iter().map(|o| ends(o)[0]).max()?;
    let bottom = screens.iter().map(|o| ends(o)[1]).max()?;
    Some(format!("{left},{top} {}x{}", right - left, bottom - top))
}

/// The name of the screen that shows a node of `focused`, the nodes with
/// the keyboard, or of the first screen.
fn screen(outputs: &[OutputInfo], focused: &[Value]) -> Option<String> {
    let screens = screens(outputs);
    let shows = |o: &&&OutputInfo| focused.iter().any(|n| n["rects"].get(&o.name).is_some());
    (screens.iter().find(shows).or(screens.first())).map(|o| o.name.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn output(name: &str, position: [i32; 2], is_virtual: bool) -> OutputInfo {
        serde_json::from_value(json!({
            "name": name, "position": position, "size": [1920, 1080], "scale": 1.0,
            "camera": {"matrix": [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]},
            "work_area": [0, 0, 1920, 1080], "default_work_area": [0, 0, 1920, 1080],
            "virtual": is_virtual,
        }))
        .unwrap()
    }

    /// The cube of the construct: each face is an output 262144 pixels away.
    /// A picture of all of them failed, so no screenshot worked (12-27).
    #[test]
    fn the_faces_of_the_cube_are_no_screens() {
        let cube = [
            output("VIRTUAL-1", [-262_144, -262_144], true),
            output("eDP-1", [0, 0], false),
        ];
        assert_eq!(area(&cube).as_deref(), Some("0,0 1920x1080"));
        let in_a_face = [json!({"rects": {"VIRTUAL-1": [0, 0, 9, 9]}})];
        assert_eq!(screen(&cube, &in_a_face).as_deref(), Some("eDP-1"));
        assert_eq!(
            area(&cube[..1]).as_deref(),
            Some("-262144,-262144 1920x1080")
        );
        assert_eq!(area(&[]), None);
    }

    #[test]
    fn two_screens_are_one_area_and_the_keyboard_names_one() {
        let two = [
            output("eDP-1", [0, 120], false),
            output("DP-3", [1920, 0], false),
        ];
        assert_eq!(area(&two).as_deref(), Some("0,0 3840x1200"));
        let focused = [json!({"rects": {"DP-3": [2000, 9, 9, 9]}})];
        assert_eq!(screen(&two, &focused).as_deref(), Some("DP-3"));
        assert_eq!(screen(&two, &[]).as_deref(), Some("eDP-1"));
    }
}
