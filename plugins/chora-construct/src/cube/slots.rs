//! Panes on the slots of a geometry that have no face (beat 8 of the
//! playbook): `geometry.spawn` with `panes` names a file of titles and
//! texts, and each slot after the faces shows one: a group in the place
//! of the slot with two text nodes over its fill. The fill takes the
//! pointer, so a click on a pane turns the geometry to it. A pane is an
//! ordinary node with text, which any client can read or change.

use chora_scene::{InputMode, NodeKind};
use serde::Deserialize;

use super::{CUBE, Host};
use crate::{Command, Construct, PropsUpdate, Transform, create};

/// The start of the id of the group of the pane on slot `i`.
const PANE: &str = "construct-cube-pane-";
/// The largest source file of panes, in bytes.
const MOST_BYTES: u64 = 64 << 10;
/// The font sizes of the title and the text, and the edge around them, in
/// units of a hundredth of the width of a slot.
const TITLE_SIZE: f64 = 7.2;
const TEXT_SIZE: f64 = 6.8;
/// The width of a character of the title, in its size, at most: a long
/// title takes more lines, and the text starts under the last.
const CHAR_WIDTH: f64 = 0.6;
const EDGE: f64 = 8.0;

/// A pane as the source file has it: the file is a list of these.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct SlotPane {
    pub(crate) title: String,
    #[serde(default)]
    pub(crate) text: String,
}

/// The panes of the file at `path`: a YAML list of `title` and `text`.
pub(crate) fn read(path: &str) -> Result<Vec<SlotPane>, String> {
    let size = std::fs::metadata(path)
        .map_err(|e| format!("panes: {path}: {e}"))?
        .len();
    if size > MOST_BYTES {
        return Err(format!("panes: {path} has {size} bytes, over {MOST_BYTES}"));
    }
    let text = std::fs::read_to_string(path).map_err(|e| format!("panes: {path}: {e}"))?;
    serde_saphyr::from_str(&text).map_err(|e| format!("panes: {path}: {e}"))
}

/// The id of the group of the pane on slot `i`.
pub(super) fn pane_id(i: usize) -> String {
    format!("{PANE}{i}")
}

/// The slot of a pane group node id, none for a node in the pane.
pub(super) fn slot_of_pane(node: &str) -> Option<usize> {
    node.strip_prefix(PANE)?.parse().ok()
}

impl Host {
    /// The pane on slot `i`, when the slot has none of a face.
    fn pane_of(&self, i: usize) -> Option<&SlotPane> {
        let k = i.checked_sub(self.outputs.len())?;
        self.panes.get(k).filter(|_| i < self.slots)
    }

    /// Whether slot `i` has a face of a window manager, not a pane or a
    /// plain fill.
    pub(crate) fn has_face(&self, i: usize) -> bool {
        i < self.outputs.len()
    }

    /// The title of the pane on slot `i`, which names the slot in the label.
    pub(crate) fn slot_title(&self, i: usize) -> Option<&str> {
        self.pane_of(i).map(|pane| pane.title.as_str())
    }

    /// The slots that have a pane.
    pub(super) fn paned(&self) -> impl Iterator<Item = usize> + '_ {
        (self.outputs.len()..self.slots).filter(|i| self.pane_of(*i).is_some())
    }
}

impl Construct {
    /// The nodes of the panes on the slots of the cube: for each, the
    /// group that stands in the place of its slot, hidden until the
    /// slot shows, with the title and the text.
    pub(super) fn slot_pane_nodes(&self) -> Vec<Command> {
        let Some(host) = &self.cube else {
            return Vec::new();
        };
        let look = self.styled();
        let [width, _] = host.size_of(0);
        let (edge, title, text) = (
            EDGE * width / 100.0,
            TITLE_SIZE * width / 100.0,
            TEXT_SIZE * width / 100.0,
        );
        let [r, g, b] = look.colors.text;
        let line = |id: &str, role: &str, (size, weight): (f64, u16), (shown, y): (&str, f64)| {
            create(
                &format!("{id}-{role}"),
                NodeKind::Text,
                id,
                PropsUpdate {
                    transform: Some(Transform::translate(edge, y, 0.0)),
                    text: Some(if shown.is_empty() { " " } else { shown }.into()),
                    family: Some(look.style.font.clone()),
                    font_size: Some(size),
                    line_height: Some(1.3),
                    weight: Some(weight),
                    color: Some([r, g, b, 1.0]),
                    max_width: Some(width - 2.0 * edge),
                    input: Some(InputMode::Pass),
                    ..PropsUpdate::default()
                },
            )
        };
        host.paned()
            .filter_map(|i| Some((i, host.pane_of(i)?)))
            .flat_map(|(i, pane)| {
                let id = pane_id(i);
                let group = create(
                    &id,
                    NodeKind::Group,
                    CUBE,
                    PropsUpdate {
                        size: Some(host.size_of(i)),
                        visible: Some(false),
                        opacity: Some(0.0),
                        ..PropsUpdate::default()
                    },
                );
                let title_at = edge * 1.6;
                let chars =
                    f64::from(u32::try_from(pane.title.chars().count()).unwrap_or(u32::MAX));
                let lines = (chars * CHAR_WIDTH * title / (width - 2.0 * edge))
                    .ceil()
                    .max(1.0);
                let text_at = title_at + lines * title * 1.3 + edge * 0.6;
                [
                    group,
                    line(&id, "title", (title, 600), (&pane.title, title_at)),
                    line(&id, "text", (text, 400), (&pane.text, text_at)),
                ]
            })
            .collect()
    }

    /// The ids that `reshape` removes with the fills of the slots.
    pub(super) fn slot_pane_ids(&self) -> Vec<String> {
        let Some(host) = &self.cube else {
            return Vec::new();
        };
        host.paned().map(pane_id).collect()
    }
}

impl Host {
    /// The update of the pane on slot `i`, with the transform and the
    /// visibility that the fill of the slot gets.
    pub(super) fn pane_update(&self, i: usize, eye: [f64; 3]) -> Option<Command> {
        self.pane_of(i)?;
        let angle = self.drawn_angle();
        let now = chora_kit::clock::now();
        Some(crate::update(
            &pane_id(i),
            PropsUpdate {
                transform: Some(Transform::from_matrix(self.face_at(i, angle))),
                visible: Some(self.faces_eye_at(i, angle, eye)),
                mesh: self.mesh_of(i, eye, 1.0),
                opacity: Some(self.fade.map_or(1.0, |f| f.at(now)) * self.slots_clear()),
                ..PropsUpdate::default()
            },
        ))
    }
}
