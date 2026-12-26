use std::convert::Infallible;

use super::{Action, ClientError, Command, Mc, PressState, Query};
use crate::config::Look;
use crate::region::{DOORS, Region};
use chora_kit::actions::System;
use chora_kit::actions::perform::{Failure, Host};

impl Mc {
    /// A drag (D55): the press takes the window of mc that asked for a
    /// move, else the window of the scene that shows, and a release on the claim of another window manager hands the
    /// window to that one. Elsewhere the window stays; mc moves none.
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
            let shown = || self.windows.get(self.current.as_deref()?).cloned();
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
            Ok(None) => return,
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
        let next = match look {
            Look::NextScene => names[(at + 1) % names.len()].clone(),
            Look::PreviousScene => names[(at + names.len() - 1) % names.len()].clone(),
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

/// The scroll of a finger or a roll that makes one step of the volume, in
/// logical pixels.
const NOTCH: f64 = 40.0;
/// A pause after which a scroll event starts a new gesture and drops the
/// rest of the last one.
const GESTURE_GAP: std::time::Duration = std::time::Duration::from_millis(300);

impl Mc {
    /// How many steps of the volume a scroll event makes, positive down
    /// (rmm2-3): a wheel makes one per notch (`discrete`), a finger or a
    /// roll adds its `dy` up to one per [`NOTCH`] pixels, so that a swipe
    /// of a touchpad never goes from the middle to the end in one gesture.
    /// `now` is the time of the event.
    pub(crate) fn wheel_steps(
        &mut self,
        dy: f64,
        discrete: [f64; 2],
        source: chora_scene::ScrollSource,
        now: std::time::Instant,
    ) -> i32 {
        let notches = match source {
            chora_scene::ScrollSource::Wheel if discrete[1] != 0.0 => discrete[1],
            _ => dy / NOTCH,
        };
        let fresh = self.wheel_at.is_none_or(|at| now - at > GESTURE_GAP);
        self.wheel_at = Some(now);
        if fresh || notches * self.wheel_acc < 0.0 {
            self.wheel_acc = 0.0;
        }
        self.wheel_acc += notches;
        let mut steps = 0;
        while self.wheel_acc.abs() >= 1.0 {
            let sign = self.wheel_acc.signum();
            steps += if sign < 0.0 { -1 } else { 1 };
            self.wheel_acc -= sign;
        }
        steps
    }

    /// The hit token of the door that the keys reached.
    pub(crate) fn door_hit(&self) -> Option<String> {
        self.door_focus.map(|i| format!("door:{}", DOORS[i]))
    }

    /// The id that the door `door` has in the current set of the column.
    fn door_base(&self, door: &str) -> String {
        format!("{}-doors-{door}", self.region_id(Region::Right))
    }

    /// Whether the doors of the column show: the column is not hidden and the
    /// full key list does not stand in their place.
    fn doors_show(&mut self) -> bool {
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
        let steps = self.wheel_steps(dy, discrete, source, std::time::Instant::now());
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

    /// Closes the window with the keyboard, when it is one of mc, else the
    /// window of the page that shows.
    fn close(&mut self) -> Result<(), Infallible> {
        let ours = |s: &String| {
            let mut all = self.windows.values().chain(self.docks.values());
            all.any(|w| w == s)
        };
        let focused = self.rt.conn.focused_surface().ok().flatten();
        let window = (focused.map(|node| node.id).filter(ours))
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
        match started {
            Some(_) => Ok(()),
            None => self.failed(Failure::NotStarted(command.to_owned())),
        }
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
    /// stays with mc, as a give of the person keeps it (D119).
    fn give(&mut self, to: &str) -> Result<(), Infallible> {
        let focused = self.rt.conn.focused_surface().ok().flatten();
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
        if self.keys == crate::keys::List::Six {
            self.sheet_gives_keyboard();
        } else if let Err(err) = self.sheet_takes_keyboard() {
            crate::log::log_warn!("keys: {err}");
        }
        if self.keys == crate::keys::List::All && self.chat == crate::Chat::Open {
            self.chat_close();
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
