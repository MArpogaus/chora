//! The room without its shaders, after the watchdog of the core took them,
//! and their way back when the settings change. A face of the cube, a card
//! and a pane show their picture without a shader too; an image in the
//! floor is one only with its shader, so none shows without it.

use super::{ClientError, Command, Construct, FOCUS, FOG, MIRRORS, PropsUpdate, update};

/// The images in the floor, shown or not.
pub(crate) fn mirrors(visible: bool) -> Command {
    let props = PropsUpdate {
        visible: Some(visible),
        ..PropsUpdate::default()
    };
    update(MIRRORS, props)
}

impl Construct {
    /// The watchdog of the core took the shaders, the effects and the
    /// meshes: the panels are plain, nothing bends, and the floor shows no
    /// image.
    pub(crate) fn shaders_gone(&mut self) -> Result<(), ClientError> {
        if !self.glass.plain {
            crate::log::log_info!(
                "chora-construct: the watchdog took the shaders; the panels stay \
                 plain until the settings change"
            );
        }
        self.glass.plain = true;
        self.effects.dropped();
        self.bends_dropped();
        self.rt.conn.apply_if_there(vec![mirrors(false)])?;
        self.draw_rests()
    }

    /// The settings changed: the floor, its images, the glow of the focus
    /// and the haze of the panes come back. The panels are drawn anew with
    /// theirs.
    pub(crate) fn shaders_back(&mut self) -> Result<(), ClientError> {
        if !std::mem::take(&mut self.glass.plain) {
            return Ok(());
        }
        let shaded = |id: &str, shader: &String| {
            let props = PropsUpdate {
                shader: Some(shader.clone()),
                ..PropsUpdate::default()
            };
            update(id, props)
        };
        let mut commands = Vec::new();
        for group in self.rt.conn.query(&format!("id:{MIRRORS}"))? {
            commands.push(mirrors(true));
            let images = group.children.iter();
            commands.extend(images.map(|id| shaded(id, &self.mirror_shader)));
        }
        for (id, shader) in [(FOG, &self.fog_shader), (FOCUS, &self.glow_shader)] {
            if !self.rt.conn.query(&format!("id:{id}"))?.is_empty() {
                commands.push(shaded(id, shader));
            }
        }
        self.sent = None;
        self.rests_shaded();
        self.rt.conn.apply_if_there(commands).map(drop)
    }
}
