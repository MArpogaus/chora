//! The old picture of a tile that is resized (dj2-4, dj1-5, dj1-7, dj3a-6).
//!
//! A client commits the new size when it is asked, and the core draws that buffer in the old box in the frame before tiling answers
//! the commit: a bare lower half, a stretched picture. So before the client is asked the tile gets a snapshot of its surface, a
//! shader node that the core draws once with the old picture. It hangs under the clip of the tile, not the fit of the surface, which
//! scales the live picture: the old picture stays at its old size and the moving box crops it or reveals the live picture beside
//! it. It covers the surface until the tile is released and stands until the box has its new size, so that no blend of two layouts
//! moves (a double image). Then it fades out over the new picture in the box that rests.

use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use crate::{commands::clip_of, dress::MOVE, wm::Placement};
use chora_scene::{Command, Easing, InputMode, NodeKind, NodeTexture, PropsUpdate, Uniform};

/// The text of the shader of the snapshots.
pub const SHADER: &str = include_str!("../snapshot.frag");

/// The start of the node of a snapshot; the window and a number follow.
const NODE: &str = "tn-";

/// How long the snapshot stands over the surface before the client is asked for the new size: the core draws it in that time.
const SETTLE: Duration = Duration::from_millis(60);

/// How long the old picture takes to fade out over the new one, in milliseconds.
const FADE: f64 = 150.0;

/// The time of an animation of `ms`, and a frame more.
fn after(ms: f64) -> Duration {
    Duration::from_secs_f64(ms / 1000.0) + Duration::from_millis(40)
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
    /// The released snapshots by window: the node and when its box rests.
    standing: HashMap<String, (String, Instant)>,
    /// The snapshots that fade out, by window: the node and when it goes.
    fading: HashMap<String, (String, Instant)>,
    made: u64,
    /// The nodes of before a restart, which [`Self::rest`] removes.
    kept: Vec<String>,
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

    /// Notes a snapshot that a restart found on one of the `windows` that are there: nobody would take it away, and a new one
    /// needs another name. That of another window goes with the window.
    pub fn keep(&mut self, node: &str, windows: &[(String, String)]) {
        let Some((window, count)) = (node.strip_prefix(NODE)).and_then(|n| n.rsplit_once('-'))
        else {
            return;
        };
        self.made = self.made.max(count.parse().unwrap_or(0));
        if windows.iter().any(|(id, _)| id == window) {
            self.kept.push(node.into());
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

    /// The times at which a released snapshot starts to fade or goes.
    fn ends(&self) -> impl Iterator<Item = Instant> + '_ {
        (self.standing.values().chain(self.fading.values())).map(|(_, until)| *until)
    }

    /// Whether a snapshot that the core has drawn waits to have its client asked, or a released one fades or goes, at or before
    /// `now`.
    #[must_use]
    pub fn due(&self, now: Instant) -> bool {
        self.windows
            .values()
            .any(|snap| !snap.asked && snap.ready <= now)
            || self.ends().any(|until| until <= now)
    }

    /// When the next snapshot is due, drawn by the core or at its end: the time that the loop wakes for.
    #[must_use]
    pub fn next(&self) -> Option<Instant> {
        (self.windows.values())
            .filter(|snap| !snap.asked)
            .map(|snap| snap.ready)
            .chain(self.ends())
            .min()
    }

    /// Notes that the client of `window` has been asked for its new size.
    pub fn asked(&mut self, window: &str) {
        if let Some(snap) = self.windows.get_mut(window) {
            snap.asked = true;
        }
    }

    /// The node over the surface of `window` that shows its old picture at `frame`, which the core draws once. A window whose
    /// old picture still stands while its box moves keeps that one: a second one would show the new picture in the old box. One that
    /// fades already stays on top of the new node.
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
        let node = format!("{NODE}{window}-{}", self.made);
        self.windows.insert(
            window.into(),
            Snap {
                node: node.clone(),
                ready: now + SETTLE,
                asked: false,
            },
        );
        let create = Command::Create {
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
        };
        let raise = self.fading.get(window).map(|(node, _)| Command::Move {
            id: node.clone(),
            parent: None,
            index: None,
        });
        std::iter::once(create).chain(raise).collect()
    }

    /// Releases the snapshot of `window`, whose new picture fits `placement`: it stands, unscaled and cropped by the box, until
    /// the box has its new size, and then fades out (`rest`).
    pub fn release(&mut self, placement: &Placement, now: Instant) -> Vec<Command> {
        if let Some(snap) = self.windows.remove(&placement.id) {
            (self.standing).insert(placement.id.clone(), (snap.node, now + after(MOVE)));
        }
        Vec::new()
    }

    /// The commands that fade the released snapshots whose box rests with its new size, and remove the ones that have faded.
    pub fn rest(&mut self, now: Instant) -> Vec<Command> {
        let mut commands: Vec<Command> = (self.fading.extract_if(|_, (_, until)| *until <= now))
            .map(|(_, (id, _))| id)
            .chain(self.kept.drain(..))
            .map(|id| Command::Remove { id, to: None })
            .collect();
        for (window, (node, _)) in self.standing.extract_if(|_, (_, until)| *until <= now) {
            commands.push(Command::Animate {
                id: node.clone(),
                props: PropsUpdate {
                    opacity: Some(0.0),
                    ..PropsUpdate::default()
                },
                duration: FADE,
                easing: Easing::EaseInOut,
            });
            self.fading.insert(window, (node, now + after(FADE)));
        }
        commands
    }

    /// Forgets the snapshot of a window that went with its group.
    pub fn forget(&mut self, window: &str) {
        self.windows.remove(window);
        self.standing.remove(window);
        self.fading.remove(window);
    }
}
