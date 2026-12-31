//! The scale at which a node comes to rest.

use super::Scene;
use crate::Node;

/// The group of the last node that [`Scene::resting_scale`] was asked for,
/// and its scale: the nodes of a group share one walk. It holds as long as
/// the scene does not change.
#[derive(Debug, Default)]
pub struct Resting {
    group: String,
    scale: Option<f64>,
}

impl Scene {
    /// How many times larger than its own size a node shows by the
    /// transforms of itself and its ancestors, once their animations have
    /// ended; the camera does not count. 1 where one of them is no plain
    /// uniform scale: a turned node or a plane in space.
    #[must_use]
    pub fn resting_scale(&self, node: &Node, last: &mut Resting) -> f64 {
        let group = node.parent.as_deref().unwrap_or_default();
        if last.group != group {
            let mut next = self.nodes.get(group);
            let groups = std::iter::from_fn(|| {
                let node = next?;
                next = node.parent.as_ref().and_then(|id| self.nodes.get(id));
                Some(node)
            });
            last.scale = groups.map(|node| self.own_scale(node)).product();
            group.clone_into(&mut last.group);
        }
        let own = last.scale.zip(self.own_scale(node));
        own.map_or(1.0, |(groups, own)| groups * own)
    }

    /// The scale of a node alone at the end of its animation; none where it
    /// is no plain uniform one.
    fn own_scale(&self, node: &Node) -> Option<f64> {
        let moves = !self.animations.is_empty();
        let animation = moves.then(|| self.animations.get(&node.id)).flatten();
        let target = animation.and_then(|a| a.to.transform);
        let (x, y) = target.unwrap_or(node.props.transform).scale_2d()?;
        let context = node.props.perspective.is_some();
        (!context && x > 0.0 && (x - y).abs() < 1e-9).then_some(x)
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

    /// The scale of the node `text` of a scene.
    fn text_scale(scene: &Scene) -> f64 {
        scene.resting_scale(scene.node("text").unwrap(), &mut Resting::default())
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
        assert_eq!(text_scale(&scene(grown)), 1.5);
        assert_eq!(text_scale(&scene(Transform::IDENTITY)), 1.0);
    }

    #[test]
    fn a_turned_or_a_stretched_group_counts_as_1() {
        for card in [
            Transform::rotate_z(20.0),
            Transform::scale(2.0, 1.0, 1.0),
            Transform::perspective([10.0, 10.0], 500.0),
        ] {
            assert_eq!(text_scale(&scene(card)), 1.0);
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
            assert_eq!(text_scale(&scene), 1.25);
            scene.advance(50.0);
        }
    }

    /// The nodes of a group share the walk over it, and one of another group
    /// has its own.
    #[test]
    fn the_scale_of_the_last_group_serves_its_nodes_alone() {
        let mut scene = scene(Transform::scale(1.5, 1.5, 1.0));
        let twice = Transform::scale(2.0, 2.0, 1.0);
        let more = [group("more", "card", twice), group("beside", ROOT, twice)];
        scene.apply("wm", &more).unwrap();
        let mut last = Resting::default();
        let nodes = ["text", "more", "beside", "text", "card"];
        let scales = nodes.map(|id| scene.resting_scale(scene.node(id).unwrap(), &mut last));
        assert_eq!(scales, [1.5, 3.0, 2.0, 1.5, 1.5]);
    }
}
