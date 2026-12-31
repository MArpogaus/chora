//! The scale at which a node comes to rest.

use super::Scene;

impl Scene {
    /// How many times larger than its own size a node shows by the
    /// transforms of itself and its ancestors, once their animations have
    /// ended; the camera does not count. 1 where one of them is no plain
    /// uniform scale: a turned node or a plane in space.
    #[must_use]
    pub fn resting_scale(&self, id: &str) -> f64 {
        let mut next = self.nodes.get(id);
        let nodes = std::iter::from_fn(|| {
            let node = next?;
            next = node.parent.as_ref().and_then(|id| self.nodes.get(id));
            Some(node)
        });
        let moves = !self.animations.is_empty();
        let scales = nodes.map(|node| {
            let animation = moves.then(|| self.animations.get(&node.id)).flatten();
            let target = animation.and_then(|a| a.to.transform);
            let transform = target.unwrap_or(node.props.transform);
            let (x, y) = transform.scale_2d()?;
            let context = node.props.perspective.is_some();
            (!context && x > 0.0 && (x - y).abs() < 1e-9).then_some(x)
        });
        scales.product::<Option<f64>>().unwrap_or(1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Command, Easing, NodeKind, PropsUpdate, ROOT, Transform};

    fn group(id: &str, parent: &str, transform: Transform) -> Command {
        Command::Create {
            id: id.into(),
            kind: NodeKind::Group,
            parent: parent.into(),
            props: turned(transform),
        }
    }

    fn turned(transform: Transform) -> PropsUpdate {
        PropsUpdate {
            transform: Some(transform),
            ..PropsUpdate::default()
        }
    }

    /// A scene with the group `card` under the root and `text` in it.
    fn scene(card: Transform) -> Scene {
        let mut scene = Scene::default();
        let text = Transform::translate(3.0, 4.0, 0.0);
        let nodes = [group("card", ROOT, card), group("text", "card", text)];
        scene.apply("wm", &nodes).unwrap();
        scene
    }

    #[test]
    fn a_node_rests_at_the_product_of_the_scales_over_it() {
        let grown = Transform::translate(9.0, 9.0, 0.0).then(&Transform::scale(1.5, 1.5, 1.0));
        assert_eq!(scene(grown).resting_scale("text"), 1.5);
        assert_eq!(scene(Transform::IDENTITY).resting_scale("text"), 1.0);
    }

    #[test]
    fn a_turned_or_a_stretched_group_counts_as_1() {
        for card in [
            Transform::rotate_z(20.0),
            Transform::scale(2.0, 1.0, 1.0),
            Transform::perspective([10.0, 10.0], 500.0),
        ] {
            assert_eq!(scene(card).resting_scale("text"), 1.0);
        }
    }

    #[test]
    fn a_moving_group_counts_with_the_end_of_its_way() {
        let mut scene = scene(Transform::scale(0.5, 0.5, 1.0));
        let grow = Command::Animate {
            id: "card".into(),
            props: turned(Transform::scale(1.25, 1.25, 1.0)),
            duration: 100.0,
            easing: Easing::Linear,
        };
        scene.apply("wm", &[grow]).unwrap();
        for _ in 0..3 {
            assert_eq!(scene.resting_scale("text"), 1.25);
            scene.advance(50.0);
        }
    }
}
