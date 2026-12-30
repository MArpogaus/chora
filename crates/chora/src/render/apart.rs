//! Hands the damage tracker opaque regions that do not overlap.
//!
//! In each frame the tracker takes the opaque regions of this frame from
//! those of the frame before, and what stays is damage. Its subtraction
//! (`Rectangle::subtract_rects_many_in_place`) can leave out a rectangle
//! once it cut another one in pieces. Then regions that overlap leave
//! damage in every frame, also where nothing changed. Regions apart from
//! each other are never cut, and the same regions leave nothing.

use smithay::{
    backend::renderer::{
        Renderer,
        element::{Element, Id, Kind, RenderElement, UnderlyingStorage},
        utils::{CommitCounter, DamageSet, OpaqueRegions},
    },
    utils::{Buffer, Physical, Point, Rectangle, Scale, Transform, user_data::UserDataMap},
};

/// An element whose opaque regions are those that no element in front of
/// it covers.
pub struct Apart<'a, E> {
    element: &'a E,
    opaque: OpaqueRegions<i32, Physical>,
}

/// The elements of a list, front first, with opaque regions that do not
/// overlap. Together they cover what the regions of the elements cover.
pub fn apart<E: Element>(elements: &[E], scale: f64) -> Vec<Apart<'_, E>> {
    let scale = Scale::from(scale);
    let mut covered: Vec<Rectangle<i32, Physical>> = Vec::new();
    let mut own = |element: &E| {
        let at = element.geometry(scale).loc;
        let first = covered.len();
        for region in element.opaque_regions(scale) {
            let free = without(Rectangle::new(region.loc + at, region.size), &covered);
            covered.extend(free);
        }
        let own = covered[first..].iter();
        own.map(|r| Rectangle::new(r.loc - at, r.size)).collect()
    };
    elements
        .iter()
        .map(|element| Apart {
            element,
            opaque: own(element),
        })
        .collect()
}

/// The parts of a rectangle outside of all the others.
fn without(
    rect: Rectangle<i32, Physical>,
    others: &[Rectangle<i32, Physical>],
) -> Vec<Rectangle<i32, Physical>> {
    let over = others.iter().filter(|other| other.overlaps(rect));
    over.fold(vec![rect], |parts, other| {
        let cut = parts
            .into_iter()
            .flat_map(|part| part.subtract_rect(*other));
        cut.collect()
    })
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
        let element = self.element;
        element.draw(frame, src, dst, damage, opaque_regions, cache)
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

    use super::*;
    use crate::{
        backend::headless::{render_all, screen_row},
        testing::{Client, Core, wayland::Wayland},
    };

    use serde_json::json;
    use wayland_client::protocol::wl_shm;

    /// The places of three opaque windows of 200 by 200, front first, as xp
    /// puts three terminals.
    const PLACES: [[i32; 2]; 3] = [[532, 444], [502, 414], [472, 384]];
    const SIDE: i32 = 200;

    /// Three opaque windows at [`PLACES`] under a parent, with the grey values
    /// 0x30, 0x60 and 0x90, front first.
    fn windows(parent: &str) -> (Core, Client, Wayland) {
        let mut core = Core::with_renderer();
        let mut wm = core.named("wm");
        wm.ok(&mut core, "output.add", json!({"spec": "1280x800"}));
        let clip = json!({"commands": [{"create": {"id": "clip", "kind": "group",
            "parent": "root", "props": {"size": [1280, 800], "clip": {"radius": 0}}}}]});
        wm.ok(&mut core, "scene.apply", clip);
        let mut wayland = Wayland::connect(&mut core);
        for (index, place) in PLACES.iter().enumerate().rev() {
            let window = wayland.toplevel(&mut core, "window");
            wayland.opaque(&window, (SIDE, SIDE));
            let grey = 0xff30_3030 + 0x0030_3030 * u32::try_from(index).unwrap();
            let pixels = (wl_shm::Format::Argb8888, grey);
            wayland.attach_filled(&mut core, &window, (SIDE, SIDE), pixels);
            let id = format!("s{}", PLACES.len() - index);
            let show = json!({"commands": [
                {"attach": {"surface": id, "parent": parent}},
                {"update": {"id": id, "props": {"transform": {"translate": place}}}},
            ]});
            wm.ok(&mut core, "scene.apply", show);
        }
        (core, wm, wayland)
    }

    fn settle(core: &mut Core) {
        for _ in 0..3 {
            render_all(&mut core.state);
        }
    }

    /// xp with three terminals drew 55 frames a second for ever: a window that
    /// two others cover in part left damage in every frame.
    #[test]
    fn three_windows_over_each_other_rest() {
        for parent in ["root", "clip"] {
            let (mut core, _wm, _wayland) = windows(parent);
            settle(&mut core);
            let settled = core.state.assets.stats.damaged_frames;
            settle(&mut core);
            let end = core.state.assets.stats.damaged_frames;
            assert_eq!(end, settled, "three windows in {parent}");
        }
    }

    /// A window shows at once where the window in front of it left.
    #[test]
    fn a_window_shows_at_once_where_the_one_in_front_left() {
        let (mut core, mut wm, _wayland) = windows("root");
        settle(&mut core);
        let at = |core: &mut Core| screen_row(&mut core.state, 0, 500, (600, 1))[0][0];
        assert_eq!(at(&mut core), 0x30, "the front window");
        for (id, below) in [("s3", 0x60), ("s2", 0x90), ("s1", 0)] {
            let away = json!({"commands": [{"update": {"id": id,
                "props": {"transform": {"translate": [0, 0]}}}}]});
            wm.ok(&mut core, "scene.apply", away);
            render_all(&mut core.state);
            assert_eq!(at(&mut core), below, "below {id}");
        }
    }

    /// Fifty windows over each other stay a short list of regions that do
    /// not overlap, and the subtraction of the tracker leaves nothing.
    #[test]
    fn fifty_windows_stay_a_short_list_of_regions_apart() {
        use smithay::backend::renderer::element::solid::SolidColorRenderElement;
        let mut seed = 7_i32;
        let mut next = |below: i32| {
            seed = (seed * 1103 + 12345) % 32768;
            seed % below
        };
        let windows: Vec<_> = (0..50)
            .map(|_| {
                let at = (next(1500), next(900)).into();
                let size = (300 + next(900), 200 + next(700)).into();
                let place = Rectangle::new(at, size);
                let commit = CommitCounter::default();
                let white = [1.0, 1.0, 1.0, 1.0];
                SolidColorRenderElement::new(Id::new(), place, commit, white, Kind::Unspecified)
            })
            .collect();
        let one = Scale::from(1.0);
        let regions: Vec<Rectangle<i32, Physical>> = apart(&windows, 1.0)
            .iter()
            .flat_map(|e| {
                let at = e.geometry(one).loc;
                e.opaque_regions(one)
                    .into_iter()
                    .map(move |r| Rectangle::new(r.loc + at, r.size))
            })
            .collect();
        for (index, region) in regions.iter().enumerate() {
            let rest = &regions[index + 1..];
            assert!(!rest.iter().any(|r| r.overlaps(*region)), "{region:?}");
        }
        for window in &windows {
            let open = without(window.geometry(one), &regions);
            assert!(open.is_empty(), "a hole in the cover: {open:?}");
        }
        let left = Rectangle::subtract_rects_many(regions.clone(), regions.clone());
        assert!(left.is_empty(), "{left:?}");
        assert!(regions.len() < 200, "{} regions", regions.len());
    }
}
