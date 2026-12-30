//! Construct files (F17): `$XDG_CONFIG_HOME/chora/constructs/NAME.yaml`
//! with the camera start pose, the leash radius R and the panes. A file
//! there is the user's own, as an mc scene file: its program panes start
//! their commands without a question (N5).

use std::path::{Path, PathBuf};

use crate::space::Pose;

use serde::{Deserialize, Serialize};

/// What a pane shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// The window of a shell command.
    #[default]
    Program,
    /// A node tree of another plugin, such as an mc scene.
    Plugin,
    /// A window manager on a virtual output of the construct.
    Manager,
    /// A title and a text of the construct itself (`pane.note`).
    Note,
}

/// The seat of a pane in a file: the name of a cylinder of the file and
/// the number of the seat, from 0.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SeatFile {
    pub cylinder: String,
    pub seat: usize,
}

/// A cylinder as the file has it. Its seats have the size of the output
/// that it stands on.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CylinderFile {
    pub name: String,
    /// The centre on the ground, (x, z).
    pub at: [f64; 2],
    /// The direction from the centre to seat 0, in radians.
    #[serde(default)]
    pub yaw: f64,
    /// How many seats it has.
    pub seats: usize,
}

impl CylinderFile {
    fn check(&self) -> Result<(), String> {
        check_name(&self.name)?;
        finite("at", &self.at)?;
        finite("yaw", &[self.yaw])?;
        if !crate::cylinder::SLOTS.contains(&self.seats) {
            return Err(format!("seats: {} is not 3 to 12", self.seats));
        }
        Ok(())
    }
}

/// A pane as the file has it.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PaneFile {
    pub kind: Kind,
    /// The shell command of a program pane.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// The client name and the scene of a plugin pane.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugin: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scene: Option<String>,
    /// The client name of the window manager of a manager pane, a key
    /// of the setting `managers`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manager: Option<String>,
    /// The words of a note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The seat that the pane has; it says where the pane is, and `size`
    /// is the size of the pane off the cylinder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seat: Option<SeatFile>,
    /// The centre on the ground, (x, z); without it, the pane goes ahead
    /// of the camera (C7).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<[f64; 2]>,
    /// The turn of its face about the y axis, in radians (F8); without
    /// it, the pane faces the camera where it comes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub yaw: Option<f64>,
    /// The size in logical pixels; without it, the size of the output or
    /// of the plugin's node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<[f64; 2]>,
    /// The pane was placed, moved or flown into; it stays in view when
    /// the cube stands back.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub placed: bool,
}

impl PaneFile {
    /// The window comes in the hand of the person: placed, but with no
    /// place yet. It gets one where the hand drops it.
    #[must_use]
    pub const fn in_the_hand(&self) -> bool {
        self.placed && self.at.is_none() && self.seat.is_none()
    }
}

/// A construct as its file has it.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct File {
    /// The start pose of the camera.
    #[serde(default)]
    pub camera: Pose,
    /// The leash radius R; without it, `radius` of the settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<f64>,
    #[serde(default)]
    pub panes: Vec<PaneFile>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cylinders: Vec<CylinderFile>,
}

/// The directory of the construct files.
pub fn dir() -> Result<PathBuf, String> {
    chora_scene::paths::config_dir("chora/constructs")
}

/// A name of a construct, a plugin or a scene: 1 to 64 letters, digits,
/// '.', '_' or '-', not from a dot. It is part of a path or a selector.
pub fn check_name(name: &str) -> Result<(), String> {
    let ok = (1..=64).contains(&name.len())
        && !name.starts_with('.')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c));
    if ok {
        Ok(())
    } else {
        Err(format!(
            "{name:?}: a name has 1 to 64 letters, digits, '.', '_' or '-'"
        ))
    }
}

fn finite(what: &str, v: &[f64]) -> Result<(), String> {
    if v.iter().all(|x| x.is_finite()) {
        Ok(())
    } else {
        Err(format!("{what}: not a finite number"))
    }
}

impl PaneFile {
    fn check(&self) -> Result<(), String> {
        match self.kind {
            Kind::Program => {
                if self.command.as_deref().is_none_or(|c| c.trim().is_empty()) {
                    return Err("a program pane needs a command".into());
                }
                if self.plugin.is_some() || self.scene.is_some() {
                    return Err("a program pane has no plugin or scene".into());
                }
            }
            Kind::Plugin => {
                check_name(
                    self.plugin
                        .as_deref()
                        .ok_or("a plugin pane needs a plugin")?,
                )?;
                check_name(self.scene.as_deref().ok_or("a plugin pane needs a scene")?)?;
                if self.command.is_some() {
                    return Err("a plugin pane has no command".into());
                }
            }
            Kind::Manager => {
                check_name(
                    self.manager
                        .as_deref()
                        .ok_or("a manager pane needs a manager")?,
                )?;
                if self.command.is_some() || self.plugin.is_some() || self.scene.is_some() {
                    return Err("a manager pane has no command, plugin or scene".into());
                }
            }
            Kind::Note => {
                let title = self.title.as_deref().ok_or("a note needs a title")?;
                crate::note::check(title, self.text.as_deref().unwrap_or_default())?;
                if self.command.is_some() || self.plugin.is_some() || self.scene.is_some() {
                    return Err("a note has no command, plugin or scene".into());
                }
            }
        }
        if self.kind != Kind::Note && (self.title.is_some() || self.text.is_some()) {
            return Err("only a note has a title and a text".into());
        }
        if self.kind != Kind::Manager && self.manager.is_some() {
            return Err("only a manager pane has a manager".into());
        }
        if let Some(at) = self.at {
            finite("at", &at)?;
        }
        if let Some(size) = self.size {
            finite("size", &size)?;
            if size.iter().any(|s| !(1.0..=16384.0).contains(s)) {
                return Err(format!("size: {size:?} is not from 1 to 16384"));
            }
        }
        Ok(())
    }
}

impl File {
    pub fn check(&self) -> Result<(), String> {
        let c = &self.camera;
        finite("camera", &[c.x, c.z, c.yaw, c.pitch])?;
        if let Some(r) = self.radius
            && !(r.is_finite() && r >= 100.0)
        {
            return Err(format!("radius: {r} is below 100"));
        }
        for (i, pane) in self.panes.iter().enumerate() {
            pane.check().map_err(|e| format!("panes[{i}]: {e}"))?;
        }
        for (i, cylinder) in self.cylinders.iter().enumerate() {
            cylinder
                .check()
                .map_err(|e| format!("cylinders[{i}]: {e}"))?;
        }
        self.check_seats()
    }

    /// Each cylinder has a name of its own, and each seat of a pane is one
    /// of a cylinder of the file that no other pane has.
    fn check_seats(&self) -> Result<(), String> {
        let mut seats = std::collections::BTreeMap::new();
        for c in &self.cylinders {
            if seats
                .insert(c.name.as_str(), vec![false; c.seats])
                .is_some()
            {
                return Err(format!("two cylinders are named {:?}", c.name));
            }
        }
        for seat in self.panes.iter().filter_map(|p| p.seat.as_ref()) {
            let SeatFile { cylinder, seat } = seat;
            let taken = (seats.get_mut(cylinder.as_str()))
                .and_then(|all| all.get_mut(*seat))
                .ok_or_else(|| format!("no seat {seat} on a cylinder {cylinder:?}"))?;
            if std::mem::replace(taken, true) {
                return Err(format!("two panes have the seat {seat} of {cylinder:?}"));
            }
        }
        Ok(())
    }
}

/// Parses and checks a construct.
pub fn parse(text: &str) -> Result<File, String> {
    let mut options = serde_saphyr::Options::default();
    options.strict_booleans = true;
    options.reject_unsupported_tags = true;
    let file: File =
        serde_saphyr::from_str_with_options(text, options).map_err(|e| e.to_string())?;
    file.check()?;
    Ok(file)
}

/// Reads the construct `name` in `dir`.
pub fn load(dir: &Path, name: &str) -> Result<File, String> {
    check_name(name)?;
    let path = dir.join(format!("{name}.yaml"));
    let text = chora_kit::read_text(&path, chora_kit::MAX_TEXT)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    parse(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Writes the construct `name` in `dir` with [`chora_kit::write_file`],
/// so that a crash never leaves half a file.
pub fn save(dir: &Path, name: &str, file: &File) -> Result<(), String> {
    check_name(name)?;
    file.check()?;
    let text = serde_saphyr::to_string(file).map_err(|e| e.to_string())?;
    let path = dir.join(format!("{name}.yaml"));
    chora_kit::write_file(&path, text.as_bytes()).map_err(|e| format!("{}: {e}", path.display()))
}

/// The names of the constructs in `dir`, sorted.
pub fn list(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = (entries.flatten())
        .filter_map(|e| {
            let name = e.file_name().to_str()?.strip_suffix(".yaml")?.to_owned();
            check_name(&name).is_ok().then_some(name)
        })
        .collect();
    names.sort();
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir() -> chora_kit::testing::TempDir {
        chora_kit::testing::TempDir::unmade("chora-construct-test")
    }

    /// Save and load give the same construct back, to the last bit of
    /// each pose.
    #[test]
    fn a_construct_survives_a_round_trip() {
        let dir = temp_dir();
        let file = File {
            camera: Pose {
                x: 12.5,
                z: -300.25,
                yaw: 0.123_456_789_012_345_6,
                pitch: -0.2,
                y: 0.0,
            },
            radius: Some(4000.0),
            panes: vec![
                PaneFile {
                    command: Some("foot -e sh -c 'echo \"hi\"'".into()),
                    at: Some([1.0 / 3.0, 2000.0]),
                    yaw: Some(-2.5),
                    size: Some([1280.0, 800.0]),
                    placed: true,
                    ..PaneFile::default()
                },
                PaneFile {
                    kind: Kind::Plugin,
                    plugin: Some("mc".into()),
                    scene: Some("mission".into()),
                    at: Some([-1408.7, 1999.9]),
                    ..PaneFile::default()
                },
                PaneFile {
                    kind: Kind::Note,
                    title: Some("One scene".into()),
                    text: Some("Every window is a node.".into()),
                    seat: Some(SeatFile {
                        cylinder: "cylinder".into(),
                        seat: 2,
                    }),
                    ..PaneFile::default()
                },
            ],
            cylinders: vec![CylinderFile {
                name: "cylinder".into(),
                at: [2.0 / 3.0, 3000.0],
                yaw: 0.7,
                seats: 8,
            }],
        };
        save(&dir, "desk", &file).unwrap();
        assert_eq!(load(&dir, "desk").unwrap(), file);
        save(&dir, "empty", &File::default()).unwrap();
        assert_eq!(list(&dir), ["desk", "empty"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A save never writes through a symlink planted as the temporary
    /// file, and the file has mode 0600 whatever the umask.
    #[test]
    fn a_save_ignores_a_planted_temp_file() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = temp_dir();
        std::fs::create_dir_all(&dir).unwrap();
        let victim = dir.join("victim");
        std::fs::write(&victim, "mine").unwrap();
        std::os::unix::fs::symlink(&victim, dir.join(".desk.yaml.tmp")).unwrap();
        save(&dir, "desk", &File::default()).unwrap();
        assert_eq!(std::fs::read_to_string(&victim).unwrap(), "mine");
        let mode = dir
            .join("desk.yaml")
            .metadata()
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A hand-written file may leave the poses out.
    #[test]
    fn wrong_files_and_names_are_refused() {
        let dir = temp_dir();
        assert!(save(&dir, "../evil", &File::default()).is_err());
        assert!(load(&dir, ".hidden").is_err());
        for text in [
            "panes: [{kind: program}]",
            "panes: [{kind: program, command: ' '}]",
            "panes: [{kind: plugin, plugin: mc}]",
            "panes: [{kind: plugin, plugin: 'mc x', scene: a}]",
            "panes: [{kind: plugin, plugin: mc, scene: a, command: foot}]",
            "panes: [{kind: program, command: foot, size: [0, 10]}]",
            "panes: [{kind: manager}]",
            "panes: [{kind: manager, manager: 'x p'}]",
            "panes: [{kind: manager, manager: xp, command: foot}]",
            "panes: [{kind: program, command: foot, manager: xp}]",
            "panes: [{kind: note}]",
            "panes: [{kind: note, title: a, command: foot}]",
            "panes: [{kind: program, command: foot, title: a}]",
            "panes: [{kind: note, title: a, seat: {cylinder: c, seat: 0}}]",
            "cylinders: [{name: c, at: [0, 9], seats: 2}]",
            "cylinders: [{name: c, at: [0, 9], seats: 3}, {name: c, at: [0, 9], seats: 3}]",
            "{cylinders: [{name: c, at: [0, 9], seats: 3}], \
              panes: [{kind: note, title: a, seat: {cylinder: c, seat: 3}}]}",
            "{cylinders: [{name: c, at: [0, 9], seats: 3}], \
              panes: [{kind: note, title: a, seat: {cylinder: c, seat: 1}}, \
                      {kind: note, title: b, seat: {cylinder: c, seat: 1}}]}",
            "radius: 10",
            "camera: {x: .nan}",
            "camera: {roll: 1}",
        ] {
            assert!(parse(text).is_err(), "{text}");
        }
        let file = parse("panes: [{kind: program, command: foot}]").unwrap();
        assert_eq!(file.camera, Pose::default());
        assert_eq!(file.panes[0].at, None);
        let file = parse("panes: [{kind: manager, manager: tiling}]").unwrap();
        assert_eq!(file.panes[0].manager.as_deref(), Some("tiling"));
    }
}
