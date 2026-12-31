//! The names under the panes in the room of a camera that rests on another
//! screen (`rest`): quiet ones, as none has the pointer there, and none
//! that would lie on another name or on something nearer.

use super::{
    CLEAR, Command, Construct, HEIGHT, InputMode, NodeKind, PropsUpdate, ROLE, WIDEST,
    enough_shows, hud, id, on_floor, quiet, space, text_id, wider,
};
use crate::frame::overlaps;

impl Construct {
    /// The nodes of the names for the camera that is set now, the nearest
    /// pane first.
    pub(crate) fn rest_names(&mut self) -> Vec<Command> {
        if !self.settings.value.labels {
            return Vec::new();
        }
        let eye = [self.pose.x, self.pose.z];
        let mut near: Vec<(f64, usize)> = (self.panes.iter().enumerate())
            .filter(|(k, p)| self.shows_whole(*k) && !space::shows_back(eye, p.at, p.yaw))
            .filter(|(_, p)| enough_shows(self.screen_box_of(p), self.lens.w))
            .map(|(k, p)| (space::depth(&self.pose, p.at), k))
            .filter(|(far, _)| *far > 0.0)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut placed: Vec<[f64; 4]> = Vec::new();
        let mut commands = Vec::new();
        for (_, k) in near {
            let Some((shown, at)) = self.rest_name(k, &placed) else {
                continue;
            };
            placed.push(at);
            commands.extend(self.rest_name_nodes(k, &shown, at));
        }
        commands
    }

    /// The name of the pane `k` cut to the part of the pane that shows, and
    /// its box; none without a free place.
    fn rest_name(&mut self, k: usize, placed: &[[f64; 4]]) -> Option<(String, [f64; 4])> {
        let name = self.pane_title(k);
        let b = self.screen_box_of(&self.panes[k]);
        let seen = b[2].min(self.lens.w) - b[0].max(0.0);
        let cap = (seen - 2.0 * CLEAR)
            .clamp(0.0, WIDEST * self.zoom())
            .floor();
        let (shown, width) = self.cut_name(&name, ROLE, cap);
        if !hud::names(&name, &shown) {
            return None;
        }
        let [under, _] = self.name_boxes(&self.pose, &self.panes[k], width, false);
        let mine = wider(under, CLEAR);
        let mut others = placed.iter().copied().chain(self.shapes_before(k));
        let free = under[3] <= self.lens.h && !others.any(|other| overlaps(mine, other));
        free.then_some((shown, under))
    }

    fn rest_name_nodes(&self, k: usize, shown: &str, at: [f64; 4]) -> [Command; 2] {
        let ink = self.glass_now().text;
        let group = PropsUpdate {
            input: Some(InputMode::Pass),
            transform: Some(chora_kit::zoom::at([at[0], at[1]], self.zoom())),
            ..PropsUpdate::default()
        };
        let text = PropsUpdate {
            color: Some(ink),
            opacity: Some(quiet(ink)),
            meta: Some(on_floor()),
            ..(self.styled()).text_props(ROLE, shown, crate::glass::rgb(ink))
        };
        debug_assert!(at[3] - at[1] >= HEIGHT);
        [
            hud::create(&id(k), NodeKind::Group, crate::NAME, group),
            hud::create(&text_id(k), NodeKind::Text, &id(k), text),
        ]
    }
}
