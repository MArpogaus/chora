//! Handing windows to other window managers and dragging windows with the pointer.

use crate::{Tiling, commands::taken, config::Action, only};
use chora_kit::{actions::System, effects::Target, give::Give, runtime, wm::Why};
use chora_scene::{
    GivenGrab,
    ipc::{ClientError, PressState, RpcError},
};

use serde_json::Value;

impl Tiling {
    /// `window.give`: hands a window to another window manager, and
    /// answers with its id.
    pub(super) fn give(&mut self, params: Value) -> Result<Value, RpcError> {
        let Give {
            surface,
            to,
            grab,
            stay,
        } = runtime::params(params)?;
        if stay && grab.is_none() {
            return self.hand_kept(&surface, &to);
        }
        self.hand_dragged(&surface, &to, grab)
    }

    /// A give of the person (a give key, the Looks door, the Apps rows,
    /// D119): as [`Self::hand`], and the keyboard stays with tiling when
    /// `to` is on another output ([`Self::keep_keys`]); when the receiver
    /// refuses, the window takes the keyboard back.
    pub(super) fn hand_kept(&mut self, surface: &str, to: &str) -> Result<Value, RpcError> {
        let kept = self.keep_keys(surface, to).map_err(RpcError::rejected)?;
        let given = self.hand_dragged(surface, to, None);
        if given.is_err() && kept {
            let back = self.focus.to(Some(surface.into()));
            self.apply(vec![back]).map_err(RpcError::rejected)?;
        }
        given
    }

    /// A press of `move` that came with a window and its drag from
    /// another window manager: the pointer holds the point of the window
    /// that the giver names, kept inside the window, and the window
    /// wobbles on from its springs.
    pub(super) fn take_given_drag(&mut self, grab: Option<GivenGrab>) {
        let (Some(grab), Some((id, _))) = (grab, self.dragged.clone()) else {
            return;
        };
        let size = self.target(&id, [0.0; 2]).map_or([0.0; 2], |t| t.size);
        let point = [0, 1].map(|axis| grab.point[axis].clamp(0.0, size[axis].max(0.0)));
        self.dragged = Some((id.clone(), point));
        self.springs = grab.wobble.map(|springs| (id, springs));
    }

    /// Hands a window to the window manager `to` with a remove with `to`
    /// (D55), as automation, the voice and MCP do; the receiver gives it
    /// the focus. The answer of `window.give`.
    pub(super) fn hand(&mut self, surface: &str, to: &str) -> Result<Value, RpcError> {
        self.hand_dragged(surface, to, None)
    }

    /// As [`Self::hand`]; with `grab` the drag of the window goes too,
    /// with the springs of its wobble unless the caller sent some, and
    /// the drag of tiling ends.
    pub(super) fn hand_dragged(
        &mut self,
        surface: &str,
        to: &str,
        mut grab: Option<GivenGrab>,
    ) -> Result<Value, RpcError> {
        only(self.wm.has(surface), || {
            format!("tiling has no window {surface}")
        })?;
        let bent = self.bent.remove(surface);
        if let (Some(grab), Some(target)) = (&mut grab, &bent) {
            let springs = self.effects.springs(surface, target);
            grab.wobble = grab.wobble.take().or(springs);
        }
        if let Some(flat) = self.effects.unbend(surface, surface) {
            self.apply(vec![flat]).map_err(RpcError::rejected)?;
        }
        let dragged = grab.is_some();
        let (answer, given) = (self.book).hand(&mut self.rt.conn, surface, to, grab)?;
        if dragged {
            self.dragged.take_if(|(id, _)| id == surface);
        }
        self.focus.gave(surface);
        self.settle(given).map_err(RpcError::rejected)?;
        self.forget_window(surface, &Why::Given(to.into()));
        self.relayout().map_err(RpcError::rejected)?;
        Ok(answer)
    }

    /// The keyboard stays where the person looks (D119), for a give of the
    /// person ([`Self::hand_kept`]):
    /// before the focused window goes to a look whose claim lies on no
    /// part of the output of the window, the window focused before it
    /// takes the keyboard, or without one the desktop of tiling, its root
    /// node. Its own transaction comes first, so that the receiver hears of
    /// the holder before the window comes and leaves the keyboard there.
    /// A query that fails keeps nothing. True when tiling kept it.
    pub(super) fn keep_keys(&mut self, surface: &str, to: &str) -> Result<bool, ClientError> {
        let held = !self.focus.lost && self.focus.surface.as_deref() == Some(surface);
        let Some(area) = self.wm.output_box_of(surface).filter(|_| held) else {
            return Ok(false);
        };
        if self.rt.conn.claims_over(to, area).unwrap_or(true) {
            return Ok(false);
        }
        let next = self.wm.focused_without(surface).map(String::from);
        let keep = self.focus.keep(next, crate::NAME);
        self.apply(vec![keep]).map(|()| true)
    }

    /// Whether a binding drags: the one of `drag`, or `move`, the
    /// interactive move of a client, for example from its title bar.
    pub(super) fn drags(&self, binding: &str) -> bool {
        matches!(self.rt.action(binding), Some(Action::System(System::Drag)))
    }

    /// A drag: the press takes the window that asked for a move, else the
    /// window under the pointer, and a release outside the claim of tiling
    /// hands it to the window manager whose claim holds the point (D55).
    /// Without one there, the window stays.
    ///
    /// Back from where the pointer left it.
    pub(super) fn drag(
        &mut self,
        binding: &str,
        state: PressState,
        point: [f64; 2],
        asked: Option<String>,
    ) {
        if !self.drags(binding) {
            return;
        }
        if state == PressState::Pressed {
            if let Some((old, _)) = self.dragged.take() {
                self.effects.release(&old);
            }
            if let Some(id) = taken(asked, |id| self.wm.has(id), || self.window_at(point)) {
                self.hold(id, point);
            }
            return;
        }
        self.let_go(point);
    }

    /// A drag of a window starts at a point of it, and it gets the focus.
    pub(super) fn hold(&mut self, id: String, point: [f64; 2]) {
        self.wm.focus(&id);
        let [x, y] = (self.sent.get(&id))
            .and_then(|p| p.at)
            .map_or(point, |at| at.map(f64::from));
        self.dragged = Some((id, [point[0] - x, point[1] - y]));
    }

    /// The button of a drag goes up at a point: a window that tiles goes to
    /// the output there.
    pub(super) fn let_go(&mut self, point: [f64; 2]) {
        let Some((surface, _)) = self.dragged.take() else {
            return;
        };
        self.effects.release(&surface);
        if self.wm.output_at(point).is_some() {
            self.wm.drop_at(&surface, point);
            return;
        }
        let given = match self.rt.conn.claimant_at(point) {
            Ok(Some(to)) => self.hand(&surface, &to).map(drop),
            Ok(None) => Err(RpcError::rejected("no claim there")),
            Err(err) => Err(err),
        };
        if let Err(err) = given {
            crate::log::log_warn!("chora-tiling: {surface} stays: {}", err.message);
            self.wm.put_at(&surface, None);
        }
    }

    /// A move of a drag: a window that does not tile follows the pointer.
    /// True when it moved.
    pub(super) fn drag_to(&mut self, binding: &str, point: [f64; 2]) -> bool {
        self.drags(binding) && self.pull(point)
    }

    /// The dragged window follows the pointer. True when it moved.
    #[allow(clippy::cast_possible_truncation, reason = "scene coordinates")]
    pub(super) fn pull(&mut self, [px, py]: [f64; 2]) -> bool {
        let Some((id, [dx, dy])) = self.dragged.clone() else {
            return false;
        };
        let at = [(px - dx).round() as i32, (py - dy).round() as i32];
        let placed = self.wm.place(&id, at, [px, py]);
        if placed {
            self.bend(&id, at.map(f64::from), [px, py]);
        }
        placed
    }

    /// The window as the effects bend it: at an origin, with its size.
    pub(super) fn target(&self, id: &str, origin: [f64; 2]) -> Option<Target> {
        let window = self.wm.windows.iter().find(|w| w.id == id)?;
        let size = self.sent.get(id).and_then(|p| p.size).or(window.size)?;
        Some(Target {
            node: id.into(),
            origin,
            size: size.map(f64::from),
            set_size: false,
        })
    }

    /// A dragged window wobbles: it starts to at the first move, and each
    /// move bends its mesh.
    pub(super) fn bend(&mut self, id: &str, origin: [f64; 2], pointer: [f64; 2]) {
        let Some(target) = self.target(id, origin) else {
            return;
        };
        if !self.effects.wobbles(id) {
            let springs = self.springs.take_if(|(of, _)| of == id).map(|(_, s)| s);
            (self.effects).grab_given(id, &target, pointer, springs.as_ref());
        }
        let mesh = self.effects.motion(id, &target);
        self.meshes.extend(mesh);
        if self.effects.wobbles(id) {
            self.bent.insert(id.into(), target);
        }
    }
}
