//! Turns the scene into render elements, and finds the surface under a
//! point.

use std::{
    collections::{HashMap, HashSet},
    time::Duration,
};

use crate::{
    backdrop::{BackdropElement, Backdrops},
    images::{self, CellElement, Images, Placement},
    layers,
    lock::Lock,
    mesh::{self, Layers, MeshElement, MeshRenderer, Placing},
    output::{Spot, default_camera, output_area, scene_rect},
    space,
    state::State,
    text::{self, Texts},
};
use chora_scene::{InputMode, Node, NodeKind, Placed, ROOT, Resting, Scene, Transform, overlay_id};

use smithay::{
    backend::allocator::Fourcc,
    backend::renderer::{
        ImportMem,
        element::{
            Id, Kind,
            memory::MemoryRenderBufferRenderElement,
            solid::{SolidColorBuffer, SolidColorRenderElement},
            surface::{WaylandSurfaceRenderElement, render_elements_from_surface_tree},
            utils::RescaleRenderElement,
        },
        gles::{GlesRenderer, GlesTexture},
    },
    desktop::{
        PopupManager, Window, WindowSurfaceType, layer_map_for_output,
        space::SpaceElement,
        utils::{
            OutputPresentationFeedback, send_frames_surface_tree,
            take_presentation_feedback_surface_tree,
        },
    },
    input::pointer::CursorImageStatus,
    output::Output,
    reexports::{
        wayland_protocols::wp::presentation_time::server::wp_presentation_feedback,
        wayland_server::protocol::wl_surface::WlSurface,
    },
    render_elements,
    utils::{Logical, Physical, Point, Rectangle, Scale},
    wayland::{compositor::SurfaceData, shell::xdg::ToplevelSurface},
};

mod apart;
mod picking;
mod reserve;
mod textures;

pub use apart::{apart, tracked_size};
pub use picking::{Under, left_out, local_in, node_hit, node_under, surface_under, window_place};
pub(crate) use picking::{plane_point, project_point};
use textures::{node_texture, texture_scale};

render_elements! {
    pub SceneElement<R> where R: MeshRenderer;
    Surface = WaylandSurfaceRenderElement<R>,
    Scaled = RescaleRenderElement<WaylandSurfaceRenderElement<R>>,
    Solid = SolidColorRenderElement,
    Cursor = MemoryRenderBufferRenderElement<R>,
    Image = CellElement<R>,
    Mesh = MeshElement,
    Text = RescaleRenderElement<MemoryRenderBufferRenderElement<R>>,
    Backdrop = BackdropElement,
}

/// The kind of a [`SceneElement`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    Surface,
    Scaled,
    Solid,
    Cursor,
    Image,
    Mesh,
    Text,
    Backdrop,
}

impl<R: MeshRenderer> SceneElement<R> {
    /// The kind of the element.
    pub fn variant(&self) -> Variant {
        match self {
            Self::Surface(_) => Variant::Surface,
            Self::Scaled(_) => Variant::Scaled,
            Self::Solid(_) => Variant::Solid,
            Self::Cursor(_) => Variant::Cursor,
            Self::Image(_) => Variant::Image,
            Self::Mesh(_) => Variant::Mesh,
            Self::Text(_) => Variant::Text,
            Self::Backdrop(_) => Variant::Backdrop,
            Self::_GenericCatcher((_, never)) => match *never {},
        }
    }
}

/// One counter per [`Variant`]; a new variant fails to compile in `slot`.
#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct ElementCounts {
    surface: u64,
    scaled: u64,
    solid: u64,
    cursor: u64,
    image: u64,
    mesh: u64,
    text: u64,
    backdrop: u64,
}

impl ElementCounts {
    fn slot(&mut self, variant: Variant) -> &mut u64 {
        match variant {
            Variant::Surface => &mut self.surface,
            Variant::Scaled => &mut self.scaled,
            Variant::Solid => &mut self.solid,
            Variant::Cursor => &mut self.cursor,
            Variant::Image => &mut self.image,
            Variant::Mesh => &mut self.mesh,
            Variant::Text => &mut self.text,
            Variant::Backdrop => &mut self.backdrop,
        }
    }
}

/// What rendering did since the start of the core, for the tests that
/// guard the cost of a scene. The counters only grow.
#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct RenderStats {
    /// The elements that [`output_elements`] returned, by variant.
    pub elements: ElementCounts,
    /// The node contents that rendered into a texture of their own.
    pub textures_rendered: u64,
    /// The shader passes over such textures: shapes, shaders and effects.
    pub passes: u64,
    /// The counters by output, for `render.stats`.
    pub by_output: HashMap<String, OutputStats>,
    /// The frames that a backend rendered.
    pub frames: u64,
    /// The frames of those that had damage.
    pub damaged_frames: u64,
    /// The nodes that drew as planes: nodes whose transform is not a 2D
    /// translation with a positive scale.
    pub planes: u64,
    /// The pieces of planes that a split or the near clip of a 3D context
    /// left, drawn on their own.
    pub splits: u64,
    /// The textures that the layers allocated on the GPU.
    pub textures_allocated: u64,
    /// The drawing orders of 3D contexts that the splitter computed; a
    /// frame and a hit test of an unchanged context reuse one.
    pub orders: std::cell::Cell<u64>,
}

/// What rendering did for one output since it came.
#[derive(Default, Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct OutputStats {
    /// The frames that rendered.
    pub frames: u64,
    /// The frames of those that had damage.
    pub damaged_frames: u64,
    /// The offscreen renders of its frames: node contents and shader
    /// passes. A capture does not count.
    pub passes: u64,
}

impl RenderStats {
    /// Counts the render of a frame of an output.
    pub fn frame(&mut self, output: &str, damaged: bool) {
        self.frames += 1;
        self.damaged_frames += u64::from(damaged);
        let of = self.by_output.entry(output.to_owned()).or_default();
        of.frames += 1;
        of.damaged_frames += u64::from(damaged);
    }

    /// The offscreen renders: node contents and shader passes.
    pub fn offscreen(&self) -> u64 {
        self.textures_rendered + self.passes
    }

    fn count<R: MeshRenderer>(&mut self, elements: &[SceneElement<R>]) {
        for element in elements {
            *self.elements.slot(element.variant()) += 1;
        }
    }
}

#[cfg(test)]
impl RenderStats {
    /// How many elements of a variant [`output_elements`] returned.
    pub fn elements_of(&mut self, variant: Variant) -> u64 {
        *self.elements.slot(variant)
    }
}

/// What the scene draws besides surfaces: a color buffer per rect node,
/// the images, the ids of the image cells of each image node, and the
/// textures of the layers.
#[derive(Default)]
pub struct Assets {
    pub rects: HashMap<String, SolidColorBuffer>,
    pub images: Images,
    /// The layouts and rasters of the text nodes.
    pub texts: Texts,
    /// The version of the image and the ids of the cells by node.
    pub cells: HashMap<String, (Option<Id>, Vec<Id>)>,
    pub layers: Layers,
    /// The blurs of the backdrops of rects.
    pub backdrops: Backdrops,
    /// The drawing orders of the 3D contexts, which the draw and the hit
    /// test share.
    pub orders: space::Orders,
    /// Errors of effect shaders since the last report.
    pub effect_errors: Vec<String>,
    /// The time of each shader file that compiled in a check.
    pub checked_effects: HashMap<String, Option<std::time::SystemTime>>,
    /// The nodes that the layer budget left out of the last frame of each
    /// output, as `layers.dropped` told them.
    pub left_out: HashMap<String, Vec<String>>,
    /// The nodes that the last render of each output left out, before the
    /// frame shows.
    pub frame_left_out: HashMap<String, Vec<String>>,
    /// Those of `frame_left_out` that draw nothing, for the input.
    pub frame_dark: HashMap<String, Vec<String>>,
    /// What rendering counted since the start of the core.
    pub stats: RenderStats,
    /// The virtual outputs, which render into textures.
    pub virtuals: Vec<crate::offscreen::Virtual>,
    /// The virtual outputs that rendered since the last frame callbacks,
    /// and whether they had damage.
    pub rendered_virtuals: Vec<(Output, bool)>,
    /// One transparent pixel, for a shader node whose output is gone.
    blank: Option<GlesTexture>,
}

impl Assets {
    /// Drops what lives in a GL context, for a new renderer: all of it
    /// draws again with the next frame. The buffers of the clients, the
    /// images and the texts stay, and a renderer imports them on use.
    pub fn renew(&mut self) {
        self.layers.renew();
        self.backdrops = Backdrops::default();
        self.blank = None;
        for output in &mut self.virtuals {
            output.renew();
        }
    }

    /// The transparent pixel.
    fn blank(&mut self, gles: &mut GlesRenderer) -> Option<GlesTexture> {
        if self.blank.is_none() {
            let pixel = gles.import_memory(&[0; 4], Fourcc::Abgr8888, (1, 1).into(), false);
            self.blank = pixel.ok();
        }
        self.blank.clone()
    }
}

/// How an output shows the scene: its camera, its scale factor and its size.
pub struct View {
    /// The transform from scene coordinates to logical output coordinates.
    pub camera: Transform,
    /// Physical pixels per logical pixel.
    pub scale: f64,
    /// The size of the target in physical pixels.
    pub size: smithay::utils::Size<i32, smithay::utils::Physical>,
    /// The least w of a point of a layer that shows: the GPU cuts at 0, a
    /// 3D context cuts its planes at [`space::NEAR_W`].
    pub near: f64,
    /// Whether planes step the scale of their textures with their size on
    /// screen; a capture renders them at the full scale.
    pub stepped: bool,
    /// Whether the popups of the windows show in front of the clip that
    /// the view is the content of, and not in the view.
    pub freed: bool,
}

impl View {
    /// The view of an output.
    pub fn of(state: &State, output: &Output) -> Self {
        Self::in_scene(&state.scene, output)
    }

    /// The view of an output with its camera in a scene.
    pub fn in_scene(scene: &Scene, output: &Output) -> Self {
        let camera = scene.current_camera(&output.name());
        Self {
            camera: camera.unwrap_or_else(|| default_camera(output)),
            scale: output.current_scale().fractional_scale(),
            size: physical_size(output),
            near: mesh::NEAR,
            stepped: true,
            freed: false,
        }
    }
}

/// The size of an output in physical pixels, after its transform.
pub fn physical_size(output: &Output) -> smithay::utils::Size<i32, smithay::utils::Physical> {
    let scale = output.current_scale().fractional_scale();
    output_area(output)
        .size
        .to_f64()
        .to_physical(scale)
        .to_i32_ceil()
}

/// The parts of the state that rendering reads. A struct of borrows, so
/// that a backend can borrow its own state at the same time.
pub struct Parts<'a> {
    pub scene: &'a Scene,
    pub windows: &'a HashMap<String, Window>,
    pub assets: &'a mut Assets,
    pub lock: Option<&'a Lock>,
    /// How deep inside node textures the rendering is; 0 at the top.
    pub depth: u8,
    /// The scale of the group of the last text.
    resting: Resting,
}

impl<'a> Parts<'a> {
    /// The parts for one frame.
    pub fn new(
        scene: &'a Scene,
        windows: &'a HashMap<String, Window>,
        assets: &'a mut Assets,
        lock: Option<&'a Lock>,
    ) -> Self {
        Self {
            scene,
            windows,
            assets,
            lock,
            depth: 0,
            resting: Resting::default(),
        }
    }
}

/// The render elements of one output without a cursor, as
/// [`screen_elements`] gives them.
pub fn output_elements<R>(
    parts: &mut Parts<'_>,
    renderer: &mut R,
    output: &Output,
    view: &View,
) -> Vec<SceneElement<R>>
where
    R: MeshRenderer,
{
    screen_elements(parts, renderer, output, view, Vec::new())
}

/// The render elements of a screen, front first: the injection mark,
/// the elements of the `cursor`, the layer surfaces above the scene, the
/// overlay, the scene, and the layer surfaces below it. No cursor and no
/// node of a client covers the mark (D23). A locked session shows only
/// the cursor and the lock surface.
///
/// The overlay of the output, above the scene and without its camera
/// (D43).
///
/// The layers that this frame of the output leaves out, for
/// `layers.dropped` once the frame shows.
pub fn screen_elements<R>(
    parts: &mut Parts<'_>,
    renderer: &mut R,
    output: &Output,
    view: &View,
    cursor: Vec<SceneElement<R>>,
) -> Vec<SceneElement<R>>
where
    R: MeshRenderer,
{
    if let Some(lock) = parts.lock {
        let surface = lock.surface(output);
        let elements = surface.map_or_else(Vec::new, |surface| {
            tree_elements(renderer, surface, Point::default(), view.scale)
        });
        parts.assets.stats.count(&elements);
        return cursor.into_iter().chain(elements).collect();
    }
    crate::offscreen::render_virtuals(parts, renderer.gles(), output);
    let passes_before = parts.assets.stats.offscreen();
    prune_assets(parts);
    begin_view(parts.assets, output, view);
    let scene = parts.scene;
    let screen = View {
        camera: Transform::IDENTITY,
        scale: view.scale,
        size: view.size,
        near: mesh::NEAR,
        stepped: true,
        freed: false,
    };
    let (mark, overlay): (Vec<_>, Vec<_>) = scene
        .overlay_layer_list(&output.name())
        .into_iter()
        .partition(|placed| placed.node.id == chora_scene::INJECTION);
    let mut out = elements(parts, renderer, &mark, &screen);
    let marks = out.len();
    for part in [layers::FRONT, layers::POPUPS] {
        out.extend(layer_elements(renderer, output, part, view.scale));
    }
    let list = scene.layer_list(chora_scene::ROOT);
    let lists = [(&overlay[..], &screen), (&list[..], view)];
    out.extend(fitted_elements(parts, renderer, output, lists));
    out.extend(layer_elements(renderer, output, layers::BACK, view.scale));
    settle_backdrops(parts.assets, &mut out, view.scale);
    let assets = &mut *parts.assets;
    assets
        .frame_left_out
        .insert(output.name(), assets.layers.left_out.clone());
    assets
        .frame_dark
        .insert(output.name(), assets.layers.dark.clone());
    assets.stats.count(&out);
    if view.stepped {
        let passes = assets.stats.offscreen() - passes_before;
        assets
            .stats
            .by_output
            .entry(output.name())
            .or_default()
            .passes += passes;
    }
    out.splice(marks..marks, cursor);
    out
}

/// The render elements of the lists of a screen, front first, each with
/// its view. Where layers do not fit into the budget, the elements come
/// again with the budget of the layers with content reserved, which takes
/// a walk of its own; a view that was short starts with it.
fn fitted_elements<R: MeshRenderer>(
    parts: &mut Parts<'_>,
    renderer: &mut R,
    output: &Output,
    lists: [(&[Placed<'_>], &View); 2],
) -> Vec<SceneElement<R>> {
    let mut out = Vec::new();
    if !parts.assets.layers.was_short() {
        for (list, view) in lists {
            out.extend(elements(parts, renderer, list, view));
        }
        if parts.assets.layers.left_out.is_empty() {
            return out;
        }
        out.clear();
        begin_view(parts.assets, output, lists[1].1);
    }
    let max = parts.assets.layers.max_side(renderer.gles());
    let content = lists.map(|(list, view)| reserve::content_pixels(parts, list, view, max));
    parts.assets.layers.reserve(content.iter().sum());
    for (list, view) in lists {
        out.extend(elements(parts, renderer, list, view));
    }
    parts.assets.layers.note_short();
    out
}

/// Names the view that renders next, the output or a capture of it, to
/// the layers and the backdrops.
fn begin_view(assets: &mut Assets, output: &Output, view: &View) {
    let shown = if view.stepped {
        ""
    } else {
        crate::backdrop::CAPTURE
    };
    let name = format!("{}{shown}", output.name());
    assets.backdrops.begin(&name);
    assets.layers.set_view(name);
    assets.layers.new_budget(view.size);
}

/// Settles the backdrops of a list of elements, front first. The draws
/// count their passes apart, so that `render.stats` does not tell when
/// the frame behind a backdrop changed.
fn settle_backdrops<R: MeshRenderer>(
    assets: &mut Assets,
    list: &mut [SceneElement<R>],
    scale: f64,
) {
    assets
        .backdrops
        .settle(list, backdrop_of, Scale::from(scale));
}

fn backdrop_of<R: MeshRenderer>(element: &mut SceneElement<R>) -> Option<&mut BackdropElement> {
    match element {
        SceneElement::Backdrop(backdrop) => Some(backdrop),
        _ => None,
    }
}

/// The elements of a surface and its subsurfaces at a place of an output.
fn tree_elements<R: MeshRenderer>(
    renderer: &mut R,
    surface: &WlSurface,
    at: Point<i32, Logical>,
    scale: f64,
) -> Vec<SceneElement<R>> {
    let at = at.to_f64().to_physical(scale).to_i32_round::<i32>();
    let kind = Kind::Unspecified;
    render_elements_from_surface_tree(renderer, surface, at, scale, 1.0, kind)
}

/// The elements of one part of the layer surfaces of an output, front
/// first.
fn layer_elements<R>(
    renderer: &mut R,
    output: &Output,
    (layers, kind): layers::Part,
    scale: f64,
) -> Vec<SceneElement<R>>
where
    R: MeshRenderer,
{
    let map = layer_map_for_output(output);
    let mut out = Vec::new();
    for layer in layers {
        for surface in map.layers_on(layer).rev() {
            let Some(geo) = map.layer_geometry(surface) else {
                continue;
            };
            let body = surface.wl_surface();
            let mut parts = Vec::new();
            if kind.contains(WindowSurfaceType::POPUP) {
                let popups = PopupManager::popups_for_surface(body);
                parts.extend(popups.map(|(popup, offset)| {
                    let at = offset - popup.geometry().loc;
                    (popup.wl_surface().clone(), at)
                }));
            }
            if kind.contains(WindowSurfaceType::TOPLEVEL) {
                parts.push((body.clone(), Point::default()));
            }
            for (part, at) in parts {
                out.extend(tree_elements(renderer, &part, geo.loc + at, scale));
            }
        }
    }
    out
}

/// The render elements of nodes of a layer list, front first. A layer in
/// the list renders into a texture and shows through its mesh.
fn elements<R: MeshRenderer>(
    parts: &mut Parts<'_>,
    renderer: &mut R,
    list: &[Placed<'_>],
    view: &View,
) -> Vec<SceneElement<R>> {
    let mut out = Vec::new();
    for placed in list.iter().rev() {
        out.extend(entry_elements(parts, renderer, placed, view));
    }
    out
}

/// The render elements of one entry of a layer list, front first.
fn entry_elements<R: MeshRenderer>(
    parts: &mut Parts<'_>,
    renderer: &mut R,
    placed: &Placed<'_>,
    view: &View,
) -> Vec<SceneElement<R>> {
    let mut out = if placed.node.is_layer() {
        let element = layer(parts, renderer, placed, view);
        let mut out = freed_popups(parts, renderer, placed, view);
        out.extend(element);
        out
    } else if placed.node.is_context() && view.camera.then(&placed.transform).is_plain() {
        context_elements(parts, renderer, placed, view)
    } else if let Some(size) = plane_size(parts, placed, view) {
        plane(parts, renderer, placed, size, view)
            .into_iter()
            .collect()
    } else {
        node_elements(parts, renderer, placed, view)
    };
    if placed.node.props.backdrop.is_some() {
        let transform = view.camera.then(&placed.transform);
        let at = Placing {
            transform: &transform,
            scale: view.scale,
            near: view.near,
        };
        let shape = mesh::shape(placed.node, &at);
        out.extend(backdrop(parts, placed, (shape, 0), view));
    }
    out
}

/// Whether any window has a popup. Without one no list of the windows in
/// a clip is needed, which costs a walk through everything in the clip.
fn any_popup(windows: &HashMap<String, Window>) -> bool {
    windows.values().any(|window| {
        let body = window.toplevel().map(ToplevelSurface::wl_surface);
        body.is_some_and(|body| PopupManager::popups_for_surface(body).next().is_some())
    })
}

/// The popups of the windows in a group that only clips, front first: they
/// show in front of the group, outside its clip. A view whose own popups
/// show in front of it gives none, and a window that the budget left out.
fn freed_popups<R: MeshRenderer>(
    parts: &mut Parts<'_>,
    renderer: &mut R,
    group: &Placed<'_>,
    view: &View,
) -> Vec<SceneElement<R>> {
    if view.freed || !any_popup(parts.windows) {
        return Vec::new();
    }
    let (scene, dark) = (parts.scene, &parts.assets.layers.dark);
    let mut surfaces = scene.freed_surfaces(group);
    surfaces.retain(|p| !dark.iter().any(|out| scene.is_within(&p.node.id, out)));
    let popups = surfaces.iter().rev();
    popups
        .flat_map(|p| window_elements(parts.windows, renderer, p, view, WindowSurfaceType::POPUP))
        .collect()
}

/// The render elements of the popups and the surface of a window, front
/// first, as far as `kind` names them.
///
/// Smithay sizes a surface by the output scale only, so the node
/// scale applies afterwards, around the node position.
fn window_elements<R: MeshRenderer>(
    windows: &HashMap<String, Window>,
    renderer: &mut R,
    placed: &Placed<'_>,
    view: &View,
    kind: WindowSurfaceType,
) -> Vec<SceneElement<R>> {
    let transform = view.camera.then(&placed.transform);
    let window = windows.get(&placed.node.id);
    let Some(((offset, scale), window)) = location_and_scale(&transform).zip(window) else {
        return Vec::new();
    };
    let Some(body) = window.toplevel().map(ToplevelSurface::wl_surface) else {
        return Vec::new();
    };
    let offset = offset.upscale(view.scale);
    let origin = offset.to_physical_precise_round(1.0);
    let geometry = window.geometry().loc;
    let at: Point<i32, Physical> =
        (offset - geometry.to_f64().upscale(view.scale)).to_physical_precise_round(1.0);
    let alpha = alpha_of(placed);
    let mut trees = Vec::new();
    if kind.contains(WindowSurfaceType::POPUP) {
        trees.extend(
            PopupManager::popups_for_surface(body).map(|(popup, place)| {
                let place = geometry + place - popup.geometry().loc;
                let place = at + place.to_physical_precise_round(view.scale);
                (popup.wl_surface().clone(), place)
            }),
        );
    }
    if kind.contains(WindowSurfaceType::TOPLEVEL) {
        trees.push((body.clone(), at));
    }
    let elements = trees.into_iter().flat_map(|(surface, at)| {
        let kind = Kind::Unspecified;
        render_elements_from_surface_tree(renderer, &surface, at, view.scale, alpha, kind)
    });
    elements
        .map(|e| SceneElement::Scaled(RescaleRenderElement::from_element(e, origin, scale)))
        .collect()
}

/// The element of the backdrop of a rect behind its shape, or a piece of
/// it. A node texture shows no backdrop, so that no shader reads what
/// lies behind a node.
fn backdrop<R: MeshRenderer>(
    parts: &mut Parts<'_>,
    placed: &Placed<'_>,
    (shape, piece): (Option<mesh::Shape>, usize),
    view: &View,
) -> Option<SceneElement<R>> {
    let shape = shape.filter(|s| s.bounds.overlaps(Rectangle::from_size(view.size)))?;
    if parts.depth > 0 || placed.opacity <= 0.0 {
        return None;
    }
    let size = (shape.bounds.size.w, shape.bounds.size.h).into();
    if !parts.assets.layers.afford(size, 2) {
        return None;
    }
    let alpha = alpha_of(placed);
    let assets = &mut *parts.assets;
    let element = assets.backdrops.element(
        assets.layers.view(),
        (placed.node, piece),
        shape,
        (alpha, view.scale),
    )?;
    Some(SceneElement::Backdrop(element))
}

/// The render elements of the planes of a 3D context, front first: sorted,
/// split and clipped at the near plane (D75). A whole plane draws as it
/// would outside the context; a piece draws the texture of its plane
/// through its part of the quad, and the pieces of a plane share one
/// texture.
fn context_elements<R: MeshRenderer>(
    parts: &mut Parts<'_>,
    renderer: &mut R,
    context: &Placed<'_>,
    view: &View,
) -> Vec<SceneElement<R>> {
    let scene = parts.scene;
    let list = scene.context_list(context);
    let pieces = {
        let (windows, assets) = (parts.windows, &*parts.assets);
        let computed = &assets.stats.orders;
        assets
            .orders
            .get(computed, context, &list, |p| flat(windows, assets, p))
    };
    let view = &View {
        near: space::NEAR_W,
        freed: false,
        ..*view
    };
    let mut textures = HashMap::new();
    let mut out = Vec::new();
    for (index, piece) in pieces.iter().enumerate().rev() {
        let entry = &list[piece.plane];
        let size = content_size(parts.windows, parts.assets, entry.node);
        let viewed = viewed(context, entry, size);
        let entry = Placed {
            node: viewed.as_ref().unwrap_or(entry.node),
            ..entry.clone()
        };
        match (&piece.part, size) {
            (None, _) => out.extend(entry_elements(parts, renderer, &entry, view)),
            (Some(part), Some(size)) => {
                let at = (part, index + 1, size, &mut textures);
                out.extend(piece_element(parts, renderer, &entry, at, view));
                if entry.node.props.backdrop.is_some() {
                    let transform = view.camera.then(&entry.transform);
                    let shape = mesh::piece_shape(&part.corners, size, &transform, view.scale);
                    out.extend(backdrop(parts, &entry, (shape, index + 1), view));
                }
            }
            (Some(_), None) => {}
        }
    }
    out
}

/// What the order of a context needs of an entry of its list: the content
/// size of a node that draws, and whether it draws as one unit, as a mesh
/// does. A group draws only as a layer, a plane or a
/// context; otherwise its children draw on their own.
fn flat(
    windows: &HashMap<String, Window>,
    assets: &Assets,
    placed: &Placed<'_>,
) -> Option<space::Flat> {
    let node = placed.node;
    let draws = node.kind != NodeKind::Group
        || node.is_layer()
        || node.is_context()
        || !placed.transform.is_plain();
    draws.then_some(())?;
    Some(space::Flat {
        size: content_size(windows, assets, node)?,
        unit: node.props.mesh.is_some(),
    })
}

/// A copy of a node of a 3D context whose shader or effects get the
/// uniforms `depth` and `facing` of its plane; `None` for a node without
/// them.
fn viewed(context: &Placed<'_>, entry: &Placed<'_>, size: Option<[f64; 2]>) -> Option<Node> {
    let node = entry.node;
    if node.kind != NodeKind::Shader && node.props.effects.is_empty() {
        return None;
    }
    let (depth, facing) = space::view(context, entry, size?)?;
    let mut node = node.clone();
    let set = |uniforms: &mut std::collections::BTreeMap<String, chora_scene::Uniform>| {
        uniforms.insert("depth".into(), chora_scene::Uniform::Float(depth));
        uniforms.insert("facing".into(), chora_scene::Uniform::Float(facing));
    };
    if node.kind == NodeKind::Shader {
        set(&mut node.props.uniforms);
    }
    for effect in &mut node.props.effects {
        set(&mut effect.uniforms);
    }
    Some(node)
}

/// A piece of a plane of a context as [`piece_element`] draws it: its
/// part, its number in the context, the content size of its plane and the
/// textures of the planes of the context in this frame.
type Piece<'a> = (
    &'a space::Part,
    usize,
    [f64; 2],
    &'a mut HashMap<String, Option<(GlesTexture, u64)>>,
);

/// The element of a piece of a plane of a context: the texture of the
/// plane, rendered once per frame for all its pieces, through the part of
/// the quad that the piece covers.
fn piece_element<R: MeshRenderer>(
    parts: &mut Parts<'_>,
    renderer: &mut R,
    placed: &Placed<'_>,
    (part, piece, size, textures): Piece<'_>,
    view: &View,
) -> Option<SceneElement<R>> {
    let mut node = placed.node.clone();
    node.props.size = Some(size);
    let transform = view.camera.then(&placed.transform);
    let shape = mesh::piece_shape(&part.corners, size, &transform, view.scale)?;
    if !shape.bounds.overlaps(Rectangle::from_size(view.size)) {
        return None;
    }
    let drawn = if let Some(drawn) = textures.get(&node.id) {
        drawn.clone()
    } else {
        let scale = texture_scale(&mut parts.assets.layers, &node, &transform, view);
        let drawn = node_texture(parts, renderer.gles(), &node, (scale, false));
        textures.insert(node.id.clone(), drawn.clone());
        drawn
    }?;
    parts.assets.stats.splits += 1;
    let alpha = alpha_of(placed);
    let element = MeshElement::piece(
        &mut parts.assets.layers,
        (&node, piece),
        drawn,
        shape,
        alpha,
    );
    Some(SceneElement::Mesh(element))
}

/// The size of a node that is a plane without being a layer: a node with
/// a content size whose transform below its layer is not a 2D translation
/// with a positive scale. The content size is the size, the window
/// geometry of a surface, the file of an image or the layout of a text.
fn plane_size(parts: &Parts<'_>, placed: &Placed<'_>, view: &View) -> Option<[f64; 2]> {
    if view.camera.then(&placed.transform).is_plain() {
        return None;
    }
    content_size(parts.windows, parts.assets, placed.node)
}

/// The size of the content of a node that draws or takes input as a
/// plane: its size, the window geometry of a surface, the file of an
/// image without a size, the layout of a text. `None` when it has none.
pub(crate) fn content_size(
    windows: &HashMap<String, Window>,
    assets: &Assets,
    node: &Node,
) -> Option<[f64; 2]> {
    let props = &node.props;
    let size = match node.kind {
        NodeKind::Surface => {
            let size = windows.get(&node.id)?.geometry().size;
            [f64::from(size.w), f64::from(size.h)]
        }
        NodeKind::Text => assets.texts.size(node)?,
        NodeKind::Image => props.size.or_else(|| {
            let image = assets.images.get(props.image.as_deref()?)?;
            Some([f64::from(image.size[0]), f64::from(image.size[1])])
        })?,
        NodeKind::Rect | NodeKind::Shader | NodeKind::Group => props.size?,
    };
    (size[0] > 0.0 && size[1] > 0.0).then_some(size)
}

/// The element of a plane: its content renders into a texture of its
/// size, which draws through the homography of the plane.
fn plane<R: MeshRenderer>(
    parts: &mut Parts<'_>,
    renderer: &mut R,
    placed: &Placed<'_>,
    size: [f64; 2],
    view: &View,
) -> Option<SceneElement<R>> {
    let mut node = placed.node.clone();
    node.props.size = Some(size);
    let sized = Placed {
        node: &node,
        ..placed.clone()
    };
    let element = layer(parts, renderer, &sized, view)?;
    parts.assets.stats.planes += 1;
    Some(element)
}

/// The element of a layer node: renders the node and its descendants into
/// its texture and draws that with the transform of the node.
///
/// A layer outside of the output renders nothing, and one that is fully
/// transparent neither, except a snapshot, which keeps what it reads now.
fn layer<R: MeshRenderer>(
    parts: &mut Parts<'_>,
    renderer: &mut R,
    placed: &Placed<'_>,
    view: &View,
) -> Option<SceneElement<R>> {
    let node = placed.node;
    if reserve::is_unseen(placed) {
        return None;
    }
    let transform = view.camera.then(&placed.transform);
    let at = Placing {
        transform: &transform,
        scale: view.scale,
        near: view.near,
    };
    let shape = mesh::shape(node, &at)?;
    if !shape.bounds.overlaps(Rectangle::from_size(view.size)) {
        return None;
    }
    let scale = texture_scale(&mut parts.assets.layers, node, &transform, view);
    let drawn = node_texture(parts, renderer.gles(), node, (scale, placed.frees_popups()))?;
    let alpha = alpha_of(placed);
    let element = MeshElement::new(&mut parts.assets.layers, node, drawn, shape, alpha);
    Some(SceneElement::Mesh(element))
}

/// The opacity of a node as the elements take it.
#[expect(
    clippy::cast_possible_truncation,
    reason = "an opacity in 0..=1, narrowed to f32"
)]
fn alpha_of(placed: &Placed) -> f32 {
    placed.opacity as f32
}

/// The render elements of a node and its descendants, front first, in node
/// coordinates: the node shows without its own transform, opacity, mesh and
/// effects. Nested layers show through their meshes. `None` for a node
/// that is gone or hidden. The planes of a 3D context show sorted.
pub fn flat_elements<R: MeshRenderer>(
    parts: &mut Parts<'_>,
    renderer: &mut R,
    id: &str,
    view: &View,
) -> Option<Vec<SceneElement<R>>> {
    let scene = parts.scene;
    let list = scene.layer_list(id);
    let (first, rest) = list.split_first()?;
    let mut content = if first.node.is_context() {
        context_elements(parts, renderer, first, view)
    } else {
        elements(parts, renderer, rest, view)
    };
    content.extend(node_elements(parts, renderer, first, view));
    Some(content)
}

/// The render elements of a node with its descendants for a capture of the
/// node: as [`flat_elements`], but with the shape, the shader and the clip
/// of the node itself. Its mesh and its effects stay out, so that a
/// capture shows the content of a window.
///
/// A capture of a node has a pixel budget of its own, not the rest of
/// the last frame.
pub fn shown_elements<R: MeshRenderer>(
    parts: &mut Parts<'_>,
    renderer: &mut R,
    id: &str,
    view: &View,
) -> Option<Vec<SceneElement<R>>> {
    parts.assets.layers.new_budget(view.size);
    root_elements(parts, renderer, id, view)
}

/// The render elements of a node with its descendants as
/// [`shown_elements`] draws them, within the budget of the frame: a node
/// texture of a shader node shows its shader (dm-3, a face of the cube).
pub fn root_elements<R: MeshRenderer>(
    parts: &mut Parts<'_>,
    renderer: &mut R,
    id: &str,
    view: &View,
) -> Option<Vec<SceneElement<R>>> {
    let scene = parts.scene;
    let list = scene.layer_list(id);
    let first = list.first()?;
    let mut node = first.node.clone();
    node.props.mesh = None;
    node.props.effects.clear();
    if !node.is_layer() {
        return flat_elements(parts, renderer, id, view);
    }
    let placed = Placed {
        node: &node,
        ..first.clone()
    };
    Some(layer(parts, renderer, &placed, view).into_iter().collect())
}

/// The render elements of one node that is not a layer, front first. The
/// rects keep one buffer per rect node, so that damage tracking sees
/// unchanged rects as unchanged.
///
/// Physical pixels from here on.
///
/// A shader node draws as a layer; outside of one it shows
/// nothing. Without its shader it draws as a rect.
fn node_elements<R: MeshRenderer>(
    parts: &mut Parts<'_>,
    renderer: &mut R,
    placed: &Placed<'_>,
    view: &View,
) -> Vec<SceneElement<R>> {
    let transform = view.camera.then(&placed.transform);
    let Some((offset, (sx, sy))) = location_and_scale(&transform) else {
        return Vec::new();
    };
    let offset = offset.upscale(view.scale);
    let scale = (sx * view.scale, sy * view.scale);
    let alpha = alpha_of(placed);
    match placed.node.kind {
        NodeKind::Surface => {
            let kind = if view.freed {
                WindowSurfaceType::TOPLEVEL
            } else {
                WindowSurfaceType::ALL
            };
            window_elements(parts.windows, renderer, placed, view, kind)
        }
        NodeKind::Rect | NodeKind::Shader => {
            Vec::from_iter(rect(placed, &mut parts.assets.rects, offset, scale, alpha))
        }
        NodeKind::Image => {
            let at = Placement {
                origin: offset,
                scale: (sx, sy),
                output_scale: view.scale,
                alpha,
            };
            let Assets { images, cells, .. } = &mut *parts.assets;
            image(placed, images, cells, renderer, &at)
        }
        NodeKind::Group => Vec::new(),
        NodeKind::Text => text::element(
            &parts.assets.texts,
            renderer,
            placed.node,
            parts.scene.resting_scale(placed.node, &mut parts.resting),
            &Placement {
                origin: offset,
                scale: (sx, sy),
                output_scale: view.scale,
                alpha,
            },
        )
        .into_iter()
        .collect(),
    }
}

/// Drops the buffers of nodes that are gone or of another kind.
fn prune_assets(parts: &mut Parts<'_>) {
    let scene = parts.scene;
    let kind_is = |id: &str, kind| scene.node(id).is_some_and(|n| n.kind == kind);
    let assets = &mut *parts.assets;
    let draws_rect = |id: &str| scene.node(id).is_some_and(chora_scene::Node::draws_rect);
    assets.rects.retain(|id, _| draws_rect(id));
    assets.cells.retain(|id, _| kind_is(id, NodeKind::Image));
    assets.texts.retain(|id| kind_is(id, NodeKind::Text));
    assets.layers.retain(|id| scene.node(id).is_some());
    assets
        .backdrops
        .retain(|id| scene.node(id).is_some_and(|n| n.props.backdrop.is_some()));
    assets.orders.retain(|id| scene.node(id).is_some());
}

fn rect<R>(
    placed: &Placed<'_>,
    rects: &mut HashMap<String, SolidColorBuffer>,
    offset: Point<f64, Logical>,
    scale: (f64, f64),
    alpha: f32,
) -> Option<SceneElement<R>>
where
    R: MeshRenderer,
{
    let props = placed.node.draws_rect().then_some(&placed.node.props)?;
    let [width, height] = props.size?;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a rounded pixel size, and colour channels narrowed to f32"
    )]
    let (size, color) = (
        (width.round() as i32, height.round() as i32),
        premultiplied(props.color?).map(|c| c as f32),
    );
    let buffer = rects.entry(placed.node.id.clone()).or_default();
    buffer.update(size, color);
    Some(SceneElement::Solid(SolidColorRenderElement::from_buffer(
        buffer,
        offset.to_physical_precise_round(1.0),
        Scale::from(scale),
        alpha,
        Kind::Unspecified,
    )))
}

/// A color of the scene, which has straight alpha, as the renderer takes
/// it: with the red, green and blue multiplied by the alpha.
pub fn premultiplied([r, g, b, a]: [f64; 4]) -> [f64; 4] {
    [r * a, g * a, b * a, a]
}

/// The render elements of an image node, if its file is loaded.
fn image<R>(
    placed: &Placed<'_>,
    images: &Images,
    cells: &mut HashMap<String, (Option<Id>, Vec<Id>)>,
    renderer: &mut R,
    at: &Placement,
) -> Vec<SceneElement<R>>
where
    R: MeshRenderer,
{
    let props = &placed.node.props;
    let Some(image) = props.image.as_deref().and_then(|p| images.get(p)) else {
        return Vec::new();
    };
    let size = props
        .size
        .unwrap_or([f64::from(image.size[0]), f64::from(image.size[1])]);
    let parts = images::cells(image.size, size, props.slice);
    let (version, ids) = cells.entry(placed.node.id.clone()).or_default();
    if version.as_ref() != Some(&image.version) {
        *version = Some(image.version.clone());
        ids.clear();
    }
    images::elements(renderer, image, &parts, ids, at)
        .into_iter()
        .map(SceneElement::Image)
        .collect()
}

/// The translation and the scale of a 2D transform with a positive scale.
/// Other transforms come with the effects milestone.
pub(crate) fn location_and_scale(t: &Transform) -> Option<(Point<f64, Logical>, (f64, f64))> {
    let (sx, sy) = t.scale_2d().filter(|(sx, sy)| *sx > 0.0 && *sy > 0.0)?;
    Some((t.translation_2d().into(), (sx, sy)))
}

/// The size of a rect or an image node; an image without a size has the
/// size of its file.
pub(crate) fn node_size(state: &State, node: &Node) -> [f64; 2] {
    let props = &node.props;
    props.size.unwrap_or_else(|| {
        props
            .image
            .as_deref()
            .and_then(|p| state.assets.images.get(p))
            .map_or([0.0; 2], |i| [f64::from(i.size[0]), f64::from(i.size[1])])
    })
}

/// Sends frame callbacks for one output: every frame to the toplevels that
/// it shows, once per second to the others, so that hidden clients do not
/// draw for nothing. Taskbars learn the toplevels on the output too.
///
/// Smithay sends every frame to a surface whose primary output is
/// this one, and applies the throttle only to the others.
pub fn send_frames(state: &mut State, output: &Output) {
    let visible = shown_surfaces(state, output);
    let time = state.time.now().saturating_duration_since(state.start_time);
    for (id, window) in &state.windows {
        let on_output = visible.contains(id);
        if on_output {
            window.output_enter(output, Rectangle::from_size(window.bbox().size));
        } else {
            window.output_leave(output);
        }
        let primary = on_output.then(|| output.clone());
        window.send_frame(output, time, Some(Duration::from_secs(1)), |_, _| {
            primary.clone()
        });
    }
    for layer in layer_map_for_output(output).layers() {
        layer.send_frame(output, time, Some(Duration::ZERO), |_, _| {
            Some(output.clone())
        });
    }
    if let CursorImageStatus::Surface(surface) = &state.cursor_status {
        send_frames_surface_tree(surface, output, time, Some(Duration::ZERO), |_, _| {
            Some(output.clone())
        });
    }
    if let Some(surface) = state.lock.as_ref().and_then(|l| l.surface(output)) {
        send_frames_surface_tree(surface, output, time, Some(Duration::ZERO), |_, _| {
            Some(output.clone())
        });
    }
    state
        .foreign_toplevel_manager_state
        .set_shown(output, &visible);
    state.shown_windows.insert(output.name(), visible);
    state.tell_scales(output);
    crate::offscreen::present_virtuals(state);
}

/// The surface nodes that an output shows: those whose scene rectangle
/// overlaps the scene area of the output.
///
/// The overlay sits in output coordinates.
pub(crate) fn shown_surfaces(state: &State, output: &Output) -> HashSet<String> {
    let screen = Rectangle::from_size(output_area(output).size);
    let shown = scene_rect(&state.camera(output), screen);
    let overlay = state.scene.overlay_draw_list(&output.name());
    let draw_list = state.scene.draw_list();
    let placed = draw_list.iter().map(|p| (p, shown));
    placed
        .chain(overlay.iter().map(|p| (p, screen.to_f64())))
        .filter(|(p, _)| p.node.kind == NodeKind::Surface)
        .filter(|(p, within)| {
            let window = state.windows.get(&p.node.id);
            window.is_some_and(|w| within.overlaps(window_rect(w, &p.transform)))
        })
        .map(|(p, _)| p.node.id.clone())
        .collect()
}

/// Takes the presentation feedback of the surfaces that an output shows,
/// for a frame with damage. A locked output shows its lock surface only.
pub fn take_feedback(state: &State, output: &Output) -> OutputPresentationFeedback {
    let mut feedback = OutputPresentationFeedback::new(output);
    let primary = |_: &WlSurface, _: &SurfaceData| Some(output.clone());
    let flags = |_: &WlSurface, _: &SurfaceData| wp_presentation_feedback::Kind::empty();
    if let Some(lock) = &state.lock {
        if let Some(surface) = lock.surface(output) {
            take_presentation_feedback_surface_tree(surface, &mut feedback, primary, flags);
        }
        return feedback;
    }
    let visible = shown_surfaces(state, output);
    for (id, window) in &state.windows {
        if visible.contains(id) {
            window.take_presentation_feedback(&mut feedback, primary, flags);
        }
    }
    for layer in layer_map_for_output(output).layers() {
        layer.take_presentation_feedback(&mut feedback, primary, flags);
    }
    feedback
}

/// The scene rectangle of a window with its subsurfaces and popups. The
/// transform places its geometry origin and scales it; under a plane it is
/// the box of the projected corners of the geometry, which its texture
/// holds.
pub(crate) fn window_rect(window: &Window, transform: &Transform) -> Rectangle<f64, Logical> {
    let bbox = window.bbox().to_f64();
    let geo = window.geometry();
    if !transform.is_plain() {
        let size = [f64::from(geo.size.w), f64::from(geo.size.h)];
        return bounding_box(transform, size);
    }
    let geo = geo.loc.to_f64();
    let (x, y) = transform.translation_2d();
    let (sx, sy) = transform.scale_2d().unwrap_or((1.0, 1.0));
    Rectangle::new(
        (x + (bbox.loc.x - geo.x) * sx, y + (bbox.loc.y - geo.y) * sy).into(),
        (bbox.size.w * sx, bbox.size.h * sy).into(),
    )
}

/// The smallest axis-aligned rectangle that holds the box from `(0, 0)` to
/// `(w, h)` after the transform.
pub(crate) fn bounding_box(transform: &Transform, size: [f64; 2]) -> Rectangle<f64, Logical> {
    bounding_box_from(transform, size, mesh::NEAR)
}

/// As [`bounding_box`], with the box clipped at `w = near`.
pub(crate) fn bounding_box_from(
    transform: &Transform,
    [w, h]: [f64; 2],
    near: f64,
) -> Rectangle<f64, Logical> {
    polygon_box(transform, [[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]], near)
}

/// The smallest axis-aligned rectangle that holds the part of a quad in
/// front of the near plane `w = near` after the transform, as the renderer
/// clips it; a 3D context clips its planes at 1/64. The
/// corners go around the quad. A quad with no corner in front overlaps
/// nothing.
fn polygon_box(
    transform: &Transform,
    corners: [[f64; 2]; 4],
    near: f64,
) -> Rectangle<f64, Logical> {
    let m = transform.matrix();
    let polygon = corners.map(|[px, py]| {
        [
            m[0] * px + m[4] * py + m[12],
            m[1] * px + m[5] * py + m[13],
            m[3] * px + m[7] * py + m[15],
        ]
    });
    let mut bounds = mesh::Bounds::default();
    bounds.add_clipped_at(&polygon, near);
    bounds.rect()
}

/// The smallest axis-aligned rectangle that holds the points after the
/// transform. The points go through the projection of the renderer, so
/// that a matrix which divides by w moves them as the frame does; the
/// depth of mesh points stays out, as in `Transform::apply`. A point at
/// or behind `w = near`, the near plane of a context or the eye, is left
/// out, and a box of no point in front overlaps nothing.
pub(crate) fn projected_box(
    transform: &Transform,
    points: impl Iterator<Item = [f64; 2]>,
    near: f64,
) -> Rectangle<f64, Logical> {
    let m = transform.matrix();
    let mut bounds = mesh::Bounds::default();
    for [px, py] in points {
        bounds.add_point_at(
            [
                m[0] * px + m[4] * py + m[12],
                m[1] * px + m[5] * py + m[13],
                m[3] * px + m[7] * py + m[15],
            ],
            near,
        );
    }
    bounds.rect()
}

#[cfg(test)]
mod blur;
#[cfg(test)]
mod budget;
#[cfg(test)]
mod context;
#[cfg(test)]
mod cost;
#[cfg(test)]
mod damage;
#[cfg(test)]
mod hit_guard;
#[cfg(test)]
mod marble;
#[cfg(test)]
mod planes;
#[cfg(test)]
mod popups;
#[cfg(test)]
mod renew;
#[cfg(test)]
mod sampling;

#[cfg(test)]
mod tests {
    use chora_scene::Transform;

    use serde_json::json;

    use super::{location_and_scale, premultiplied, send_frames, surface_under};
    use crate::testing::{Core, wayland::Wayland};

    /// The mesh points of a layer wholly behind the eye, or of a context
    /// between the eye and its near plane, give an empty box.
    #[test]
    fn mesh_points_behind_the_eye_give_an_empty_box() {
        let mut behind = [0.0; 16];
        behind[0] = 1.0;
        behind[5] = 1.0;
        behind[10] = 1.0;
        behind[15] = -1.0;
        let points = [[0.0, 0.0], [100.0, 0.0], [0.0, 80.0]];
        let rect = super::projected_box(
            &Transform::from_matrix(behind),
            points.into_iter(),
            crate::mesh::NEAR,
        );
        assert_eq!(rect, smithay::utils::Rectangle::default());
        let mut near = behind;
        near[15] = 0.01;
        let rect = super::projected_box(
            &Transform::from_matrix(near),
            points.into_iter(),
            1.0 / 64.0,
        );
        assert_eq!(
            rect,
            smithay::utils::Rectangle::default(),
            "inside the near plane of a context"
        );
    }

    /// A window that no output shows gets a frame callback at most once a
    /// second, so that a hidden client stops drawing (#60).
    #[test]
    fn a_hidden_window_gets_no_frame_callback_each_frame() {
        let mut core = Core::new();
        let output = core.add_output("HDMI-1", (800, 600));
        let mut wayland = Wayland::connect(&mut core);
        let shown = wayland.toplevel(&mut core, "shown");
        let hidden = wayland.toplevel(&mut core, "hidden");
        wayland.attach(&mut core, &shown, (100, 100));
        wayland.attach(&mut core, &hidden, (100, 100));
        let mut wm = core.named("wm");
        let commands = json!({"commands": [{"attach": {"surface": "s1", "parent": "root"}}]});
        wm.ok(&mut core, "scene.apply", commands);
        for _ in 0..3 {
            wayland.frame(&mut core, &shown);
            wayland.frame(&mut core, &hidden);
            send_frames(&mut core.state, &output);
            wayland.roundtrip(&mut core);
        }
        assert_eq!(wayland.configures(&shown).frames, 3);
        assert!(wayland.configures(&hidden).frames <= 1);
    }

    /// A laptop at 150 % beside a monitor at 100 %: a program draws for the
    /// screen that shows its window, the largest scale when two do, and
    /// goes on so while none does.
    #[test]
    fn a_window_hears_the_scale_of_the_output_that_shows_it() {
        let mut core = Core::with_renderer();
        let laptop = core.add_output("eDP-1", (1200, 600));
        let monitor = core.add_output("DP-1", (800, 600));
        let mut wm = core.named("wm");
        let scale = json!({"output": "eDP-1", "scale": 1.5});
        wm.ok(&mut core, "output.configure", scale);
        let mut wayland = Wayland::connect(&mut core);
        let window = wayland.toplevel(&mut core, "window");
        wayland.attach(&mut core, &window, (100, 100));
        wayland.ask_scale(&mut core, &window);
        let create = json!({"commands": [
            {"create": {"id": "place", "kind": "group", "parent": "root"}},
            {"attach": {"surface": "s1", "parent": "place"}},
        ]});
        wm.ok(&mut core, "scene.apply", create);
        for (x, scale) in [(900, 1.0), (100, 1.5), (900, 1.0), (750, 1.5), (5000, 1.5)] {
            let place = json!({"commands": [{"update": {"id": "place",
                "props": {"transform": {"translate": [x, 0]}}}}]});
            wm.ok(&mut core, "scene.apply", place);
            send_frames(&mut core.state, &monitor);
            send_frames(&mut core.state, &laptop);
            send_frames(&mut core.state, &monitor);
            wayland.roundtrip(&mut core);
            assert_eq!(wayland.configures(&window).scale, Some(scale), "at {x}");
        }
    }

    #[test]
    fn a_client_gets_the_pointer_in_its_own_units_on_a_scaled_node() {
        let mut core = Core::new();
        core.add_output("HDMI-1", (800, 600));
        let mut wayland = Wayland::connect(&mut core);
        let window = wayland.toplevel(&mut core, "window");
        wayland.attach(&mut core, &window, (200, 200));
        let mut wm = core.named("wm");
        let commands = json!({"commands": [
            {"create": {"id": "thumb", "kind": "group", "parent": "root",
                        "props": {"transform": {"translate": [100, 100], "scale": 0.5}}}},
            {"attach": {"surface": "s1", "parent": "thumb"}},
        ]});
        wm.ok(&mut core, "scene.apply", commands);
        let spot = core.state.spot((150.0, 150.0).into()).expect("a spot");
        let under = surface_under(&core.state, &spot).expect("the window");
        assert_eq!(spot.scene - under.location, (100.0, 100.0).into());
    }

    #[test]
    fn a_color_with_alpha_is_premultiplied_for_the_renderer() {
        assert_eq!(premultiplied([1.0, 1.0, 1.0, 0.5]), [0.5, 0.5, 0.5, 0.5]);
        assert_eq!(premultiplied([1.0, 0.0, 0.5, 0.0]), [0.0; 4]);
        assert_eq!(premultiplied([0.2, 0.4, 0.8, 1.0]), [0.2, 0.4, 0.8, 1.0]);
    }

    #[test]
    fn mirrored_and_collapsed_nodes_are_not_drawn() {
        assert!(location_and_scale(&Transform::scale(-1.0, 1.0, 1.0)).is_none());
        assert!(location_and_scale(&Transform::scale(1.0, 0.0, 1.0)).is_none());
        assert!(location_and_scale(&Transform::rotate_z(30.0)).is_none());
        assert!(location_and_scale(&Transform::scale(2.0, 2.0, 1.0)).is_some());
    }
}
