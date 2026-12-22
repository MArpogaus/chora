//! The working ring of the construct look (v2, section 2): it turns while
//! something starts, as on the card of a face.

use chora_scene::{Command, InputMode, NodeKind, PropsUpdate, Transform, Uniform};

use crate::{hud::Look, panes::create};

/// The diameter of the ring, and its mode in `glass.frag`: working.
const RING: f64 = 80.0;
const WORKING: f64 = 3.0;
/// The side of the node that draws the ring: the ring with a margin.
pub const SPOT: f64 = RING + 8.0;

/// The node of the working ring `id` in `parent`, centred on `centre`;
/// none without shaders.
#[must_use]
pub fn ring(look: &Look, id: &str, parent: &str, centre: [f64; 2]) -> Option<Command> {
    if look.plain {
        return None;
    }
    let ring = [SPOT / 2.0, SPOT / 2.0, RING, WORKING];
    let mut uniforms = look.glow_uniforms([SPOT, SPOT], 0.0, 0.0, ring, 0.0);
    if let Some(Uniform::Vector(accent)) = uniforms.get_mut("accent") {
        accent[3] = 0.0;
    }
    Some(create(
        id,
        NodeKind::Shader,
        parent,
        PropsUpdate {
            size: Some([SPOT, SPOT]),
            transform: Some(Transform::translate(
                centre[0] - SPOT / 2.0,
                centre[1] - SPOT / 2.0,
                0.0,
            )),
            shader: Some(look.shader.into()),
            uniforms: Some(uniforms),
            input: Some(InputMode::Pass),
            ..PropsUpdate::default()
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{config::Config, hud::Metrics};
    use chora_kit::glass::Material;
    use chora_scene::Uniform;

    fn drawn(plain: bool) -> Vec<Command> {
        let config: Config = serde_saphyr::from_str(crate::config::DEFAULT).unwrap();
        let metrics = Metrics::default();
        let look = Look {
            style: &config.style,
            colors: &config.style.themes.dark,
            plain,
            shader: "/glass.frag",
            shadow: "/shadow.frag",
            glass: Material::of(true),
            metrics: &metrics,
        };
        ring(&look, "wait-ring", "wait", [640.0, 360.0])
            .into_iter()
            .collect()
    }

    fn created<'a>(commands: &'a [Command], id: &str) -> &'a chora_scene::PropsUpdate {
        commands
            .iter()
            .find_map(|c| match c {
                Command::Create { id: i, props, .. } if i == id => Some(props),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no node {id}"))
    }

    #[test]
    fn the_ring_works_without_a_glow() {
        let commands = drawn(false);
        let ring = created(&commands, "wait-ring");
        let uniforms = ring.uniforms.as_ref().unwrap();
        let Some(Uniform::Vector(ring)) = uniforms.get("ring") else {
            panic!("no ring uniform");
        };
        assert_eq!((ring[2], ring[3]), (80.0, 3.0));
        let Some(Uniform::Vector(accent)) = uniforms.get("accent") else {
            panic!("no accent uniform");
        };
        assert_eq!(accent[3], 0.0);
    }

    #[test]
    fn without_shaders_there_is_no_ring() {
        assert_eq!(drawn(true).len(), 0);
    }
}
