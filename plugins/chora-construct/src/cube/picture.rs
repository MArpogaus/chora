//! The cube as a picture in the room of a camera that rests on another
//! screen (`rest`): each face shows its output, with the windows that float
//! on it, and takes no input.

use super::{
    CUBE, Command, Construct, Health, Host, NodeKind, PANES, PropsUpdate, Transform, face_id,
    mirror_id, placement,
};
use crate::{
    float::plane_id,
    panes::{CUBE_FALL, CUBE_FEATHER, PaneLook, create, mirror_size, mirror_uniforms},
};
use chora_scene::{NodeTexture, OutputTexture, Uniform};
use std::collections::BTreeMap;

impl Construct {
    /// The nodes of the cube for the camera that is set now.
    pub(crate) fn cube_picture(&self, look: &PaneLook) -> Vec<Command> {
        let Some(host) = self.cube_shown() else {
            return Vec::new();
        };
        let group = PropsUpdate {
            transform: Some(Transform::from_matrix(placement(host.centre(), host.yaw))),
            opacity: Some(host.faded_in()),
            ..PropsUpdate::default()
        };
        let mut commands = vec![create(CUBE, NodeKind::Group, PANES, group)];
        let eye = host.eye([self.pose.x, self.pose.z]);
        for i in 0..host.outputs.len() {
            if host.faces_eye_at(i, host.angle, eye) && !self.burnt.contains(&face_id(i)) {
                commands.extend(self.face_picture(host, i, look));
            }
        }
        commands
    }

    /// A face that shows: a plain one while its output does not work, else
    /// its output, the windows that float on it, and its mirror image while
    /// the cube stands back.
    fn face_picture(&self, host: &Host, i: usize, look: &PaneLook) -> Vec<Command> {
        let size = host.face_size();
        let place = Some(Transform::from_matrix(host.face_at(i, host.angle)));
        if host.health.get(i) != Some(&Health::Up) {
            let [r, g, b, _] = self.styled().glass.strong;
            let plain = PropsUpdate {
                size: Some(size),
                color: Some([r, g, b, 1.0]),
                transform: place,
                ..PropsUpdate::default()
            };
            return vec![create(&face_id(i), NodeKind::Rect, CUBE, plain)];
        }
        let win = Uniform::Output(OutputTexture {
            output: host.outputs[i].clone(),
        });
        let picture = |size, win, transform| PropsUpdate {
            size: Some(size),
            shader: Some(self.source_shader.clone()),
            uniforms: Some(BTreeMap::from([("win".into(), win)])),
            transform,
            ..PropsUpdate::default()
        };
        let mut commands = vec![create(
            &face_id(i),
            NodeKind::Shader,
            CUBE,
            picture(size, win.clone(), place),
        )];
        commands.extend((host.stand > 0.0).then(|| self.face_mirror(host, i, (win, look))));
        let places = host.planes(i, true);
        for (window, place) in host.floats_of(i).unwrap_or_default().iter().zip(places) {
            let win = Uniform::Texture(NodeTexture {
                node: window.node.clone(),
            });
            let size = [window.rect[2], window.rect[3]];
            let id = plane_id(i, &window.surface);
            commands.push(create(
                &id,
                NodeKind::Shader,
                CUBE,
                picture(size, win, None),
            ));
            commands.push(place);
        }
        commands
    }

    /// The mirror image of a face in the floor, which reads `win`.
    fn face_mirror(&self, host: &Host, i: usize, (win, look): (Uniform, &PaneLook)) -> Command {
        let place = host.mirror_world(i, self.lens.ground);
        let props = PropsUpdate {
            size: Some(mirror_size(host.face_size())),
            shader: Some(self.mirror_shader.clone()),
            uniforms: Some(mirror_uniforms(win, look, (CUBE_FEATHER, CUBE_FALL))),
            transform: Some(Transform::from_matrix(place)),
            ..PropsUpdate::default()
        };
        create(&mirror_id(i), NodeKind::Shader, crate::MIRRORS, props)
    }
}
