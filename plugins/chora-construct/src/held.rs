//! A window in full view on a screen that is not in use. The camera that
//! rests there stays in the window, and the window itself stays on that
//! screen, so it takes the pointer and the keys at once, with no click lost.
//! Its pane in the room of the person shows a picture meanwhile. A flight
//! into that pane takes the window along, and the camera that rested in it
//! steps back to where it stood.

use super::{
    BTreeMap, ClientError, Command, Construct, FRONT, LOOK, Lens, NodeKind, Pane, PropsUpdate,
    panes,
    rest::{Rest, twin_id},
    space, update,
};
use crate::{adopt::follows_buffer, scene::notes_flown};

/// Where a window lies on the screen of a resting camera, and its size.
pub(crate) type Place = ([f64; 2], [f64; 2]);

/// The picture of the window in its pane while another screen has it.
fn picture_id(pane: &Pane) -> String {
    format!("{}-held", pane.node())
}

/// The place of a window of `size` in the middle of a screen.
fn place(lens: &Lens, size: [f64; 2]) -> Place {
    let middle = [lens.w - size[0], lens.h - size[1]].map(|room| (room / 2.0).round());
    (middle, size)
}

/// The window node moves under `parent`, to `at`.
fn moved(surface: &str, parent: String, at: [f64; 2]) -> [Command; 2] {
    let goes = Command::Move {
        id: surface.into(),
        parent: Some(parent),
        index: None,
    };
    [goes, update(surface, PropsUpdate::at(at))]
}

impl Rest {
    /// The window that this camera is in, when the window itself shows here.
    pub(crate) fn window(&self) -> Option<&str> {
        let flown = self.flown.as_ref().filter(|flown| flown.attached)?;
        Some(&flown.surface)
    }

    /// Whether the point of the scene is on this screen.
    pub(crate) fn has(&self, point: [f64; 2]) -> bool {
        let [x, y] = self.output.position.map(f64::from);
        let inside = |from: f64, size: f64, at: f64| (from..from + size).contains(&at);
        inside(x, self.lens.w, point[0]) && inside(y, self.lens.h, point[1])
    }

    /// The camera steps back to where it stood.
    fn step_back(&mut self) {
        if let Some(flown) = self.flown.take() {
            self.pose = flown.back;
        }
        self.held = None;
    }
}

impl Construct {
    /// The pane whose picture in the room is `node`, while another screen
    /// has its window.
    pub(crate) fn held_pane(&self, node: &str) -> Option<usize> {
        let is = |p: &Pane| self.rests.screen_with(&p.source).is_some() && picture_id(p) == node;
        self.panes.iter().position(is)
    }

    /// The size of the screen that shows the window `surface` in full view:
    /// of the other one that has it, else of the one in use.
    pub(crate) fn size_of_its_screen(&self, surface: &str) -> [f64; 2] {
        let held = (self.rests.list.iter()).find(|rest| rest.window() == Some(surface));
        let lens = held.map_or(&self.lens, |rest| &rest.lens);
        [lens.w, lens.h]
    }

    /// The screen of a resting camera has the size `now` instead of `was`:
    /// the window in full view there that filled it fills it again.
    pub(crate) fn fit_held(
        &mut self,
        name: &str,
        [was, now]: [[f64; 2]; 2],
    ) -> Result<(), ClientError> {
        let same = |a, b| follows_buffer(a, b).is_none();
        let window = self.rests.on(name).and_then(Rest::window);
        let filled = |p: &Pane| p.window() == window && same(p.size, was);
        let held = window.and_then(|_| self.panes.iter().position(filled));
        if same(was, now) {
            return Ok(());
        }
        let window = window.map(str::to_owned);
        if let Some(before) = window.and_then(|w| self.full.get_mut(&w))
            && same(*before, was)
        {
            *before = now;
        }
        held.map_or(Ok(()), |i| self.size_pane(i, now))
    }

    /// The commands of a change of the screens for the windows in full view:
    /// the one that the person leaves on `left` stays there, and the one of
    /// the camera that they take over comes with the space.
    pub(crate) fn windows_change(&mut self, left: &str) -> Vec<Command> {
        let mut commands = Vec::new();
        let source_shader = self.source_shader.clone();
        if let Some(rest) = self.rests.on(left)
            && let Some(window) = rest.window()
            && let Some(pane) = self.panes.iter().find(|p| p.window() == Some(window))
        {
            let (at, size) = place(&rest.lens, pane.size);
            commands.push(panes::create(
                &picture_id(pane),
                NodeKind::Shader,
                &pane.node(),
                PropsUpdate {
                    size: Some(size),
                    shader: Some(source_shader),
                    uniforms: Some(BTreeMap::from([("win".into(), pane.reads())])),
                    ..PropsUpdate::default()
                },
            ));
            commands.extend(moved(window, twin_id(left, FRONT), at));
            commands.push(update(window, notes_flown(false)));
        }
        let inside = self.flown.as_ref().filter(|flown| flown.attached);
        let pane = inside.and_then(|f| self.panes.iter().find(|p| p.window() == Some(&f.surface)));
        if let Some(pane) = pane {
            let (at, _) = place(&self.lens, pane.size);
            commands.push(removed(pane));
            commands.extend(moved(&pane.source, FRONT.into(), at));
            commands.push(update(&pane.source, notes_flown(true)));
        }
        commands.push(update(
            LOOK,
            PropsUpdate {
                visible: Some(pane.is_none()),
                ..PropsUpdate::default()
            },
        ));
        commands
    }

    /// The camera that rests in the window of a pane follows the pane, the
    /// window its size and the size of the screen; a camera whose pane went
    /// steps back.
    pub(crate) fn follow_held(&mut self, i: usize) -> Result<(), ClientError> {
        let Some(rest) = self.rests.list.get(i) else {
            return Ok(());
        };
        let Some(flown) = rest.flown.as_ref() else {
            return Ok(());
        };
        let pane = self.panes.iter().find(|p| p.source == flown.surface);
        let wanted = pane.map(|pane| {
            let (at, yaw) = (self.seat_at_rest(&pane.name)).unwrap_or((pane.at, pane.yaw));
            let pose = space::fly_in(&rest.lens, at, yaw);
            (pose, place(&rest.lens, pane.size), picture_id(pane))
        });
        let window = rest.window().map(str::to_owned);
        let Some(rest) = self.rests.list.get_mut(i) else {
            return Ok(());
        };
        let Some((pose, place, picture)) = wanted else {
            rest.step_back();
            return Ok(());
        };
        rest.pose = pose;
        let was = rest.held.replace(place);
        let Some(window) = window.filter(|_| was.is_some_and(|was| was != place)) else {
            return Ok(());
        };
        let sized = PropsUpdate {
            size: Some(place.1),
            ..PropsUpdate::default()
        };
        let commands = vec![
            update(&window, PropsUpdate::at(place.0)),
            update(&picture, sized),
        ];
        self.rt.conn.apply(commands)
    }

    /// The camera on the screen `name` leaves its window, which goes back
    /// into its pane.
    pub(crate) fn release_held(&mut self, name: &str) -> Result<(), ClientError> {
        let Some(rest) = self.rests.list.iter_mut().find(|r| r.output.name == name) else {
            return Ok(());
        };
        let window = rest.window().map(str::to_owned);
        rest.step_back();
        let pane = window.and_then(|w| self.panes.iter().find(|p| p.window() == Some(&w)));
        let Some(pane) = pane else {
            return Ok(());
        };
        let mut commands = vec![removed(pane)];
        commands.extend(moved(&pane.source, pane.node(), [0.0; 2]));
        commands.push(update(&pane.source, notes_flown(false)));
        self.rt.conn.apply(commands)
    }

    /// The window of the pane `i`, into which the person flies, leaves the
    /// other screen, and one that filled a screen of another size is asked
    /// for the size of this one. A size that a person chose stays.
    pub(crate) fn comes_here(&mut self, i: usize) -> Result<(), ClientError> {
        if !self.rests.any() {
            return Ok(());
        }
        let source = &self.panes[i].source;
        self.rests.dialogs.retain(|_, dialog| dialog != source);
        if let Some(name) = self.rests.screen_with(&self.panes[i].source) {
            self.release_held(&name)?;
        }
        let pane = &self.panes[i];
        let here = [self.lens.w, self.lens.h];
        let same = |a, b| follows_buffer(a, b).is_none();
        let filled = |rest: &Rest| same(pane.size, [rest.lens.w, rest.lens.h]);
        let fits = same(pane.size, here) || !self.rests.list.iter().any(filled);
        let screens: Vec<_> = (self.rests.list.iter())
            .map(|rest| [rest.lens.w, rest.lens.h])
            .collect();
        if let Some(before) = self.full.get_mut(&self.panes[i].source)
            && screens.iter().any(|screen| same(*before, *screen))
        {
            *before = here;
        }
        let own_size = self.loose.contains(&pane.source) && !self.full.contains_key(&pane.source);
        if fits || own_size || !pane.attached || self.seated(&pane.name) {
            return Ok(());
        }
        self.panes[i].size = here;
        let surface = self.panes[i].source.clone();
        let mut commands = vec![self.asks_to_fill(&surface, here)];
        commands.extend(self.placed(&self.panes[i]));
        self.rt.conn.apply(commands)
    }
}

fn removed(pane: &Pane) -> Command {
    Command::Remove {
        id: picture_id(pane),
        to: None,
    }
}

#[cfg(test)]
#[path = "held_tests.rs"]
mod tests;
