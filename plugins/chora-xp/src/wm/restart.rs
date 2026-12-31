//! Restart with `resume`: the core keeps the nodes of `chora-xp` for a
//! grace time. `chora-xp` writes its model into the `meta` of its nodes
//! after each change, so that a crash loses no more than Restart does.
//! The root group keeps the current desktop. The
//! group of each window keeps its frame, desktop, frame before
//! maximizing, full screen, home on a screen that is away and stacking,
//! and its opacity and effects stay in its
//! props. The new instance reads it,
//! removes the kept nodes, builds its scene again and puts the windows
//! back.

use std::collections::BTreeMap;

use super::{NAME, Wm};
use crate::{
    decoration,
    theme::Rect,
    window::{Seat, Spot},
};
use chora_kit::wm::lodging::Lodging;
use chora_scene::{Command, Node, NodeKind, PropsUpdate, ipc::ClientError};

use serde::{Deserialize, Serialize};

/// The key of the meta. The key `xp` marks a window for other clients.
pub(super) const KEY: &str = "xp.kept";
/// The key that an earlier version wrote before Restart.
pub(super) const OLD_KEY: &str = "xp";

/// A window before the restart.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct KeptWindow {
    /// The frame.
    pub frame: Rect,
    /// The desktop, a face of the cube.
    pub desktop: usize,
    /// The frame before maximizing, for a maximized window.
    pub restore: Option<Rect>,
    /// The place in the stack, the lowest first.
    pub z: usize,
    /// The place on the taskbar, the first first.
    pub opened: usize,
    /// The window is minimized.
    pub minimized: bool,
    /// The area that the window fills on the full screen; the frame is the
    /// one of before.
    #[serde(default)]
    pub fullscreen: Option<Rect>,
    /// The opacity that the window has again when it floats no more.
    #[serde(default)]
    pub lands: Option<f64>,
    /// Its seat on its own screen, while that is away.
    #[serde(default)]
    pub away: Option<Lodging<Seat, Spot>>,
    /// Show Desktop put it away, and brings it back.
    #[serde(default)]
    pub put_away: bool,
    /// The window that opened this one as its dialog.
    #[serde(default)]
    pub parent: Option<String>,
    /// The opacity and the effects of the group, from its props: what
    /// other clients asked for (D58).
    #[serde(skip)]
    pub look: PropsUpdate,
}

/// What the nodes keep for the next instance.
#[derive(Debug, Default, PartialEq)]
pub(super) struct Model {
    /// The current desktop, in the root group.
    desktop: Option<usize>,
    /// Each window by its surface, in its group.
    pub(super) windows: BTreeMap<String, KeptWindow>,
}

impl Model {
    /// The commands that write what differs from another model.
    fn changes(&self, written: &Self) -> Vec<Command> {
        let desktop = (self.desktop != written.desktop).then(|| Command::Update {
            id: NAME.into(),
            props: meta(&self.desktop),
        });
        let windows = (self.windows.iter())
            .filter(|(surface, kept)| written.windows.get(*surface) != Some(kept))
            .map(|(surface, kept)| Command::Update {
                id: decoration::group_id(surface),
                props: meta(kept),
            });
        desktop.into_iter().chain(windows).collect()
    }
}

/// A value as the meta of a node.
fn meta(value: &impl Serialize) -> PropsUpdate {
    PropsUpdate {
        meta: serde_json::to_string(value)
            .ok()
            .map(|json| BTreeMap::from([(KEY.into(), json)])),
        ..PropsUpdate::default()
    }
}

/// The value in the meta of a node.
fn read<T: for<'a> Deserialize<'a>>(node: &Node) -> Option<T> {
    let meta = &node.props.meta;
    serde_json::from_str(meta.get(KEY).or(meta.get(OLD_KEY))?).ok()
}

impl Wm {
    /// The meta of the nodes for the next instance, before Restart.
    pub(super) fn keep_for_restart(&self) -> Vec<Command> {
        self.model().changes(&Model::default())
    }

    /// What the next instance needs.
    fn model(&self) -> Model {
        let stacked = self.stacked().into_iter().map(|i| &self.windows[i]);
        let windows = (stacked.enumerate().filter(|(_, w)| w.shown)).map(|(z, w)| {
            let kept = KeptWindow {
                frame: w.fullscreen.map_or(w.rect(), |full| full.back),
                desktop: w.desktop,
                restore: w.restore,
                z,
                opened: self
                    .opened
                    .iter()
                    .position(|s| *s == w.surface)
                    .unwrap_or(usize::MAX),
                minimized: w.minimized,
                fullscreen: w.fullscreen.map(|_| w.rect()),
                lands: self.floats.lands(&w.surface),
                away: w.away.clone(),
                put_away: self.hidden.contains(&w.surface),
                parent: w.parent.clone(),
                look: PropsUpdate::default(),
            };
            (w.surface.clone(), kept)
        });
        Model {
            desktop: Some(self.desktop),
            windows: windows.collect(),
        }
    }

    /// Writes what changed of the model since the last time, but not while a
    /// drag goes on.
    pub(super) fn keep_model(&mut self) {
        if self.drag.is_some() || self.resize.is_some() {
            return;
        }
        let model = self.model();
        if model == self.written {
            return;
        }
        let changed = model.changes(&self.written);
        let applied = if changed.is_empty() {
            Ok(())
        } else {
            self.apply(changed)
        };
        match applied {
            Ok(()) => self.written = model,
            Err(err) => chora_kit::runtime::report(NAME, &err),
        }
    }

    /// Removes the scene of the plugin at its end, but for Restart: nodes
    /// of a plugin with resume outlive it for the grace time.
    pub fn leave(&mut self) -> Result<(), ClientError> {
        let commands = self.remove_scene()?;
        self.apply(commands)
    }

    /// Removes the nodes of the plugin that sit on nodes of others, the
    /// roots of its trees.
    fn remove_scene(&mut self) -> Result<Vec<Command>, ClientError> {
        let nodes = self.rt.conn.query(&format!("owner:{NAME}"))?;
        let owned = |id: &str| nodes.iter().any(|n| n.id == id);
        Ok(nodes
            .iter()
            .filter(|n| n.parent.as_deref().is_none_or(|p| !owned(p)))
            .map(|n| Command::Remove {
                id: n.id.clone(),
                to: None,
            })
            .collect())
    }

    /// Reads the windows that a restart kept into `kept`, and removes the
    /// kept nodes, whose surfaces the new scene adopts. Sets the current
    /// desktop. Nodes without this meta go
    /// too. Returns whether the root group is still there: it holds the
    /// claim of the plugin, so it goes only with the creation of the new
    /// one.
    /// The surfaces stay reserved for chora-xp, so that no other window
    /// manager takes them before the new scene adopts them (D55).
    pub(super) fn take_kept(&mut self) -> Result<bool, ClientError> {
        let nodes = self.rt.conn.query(&format!("owner:{NAME}"))?;
        if let Some(desktop) = nodes.iter().find(|n| n.id == NAME).and_then(read) {
            self.desktop = desktop;
        }
        for node in &nodes {
            if let (Some(surface), Some(mut kept)) =
                (decoration::surface_of(&node.id), read::<KeptWindow>(node))
            {
                kept.look = PropsUpdate {
                    opacity: Some(kept.lands.unwrap_or(node.props.opacity)),
                    effects: Some(node.props.effects.clone()),
                    ..PropsUpdate::default()
                };
                self.kept.insert(surface.into(), kept);
            }
        }
        let mut commands: Vec<Command> = nodes
            .iter()
            .filter(|n| n.kind == NodeKind::Surface)
            .map(|n| Command::Remove {
                id: n.id.clone(),
                to: Some(NAME.into()),
            })
            .collect();
        let old_root = nodes.iter().any(|n| n.id == NAME);
        commands.extend(
            self.remove_scene()?
                .into_iter()
                .filter(|c| !matches!(c, Command::Remove { id, .. } if id == NAME)),
        );
        self.apply(commands)?;
        Ok(old_root)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One window fits into the 1 KiB of a value of meta.
    #[test]
    fn a_kept_window_reads_back_from_its_meta() {
        let wide = [12800, 12800, 10240, 10240];
        let mut window = crate::window::Window::new("s2", None, None);
        window.pos = [12800, 12800];
        window.given = Some([10240, 10240]);
        window.size = window.given;
        window.restore = Some(wide);
        window.fill(wide);
        let seat = window.seat("a connector with a long name", wide);
        let kept = KeptWindow {
            frame: wide,
            desktop: 1,
            restore: Some(wide),
            z: 2,
            opened: 1,
            minimized: true,
            fullscreen: Some(wide),
            lands: Some(0.123_456_789_012_345_6),
            away: Some(Lodging {
                home: seat,
                spot: ([-12800, -12800], true, true),
            }),
            put_away: true,
            parent: Some("s1".into()),
            look: PropsUpdate::default(),
        };
        let meta = meta(&kept).meta.expect("meta");
        assert_eq!(
            serde_json::from_str::<KeptWindow>(&meta[KEY]).ok(),
            Some(kept)
        );
        assert!(meta[KEY].len() < 1024);
    }
}
