//! Scene model, commands, events and IPC types of the chora compositor.
//!
//! This crate has no Smithay dependency. The core, `choractl` and plugins
//! share it as the one definition of the API.

mod animation;
mod binding;
pub mod boxes;
mod command;
mod event;
pub mod ipc;
pub mod logs;
mod node;
pub mod paths;
mod scene;
mod selector;
mod transform;

pub use animation::{Easing, MAX_DURATION};
pub use binding::{Binding, BindingError, MOVE, Modifiers};
pub use command::{Command, Effect, GivenGrab, ToplevelState};
pub use event::{
    Event, ListedOutput, NAMES as EVENT_NAMES, OutputInfo, ScrollSource, SurfaceRequest,
};
pub use node::{
    Backdrop, Border, Clip, Decoration, FontStyle, InputMode, MAX_EFFECTS, MAX_MESH_CELLS,
    MAX_META_VALUE, MAX_NODE_TEXTURES, MAX_UNIFORMS, Mesh, Node, NodeKind, NodeTexture, Order,
    OutputTexture, Props, PropsUpdate, ROOT, ShaderEffect, SurfaceInfo, Uniform, text_meta,
};
pub use scene::{
    INJECTION, MARK_SIDE, MAX_CAMERAS, MAX_DEPTH, MAX_NODES, NewToplevel, OVERLAY, Placed, Resting,
    Scene, SceneError, TransactionError, claimant_at, overlay_id,
};
pub use selector::{Selector, SelectorError};
pub use transform::{Decomposed, Transform};

#[cfg(any(test, feature = "testing"))]
pub mod testing;
#[cfg(test)]
mod tests;
