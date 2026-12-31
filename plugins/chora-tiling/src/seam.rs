//! The space between the masters and the stack: a drag of it moves the
//! share of the masters, as the bindings of `inc_master_width` do in steps.
//!
//! Each output has a clear node over that space, below the windows, and a
//! pill in its middle that shows under the pointer. A tile that has not
//! answered its last size takes no new one, so a slow client gets fewer
//! sizes, never a queue of them.

use std::collections::{BTreeMap, BTreeSet};

use chora_scene::{Command, Event, InputMode, NodeKind, PropsUpdate, Transform, ipc::ClientError};

use crate::{NAME, Tiling, layout::Rect, theme};

/// The start of the group of a seam; the name of the output follows, as in
/// the names of its nodes.
const GROUP: &str = "tsg-";

/// The start of the node that takes the pointer.
const SEAM: &str = "tse-";

/// The length and the thickness of the pill.
const PILL: [f64; 2] = [56.0, 4.0];

/// The seams that the core has.
#[derive(Default)]
pub(crate) struct Seams {
    /// The outputs whose seam has nodes.
    made: BTreeSet<String>,
    /// Where each one shows, by output, or that it hides. Empty when that
    /// is not known.
    sent: BTreeMap<String, Option<Rect>>,
    /// The output whose seam is held, and the pointer relative to its middle.
    held: Option<(String, [f64; 2])>,
}

impl Seams {
    /// How many nodes lie below the windows.
    pub(crate) fn len(&self) -> usize {
        self.made.len()
    }

    /// Takes the node of a seam that a restart kept.
    pub(crate) fn keep(&mut self, node: &str) {
        if let Some(output) = node.strip_prefix(GROUP) {
            self.made.insert(output.into());
        }
    }

    /// Has the next transaction send all.
    pub(crate) fn forget(&mut self) {
        self.sent.clear();
    }

    /// The commands that bring the seams to `wanted`.
    fn changes(&self, wanted: &[(String, Option<Rect>)]) -> Vec<Command> {
        let gone = self
            .made
            .iter()
            .filter(|o| wanted.iter().all(|w| w.0 != **o));
        let mut commands: Vec<Command> = gone
            .map(|output| Command::Remove {
                id: format!("{GROUP}{output}"),
                to: None,
            })
            .collect();
        for (output, rect) in wanted {
            let made = self.made.contains(output);
            if self.sent.get(output) == Some(rect) || !made && rect.is_none() {
                continue;
            }
            if !made {
                commands.extend(create(output));
            }
            commands.extend(place(output, *rect));
        }
        commands
    }

    /// Notes what [`Self::changes`] set.
    fn note(&mut self, wanted: Vec<(String, Option<Rect>)>) {
        self.made = (wanted.iter())
            .filter(|(output, rect)| rect.is_some() || self.made.contains(output))
            .map(|(output, _)| output.clone())
            .collect();
        self.sent = wanted.into_iter().collect();
    }
}

fn pill_of(output: &str) -> String {
    format!("tsm-{output}")
}

/// The nodes of a seam in a group below every window.
fn create(output: &str) -> [Command; 4] {
    let group = format!("{GROUP}{output}");
    let node = |id, kind, parent: &str, props| Command::Create {
        id,
        kind,
        parent: parent.into(),
        props,
    };
    let clear = PropsUpdate {
        color: Some([0.0; 4]),
        ..PropsUpdate::default()
    };
    let pill = PropsUpdate {
        radius: Some(PILL[1] / 2.0),
        input: Some(InputMode::Pass),
        visible: Some(false),
        ..PropsUpdate::default()
    };
    [
        node(group.clone(), NodeKind::Group, NAME, PropsUpdate::default()),
        Command::Move {
            id: group.clone(),
            parent: None,
            index: Some(0),
        },
        node(format!("{SEAM}{output}"), NodeKind::Rect, &group, clear),
        node(pill_of(output), NodeKind::Rect, &group, pill),
    ]
}

/// The updates that show a seam at a rect, or hide it.
fn place(output: &str, rect: Option<Rect>) -> Vec<Command> {
    let update = |id: String, props| Command::Update { id, props };
    let shown = PropsUpdate {
        visible: Some(rect.is_some()),
        ..PropsUpdate::default()
    };
    let mut commands = vec![update(format!("{GROUP}{output}"), shown)];
    if let Some([x, y, w, h]) = rect.map(|rect| rect.map(f64::from)) {
        let [long, thin] = PILL;
        let [pw, ph] = if w < h { [thin, long] } else { [long, thin] };
        let at = |x, y, size| PropsUpdate {
            size: Some(size),
            transform: Some(Transform::translate(x, y, 0.0)),
            ..PropsUpdate::default()
        };
        let middle = at(x + (w - pw) / 2.0, y + (h - ph) / 2.0, [pw, ph]);
        commands.push(update(format!("{SEAM}{output}"), at(x, y, [w, h])));
        commands.push(update(pill_of(output), middle));
    }
    commands
}

impl Tiling {
    /// Brings the seams to where the layout has them now.
    pub(crate) fn place_seams(&mut self) -> Result<(), ClientError> {
        let wanted = self.wm.seams();
        let commands = self.seams.changes(&wanted);
        if !commands.is_empty() && self.apply_report(commands)? {
            self.seams.note(wanted);
        }
        Ok(())
    }

    /// The events of a seam: the pointer over it shows its pill, and a drag
    /// with the left button moves it. `None` for any other event.
    ///
    /// injected: hears drops an injected press unless tiling accepts them
    pub(crate) fn seam_event(&mut self, event: &Event) -> Option<Result<(), ClientError>> {
        match event {
            Event::PointerEntered { node, .. } => { // injected: hears drops an injected entry unless tiling accepts them
                let output = node.strip_prefix(SEAM)?;
                Some(self.show_pill(output, true))
            }
            Event::PointerLeft { node } => {
                let output = node.strip_prefix(SEAM)?;
                Some(self.show_pill(output, false))
            }
            Event::PointerPressed {
                node, button: 272, position, .. // injected: hears drops an injected press unless tiling accepts them
            } => self.hold_seam(node.strip_prefix(SEAM)?, *position),
            Event::PointerMoved {
                node, position, .. // injected: hears drops an injected move unless tiling accepts them
            } if node.starts_with(SEAM) => Some(self.pull_seam(*position)),
            Event::PointerReleased {
                node, button: 272, position, .. // injected: hears drops an injected release unless tiling accepts them
            } if node.starts_with(SEAM) => {
                let done = self.pull_seam(*position);
                self.seams.held = None;
                Some(done)
            }
            Event::SurfaceChanged {
                surface,
                size: Some(size),
                ..
            } if self.seams.held.is_some() && self.wm.has(surface) => {
                self.wm.set_size(surface, *size);
                Some(self.relayout_still())
            }
            _ => None,
        }
    }

    /// A press on the seam of an output takes hold of it.
    fn hold_seam(&mut self, output: &str, [px, py]: [f64; 2]) -> Option<Result<(), ClientError>> {
        let seams = self.wm.seams();
        let [x, y, w, h] = (seams.into_iter())
            .find(|(name, _)| name == output)?
            .1?
            .map(f64::from);
        let grip = [px - x - w / 2.0, py - y - h / 2.0];
        self.seams.held = Some((output.into(), grip));
        Some(Ok(()))
    }

    /// The held seam follows the pointer. The tiles that still owe a
    /// picture get the newest share with their answer.
    fn pull_seam(&mut self, [px, py]: [f64; 2]) -> Result<(), ClientError> {
        let Some((output, [dx, dy])) = self.seams.held.clone() else {
            return Ok(());
        };
        if self.wm.move_seam(&output, [px - dx, py - dy]) && self.held.is_empty() {
            return self.relayout_still();
        }
        Ok(())
    }

    /// A layout that follows the pointer: nothing slides or fades.
    pub(crate) fn relayout_still(&mut self) -> Result<(), ClientError> {
        let still = std::mem::replace(&mut self.still, true);
        let done = self.relayout();
        self.still = still;
        done
    }

    /// Shows or hides the pill of a seam. The core tells that the pointer
    /// left a seam also when that went with its output.
    fn show_pill(&mut self, output: &str, shows: bool) -> Result<(), ClientError> {
        if !self.seams.made.contains(output) {
            return Ok(());
        }
        let [r, g, b] = theme::channels(&self.colors.muted);
        self.apply(vec![Command::Update {
            id: pill_of(output),
            props: PropsUpdate {
                visible: Some(shows),
                color: Some([r, g, b, 1.0]),
                ..PropsUpdate::default()
            },
        }])
    }
}

#[cfg(test)]
#[path = "seam_tests.rs"]
mod tests;
