//! The screen in use. A click on the room of a resting camera, or a key,
//! makes its screen the one that the person works on: the two cameras
//! change their places, and the space with the windows and the bar goes to
//! the other screen in one transaction. A camera that is in a window stays
//! in it (`held`).
//!
//! The change waits until the camera of the person rests: a flight, a walk
//! and a step of the cube end first, and the camera leaves the face that it
//! is in, the view of all windows, or the window that the person takes
//! along. The lists close. While the hand holds a pane, the space or the
//! cube nothing changes, and the wish is dropped.

use super::{
    BTN_LEFT, ClientError, Command, Construct, Event, NAME, PressState, config::Own, rest::twin_id,
};
use crate::view::Act;
use chora_kit::wm::focus;
use chora_scene::overlay_id;

/// How far the pointer moves in a click at most.
const CLICK: f64 = 8.0;

/// What the person wants to do on the other screen.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Then {
    Nothing,
    /// Types into the window of this pane, by the source of the pane.
    Use(String),
    /// Flies into the pane of this source.
    Fly(String),
}

/// A change of the screen in use that waits for the camera.
#[derive(Clone, Debug)]
pub(crate) struct Wish {
    output: String,
    then: Then,
}

impl Wish {
    /// The source of the pane that goes along to the other screen.
    fn along(&self) -> Option<&str> {
        match &self.then {
            Then::Fly(source) => Some(source),
            Then::Nothing | Then::Use(_) => None,
        }
    }
}

/// A press on the room of a resting camera: the node and the point.
pub(crate) struct Press {
    node: String,
    at: [f64; 2],
}

impl Construct {
    /// A click on the room of a resting camera makes its screen the one in
    /// use, and the window of a clicked picture gets the keyboard; whether
    /// the event was one of such a room. The click itself reaches no
    /// program. A press on a window that a resting camera is in goes to the
    /// program, and the screen changes at once: the core tells of no release
    /// over a window, and the window keeps its place, so the press goes on.
    pub(crate) fn rest_input(&mut self, event: &Event) -> Result<bool, ClientError> {
        match event {
            Event::PointerPressed {
                node,
                button,
                position,
                .. // injected: Construct::event drops an injected pointer event first
            } if self.rests.screen_of(node).is_some() => {
                self.rests.press = (*button == BTN_LEFT).then(|| Press {
                    node: node.clone(),
                    at: *position,
                });
                Ok(true)
            }
            Event::PointerPressed {
                node, .. // injected: Construct::event drops an injected pointer event first
            } if self.rests.screen_with(node).is_some() => {
                self.rt.conn.apply(vec![focus::give(node.clone())])?;
                self.goes_to_its_screen(node)
            }
            Event::InputButton {
                state: PressState::Pressed,
                position,
                .. // injected: Construct::event drops an injected pointer event first
            } => Ok(self.rests.list.iter().any(|rest| rest.has(*position))),
            Event::PointerReleased {
                node, position, .. // injected: Construct::event drops an injected pointer event first
            } => {
                let Some(press) = self.rests.press.take() else {
                    return Ok(false);
                };
                let far = (position[0] - press.at[0]).hypot(position[1] - press.at[1]);
                if press.node == *node && far <= CLICK {
                    self.rest_clicked(node)?;
                }
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn rest_clicked(&mut self, node: &str) -> Result<(), ClientError> {
        let Some(output) = self.rests.screen_of(node) else {
            return Ok(());
        };
        let clicked = self.panes.iter().find(|pane| {
            let picture = crate::rest::picture_of(pane).texture();
            picture.is_some_and(|id| twin_id(&output, &id) == node)
        });
        let then = clicked.map_or(Then::Nothing, |pane| Then::Use(pane.source.clone()));
        self.use_screen(Wish { output, then })
    }

    /// Makes the screen the one in use on which the window `surface` is in
    /// full view already; false when there is none.
    pub(crate) fn goes_to_its_screen(&mut self, surface: &str) -> Result<bool, ClientError> {
        let Some(output) = self.rests.screen_with(surface) else {
            return Ok(false);
        };
        let then = Then::Use(surface.to_owned());
        self.use_screen(Wish { output, then }).map(|()| true)
    }

    /// A window asks for full screen, or for the end of it. The one in use
    /// may name the screen `output` for it, as a film or a presentation
    /// does: it goes there with the person. The window that they were in as
    /// it opened keeps this screen.
    pub(crate) fn fills(
        &mut self,
        surface: &str,
        on: bool,
        output: Option<String>,
    ) -> Result<(), ClientError> {
        self.full_screen(surface, on)?;
        let there = on && self.inside().as_deref() == Some(surface);
        let Some(output) = output.filter(|name| there && self.rests.shows(name)) else {
            return Ok(());
        };
        let came = |g: &crate::Glide| g.into.as_ref().is_some_and(|f| f.back != g.from);
        let left = self.recent.latest_but(surface);
        let left = left.filter(|_| self.glide.as_ref().is_some_and(came));
        if let Some(i) = left.and_then(|s| self.panes.iter().position(|p| p.window() == Some(s))) {
            self.fly_in(i)?;
        }
        let then = Then::Fly(surface.to_owned());
        self.use_screen(Wish { output, then })
    }

    /// The keys of the screens: the next one, the one before, and the next
    /// one with the window in use. They do nothing with one screen.
    pub(crate) fn screen_key(&mut self, key: Own) -> Result<(), ClientError> {
        let Some(output) = self.screen_beside(key != Own::PreviousScreen)? else {
            return Ok(());
        };
        let window = (self.inside())
            .or_else(|| self.focus().map(|i| self.panes[i].source.clone()))
            .filter(|_| key == Own::ToNextScreen);
        let then = window.map_or(Then::Nothing, Then::Fly);
        self.use_screen(Wish { output, then })
    }

    /// The screen after the one in use, or before it, in the order of the
    /// core, among those that a camera of the construct shows.
    fn screen_beside(&mut self, next: bool) -> Result<Option<String>, ClientError> {
        let Some(used) = self.output.as_ref().map(|o| o.name.clone()) else {
            return Ok(None);
        };
        let mut names: Vec<String> = (self.rt.outputs()?.into_iter().map(|o| o.name))
            .filter(|name| *name == used || self.rests.shows(name))
            .collect();
        if !next {
            names.reverse();
        }
        let at = names.iter().position(|name| *name == used);
        let beside = at.map(|at| (at + 1) % names.len());
        Ok(beside.map(|i| names.swap_remove(i)).filter(|n| *n != used))
    }

    /// Whether the hand holds a pane, the space or the cube.
    fn hand_holds(&self) -> bool {
        let cube = (self.cube.as_ref()).is_some_and(crate::cube::Host::is_held);
        self.drag.is_some() || self.moving.is_some() || cube
    }

    fn use_screen(&mut self, wish: Wish) -> Result<(), ClientError> {
        if self.hand_holds() {
            return Ok(());
        }
        self.close_overlays()?;
        self.stride = None;
        self.rests.wish = Some(wish);
        self.follow_the_wish()
    }

    /// Changes the screen in use once the camera rests, and sends it out of
    /// the face that it is in, or of the window that goes along. Called
    /// after each event and each frame.
    pub(crate) fn follow_the_wish(&mut self) -> Result<(), ClientError> {
        if self.rests.wish.is_none() || self.glide.is_some() || self.cube_turns() {
            return Ok(());
        }
        if self.overview.is_some() {
            return self.leave_overview();
        }
        if self.cube_in_use() {
            return self.mode_act(Act::StepBack, crate::modes::By::Person);
        }
        let along = self.rests.wish.as_ref().and_then(Wish::along);
        if along.is_some() && self.inside().as_deref() == along {
            return self.leave_window();
        }
        let Some(wish) = self.rests.wish.take().filter(|_| !self.hand_holds()) else {
            return Ok(());
        };
        self.stride = None;
        self.close_overlays()?;
        if !self.change_screens(&wish.output)? {
            return Ok(());
        }
        self.then(&wish.then)
    }

    fn then(&mut self, then: &Then) -> Result<(), ClientError> {
        let (Then::Use(source) | Then::Fly(source)) = then else {
            self.keys_for_the_view()?;
            let launcher = self.launcher_window.clone().map(focus::give);
            return self.rt.conn.apply(launcher.into_iter().collect());
        };
        let Some(i) = self.panes.iter().position(|p| p.source == *source) else {
            return self.keys_for_the_view();
        };
        if let Some(dialog) = self.rests.dialogs.remove(source)
            && let Some(i) = self.panes.iter().position(|p| p.source == dialog)
        {
            return self.fly_in(i);
        }
        let elsewhere = self.rests.screen_with(source).is_some();
        let beside = self.inside().is_some_and(|inside| inside != *source);
        if elsewhere || beside || matches!(then, Then::Fly(_)) {
            return self.fly_in(i);
        }
        if self.own_window(source) {
            self.walk_keys = false;
            self.core_focus = Some(source.clone());
            self.rt.conn.apply(vec![focus::give(source.clone())])?;
            self.regrab()?;
            return self.frame();
        }
        self.keys_for_the_view()
    }

    /// The keyboard goes to what the camera is in, else to the walk: never
    /// does it stay on the screen that the person left.
    fn keys_for_the_view(&mut self) -> Result<(), ClientError> {
        let own = self.flown.as_ref().map(|flown| flown.surface.clone());
        if let Some(source) = own.filter(|source| self.own_window(source)) {
            return self.then(&Then::Use(source));
        }
        self.core_focus = None;
        let walk = self.keys_to_the_walk();
        self.rt.conn.apply(vec![walk])?;
        match self.flown.take() {
            Some(flown) => self.snap(flown),
            None => self.regrab(),
        }
    }

    /// The camera in use and the one of the screen `name` change their
    /// places; false when no camera rests there. The room that the person
    /// leaves shows as pictures before the space goes, and the pictures of
    /// the other one go after it came, so no screen is ever empty. No room
    /// stays on a screen that another look claims.
    fn change_screens(&mut self, name: &str) -> Result<bool, ClientError> {
        let Some(used) = self.output.clone() else {
            return Ok(false);
        };
        if !self.rests.shows(name) {
            return Ok(false);
        }
        let old = used.name.clone();
        let here = (used, self.lens, self.pose, self.flown.take());
        let Some((there, left)) = self.rests.change(name, here) else {
            return Ok(false);
        };
        self.draw_rests()?;
        let (output, lens, pose, flown) = there;
        (self.lens, self.pose, self.flown) = (lens, pose, flown);
        self.output = Some(output.clone());
        (self.hovered, self.pointer, self.chat) = (None, None, None);
        let mut commands = vec![Command::Move {
            id: NAME.into(),
            parent: Some(overlay_id(&output.name)),
            index: None,
        }];
        commands.extend(self.sized(&output));
        commands.extend(self.panes.iter().flat_map(|p| self.placed(p)));
        commands.extend(self.cylinder_places());
        commands.extend(self.windows_change(&old));
        self.frame_with(commands)?;
        self.rt
            .conn
            .apply(vec![Command::Remove { id: left, to: None }])?;
        self.build()?;
        self.regrab()?;
        self.draw_hints()?;
        self.sync_rests()?;
        Ok(true)
    }
}

#[cfg(test)]
#[path = "screens_tests.rs"]
pub(crate) mod tests;
