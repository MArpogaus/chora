//! The old picture of a tile that is resized (dj2-4, dj1-5, dj1-7, dj3a-6).
//!
//! A client commits the new size when it is asked, and the core draws that buffer in the old box in the frame before tiling answers
//! the commit: a bare lower half, a stretched picture. So before the client is asked the tile gets a snapshot of its surface, a
//! shader node that the core draws once with the old picture. It hangs under the clip of the tile, not the fit of the surface, which
//! scales the live picture: the old picture stays at its old size and the moving box crops it or reveals the live picture beside
//! it. It covers the surface until the tile is released, stands until the box has its new size, and goes at once: the new picture
//! comes, never a blend of two layouts (a double image).

use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use crate::{commands::clip_of, dress::RESHAPE, wm::Placement};
use chora_scene::{Command, InputMode, NodeKind, NodeTexture, PropsUpdate, Uniform};

/// The text of the shader of the snapshots.
pub const SHADER: &str = include_str!("../snapshot.frag");

/// How long the snapshot stands over the surface before the client is asked for the new size: the core draws it in that time.
const SETTLE: Duration = Duration::from_millis(60);

/// How long a released snapshot stands before it goes: as long as the box takes to its new size, and a frame more.
fn gone_after() -> Duration {
    Duration::from_secs_f64(RESHAPE / 1000.0) + Duration::from_millis(40)
}

/// The snapshot of a window: its node, when the core has drawn it and whether the client has been asked since.
struct Snap {
    node: String,
    ready: Instant,
    asked: bool,
}

/// The snapshots over the surfaces of the windows that are resized.
#[derive(Default)]
pub struct Snapshots {
    shader: Option<String>,
    windows: HashMap<String, Snap>,
    /// The released snapshots by window: the node and when it goes.
    standing: HashMap<String, (String, Instant)>,
    made: u64,
}

impl Snapshots {
    /// Snapshots with the shader at `shader`; none without one.
    #[must_use]
    pub fn new(shader: Option<String>) -> Self {
        Self {
            shader,
            ..Self::default()
        }
    }

    /// Whether the window has a snapshot.
    #[must_use]
    pub fn has(&self, window: &str) -> bool {
        self.windows.contains_key(window)
    }

    /// The windows whose snapshot the core has not drawn yet at `now`.
    #[must_use]
    pub fn settling(&self, now: Instant) -> Vec<String> {
        self.windows
            .iter()
            .filter(|(_, snap)| snap.ready > now)
            .map(|(id, _)| id.clone())
            .collect()
    }

    /// Whether a snapshot that the core has drawn waits to have its client asked, or a released one goes, at or before `now`.
    #[must_use]
    pub fn due(&self, now: Instant) -> bool {
        self.windows
            .values()
            .any(|snap| !snap.asked && snap.ready <= now)
            || self.standing.values().any(|(_, until)| *until <= now)
    }

    /// When the next snapshot is due, drawn by the core or at its end: the time that the loop wakes for.
    #[must_use]
    pub fn next(&self) -> Option<Instant> {
        (self.windows.values())
            .filter(|snap| !snap.asked)
            .map(|snap| snap.ready)
            .chain(self.standing.values().map(|(_, until)| *until))
            .min()
    }

    /// Notes that the client of `window` has been asked for its new size.
    pub fn asked(&mut self, window: &str) {
        if let Some(snap) = self.windows.get_mut(window) {
            snap.asked = true;
        }
    }

    /// The node over the surface of `window` that shows its old picture at `frame`, which the core draws once. A window whose
    /// old picture still stands while its box moves keeps that one: a second one would show the new picture in the old box.
    pub fn take(&mut self, window: &str, frame: [i32; 2], now: Instant) -> Vec<Command> {
        let Some(shader) = self.shader.clone() else {
            return Vec::new();
        };
        if let Some((node, _)) = self.standing.remove(window) {
            let snap = Snap {
                node,
                ready: now,
                asked: false,
            };
            self.windows.insert(window.into(), snap);
            return Vec::new();
        }
        self.made += 1;
        let node = format!("tn-{window}-{}", self.made);
        self.windows.insert(
            window.into(),
            Snap {
                node: node.clone(),
                ready: now + SETTLE,
                asked: false,
            },
        );
        vec![Command::Create {
            id: node,
            kind: NodeKind::Shader,
            parent: clip_of(window),
            props: PropsUpdate {
                size: Some(frame.map(f64::from)),
                shader: Some(shader),
                snapshot: Some(true),
                input: Some(InputMode::Pass),
                uniforms: Some(
                    [(
                        "win".to_owned(),
                        Uniform::Texture(NodeTexture {
                            node: window.into(),
                        }),
                    )]
                    .into(),
                ),
                ..PropsUpdate::default()
            },
        }]
    }

    /// Releases the snapshot of `window`, whose new picture fits `placement`: it stands, unscaled and cropped by the box, until
    /// the box has its new size, and then goes (`gone`).
    pub fn release(&mut self, placement: &Placement, now: Instant) -> Vec<Command> {
        if let Some(snap) = self.windows.remove(&placement.id) {
            (self.standing).insert(placement.id.clone(), (snap.node, now + gone_after()));
        }
        Vec::new()
    }

    /// The commands that remove the released snapshots whose box has its new size.
    pub fn gone(&mut self, now: Instant) -> Vec<Command> {
        let (done, stands) = std::mem::take(&mut self.standing)
            .into_iter()
            .partition(|(_, (_, until))| *until <= now);
        self.standing = stands;
        let done: HashMap<_, _> = done;
        (done.into_values())
            .map(|(id, _)| Command::Remove { id, to: None })
            .collect()
    }

    /// Forgets the snapshot of a window that went with its group.
    pub fn forget(&mut self, window: &str) {
        self.windows.remove(window);
        self.standing.remove(window);
    }
}
