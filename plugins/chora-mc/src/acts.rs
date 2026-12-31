use std::convert::Infallible;

use super::{Action, ClientError, Command, Mc, PressState, Query};
use crate::config::Look;
use crate::region::{DOORS, Region};
use chora_kit::actions::System;
use chora_kit::actions::perform::{Failure, Host};

impl Mc {
    /// A drag (D55): the press takes the window of mc that asked for a
    /// move, else the window of the scene that shows, and a release on the claim of another window manager hands the
    /// window to that one. On another screen of mc its page goes there;
    /// elsewhere the window stays.
    pub(crate) fn drag(
        &mut self,
        binding: &str,
        state: PressState,
        point: [f64; 2],
        on: Option<String>,
    ) {
        if !matches!(self.rt.action(binding), Some(Action::System(System::Drag))) {
            return;
        }
        if state == PressState::Pressed {
            if binding == chora_kit::give::MOVE {
                self.dragged = on;
                return;
            }
            let used = self.screen_in_use().ok().flatten();
            let shown = || self.windows.get(self.page_on(&used?)?).cloned();
            self.dragged = on
                .filter(|s| self.windows.values().any(|w| w == s))
                .or_else(shown);
            return;
        }
        let Some(surface) = self.dragged.take() else {
            return;
        };
        let given = match self.rt.conn.claimant_at(point) {
            Ok(Some(to)) => self.give(chora_kit::give::Give {
                surface: surface.clone(),
                to,
                grab: None,
                stay: false,
            }),
            Ok(None) => return self.dropped_at(&surface, point),
            Err(err) => Err(err),
        };
        if let Err(err) = given {
            crate::log::log_warn!("{surface} stays: {}", err.message);
        }
    }

    pub fn act(&mut self, binding: &str) {
        if let Some(action) = self.rt.action(binding).cloned() {
            self.perform(action);
        }
    }

    pub fn perform(&mut self, action: Action) {
        match action {
            Action::System(system) => {
                let Ok(()) = chora_kit::actions::perform::perform(self, &system);
            }
            Action::Look(look) => self.turn(look),
        }
    }

    /// Does an action of mc: a scene, or a region.
    pub(crate) fn turn(&mut self, look: Look) {
        let names = self.order();
        let at = self
            .current
            .as_ref()
            .and_then(|c| names.iter().position(|n| n == c))
            .unwrap_or(0);
        let turned = |step: usize| {
            let mut round = (1..=names.len()).map(|n| &names[(at + n * step) % names.len()]);
            round.find(|name| !self.elsewhere(name)).cloned()
        };
        let next = match look {
            Look::NextScene | Look::PreviousScene => {
                let back = matches!(look, Look::PreviousScene);
                let Some(next) = turned(if back { names.len() - 1 } else { 1 }) else {
                    return;
                };
                next
            }
            Look::Back => return self.step_back(),
            Look::Swallow => return,
            Look::Scene(name) => name,
            Look::Toggle(region) => {
                if let Err(err) = self.toggle(region, None, true) {
                    crate::log::log_warn!("toggle {}: {err}", region.name());
                }
                return;
            }
            Look::Solo { content, region } => {
                if let Err(err) = self.solo(&content, region, None, true) {
                    crate::log::log_warn!("solo {content}: {err}");
                }
                return;
            }
        };
        if let Err(err) = self.show(&next, true) {
            crate::log::log_warn!("{next}: {}", err.message);
        }
    }
}

impl Mc {
    /// The hit token of the door that the keys reached.
    pub(crate) fn door_hit(&self) -> Option<String> {
        self.door_focus.map(|i| format!("door:{}", DOORS[i]))
    }

    /// The id that the door `door` has in the current set of the column.
    fn door_base(&self, door: &str) -> String {
        format!("{}-doors-{door}", self.region_id(Region::Right))
    }

    /// Whether the doors of the column show on the screen at hand: the column
    /// is not hidden and the full key list does not stand in their place.
    fn doors_show(&mut self) -> bool {
        if !self.at_main() {
            return false;
        }
        let query = Query::new(format!("id:{}-hit", self.door_base(DOORS[0])));
        let found: Result<Vec<serde_json::Value>, ClientError> =
            self.rt.conn.call("scene.query", query);
        found.is_ok_and(|nodes| nodes.first().is_some_and(|n| n["visible"] == true))
    }

    /// Shows the mark of the door that the keys reached, and of no other.
    fn door_marks(&mut self) {
        let commands = (DOORS.iter().enumerate())
            .map(|(i, door)| {
                crate::region::mark_shown(&self.door_base(door), self.door_focus == Some(i))
            })
            .collect();
        if let Err(err) = self.apply(commands) {
            crate::log::log_warn!("door marks: {err}");
        }
    }

    /// A key without a modifier on a page that holds the keyboard, for the
    /// doors of the column, so that a remote with arrows, Return and Escape
    /// reaches Programs, Lock, Power, Screenshot, Settings and Volume (mc-68): Down
    /// goes to the first door when the page has no more to scroll and on to
    /// the next, Up back, Return acts like a click, Left and Right set the
    /// volume on its door, Escape leaves. A program that Return starts
    /// leaves the keyboard on its page (mc-65); a click on Programs gives it
    /// to the program. True when the key was for a door.
    pub(crate) fn door_key(&mut self, key: &str) -> bool {
        let last = DOORS.len() - 1;
        if self.door_focus.is_some() && !self.doors_show() {
            self.door_focus = None;
        }
        let at = self.door_focus;
        let next = match (key, at) {
            ("Down", None) if self.page_scrolls_on() || !self.doors_show() => return false,
            ("Down", None) => Some(0),
            ("Down", Some(i)) => Some((i + 1).min(last)),
            ("Up", Some(0)) | ("Escape", Some(_)) => None,
            ("Up", Some(i)) => Some(i - 1),
            ("Return", Some(i)) => {
                self.door(DOORS[i]);
                self.door_start = (DOORS[i] == "programs").then(std::time::Instant::now);
                return true;
            }
            ("Left" | "Right", Some(i)) if i == last => {
                let change = if key == "Right" {
                    chora_kit::volume::Change::Up
                } else {
                    chora_kit::volume::Change::Down
                };
                self.change_volume(change, true);
                return true;
            }
            ("Left" | "Right", Some(_)) => {
                self.door_focus = None;
                self.door_marks();
                return false;
            }
            _ => return false,
        };
        self.door_focus = next;
        self.door_marks();
        true
    }

    /// Whether the page that shows has more to scroll down.
    fn page_scrolls_on(&self) -> bool {
        let Some(name) = self.current.as_deref() else {
            return false;
        };
        let at = self.scroll.get(name).copied().unwrap_or_default();
        at + 1.0 < self.scroll_most(name)
    }

    /// A wheel over a node: over the volume door it raises the level
    /// (up) or lowers it (down) by a step, as the volume keys do, the
    /// mouse path of the remote's volume (rpx1-15); elsewhere it
    /// scrolls the page under it.
    pub(crate) fn wheel(
        &mut self,
        node: &str,
        dy: f64,
        discrete: [f64; 2],
        source: chora_scene::ScrollSource,
    ) -> Result<(), ClientError> {
        if !node.ends_with("-doors-volume-hit") && !node.starts_with(crate::level::LEVEL) {
            return self.scroll_page(node, dy);
        }
        let steps = (self.wheel).steps(dy, discrete, source, std::time::Instant::now());
        let change = if steps < 0 {
            chora_kit::volume::Change::Up
        } else {
            chora_kit::volume::Change::Down
        };
        for _ in 0..steps.abs() {
            self.change_volume(change, true);
        }
        Ok(())
    }
}

/// What mc does for the actions of every look that it has: the volume, the
/// chat and the key list. The rest has no meaning in mc.
impl Host for Mc {
    type Error = Infallible;

    /// The door in the column says the level; a notice only without it.
    fn volume(&mut self, change: chora_kit::volume::Change) -> Result<(), Infallible> {
        self.change_volume(change, self.column_box().is_none());
        Ok(())
    }

    /// Closes the window with the keyboard, when it is one of mc in sight,
    /// else the window of the page that shows.
    fn close(&mut self) -> Result<(), Infallible> {
        let focused = self.rt.conn.focused_surface().ok().flatten();
        let window = (focused.map(|node| node.id))
            .filter(|surface| self.in_sight(surface))
            .or_else(|| self.windows.get(self.current.as_deref()?).cloned());
        if let Some(surface) = window
            && let Err(err) = self.apply(vec![Command::Close { surface }])
        {
            crate::log::log_warn!("close: {err}");
        }
        Ok(())
    }

    /// The key of the screencast: the door of the task card.
    fn screencast(&mut self) -> Result<(), Infallible> {
        self.screencast_door("key");
        Ok(())
    }

    /// `fuzzel` is the Apps list of kit, which says "Nothing found" for
    /// text that matches nothing; the real fuzzel closes without a word
    /// (mc-44). Another command runs as it is.
    fn run(&mut self, command: &str) -> Result<(), Infallible> {
        self.door_start = None;
        let command = &self.themed(command);
        let token = self.rt.conn.activation_token();
        let started =
            chora_kit::launch::start(&chora_kit::shared::launcher(command), token.as_deref());
        let Some((token, _)) = started else {
            return self.failed(Failure::NotStarted(command.to_owned()));
        };
        self.starts.note(&token, std::time::Instant::now(), ());
        Ok(())
    }

    /// The power menu of the shared script with the fuzzel of mc as its
    /// menu, in the colors of the theme (rpx1-10); plain when the config
    /// of the menus is not written.
    fn power(&mut self) -> Result<bool, Infallible> {
        let Some(command) = chora_kit::shared::command("power", &[]) else {
            return Ok(false);
        };
        let token = self.rt.conn.activation_token();
        let started = chora_kit::launch::start(&self.themed(&command), token.as_deref());
        Ok(started.is_some())
    }

    /// Gives the focused window to the look `to`, or, while the page holds
    /// the keyboard (mc-65), the window of the page that shows: the keyboard
    /// stays with mc, as a give of the person keeps it (D119). A window of
    /// a hidden page, which keeps the focus while the chat has the keyboard,
    /// stays.
    fn give(&mut self, to: &str) -> Result<(), Infallible> {
        let focused = (self.rt.conn.focused_surface().ok().flatten())
            .filter(|node| !self.holds(&node.id) || self.in_sight(&node.id));
        let page = (self.current.as_ref()).and_then(|name| self.windows.get(name).cloned());
        let node = focused.or_else(|| {
            let id = page?;
            self.rt
                .conn
                .query(&format!("id:{id}"))
                .ok()?
                .into_iter()
                .next()
        });
        match chora_kit::give::window(self, node.as_ref(), to) {
            Ok(_) => Ok(()),
            Err(err) => self.failed(Failure::NotGiven {
                to: to.to_owned(),
                why: err.message,
            }),
        }
    }

    fn keys(&mut self) -> Result<(), Infallible> {
        if let Err(err) = self.rows_close() {
            crate::log::log_warn!("settings: {err}");
        }
        self.keys = self.keys.flip();
        if self.keys == crate::keys::List::All {
            self.chat_gives_way();
        }
        let done = if self.keys == crate::keys::List::Six {
            self.sheet_gives_keyboard();
            self.sheet_returns_column()
        } else {
            (self.sheet_takes_keyboard()).and_then(|()| self.sheet_brings_column())
        };
        if let Err(err) = done {
            crate::log::log_warn!("keys: {err}");
        }
        if let Err(err) = self.render() {
            crate::log::log_warn!("keys: {err}");
        }
        Ok(())
    }

    fn shared_settings(&mut self) -> Result<(), Infallible> {
        if let Err(err) = self.rows_toggle() {
            crate::log::log_warn!("settings: {err}");
        }
        Ok(())
    }

    fn chat(&mut self) -> Result<(), Infallible> {
        self.chat_with(None);
        Ok(())
    }

    fn failed(&mut self, failure: Failure) -> Result<(), Infallible> {
        match failure {
            Failure::NoScript(script) => {
                self.notice(&script, "The shared script is not installed.");
            }
            Failure::NotStarted(_) => {}
            Failure::NotGiven { to, why } => crate::log::log_warn!("give to {to}: {why}"),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
