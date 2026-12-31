//! Nodes of the scene and their properties.

use std::collections::BTreeMap;

use crate::Transform;

use serde::{Deserialize, Serialize};

/// The id of the root group. Every other node is a descendant of it.
pub const ROOT: &str = "root";

/// The kind of a node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum NodeKind {
    /// Contains other nodes.
    Group,
    /// Shows a Wayland client.
    Surface,
    /// A colored rectangle.
    Rect,
    /// A PNG image, for example a part of a window border.
    Image,
    /// A GLSL ES fragment shader drawn over the size of the node. Its
    /// children render into the texture `tex` that the shader reads.
    Shader,
    /// Text the core lays out from a font, for example a HUD label. Its
    /// size is the size of its layout.
    Text,
}

/// The order of a group under the root (D89): the core draws the root
/// groups of one order above every group of a lower order, whatever their
/// place among the children of the root; inside one order the clients
/// order with `move`. The order of a deeper group has no effect.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum Order {
    /// Below every other root, for example a full-screen page under the
    /// windows of other window managers.
    Background,
    /// The roots of the window managers and their windows.
    #[default]
    Normal,
    /// The window that a person holds in a drag, above every window.
    Held,
    /// Bars, menus and notices above the windows.
    Overlay,
    /// The lock screen and the safety layer of the core. No client takes
    /// it, so no plugin draws above the lock.
    Lock,
}

impl Order {
    /// Every order, bottom first.
    pub const ALL: [Self; 5] = [
        Self::Background,
        Self::Normal,
        Self::Held,
        Self::Overlay,
        Self::Lock,
    ];
}

/// How a node takes part in pointer input.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum InputMode {
    /// The node receives input.
    #[default]
    Accept,
    /// Input goes to the nodes below.
    Pass,
    /// The node takes the input and gives it to nobody.
    Block,
}

/// The most cells of a mesh along one side.
pub const MAX_MESH_CELLS: u32 = 64;

/// A grid that deforms how a node shows, for example for wobbly windows:
/// `cols` by `rows` cells over the size of the node. `points` holds the
/// place of each grid point in node coordinates, row by row from the top
/// left, `(cols + 1) * (rows + 1)` points. `depth` holds the z of each
/// point, or nothing for a flat grid; the transform of the node projects
/// the points, so a grid can bend into 3D.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Mesh {
    /// Cells along x, from 1 to 64.
    pub cols: u32,
    /// Cells along y, from 1 to 64.
    pub rows: u32,
    /// The grid points.
    pub points: Vec<[f64; 2]>,
    /// The z of each grid point; empty for a flat grid.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub depth: Vec<f64>,
}

impl Mesh {
    /// The undeformed grid over a size.
    #[must_use]
    pub fn flat(cols: u32, rows: u32, [w, h]: [f64; 2]) -> Self {
        let points = (0..=rows)
            .flat_map(|r| {
                (0..=cols).map(move |c| {
                    [
                        w * f64::from(c) / f64::from(cols),
                        h * f64::from(r) / f64::from(rows),
                    ]
                })
            })
            .collect();
        Self {
            cols,
            rows,
            points,
            depth: Vec::new(),
        }
    }

    /// Whether the grid has 1 to 64 cells per side, a point for each grid
    /// point, and no depth or a depth for each point.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let cells = 1..=MAX_MESH_CELLS;
        cells.contains(&self.cols)
            && cells.contains(&self.rows)
            && self.points.len() == ((self.cols + 1) * (self.rows + 1)) as usize
            && (self.depth.is_empty() || self.depth.len() == self.points.len())
    }

    /// The z of a grid point.
    #[must_use]
    pub fn z(&self, index: usize) -> f64 {
        self.depth.get(index).copied().unwrap_or_default()
    }
}

/// The most effects of one node.
pub const MAX_EFFECTS: usize = 8;
/// The most uniforms of one effect.
pub const MAX_UNIFORMS: usize = 16;

/// A fragment shader that changes how a layer looks, with its inputs. The
/// core applies the effects of a node one after another to its texture.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct ShaderEffect {
    /// The absolute path of a GLSL ES fragment shader.
    pub shader: String,
    /// Values of uniforms of the shader by name: a number for a `float`,
    /// two to four for a `vec2` to `vec4`.
    #[serde(default)]
    pub uniforms: BTreeMap<String, Uniform>,
}

/// The value of a uniform of a shader.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(
    untagged,
    expecting = "a uniform of a number, a list of 2 to 4 numbers, {\"node\": ID} or {\"output\": NAME}"
)]
pub enum Uniform {
    /// A `float`.
    Float(f64),
    /// A `vec2`, `vec3` or `vec4`.
    Vector(Vec<f64>),
    /// A `sampler2D` with another node, as it shows on its own; shader
    /// nodes only.
    Texture(NodeTexture),
    /// A `sampler2D` with the last frame of a virtual output of the
    /// client; shader nodes only.
    Output(OutputTexture),
}

/// A node that a shader reads as a texture.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct NodeTexture {
    /// The id of the node.
    pub node: String,
}

/// A virtual output that a shader reads as a texture.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct OutputTexture {
    /// The name of the output.
    pub output: String,
}

impl Uniform {
    /// The numbers of the value; none for a texture.
    #[must_use]
    pub fn values(&self) -> &[f64] {
        match self {
            Self::Float(v) => std::slice::from_ref(v),
            Self::Vector(v) => v,
            Self::Texture(_) | Self::Output(_) => &[],
        }
    }
}

/// The most node textures of one shader node.
pub const MAX_NODE_TEXTURES: usize = 4;

/// A line along the inner edge of a rect.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Border {
    /// The width in logical pixels.
    pub width: f64,
    /// RGBA, each from 0 to 1.
    pub color: [f64; 4],
}

/// The frame behind a rect, blurred, under its own fill: the glass of
/// a panel. The color of the rect is its tint.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Backdrop {
    /// The radius of the blur in logical pixels, from 2 to 128.
    pub blur: f64,
    /// The saturation of the blurred frame: 0 is grey, 1 keeps the
    /// colors, up to 4.
    #[serde(default = "one")]
    pub saturation: f64,
}

fn one() -> f64 {
    1.0
}

/// The area outside of which a node and its descendants do not show.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Clip {
    /// The radius of the corners in logical pixels; 0 for sharp corners.
    #[serde(default)]
    pub radius: f64,
}

/// Who draws the frame of a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Decoration {
    /// A plugin: the client asked for it through `xdg-decoration`.
    Server,
    /// The client itself, for example a GTK program.
    Client,
}

/// What the client tells about a surface.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SurfaceInfo {
    /// The application id, for example `foot`.
    pub app_id: Option<String>,
    /// The window title.
    pub title: Option<String>,
    /// The size of the window geometry, in logical pixels.
    pub size: Option<[i32; 2]>,
    /// Who draws the frame of the window.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decoration: Option<Decoration>,
    /// The client name of the client socket that the window came through
    /// (D33).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client: Option<String>,
    /// Whether the smallest and the largest size of the window are one, so
    /// that it cannot change its size.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fixed: bool,
}

/// One element of the scene.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Node {
    /// The stable id of the node.
    pub id: String,
    /// The kind of the node.
    pub kind: NodeKind,
    /// The client name of the owner; `None` for the root and for surfaces
    /// without an owner.
    pub owner: Option<String>,
    /// The parent; `None` for the root and for detached surfaces.
    pub parent: Option<String>,
    /// The children, bottom first.
    pub children: Vec<String>,
    /// The properties that clients can change.
    #[serde(flatten)]
    pub props: Props,
    /// The client data of a surface node.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surface: Option<SurfaceInfo>,
    /// The only client name that can attach this detached surface (D55).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

impl Node {
    /// Whether the node draws as a rect: a rect, or a shader node whose
    /// shader the watchdog took, which shows its plain form.
    #[must_use]
    pub fn draws_rect(&self) -> bool {
        self.kind == NodeKind::Rect
            || (self.kind == NodeKind::Shader && self.props.shader.is_none())
    }

    /// Whether the node shows the node texture that it reads as it is: a
    /// shader node whose shader the watchdog took and that reads exactly
    /// one.
    #[must_use]
    pub fn shows_picture(&self) -> bool {
        let read = |u: &&Uniform| matches!(u, Uniform::Texture(_) | Uniform::Output(_));
        self.kind == NodeKind::Shader
            && self.props.shader.is_none()
            && self.props.uniforms.values().filter(read).count() == 1
    }

    /// Whether the node renders into a texture of its size first: a node
    /// with a size and a mesh, or with a transform that is not a 2D
    /// translation with a positive scale, for example a rotation, a mirror
    /// or a perspective.
    #[must_use]
    pub fn is_layer(&self) -> bool {
        let props = &self.props;
        let shape = self.kind == NodeKind::Rect && (props.radius > 0.0 || props.border.is_some());
        self.id != ROOT
            && props.size.is_some()
            && (props.mesh.is_some()
                || !props.effects.is_empty()
                || !props.transform.is_plain()
                || props.clip.is_some()
                || shape
                || self.kind == NodeKind::Shader)
    }

    /// Whether the node is a 3D context: a group with a size and a
    /// `perspective`, whose descendants project with w = 1 + z / d around
    /// its centre.
    #[must_use]
    pub fn is_context(&self) -> bool {
        self.kind == NodeKind::Group
            && self.props.size.is_some()
            && self.props.perspective.is_some()
    }

    /// The projection of a 3D context from the coordinates of its
    /// descendants to its own; `None` for another node.
    #[must_use]
    pub fn projection(&self) -> Option<Transform> {
        let [w, h] = self.props.size?;
        let d = self.props.perspective.filter(|_| self.is_context())?;
        Some(Transform::perspective([w / 2.0, h / 2.0], d))
    }
}

/// The properties that clients can change.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Props {
    /// Relative to the parent.
    pub transform: Transform,
    /// From 0 to 1, multiplied with the opacity of the parent.
    pub opacity: f64,
    /// An invisible node hides its descendants.
    pub visible: bool,
    /// Pointer input behavior.
    pub input: InputMode,
    /// Free key/value pairs to tag and find nodes.
    pub meta: BTreeMap<String, String>,
    /// Width and height of a rect, an image or a shader node. An image
    /// without a size has the size of its file. For a group, the area that
    /// a layer shows.
    pub size: Option<[f64; 2]>,
    /// RGBA color of a rect, each from 0 to 1.
    pub color: Option<[f64; 4]>,
    /// The absolute path of the PNG file of an image.
    pub image: Option<String>,
    /// The insets of an image that keep their size when the image
    /// stretches, in pixels of the file: left, top, right, bottom. The
    /// edges between them stretch in one direction, the center in both.
    pub slice: Option<[f64; 4]>,
    /// A grid that deforms the node and its descendants.
    pub mesh: Option<Mesh>,
    /// Shaders that change how the node and its descendants look.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub effects: Vec<ShaderEffect>,
    /// The radius of the corners of a rect, in logical pixels.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub radius: f64,
    /// A line along the inner edge of a rect.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub border: Option<Border>,
    /// Shows the node and its descendants only inside its size.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clip: Option<Clip>,
    /// The blurred frame behind a rect, under its fill.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backdrop: Option<Backdrop>,
    /// The absolute path of the fragment shader of a shader node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shader: Option<String>,
    /// The distance of the eye in front of the centre of a group with a
    /// size, which makes the group a 3D context.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub perspective: Option<f64>,
    /// The uniforms of the shader of a shader node.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub uniforms: BTreeMap<String, Uniform>,
    /// Whether a shader node passes the pointer into the virtual output
    /// that it reads.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub forward: bool,
    /// Whether a shader node keeps the node textures that it first drew:
    /// a snapshot, which shows the node as it was, also after the node
    /// changed, hid or went.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub snapshot: bool,
    /// The scene area of the owner as a window manager: x, y, width and
    /// height in scene coordinates (D55).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim: Option<[f64; 4]>,
    /// The UTF-8 text of a text node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The font family of a text node; without it the core picks a font.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
    /// The font size of a text node in logical pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font_size: Option<f64>,
    /// The width at which a text node wraps lines; it only wraps.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_width: Option<f64>,
    /// The line height of a text node, as a multiple of its font size.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_height: Option<f64>,
    /// The font weight of a text node, from 1 to 1000: 400 is normal,
    /// 700 bold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight: Option<u16>,
    /// The font style of a text node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<FontStyle>,
    /// Extra space after each character of a text node, in em.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub letter_spacing: Option<f64>,
    /// OpenType features of a text node by tag, for example `smcp: 1`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub features: BTreeMap<String, u32>,
    /// The order of a group under the root (D89).
    #[serde(default, skip_serializing_if = "is_normal")]
    pub order: Order,
}

/// The style of a font.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum FontStyle {
    /// Upright.
    Normal,
    /// Italic, or slanted when the family has no italic.
    Italic,
}

#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde passes a reference"
)]
fn is_normal(order: &Order) -> bool {
    *order == Order::Normal
}

#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde passes a reference"
)]
fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

/// Reads a property that `null` removes: a missing field is `None`, `null`
/// is `Some(None)`.
#[allow(clippy::option_option, reason = "three states: keep, remove, set")]
fn nullable<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

impl Default for Props {
    fn default() -> Self {
        Self {
            transform: Transform::IDENTITY,
            opacity: 1.0,
            visible: true,
            input: InputMode::Accept,
            meta: BTreeMap::new(),
            size: None,
            color: None,
            image: None,
            slice: None,
            mesh: None,
            effects: Vec::new(),
            radius: 0.0,
            border: None,
            clip: None,
            backdrop: None,
            shader: None,
            perspective: None,
            uniforms: BTreeMap::new(),
            forward: false,
            snapshot: false,
            claim: None,
            text: None,
            family: None,
            font_size: None,
            max_width: None,
            line_height: None,
            weight: None,
            style: None,
            letter_spacing: None,
            features: BTreeMap::new(),
            order: Order::Normal,
        }
    }
}

/// A partial update of [`Props`]: every field that is set replaces the old
/// value.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct PropsUpdate {
    /// Relative to the parent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transform: Option<Transform>,
    /// From 0 to 1, multiplied with the opacity of the parent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f64>,
    /// An invisible node hides its descendants.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visible: Option<bool>,
    /// Pointer input behavior.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<InputMode>,
    /// Keys to set; an empty value removes the key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<BTreeMap<String, String>>,
    /// Width and height of a rect, an image or a shader node. An image
    /// without a size has the size of its file. For a group, the area that
    /// a layer shows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<[f64; 2]>,
    /// RGBA color of a rect, each from 0 to 1. A shader node shows its
    /// color, its radius and its border once the watchdog took its shader.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<[f64; 4]>,
    /// The absolute path of the PNG file of an image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// The insets of an image that keep their size when the image
    /// stretches, in pixels of the file: left, top, right, bottom. The
    /// edges between them stretch in one direction, the center in both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slice: Option<[f64; 4]>,
    /// A grid that deforms the node and its descendants. A mesh without
    /// points removes the mesh.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mesh: Option<Mesh>,
    /// Shaders that change how the node and its descendants look. An empty
    /// list removes the effects.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effects: Option<Vec<ShaderEffect>>,
    /// The radius of the corners of a rect, in logical pixels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radius: Option<f64>,
    /// A line along the inner edge of a rect. `null` removes the border.
    #[serde(
        default,
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub border: Option<Option<Border>>,
    /// Shows the node and its descendants only inside its size. `null`
    /// removes the clip.
    #[serde(
        default,
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub clip: Option<Option<Clip>>,
    /// The blurred frame behind a rect, under its fill. `null` removes
    /// it, so the field has three states: keep, remove and set.
    #[serde(
        default,
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub backdrop: Option<Option<Backdrop>>,
    /// The absolute path of the fragment shader of a shader node.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shader: Option<String>,
    /// The distance of the eye in front of the centre of a group with a
    /// size, from 1 to 10^6 logical pixels: the group becomes a 3D context.
    /// A missing field keeps it, `null` removes it.
    #[serde(
        default,
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub perspective: Option<Option<f64>>,
    /// The uniforms of the shader of a shader node. Replaces all uniforms.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uniforms: Option<BTreeMap<String, Uniform>>,
    /// Whether a shader node passes the pointer into the virtual output
    /// that it reads with `{"output": NAME}`: the pointer is then at the
    /// point of the output that the node shows under it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forward: Option<bool>,
    /// Whether a shader node keeps the node textures that it first drew,
    /// a snapshot of the nodes that its uniforms read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<bool>,
    /// The scene area of the owner as a window manager: x, y, width and
    /// height in scene coordinates. A new toplevel can go to the owner
    /// (D55). `null` removes the claim.
    #[serde(
        default,
        deserialize_with = "nullable",
        skip_serializing_if = "Option::is_none"
    )]
    pub claim: Option<Option<[f64; 4]>>,
    /// The UTF-8 text of a text node.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The font family of a text node; without it the core picks a font.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
    /// The font size of a text node in logical pixels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_size: Option<f64>,
    /// The width at which a text node wraps lines; it only wraps.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_width: Option<f64>,
    /// The line height of a text node, as a multiple of its font size.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_height: Option<f64>,
    /// The font weight of a text node, from 1 to 1000.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight: Option<u16>,
    /// The font style of a text node.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<FontStyle>,
    /// Extra space after each character of a text node, in em.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub letter_spacing: Option<f64>,
    /// OpenType features of a text node by tag; replaces all features.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub features: Option<BTreeMap<String, u32>>,
    /// The order of a group under the root (D89); `lock` belongs to the
    /// core.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<Order>,
}

impl PropsUpdate {
    /// Puts a node at a place of its parent, in logical pixels, and changes
    /// nothing else.
    #[must_use]
    pub fn at(place: [impl Into<f64>; 2]) -> Self {
        let [x, y] = place.map(Into::into);
        Self {
            transform: Some(Transform::translate(x, y, 0.0)),
            ..Self::default()
        }
    }
}

/// The longest key or value of the meta data of a node, in bytes.
pub const MAX_META_VALUE: usize = 1024;

/// The words that a node shows as its meta data `text`, for readers of the
/// scene. Longer words end in `…` at the limit, since the core refuses the
/// whole call with a longer value.
#[must_use]
pub fn text_meta(words: impl Into<String>) -> BTreeMap<String, String> {
    const MORE: char = '\u{2026}';
    let mut words = words.into();
    if words.len() > MAX_META_VALUE {
        let mut end = MAX_META_VALUE - MORE.len_utf8();
        while !words.is_char_boundary(end) {
            end -= 1;
        }
        words.truncate(end);
        words.push(MORE);
    }
    [("text".to_owned(), words)].into()
}

/// Sets the keys of an update of `meta`; an empty value removes its key.
pub(crate) fn apply_meta(meta: &mut BTreeMap<String, String>, update: &BTreeMap<String, String>) {
    for (k, v) in update {
        if v.is_empty() {
            meta.remove(k);
        } else {
            meta.insert(k.clone(), v.clone());
        }
    }
}

impl Props {
    /// Applies an update.
    pub fn apply(&mut self, update: &PropsUpdate) {
        if let Some(t) = update.transform {
            self.transform = t;
        }
        if let Some(o) = update.opacity {
            self.opacity = o.clamp(0.0, 1.0);
        }
        if let Some(v) = update.visible {
            self.visible = v;
        }
        if let Some(i) = update.input {
            self.input = i;
        }
        if let Some(meta) = &update.meta {
            apply_meta(&mut self.meta, meta);
        }
        if let Some(claim) = update.claim {
            self.claim = claim;
        }
        if let Some(order) = update.order {
            self.order = order;
        }
        self.apply_drawing(update);
        self.apply_text(update);
    }

    /// Applies the properties of a text node.
    fn apply_text(&mut self, update: &PropsUpdate) {
        if update.text.is_some() {
            self.text.clone_from(&update.text);
        }
        if update.family.is_some() {
            self.family.clone_from(&update.family);
        }
        if update.font_size.is_some() {
            self.font_size = update.font_size;
        }
        if update.max_width.is_some() {
            self.max_width = update.max_width;
        }
        if update.line_height.is_some() {
            self.line_height = update.line_height;
        }
        if update.weight.is_some() {
            self.weight = update.weight;
        }
        if update.style.is_some() {
            self.style = update.style;
        }
        if update.letter_spacing.is_some() {
            self.letter_spacing = update.letter_spacing;
        }
        if let Some(features) = &update.features {
            self.features.clone_from(features);
        }
    }

    /// Applies the properties of rects and images.
    fn apply_drawing(&mut self, update: &PropsUpdate) {
        if update.size.is_some() {
            self.size = update.size;
        }
        if update.color.is_some() {
            self.color = update.color;
        }
        if update.image.is_some() {
            self.image.clone_from(&update.image);
        }
        if update.slice.is_some() {
            self.slice = update.slice;
        }
        if let Some(mesh) = &update.mesh {
            self.mesh = (!mesh.points.is_empty()).then(|| mesh.clone());
        }
        if let Some(effects) = &update.effects {
            self.effects.clone_from(effects);
        }
        self.apply_shapes(update);
    }

    /// Applies the corners, the border, the clip, the backdrop and the
    /// shader.
    fn apply_shapes(&mut self, update: &PropsUpdate) {
        if let Some(radius) = update.radius {
            self.radius = radius;
        }
        if let Some(border) = update.border {
            self.border = border;
        }
        if let Some(clip) = update.clip {
            self.clip = clip;
        }
        if let Some(backdrop) = update.backdrop {
            self.backdrop = backdrop;
        }
        if update.shader.is_some() {
            self.shader.clone_from(&update.shader);
        }
        if let Some(perspective) = update.perspective {
            self.perspective = perspective;
        }
        if let Some(uniforms) = &update.uniforms {
            self.uniforms.clone_from(uniforms);
        }
        if let Some(forward) = update.forward {
            self.forward = forward;
        }
        if let Some(snapshot) = update.snapshot {
            self.snapshot = snapshot;
        }
    }
}
