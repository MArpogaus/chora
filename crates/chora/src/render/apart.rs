//! What a list of elements covers, each part named by one element. The
//! damage tracker of Smithay subtracts the opaque regions of a frame from
//! those of the last one. Where three or more of them overlap, its
//! `subtract_rects_many_in_place` skips a rectangle now and then, so that
//! something stays although both are the same: the same corner of a window
//! draws again in every frame, for ever. Regions that lie apart subtract
//! as they should.

use smithay::{
    backend::renderer::{
        Renderer,
        element::{Element, Id, Kind, RenderElement, UnderlyingStorage},
        utils::{CommitCounter, DamageSet, OpaqueRegions},
    },
    utils::{Buffer, Physical, Point, Rectangle, Scale, Transform, user_data::UserDataMap},
};

/// An element that covers only what no element above it covers.
pub struct Apart<'a, E> {
    element: &'a E,
    opaque: Vec<Rectangle<i32, Physical>>,
}

/// The elements of a list, front first, with their opaque regions apart
/// at a scale.
pub fn apart<E: Element>(elements: &[E], scale: f64) -> Vec<Apart<'_, E>> {
    let scale = Scale::from(scale);
    let mut covered: Vec<Rectangle<i32, Physical>> = Vec::new();
    let mut out = Vec::with_capacity(elements.len());
    for element in elements {
        let at = element.geometry(scale).loc;
        let above = covered.len();
        for mut region in element.opaque_regions(scale) {
            region.loc += at;
            let mut parts = vec![region];
            for other in &covered {
                parts = (parts.into_iter())
                    .flat_map(|part| part.subtract_rect(*other))
                    .collect();
            }
            covered.extend(parts);
        }
        let own = covered[above..].iter().map(|region| {
            let mut region = *region;
            region.loc -= at;
            region
        });
        out.push(Apart {
            element,
            opaque: own.collect(),
        });
    }
    out
}

impl<E: Element> Element for Apart<'_, E> {
    fn id(&self) -> &Id {
        self.element.id()
    }

    fn current_commit(&self) -> CommitCounter {
        self.element.current_commit()
    }

    fn location(&self, scale: Scale<f64>) -> Point<i32, Physical> {
        self.element.location(scale)
    }

    fn src(&self) -> Rectangle<f64, Buffer> {
        self.element.src()
    }

    fn transform(&self) -> Transform {
        self.element.transform()
    }

    fn geometry(&self, scale: Scale<f64>) -> Rectangle<i32, Physical> {
        self.element.geometry(scale)
    }

    fn damage_since(
        &self,
        scale: Scale<f64>,
        commit: Option<CommitCounter>,
    ) -> DamageSet<i32, Physical> {
        self.element.damage_since(scale, commit)
    }

    fn opaque_regions(&self, _scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        self.opaque.iter().copied().collect()
    }

    fn alpha(&self) -> f32 {
        self.element.alpha()
    }

    fn kind(&self) -> Kind {
        self.element.kind()
    }

    fn is_framebuffer_effect(&self) -> bool {
        self.element.is_framebuffer_effect()
    }
}

impl<R: Renderer, E: RenderElement<R>> RenderElement<R> for Apart<'_, E> {
    fn draw(
        &self,
        frame: &mut R::Frame<'_, '_>,
        src: Rectangle<f64, Buffer>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        opaque_regions: &[Rectangle<i32, Physical>],
        cache: Option<&UserDataMap>,
    ) -> Result<(), R::Error> {
        (self.element).draw(frame, src, dst, damage, opaque_regions, cache)
    }

    fn underlying_storage(&self, renderer: &mut R) -> Option<UnderlyingStorage<'_>> {
        self.element.underlying_storage(renderer)
    }

    fn capture_framebuffer(
        &self,
        frame: &mut R::Frame<'_, '_>,
        src: Rectangle<f64, Buffer>,
        dst: Rectangle<i32, Physical>,
        cache: &UserDataMap,
    ) -> Result<(), R::Error> {
        self.element.capture_framebuffer(frame, src, dst, cache)
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        backend::headless::render_all,
        testing::{Core, wayland::Wayland},
    };

    use serde_json::json;

    /// The frames with damage of a while in which nothing happens, for
    /// each number of windows that lie as a window manager cascades them.
    fn damaged_at_rest(most: usize) -> Vec<u64> {
        let mut core = Core::with_renderer();
        let mut wm = core.named("wm");
        wm.ok(&mut core, "output.add", json!({"spec": "1280x800"}));
        let mut wayland = Wayland::connect(&mut core);
        let mut windows = Vec::new();
        let mut damaged = Vec::new();
        for n in 1..=most {
            let window = wayland.toplevel(&mut core, &format!("w{n}"));
            let attach = json!({"commands": [
                {"attach": {"surface": format!("s{n}"), "parent": "root"}},
                {"update": {"id": format!("s{n}"),
                    "props": {"transform": {"translate": [30 * n, 30 * n]}}}},
            ]});
            wm.ok(&mut core, "scene.apply", attach);
            wayland.opaque(&window, (400, 300));
            wayland.attach(&mut core, &window, (400, 300));
            windows.push(window);
            for _ in 0..3 {
                render_all(&mut core.state);
            }
            let before = core.state.assets.stats.damaged_frames;
            for _ in 0..5 {
                render_all(&mut core.state);
            }
            damaged.push(core.state.assets.stats.damaged_frames - before);
        }
        damaged
    }

    /// P1 of 12-30: with 3, 5, 6 or more windows the screen drew for ever.
    #[test]
    fn windows_at_rest_draw_nothing_however_many_they_are() {
        assert_eq!(damaged_at_rest(12), [0; 12]);
    }
}
