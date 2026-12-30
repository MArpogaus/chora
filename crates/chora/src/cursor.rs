//! Cursor images from the xcursor theme, for outputs on which no host
//! compositor draws a cursor.
//!
//! The theme loading follows `cursor.rs` of Smithay's anvil, MIT License
//! (see `LICENSES/MIT-Smithay.txt`).

use std::{collections::HashMap, sync::PoisonError};

use crate::{mesh::MeshRenderer, render::SceneElement};

use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::element::{
            Kind,
            memory::{MemoryRenderBuffer, MemoryRenderBufferRenderElement},
            surface::render_elements_from_surface_tree,
        },
    },
    input::pointer::{CursorImageStatus, CursorImageSurfaceData},
    reexports::wayland_server::Resource,
    utils::{Logical, Physical, Point, Rectangle, Size, Transform},
    wayland::compositor::with_states,
};
use xcursor::{
    CursorTheme,
    parser::{Image, parse_xcursor},
};

/// The images of the cursor theme, each loaded on first use.
pub struct Cursors {
    theme: CursorTheme,
    size: u32,
    /// By the name and the size in physical pixels.
    images: HashMap<(String, u32), Option<CursorImage>>,
}

/// One cursor image.
#[derive(Clone)]
pub struct CursorImage {
    pub buffer: MemoryRenderBuffer,
    /// The size of the buffer in pixels.
    pub pixels: Size<f64, Logical>,
    /// The size at which it shows.
    pub size: Size<i32, Logical>,
    /// The point of it that points, at that size.
    pub hotspot: Point<f64, Logical>,
}

impl Cursors {
    /// The theme in `XCURSOR_THEME` with the size in `XCURSOR_SIZE`, the
    /// variables that toolkits read too.
    pub fn from_env() -> Self {
        let name = std::env::var("XCURSOR_THEME").unwrap_or_else(|_| "default".into());
        let size = std::env::var("XCURSOR_SIZE")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(24);
        Self {
            theme: CursorTheme::load(&name),
            size,
            images: HashMap::new(),
        }
    }

    /// The image of a named cursor for an output scale, or of the default
    /// cursor if the theme lacks the name.
    pub fn get(&mut self, name: &str, scale: f64) -> Option<CursorImage> {
        let sizes = (self.size, physical(self.size, scale));
        let theme = &self.theme;
        let image = self
            .images
            .entry((name.into(), sizes.1))
            .or_insert_with(|| pick(&load(theme, name)?, sizes))
            .clone();
        image.or_else(|| (name != "default").then(|| self.get("default", scale))?)
    }
}

/// The most bytes of a cursor file: a theme in the home directory may
/// name any file.
const MAX_FILE: u64 = 16 << 20;

/// A cursor size at an output scale in physical pixels.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a cursor size times an output scale, both positive and small"
)]
fn physical(size: u32, scale: f64) -> u32 {
    (f64::from(size) * scale).round() as u32
}

/// The images of a named cursor in all its sizes.
fn load(theme: &CursorTheme, name: &str) -> Option<Vec<Image>> {
    let path = theme.load_icon(name)?;
    let (file, _) = crate::images::open_file(path.to_str()?, MAX_FILE).ok()?;
    let mut data = Vec::new();
    std::io::Read::read_to_end(&mut std::io::Read::take(file, MAX_FILE), &mut data).ok()?;
    parse_xcursor(&data)
}

/// The first image of the size nearest to `physical`; animations show
/// their first frame. It shows as large as the one nearest to `size` does
/// at scale 1.
///
/// xcursor stores ARGB words in little endian, which are the bytes
/// that this name calls rgba.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the side of a cursor image, below i32::MAX"
)]
fn pick(images: &[Image], (size, physical): (u32, u32)) -> Option<CursorImage> {
    let nearest = |to: u32| images.iter().min_by_key(|i| i.size.abs_diff(to));
    let (image, shown) = (nearest(physical)?, nearest(size)?);
    let int = |v: u32| i32::try_from(v).ok();
    let factor = f64::from(shown.size.max(1)) / f64::from(image.size.max(1));
    let logical = |v: u32| ((f64::from(v) * factor).round() as i32).max(1);
    let buffer = MemoryRenderBuffer::from_slice(
        &image.pixels_rgba,
        Fourcc::Argb8888,
        (int(image.width)?, int(image.height)?),
        1,
        Transform::Normal,
        None,
    );
    Some(CursorImage {
        buffer,
        pixels: (f64::from(image.width), f64::from(image.height)).into(),
        size: (logical(image.width), logical(image.height)).into(),
        hotspot: (
            f64::from(image.xhot) * factor,
            f64::from(image.yhot) * factor,
        )
            .into(),
    })
}

/// The render elements of the cursor at a position in logical output
/// coordinates: the surface of the client under the pointer, or a named
/// cursor of the theme.
pub fn elements<R>(
    renderer: &mut R,
    status: &CursorImageStatus,
    cursors: &mut Cursors,
    position: Point<f64, Logical>,
    scale: f64,
) -> Vec<SceneElement<R>>
where
    R: MeshRenderer,
{
    let position = position.to_physical(scale);
    match status {
        CursorImageStatus::Hidden => Vec::new(),
        CursorImageStatus::Surface(surface) if surface.is_alive() => {
            let hotspot = with_states(surface, |states| {
                states
                    .data_map
                    .get::<CursorImageSurfaceData>()
                    .map(|d| d.lock().unwrap_or_else(PoisonError::into_inner).hotspot)
            })
            .unwrap_or_default();
            let location = position - hotspot.to_f64().to_physical(scale);
            render_elements_from_surface_tree(
                renderer,
                surface,
                location.to_i32_round(),
                scale,
                1.0,
                Kind::Cursor,
            )
            .into_iter()
            .map(SceneElement::Surface)
            .collect()
        }
        CursorImageStatus::Surface(_) => named(renderer, cursors, "default", (position, scale)),
        CursorImageStatus::Named(icon) => named(renderer, cursors, icon.name(), (position, scale)),
    }
}

fn named<R>(
    renderer: &mut R,
    cursors: &mut Cursors,
    name: &str,
    (position, scale): (Point<f64, Physical>, f64),
) -> Vec<SceneElement<R>>
where
    R: MeshRenderer,
{
    let Some(image) = cursors.get(name, scale) else {
        return Vec::new();
    };
    let location = position - image.hotspot.to_physical(scale);
    MemoryRenderBufferRenderElement::from_buffer(
        renderer,
        location,
        &image.buffer,
        None,
        Some(Rectangle::from_size(image.pixels)),
        Some(image.size),
        Kind::Cursor,
    )
    .map(SceneElement::Cursor)
    .into_iter()
    .collect()
}

#[cfg(test)]
mod tests {
    use super::{Cursors, elements, physical, pick};
    use crate::{backend::Backend, testing::Core};

    use smithay::{
        backend::renderer::element::Element,
        input::pointer::{CursorIcon, CursorImageStatus},
    };
    use xcursor::parser::Image;

    /// A square image of a theme whose hotspot is its middle.
    fn image(size: u32) -> Image {
        let pixels = vec![255; (size * size * 4) as usize];
        Image {
            size,
            width: size,
            height: size,
            xhot: size / 2,
            yhot: size / 2,
            delay: 0,
            pixels_rgba: pixels.clone(),
            pixels_argb: pixels,
        }
    }

    /// The corner and the side in physical pixels, and the side of the
    /// buffer, of the text beam of a theme with images of `sizes`, for a
    /// pointer at (100, 100).
    fn beam(sizes: &[u32], scale: f64) -> ([i32; 2], i32, f64) {
        let mut core = Core::with_renderer();
        let Some(Backend::Headless(headless)) = &mut core.state.backend else {
            panic!("a headless backend");
        };
        let mut cursors = Cursors::from_env();
        cursors.size = 24;
        let images: Vec<Image> = sizes.iter().map(|size| image(*size)).collect();
        let side = physical(24, scale);
        let picked = pick(&images, (24, side));
        cursors.images.insert(("text".into(), side), picked);
        let status = CursorImageStatus::Named(CursorIcon::Text);
        let at = (100.0, 100.0).into();
        let shown = elements(headless.gles(), &status, &mut cursors, at, scale);
        let [beam] = shown.as_slice() else {
            panic!("one element, not {}", shown.len());
        };
        let area = beam.geometry(scale.into());
        ([area.loc.x, area.loc.y], area.size.w, beam.src().size.w)
    }

    #[test]
    fn a_cursor_points_at_the_pointer_at_every_scale() {
        for (scale, corner, side) in [
            (1.0, [88, 88], 24),
            (1.25, [110, 110], 30),
            (1.5, [132, 132], 36),
            (2.0, [176, 176], 48),
        ] {
            for sizes in [&[24][..], &[24, 48], &[32, 24, 64, 96]] {
                let (at, wide, _) = beam(sizes, scale);
                assert_eq!((at, wide), (corner, side), "{sizes:?} at {scale}");
            }
        }
    }

    #[test]
    fn a_cursor_takes_the_image_nearest_to_its_physical_size() {
        for (scale, side) in [(1.0, 24.0), (1.25, 32.0), (2.0, 48.0)] {
            let (_, _, pixels) = beam(&[24, 32, 48], scale);
            assert!((pixels - side).abs() < 1e-9, "{pixels} at {scale}");
        }
    }
}
