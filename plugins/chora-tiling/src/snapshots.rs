//! The old picture of a tile that is resized (dj2-4, dj1-5, dj1-7).
//!
//! A client commits the new size when it is asked, and the core draws that buffer in the old box in the frame before tiling answers
//! the commit: a bare lower half, a stretched picture. So before the client is asked the tile gets a snapshot of its surface, a
//! shader node over it that the core draws once with the old picture. It covers the surface until the tile is released, and then
//! fades out over the new picture, which is cross-faded in instead of cutting in.

use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use chora_scene::{Command, Easing, InputMode, NodeKind, NodeTexture, PropsUpdate, Uniform};

use crate::{
    commands::{fit_of, update},
    wm::Placement,
};

/// The text of the shader of the snapshots.
pub const SHADER: &str = include_str!("../snapshot.frag");

/// How long the snapshot stands over the surface before the client is asked for the new size: the core draws it in that time.
const SETTLE: Duration = Duration::from_millis(60);

/// How long the old picture takes to fade out of the new one, in milliseconds.
const FADE: f64 = 200.0;

/// How long a faded snapshot stands before it goes.
const GONE: Duration = Duration::from_millis(260);

/// The snapshot of a window: its node, when the core has drawn it and whether the client has been asked since.
struct Snap {
    node: String,
    frame: [i32; 2],
    ready: Instant,
    asked: bool,
}

/// The snapshots over the surfaces of the windows that are resized.
#[derive(Default)]
pub struct Snapshots {
    shader: Option<String>,
    windows: HashMap<String, Snap>,
    fading: HashMap<String, Instant>,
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

    /// Whether a snapshot that the core has drawn waits to have its client asked, or a faded one goes, at or before `now`.
    #[must_use]
    pub fn due(&self, now: Instant) -> bool {
        self.windows
            .values()
            .any(|snap| !snap.asked && snap.ready <= now)
            || self.fading.values().any(|until| *until <= now)
    }

    /// When the next snapshot is due, drawn by the core or faded out: the time that the loop wakes for.
    #[must_use]
    pub fn next(&self) -> Option<Instant> {
        (self.windows.values())
            .filter(|snap| !snap.asked)
            .map(|snap| snap.ready)
            .chain(self.fading.values().copied())
            .min()
    }

    /// Notes that the client of `window` has been asked for its new size.
    pub fn asked(&mut self, window: &str) {
        if let Some(snap) = self.windows.get_mut(window) {
            snap.asked = true;
        }
    }

    /// The node over the surface of `window` that shows its old picture at `frame`, which the core draws once.
    pub fn take(&mut self, window: &str, frame: [i32; 2], now: Instant) -> Vec<Command> {
        let Some(shader) = self.shader.clone() else {
            return Vec::new();
        };
        self.made += 1;
        let node = format!("tn-{window}-{}", self.made);
        self.windows.insert(
            window.into(),
            Snap {
                node: node.clone(),
                frame,
                ready: now + SETTLE,
                asked: false,
            },
        );
        vec![Command::Create {
            id: node,
            kind: NodeKind::Shader,
            parent: fit_of(window),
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

    /// The commands that fade the snapshot of `window` out over its new picture, which fits `placement`: the node has the smaller
    /// side of the old and the new frame along each axis, so that the fit of the surface (it scales along an axis that shrinks only)
    /// draws the old picture at its old size.
    pub fn release(&mut self, placement: &Placement, now: Instant) -> Vec<Command> {
        let Some(snap) = self.windows.remove(&placement.id) else {
            return Vec::new();
        };
        self.fading.insert(snap.node.clone(), now + GONE);
        vec![
            update(
                snap.node.clone(),
                PropsUpdate {
                    size: Some(
                        [0, 1].map(|axis| f64::from(snap.frame[axis].min(placement.frame[axis]))),
                    ),
                    ..PropsUpdate::default()
                },
            ),
            Command::Animate {
                id: snap.node,
                props: PropsUpdate {
                    opacity: Some(0.0),
                    ..PropsUpdate::default()
                },
                duration: FADE,
                easing: Easing::EaseOut,
            },
        ]
    }

    /// The commands that remove the faded snapshots.
    pub fn gone(&mut self, now: Instant) -> Vec<Command> {
        let done: Vec<String> = self
            .fading
            .iter()
            .filter(|(_, until)| **until <= now)
            .map(|(node, _)| node.clone())
            .collect();
        done.into_iter()
            .map(|node| {
                self.fading.remove(&node);
                Command::Remove { id: node, to: None }
            })
            .collect()
    }

    /// Forgets the snapshot of a window that went with its group.
    pub fn forget(&mut self, window: &str) {
        self.windows.remove(window);
    }
}
