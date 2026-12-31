//! `input.inject`: synthetic input of agents (D33). It needs a grant of the
//! user and fails while the session is locked, so that no client types into
//! the lock screen. Injected keys never reach the safety layer (D23); the
//! grabs of plugins see them. Keys and buttons that a request leaves down
//! go up at its end, so that no key sticks. A press with `hold`
//! stays down until a later event releases it.
//!
//! Every executed request shows a small yellow mark of the core next to
//! the pointer, gone 500 ms after the last injected event (D23).
//!
//! Key names and text resolve through the first layout of the keymap: a
//! character needs a key of that layout, with Shift or `AltGr` at most.
//! A text goes whole as one commit to the focus with an enabled text
//! input, so it also carries characters the keymap cannot reach.

use std::{collections::HashMap, time::Duration};

use crate::{
    input,
    ipc::{keysym, params_of},
    output::output_area,
    render::{node_size, node_under, project_point},
    state::State,
};
use chora_scene::{
    Binding, MARK_SIDE, Node, NodeKind, Transform,
    ipc::{Capability, Inject, InjectEvent, Key, PressState, RpcError},
};

use serde_json::Value;
use smithay::{
    backend::input::{ButtonState, InputTime, KeyState},
    input::keyboard::{Keycode, Keysym, xkb},
    utils::{Logical, Point, Rectangle},
    wayland::text_input::TextInputSeat,
};

/// The most events of one request.
const MAX_EVENTS: usize = 256;
/// The longest text of one request, in characters, over all its events.
const MAX_TEXT: usize = 4096;
/// The most steps of one request: key presses and releases, moves, button
/// presses and scrolls.
const MAX_STEPS: usize = 32_768;
/// The offset of XKB key codes from Linux key codes.
const XKB_OFFSET: u32 = 8;
/// How long the injection mark stays after the last injected event (D23).
const MARK_FOR: Duration = Duration::from_millis(500);
/// The distance of the mark from the pointer, in logical pixels.
const MARK_GAP: f64 = 8.0;

/// One step of an injection, with its keys and points resolved.
#[derive(Debug, Clone, PartialEq)]
enum Step {
    Move(Point<f64, Logical>),
    /// The button, its state, and whether a press stays down at the end.
    Button(u32, ButtonState, bool),
    Scroll(f64, f64),
    Key(Keycode, KeyState, bool),
    /// A text for the text input of the focus, and the keys that type it;
    /// without keys, or while a modifier is down, it goes as one commit.
    Commit(String, Vec<Step>),
}

impl State {
    /// `input.inject`. Checks every event before the first one runs.
    pub fn ipc_inject(&mut self, conn: u64, params: Value) -> Result<Value, RpcError> {
        self.check_grant(conn, Capability::InputInject)?;
        if self.lock.is_some() {
            return Err(RpcError::rejected("the session is locked"));
        }
        let inject: Inject = params_of(params)?;
        if inject.events.len() > MAX_EVENTS {
            return Err(RpcError::limit_reached(format!(
                "a request has at most {MAX_EVENTS} events"
            )));
        }
        let needs_keys = inject.events.iter().any(|e| {
            matches!(
                e,
                InjectEvent::Key {
                    key: Key::Name(_),
                    ..
                } | InjectEvent::Shortcut { .. }
                    | InjectEvent::Text { .. }
            )
        });
        let keys = if needs_keys {
            Some(Keys::of(self).map_err(RpcError::rejected)?)
        } else {
            None
        };
        let text: usize = inject
            .events
            .iter()
            .map(|e| match e {
                InjectEvent::Text { text } => text.chars().count(),
                _ => 0,
            })
            .sum();
        if text > MAX_TEXT {
            return Err(RpcError::limit_reached(format!(
                "a request types at most {MAX_TEXT} characters"
            )));
        }
        let mut steps = Vec::new();
        for event in &inject.events {
            steps.extend(
                self.steps(event, keys.as_ref())
                    .map_err(RpcError::rejected)?,
            );
        }
        if steps.len() > MAX_STEPS {
            return Err(RpcError::limit_reached(format!(
                "a request has at most {MAX_STEPS} steps"
            )));
        }
        if inject.dry_run {
            return Ok(Value::Null);
        }
        self.forget_real_button();
        self.run_steps(&steps);
        self.mark_injection();
        Ok(Value::Null)
    }

    /// Shows the injection mark (D23): a small yellow rect of the core
    /// next to the pointer and on its output, gone `MARK_FOR` after the
    /// last injected
    /// event. The mark belongs to the core, so no client can remove it.
    fn mark_injection(&mut self) {
        let until = self.time.now() + MARK_FOR;
        self.inject_mark = Some(until);
        let _ = self.expire_at(until);
        if let Some(spot) = self.screen_spot(self.pointer_layout) {
            let size = output_area(&spot.output).size.to_f64();
            let at = [
                (spot.local.x + MARK_GAP).min(size.w - MARK_SIDE),
                (spot.local.y + MARK_GAP).min(size.h - MARK_SIDE),
            ];
            self.scene.show_injection(&spot.output.name(), at);
        }
    }

    /// Removes the injection mark.
    pub(crate) fn unmark_injection(&mut self) {
        self.inject_mark = None;
        self.scene.remove_injection();
    }

    /// The steps of one event.
    fn steps(&self, event: &InjectEvent, keys: Option<&Keys>) -> Result<Vec<Step>, String> {
        let keys = || keys.ok_or_else(|| String::from("no keymap"));
        Ok(match event {
            InjectEvent::PointerMove {
                position,
                output,
                node,
                point,
            } => {
                let at = match (position, node, point) {
                    (Some(position), None, None) => {
                        self.inject_point(*position, output.as_deref())?
                    }
                    (None, Some(node), Some(point)) => {
                        self.node_point(node, *point, output.as_deref())?
                    }
                    _ => return Err("pointer_move needs position or node and point".into()),
                };
                vec![Step::Move(at)]
            }
            InjectEvent::Button {
                button,
                state,
                hold,
            } => vec![Step::Button(*button, button_state(*state), *hold)],
            InjectEvent::Click { button } => vec![
                Step::Button(*button, ButtonState::Pressed, false),
                Step::Button(*button, ButtonState::Released, false),
            ],
            InjectEvent::Scroll { dx, dy } => vec![Step::Scroll(*dx, *dy)],
            InjectEvent::Key { key, state, hold } => {
                let code = match key {
                    Key::Code(code) => linux_key(*code)?,
                    Key::Name(name) => keys()?.named(name)?,
                };
                vec![Step::Key(code, key_state(*state), *hold)]
            }
            InjectEvent::Shortcut { keys: binding } => keys()?.shortcut(binding)?,
            InjectEvent::Text { text } => {
                if self.commits_text() {
                    let plain = !text.contains(char::is_control);
                    let typed = keys().ok().filter(|_| plain);
                    let typed = typed.and_then(|keys| keys.text(text).ok());
                    vec![Step::Commit(text.clone(), typed.unwrap_or_default())]
                } else {
                    keys()?.text(text)?
                }
            }
        })
    }

    /// Whether the focus has an enabled text input: the core then commits
    /// its texts to it instead of typing keys.
    fn commits_text(&self) -> bool {
        let mut enabled = false;
        self.seat
            .text_input()
            .with_active_text_input(|_, _| enabled = true);
        enabled
    }

    /// A point in the logical coordinates of an output, in the layout.
    fn inject_point(
        &self,
        [x, y]: [f64; 2],
        output: Option<&str>,
    ) -> Result<Point<f64, Logical>, String> {
        if !(x.is_finite() && y.is_finite()) {
            return Err("the position is not finite".into());
        }
        let output = match output {
            Some(name) => self.outputs.iter().find(|o| o.name() == name),
            None => self.outputs.first(),
        }
        .ok_or("no such output")?;
        let point = output_area(output).loc.to_f64() + Point::from((x, y));
        Ok(self.clamp_to_outputs(point))
    }

    /// A point inside a node, in the coordinates of the node, as a point
    /// of the layout. Maps it through the same transforms as the `rects`
    /// of a query, so pan, zoom and scaled parents need no client math.
    /// The point must lie in the box the node draws; `output`, if given,
    /// limits the search to that output. A mesh, a perspective or a clip
    /// may draw the point elsewhere.
    /// The overlay sits in the coordinates of its output, without
    /// its camera (D43).
    fn node_point(
        &self,
        node: &str,
        [x, y]: [f64; 2],
        output: Option<&str>,
    ) -> Result<Point<f64, Logical>, String> {
        if !(x.is_finite() && y.is_finite()) {
            return Err("the point is not finite".into());
        }
        let outputs: &[_] = match output {
            Some(name) => std::slice::from_ref(
                self.outputs
                    .iter()
                    .find(|o| o.name() == name)
                    .ok_or("no such output")?,
            ),
            None => &self.outputs,
        };
        for output in outputs {
            let name = output.name();
            let area = output_area(output);
            let views = [
                (Transform::IDENTITY, self.scene.overlay_draw_list(&name)),
                (self.camera(output), self.scene.draw_list()),
            ];
            for (camera, list) in views {
                let Some(placed) = list
                    .iter()
                    .find(|p| p.node.id == node && self.draws_something(p.node))
                else {
                    continue;
                };
                if !self.shows_point(placed.node, x, y) {
                    continue;
                }
                let total = camera.then(&placed.transform);
                if let Some(at) = self.lands(node, &total, [x, y], area) {
                    return Ok(at);
                }
            }
        }
        Err(format!("the node {node:?} shows no point [{x}, {y}]"))
    }

    /// The layout point where a point of a node shows on an output, if it
    /// shows there. Under a plane the node must also take the pointer
    /// there.
    fn lands(
        &self,
        node: &str,
        total: &Transform,
        [x, y]: [f64; 2],
        area: Rectangle<i32, Logical>,
    ) -> Option<Point<f64, Logical>> {
        let (at_x, at_y) = project_point(total, x, y)?;
        let on_output = at_x >= 0.0
            && at_y >= 0.0
            && at_x < f64::from(area.size.w)
            && at_y < f64::from(area.size.h);
        let at = area.loc.to_f64() + Point::from((at_x, at_y));
        (on_output && (total.is_plain() || self.takes_pointer_at(node, at))).then_some(at)
    }

    /// Whether the node is the one that takes the pointer at a point of the
    /// layout. A node under a plane may be covered where its projection
    /// lands.
    fn takes_pointer_at(&self, node: &str, at: Point<f64, Logical>) -> bool {
        self.screen_spot(at)
            .and_then(|spot| node_under(self, &spot))
            .is_some_and(|under| under == node)
    }

    /// Whether a point of the node's own coordinates lies in the box the
    /// node draws. The box of a surface is its bounds, which include
    /// subsurfaces and decorations. The bounds are the box of the bounds:
    /// `hit` in the renderer is stricter, it also takes the clips and the
    /// surface tree into account.
    /// A text node draws inside the box of its layout.
    fn shows_point(&self, node: &Node, x: f64, y: f64) -> bool {
        let (at_x, at_y, w, h) = match node.kind {
            NodeKind::Rect | NodeKind::Image => {
                let [w, h] = node_size(self, node);
                (0.0, 0.0, w, h)
            }
            NodeKind::Surface => {
                let Some(window) = self.windows.get(node.id.as_str()) else {
                    return false;
                };
                let bbox = window.bbox().to_f64();
                let geo = window.geometry().loc.to_f64();
                (
                    bbox.loc.x - geo.x,
                    bbox.loc.y - geo.y,
                    bbox.size.w,
                    bbox.size.h,
                )
            }
            NodeKind::Text => match self.assets.texts.size(node) {
                Some([w, h]) => (0.0, 0.0, w, h),
                None => return false,
            },
            NodeKind::Group | NodeKind::Shader => return false,
        };
        (at_x..at_x + w).contains(&x) && (at_y..at_y + h).contains(&y)
    }

    /// Whether a node draws at a place of its own: groups and shaders
    /// draw nothing, a surface without a window draws nothing, and a
    /// text node draws when its layout exists.
    fn draws_something(&self, node: &Node) -> bool {
        match node.kind {
            NodeKind::Surface => self.windows.contains_key(node.id.as_str()),
            NodeKind::Rect | NodeKind::Image => true,
            NodeKind::Text => node.props.text.is_some(),
            NodeKind::Group | NodeKind::Shader => false,
        }
    }

    fn run_steps(&mut self, steps: &[Step]) {
        self.injecting = true;
        let mut keys_down = Vec::new();
        let mut buttons_down = Vec::new();
        for step in steps {
            let now = InputTime::now();
            match step {
                Step::Move(point) => {
                    input::cancel_client_drag(self);
                    input::move_pointer(self, *point, now);
                }
                Step::Button(button, state, hold) => {
                    let pressed = *state == ButtonState::Pressed && !hold;
                    note(&mut buttons_down, *button, pressed);
                    input::press_button(self, *button, *state, now, true);
                }
                Step::Scroll(dx, dy) => input::scroll(self, *dx, *dy, now),
                Step::Key(code, state, hold) => {
                    let pressed = *state == KeyState::Pressed && !hold;
                    note(&mut keys_down, *code, pressed);
                    input::key(self, *code, *state, now, true);
                }
                Step::Commit(_, typed) if !typed.is_empty() && self.types_plainly() => {
                    self.run_steps(typed);
                    self.injecting = true;
                }
                Step::Commit(text, _) => self.commit_text(text),
            }
        }
        for code in keys_down.into_iter().rev() {
            input::key(self, code, KeyState::Released, InputTime::now(), true);
        }
        for button in buttons_down {
            input::press_button(self, button, ButtonState::Released, InputTime::now(), true);
        }
        self.injecting = false;
    }

    /// Whether a key gives the character of its first level now: the first
    /// layout is on and no modifier is down.
    fn types_plainly(&self) -> bool {
        let mods = self.keyboard().modifier_state();
        let down = mods.ctrl || mods.alt || mods.shift || mods.logo;
        let level = mods.caps_lock || mods.iso_level3_shift || mods.iso_level5_shift;
        !down && !level && mods.serialized.layout_effective == 0
    }

    /// Commits a text to the text input of the focus. A client may drop a
    /// text whose `done` counts fewer commits than it sent, as foot does, so
    /// the core first takes the requests that wait.
    fn commit_text(&mut self, text: &str) {
        if let Err(err) = self.read_clients() {
            tracing::warn!("cannot read the clients before a text: {err}");
        }
        let text_input = self.seat.text_input();
        text_input.with_active_text_input(|input, _| input.commit_string(Some(text.into())));
        text_input.done(false);
    }
}

/// Keeps the list of keys or buttons that are down.
fn note<T: PartialEq>(down: &mut Vec<T>, item: T, pressed: bool) {
    down.retain(|d| *d != item);
    if pressed {
        down.push(item);
    }
}

fn button_state(state: PressState) -> ButtonState {
    match state {
        PressState::Pressed => ButtonState::Pressed,
        PressState::Released => ButtonState::Released,
    }
}

fn key_state(state: PressState) -> KeyState {
    match state {
        PressState::Pressed => KeyState::Pressed,
        PressState::Released => KeyState::Released,
    }
}

/// The XKB key code of a Linux key code.
fn linux_key(code: u32) -> Result<Keycode, String> {
    if code == 0 || code > 767 {
        return Err(format!("no key code {code}"));
    }
    Ok(Keycode::new(code + XKB_OFFSET))
}

/// The keymap of the seat, compiled again, so that safe code can read it.
struct Keys {
    /// For each keysym of the first layout: the key, and the modifier keys
    /// with the fewest modifiers.
    ways: HashMap<Keysym, (Keycode, Vec<Keycode>)>,
    /// For each keysym: the first key whose first level gives it.
    plain: HashMap<Keysym, Keycode>,
}

impl Keys {
    fn of(state: &mut State) -> Result<Self, String> {
        let keyboard = state.keyboard();
        let source = keyboard
            .with_xkb_state(state, |context| {
                context.xkb().lock().map(|xkb| xkb.keymap_as_string()).ok()
            })
            .ok_or("the keymap is in use")?;
        let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
        let keymap = xkb::Keymap::new_from_string(
            &context,
            source,
            xkb::KEYMAP_FORMAT_TEXT_V1,
            xkb::KEYMAP_COMPILE_NO_FLAGS,
        )
        .ok_or("the keymap does not compile")?;
        Ok(Self::from_keymap(&keymap))
    }

    /// Reads every key of the first layout once.
    fn from_keymap(keymap: &xkb::Keymap) -> Self {
        let codes = || (keymap.min_keycode().raw()..=keymap.max_keycode().raw()).map(Keycode::new);
        let mut plain = HashMap::new();
        for code in codes() {
            for sym in keymap.key_get_syms_by_level(code, 0, 0) {
                plain.entry(*sym).or_insert(code);
            }
        }
        let mut ways = HashMap::new();
        for code in codes() {
            for level in 0..keymap.num_levels_for_key(code, 0) {
                add_level(keymap, &plain, &mut ways, code, level);
            }
        }
        Self { ways, plain }
    }

    /// The key of a keysym name, without its modifiers.
    fn named(&self, name: &str) -> Result<Keycode, String> {
        let mut sym = keysym(name, xkb::KEYSYM_NO_FLAGS);
        if sym.raw() == 0 {
            sym = keysym(name, xkb::KEYSYM_CASE_INSENSITIVE);
        }
        if sym.raw() == 0 {
            return Err(format!("unknown key {name:?}"));
        }
        self.find(sym)
            .map(|(code, _)| code)
            .ok_or_else(|| format!("the keymap has no key {name:?}"))
    }

    /// The steps of a shortcut: the modifiers down, the key down and up,
    /// the modifiers up. A symbol that the layout has only with Shift, as
    /// the question mark of `Super+question`, takes that Shift, as a person
    /// presses it.
    fn shortcut(&self, binding: &Binding) -> Result<Vec<Step>, String> {
        let m = binding.mods;
        let mut mods = Vec::new();
        for (on, sym) in [
            (m.ctrl, Keysym::Control_L),
            (m.alt, Keysym::Alt_L),
            (m.shift, Keysym::Shift_L),
            (m.logo, Keysym::Super_L),
        ] {
            if on {
                mods.push(
                    self.plain(sym)
                        .ok_or_else(|| format!("the keymap has no {sym:?}"))?,
                );
            }
        }
        let code = self.named(&binding.key)?;
        let sym = keysym(&binding.key, xkb::KEYSYM_NO_FLAGS);
        let symbol = sym.key_char().is_some_and(|c| !c.is_alphabetic());
        if let Some((_, with)) = self.find(sym).filter(|_| symbol && !m.shift) {
            mods.extend(with);
        }
        Ok(press(&mods, code))
    }

    /// The steps that type a text.
    fn text(&self, text: &str) -> Result<Vec<Step>, String> {
        let mut steps = Vec::new();
        for c in text.chars() {
            let sym = match c {
                '\n' => Keysym::Return,
                '\t' => Keysym::Tab,
                _ => xkb::utf32_to_keysym(u32::from(c)),
            };
            let (code, mods) = self
                .find(sym)
                .ok_or_else(|| format!("the keymap cannot type {c:?}"))?;
            steps.extend(press(&mods, code));
        }
        Ok(steps)
    }

    /// The key and the modifier keys that give a keysym on the first
    /// layout, with the fewest modifiers.
    fn find(&self, sym: Keysym) -> Option<(Keycode, Vec<Keycode>)> {
        self.ways.get(&sym).cloned()
    }

    /// The key whose first level gives a keysym.
    fn plain(&self, sym: Keysym) -> Option<Keycode> {
        self.plain.get(&sym).copied()
    }
}

/// Notes the keysyms of a level of a key, unless a key with fewer
/// modifiers gives them.
fn add_level(
    keymap: &xkb::Keymap,
    plain: &HashMap<Keysym, Keycode>,
    ways: &mut HashMap<Keysym, (Keycode, Vec<Keycode>)>,
    code: Keycode,
    level: xkb::LevelIndex,
) {
    let mut masks = [0; 8];
    let n = keymap.key_get_mods_for_level(code, 0, level, &mut masks);
    let Some(mods) = masks
        .into_iter()
        .take(n)
        .filter_map(|mask| modifier_keys(keymap, plain, mask))
        .min_by_key(Vec::len)
    else {
        return;
    };
    for sym in keymap.key_get_syms_by_level(code, 0, level) {
        if ways
            .get(sym)
            .is_none_or(|(_, old): &(Keycode, Vec<Keycode>)| mods.len() < old.len())
        {
            ways.insert(*sym, (code, mods.clone()));
        }
    }
}

/// The keys that set the modifiers of a mask: Shift and `AltGr` only.
fn modifier_keys(
    keymap: &xkb::Keymap,
    plain: &HashMap<Keysym, Keycode>,
    mask: xkb::ModMask,
) -> Option<Vec<Keycode>> {
    let mut keys = Vec::new();
    for index in 0..keymap.num_mods().min(32) {
        if mask & (1 << index) == 0 {
            continue;
        }
        let sym = match keymap.mod_get_name(index) {
            "Shift" => Keysym::Shift_L,
            "Mod5" | "LevelThree" => Keysym::ISO_Level3_Shift,
            _ => return None,
        };
        keys.push(*plain.get(&sym)?);
    }
    Some(keys)
}

/// Modifiers down, a key down and up, the modifiers up again.
fn press(mods: &[Keycode], code: Keycode) -> Vec<Step> {
    let mut steps: Vec<Step> = mods
        .iter()
        .map(|m| Step::Key(*m, KeyState::Pressed, false))
        .collect();
    steps.push(Step::Key(code, KeyState::Pressed, false));
    steps.push(Step::Key(code, KeyState::Released, false));
    steps.extend(
        mods.iter()
            .rev()
            .map(|m| Step::Key(*m, KeyState::Released, false)),
    );
    steps
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Core, wayland::Wayland};
    use chora_scene::INJECTION;
    use serde_json::json;

    /// An `input.inject` request that presses the left button, with `hold`.
    fn button_press(hold: bool) -> Value {
        let mut button = json!({"state": "pressed"});
        if hold {
            button["hold"] = json!(true);
        }
        json!({"events": [{"button": button}]})
    }

    /// The voice agent takes a physical key for a security confirmation: an
    /// injected key reaches a grab with `injected`, a physical one without.
    #[test]
    fn an_injected_key_reaches_a_grab_with_the_mark() {
        let mut core = Core::new();
        let grant = json!({"client": "agent", "capabilities": ["input.inject"]});
        core.admin().ok(&mut core, "grants.set", grant);
        let mut agent = core.named("agent");
        let mut voice = core.named("voice");
        voice.ok(&mut core, "input.grab", json!({"binding": "Alt+y"}));
        let shortcut = json!({"events": [{"shortcut": {"keys": "Alt+y"}}]});
        agent.ok(&mut core, "input.inject", shortcut);
        let keys = |client: &mut crate::testing::Client, core: &mut Core| -> Vec<Value> {
            let events = client.events_now(core).into_iter();
            events
                .map(|e| e["params"].clone())
                .filter(|p| p["event"] == "input.key")
                .collect()
        };
        let injected = keys(&mut voice, &mut core);
        assert!(!injected.is_empty(), "the grab gets the key");
        assert!(
            injected.iter().all(|e| e["injected"] == true),
            "{injected:?}"
        );
        for (code, state) in [(56, true), (21, true), (21, false), (56, false)] {
            crate::input::key(
                &mut core.state,
                Keycode::new(code + XKB_OFFSET),
                if state {
                    KeyState::Pressed
                } else {
                    KeyState::Released
                },
                InputTime::now(),
                false,
            );
        }
        let physical = keys(&mut voice, &mut core);
        assert!(!physical.is_empty(), "the grab gets the key");
        assert!(
            physical.iter().all(|e| e.get("injected").is_none()),
            "{physical:?}"
        );
    }

    /// Injected input is no activity for idle-notify: a client with
    /// `input.inject` cannot keep the session from locking. Input of the
    /// person still ends the idle state, and the idle timer that this starts
    /// may fire again before the roundtrip. `slow` is the time that a loaded
    /// machine takes between the activity and the roundtrip.
    fn injected_input_keeps_the_session_idle_with(slow: std::time::Duration) {
        let mut core = Core::new();
        core.add_output("DP-1", (800, 600));
        let grant = json!({"client": "agent", "capabilities": ["input.inject"]});
        core.admin().ok(&mut core, "grants.set", grant);
        let mut agent = core.named("agent");
        let mut wayland = Wayland::connect(&mut core);
        let _notification = wayland.idle_notification(&mut core, 10);
        let mut idled = Vec::new();
        for _ in 0..400 {
            idled = wayland.take_idle_events();
            if !idled.is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
            wayland.roundtrip(&mut core);
        }
        assert_eq!(idled, vec![true], "the session went idle");
        let key = json!({"events": [{"shortcut": {"keys": "a"}}]});
        agent.ok(&mut core, "input.inject", key);
        wayland.roundtrip(&mut core);
        assert_eq!(wayland.take_idle_events(), Vec::<bool>::new());
        let seat = core.state.seat.clone();
        core.state.idle_notifier_state.notify_activity(&seat);
        std::thread::sleep(slow);
        wayland.roundtrip(&mut core);
        let resumed = wayland.take_idle_events();
        assert!(
            matches!(resumed.as_slice(), [false] | [false, true]),
            "the activity ends the idle state, and the timer that it starts may end it again: {resumed:?}"
        );
    }

    #[test]
    fn injected_input_keeps_the_session_idle() {
        injected_input_keeps_the_session_idle_with(std::time::Duration::ZERO);
    }

    /// The idle timer of 10 ms starts again with the activity of the
    /// person, so on a loaded machine its `true` can come before the
    /// roundtrip that brings the `false` (FLK-IN1).
    #[test]
    fn injected_input_keeps_the_session_idle_when_the_roundtrip_is_slow() {
        injected_input_keeps_the_session_idle_with(std::time::Duration::from_millis(50));
    }

    /// The safety chords need Ctrl and Alt of the person: an injected
    /// release lifts no modifier that the person holds.
    #[test]
    fn an_injected_release_leaves_the_modifier_of_the_person_down() {
        let mut core = Core::new();
        let grant = json!({"client": "agent", "capabilities": ["input.inject"]});
        core.admin().ok(&mut core, "grants.set", grant);
        let mut agent = core.named("agent");
        let mut voice = core.named("voice");
        voice.ok(&mut core, "input.grab", json!({"binding": "Alt+y"}));
        let physical = |core: &mut Core, key: u32, state: KeyState| {
            let key = Keycode::new(key + XKB_OFFSET);
            crate::input::key(&mut core.state, key, state, InputTime::now(), false);
        };
        physical(&mut core, 56, KeyState::Pressed);
        let release = json!({"events": [{"key": {"key": 56, "state": "released"}}]});
        agent.ok(&mut core, "input.inject", release);
        physical(&mut core, 21, KeyState::Pressed);
        let events = voice.events_now(&mut core);
        assert!(
            events.iter().any(|e| e["params"]["event"] == "input.key"),
            "Alt of the person still holds: {events:?}"
        );
    }

    /// A press of `input.inject` reaches the plugin of a node with
    /// `injected`, a physical press without.
    #[test]
    fn an_injected_press_reaches_a_node_with_the_mark() {
        let mut core = Core::new();
        core.add_output("HDMI-1", (800, 600));
        let grant = json!({"client": "agent", "capabilities": ["input.inject"]});
        core.admin().ok(&mut core, "grants.set", grant);
        let mut agent = core.named("agent");
        let mut watcher = core.named("watcher");
        watcher.ok(
            &mut core,
            "scene.apply",
            json!({"commands": [{"create": {"id": "menu", "kind": "rect",
                "parent": "root", "props": {"size": [100, 100],
                "color": [1, 1, 1, 1]}}}]}),
        );
        watcher.ok(&mut core, "events.subscribe", json!({"events": []}));
        let click = json!({"events": [
            {"pointer_move": {"position": [50.0, 50.0]}},
            {"click": {"button": 272}}
        ]});
        agent.ok(&mut core, "input.inject", click);
        let presses = |watcher: &mut crate::testing::Client, core: &mut Core| -> Vec<Value> {
            let events = watcher.events_now(core).into_iter();
            events
                .map(|e| e["params"].clone())
                .filter(|p| p["event"] == "pointer.pressed")
                .collect()
        };
        let injected = presses(&mut watcher, &mut core);
        assert_eq!(injected.len(), 1, "{injected:?}");
        assert_eq!(injected[0]["injected"], true);
        input::press_button(
            &mut core.state,
            272,
            ButtonState::Pressed,
            InputTime::now(),
            false,
        );
        let physical = presses(&mut watcher, &mut core);
        assert_eq!(physical.len(), 1, "{physical:?}");
        assert!(physical[0].get("injected").is_none(), "{physical:?}");
    }

    /// In the test mode of `--test-injected-press-is-real` an injected
    /// press counts as one of the user, so its event carries no mark: a
    /// gate clicks the answer button of a question with it.
    #[test]
    fn the_test_mode_presses_without_the_mark() {
        let mut core = Core::new();
        core.add_output("HDMI-1", (800, 600));
        core.state.injected_press_is_real = true;
        let grant = json!({"client": "agent", "capabilities": ["input.inject"]});
        core.admin().ok(&mut core, "grants.set", grant);
        let mut agent = core.named("agent");
        let mut watcher = core.named("watcher");
        let menu = json!({"commands": [{"create": {"id": "menu", "kind": "rect",
            "parent": "root", "props": {"size": [100, 100], "color": [1, 1, 1, 1]}}}]});
        watcher.ok(&mut core, "scene.apply", menu);
        watcher.ok(&mut core, "events.subscribe", json!({"events": []}));
        let click = json!({"events": [
            {"pointer_move": {"position": [50.0, 50.0]}},
            {"click": {"button": 272}}
        ]});
        agent.ok(&mut core, "input.inject", click);
        let events = watcher.events_now(&mut core).into_iter();
        let pressed: Vec<Value> = events
            .map(|e| e["params"].clone())
            .filter(|p| p["event"] == "pointer.pressed")
            .collect();
        assert_eq!(pressed.len(), 1, "{pressed:?}");
        assert!(pressed[0].get("injected").is_none(), "{pressed:?}");
    }

    /// A client that takes a drag for the user must know which moves and
    /// which release came from `input.inject`: during a press of a real
    /// button, an injected move and an injected release carry `injected`,
    /// and a move of a real pointer does not.
    #[test]
    fn injected_moves_and_releases_of_a_node_drag_carry_the_mark() {
        let mut core = Core::new();
        core.add_output("HDMI-1", (800, 600));
        let grant = json!({"client": "agent", "capabilities": ["input.inject"]});
        core.admin().ok(&mut core, "grants.set", grant);
        let mut agent = core.named("agent");
        let mut watcher = core.named("watcher");
        let menu = json!({"commands": [{"create": {"id": "menu", "kind": "rect",
            "parent": "root", "props": {"size": [100, 100], "color": [1, 1, 1, 1]}}}]});
        watcher.ok(&mut core, "scene.apply", menu);
        watcher.ok(&mut core, "events.subscribe", json!({"events": []}));
        let named = |watcher: &mut crate::testing::Client, core: &mut Core, name: &str| {
            let events = watcher.events_now(core).into_iter();
            let params = events.map(|e| e["params"].clone());
            params
                .filter(|p| p["event"] == name)
                .collect::<Vec<Value>>()
        };
        let now = InputTime::now;
        input::move_pointer(&mut core.state, (50.0, 50.0).into(), now());
        input::press_button(&mut core.state, 272, ButtonState::Pressed, now(), false);
        input::move_pointer(&mut core.state, (60.0, 50.0).into(), now());
        let real = named(&mut watcher, &mut core, "pointer.moved");
        assert_eq!(real.len(), 1, "{real:?}");
        assert!(real[0].get("injected").is_none(), "{real:?}");
        let moves = json!({"events": [{"pointer_move": {"position": [70.0, 50.0]}}]});
        agent.ok(&mut core, "input.inject", moves);
        let injected = named(&mut watcher, &mut core, "pointer.moved");
        assert_eq!(injected.len(), 1, "{injected:?}");
        assert_eq!(injected[0]["injected"], true);
        let release = json!({"events": [{"button": {"state": "released"}}]});
        agent.ok(&mut core, "input.inject", release);
        let released = named(&mut watcher, &mut core, "pointer.released");
        assert_eq!(released.len(), 1, "{released:?}");
        assert_eq!(released[0]["injected"], true);
    }

    /// Gate check 9 of 0.7: the limit of a request has its own code.
    #[test]
    fn more_events_than_the_limit_answer_limit_reached() {
        let mut core = Core::new();
        let grant = json!({"client": "agent", "capabilities": ["input.inject"]});
        core.admin().ok(&mut core, "grants.set", grant);
        let mut agent = core.named("agent");
        let events: Vec<Value> = (0..=MAX_EVENTS)
            .map(|_| json!({"click": {"button": 272}}))
            .collect();
        let (error_code, message) = agent.fails(
            &mut core,
            "input.inject",
            json!({"events": events, "dry_run": true}),
        );
        assert_eq!(error_code, RpcError::LIMIT_REACHED);
        assert!(message.contains("at most"), "{message}");
    }

    #[test]
    fn a_key_name_with_a_nul_is_an_unknown_key() {
        let mut core = Core::new();
        let mut ctl = core.admin();
        let grant = json!({"client": "agent", "capabilities": ["input.inject"]});
        ctl.ok(&mut core, "grants.set", grant);
        let mut agent = core.named("agent");
        let bad = json!({"dry_run": true,
            "events": [{"key": {"key": "a\u{0}", "state": "pressed"}}]});
        let (_, message) = agent.fails(&mut core, "input.inject", bad);
        assert!(message.contains("unknown key"), "{message}");
    }

    /// The mark stays on the output when the pointer is in its corner.
    #[test]
    fn the_mark_stays_on_the_output_at_its_edge() {
        let mut core = Core::new();
        core.add_output("HDMI-1", (800, 600));
        let grant = json!({"client": "agent", "capabilities": ["input.inject"]});
        core.admin().ok(&mut core, "grants.set", grant);
        let mut agent = core.named("agent");
        let corner = json!({"events": [{"pointer_move": {"position": [799.0, 599.0]}}]});
        agent.ok(&mut core, "input.inject", corner);
        let mark = core
            .state
            .scene
            .node(chora_scene::INJECTION)
            .expect("a mark");
        let side = mark.props.size.expect("a size")[0];
        let (x, y) = mark.props.transform.translation_2d();
        assert!(
            x + side <= 800.0 && y + side <= 600.0,
            "the mark at {x}, {y}"
        );
    }

    /// The watcher reports the pointer events of its rect at the origin.
    /// A wrong key symbol fails the check.
    /// A good batch passes and sends nothing.
    /// The same batch without the dry run does send.
    #[test]
    fn a_dry_run_checks_the_events_and_sends_nothing() {
        let mut core = Core::new();
        core.add_output("HDMI-1", (800, 600));
        let mut ctl = core.admin();
        let grant = json!({"client": "agent", "capabilities": ["input.inject"]});
        ctl.ok(&mut core, "grants.set", grant);
        let mut agent = core.named("agent");
        let mut watcher = core.named("watcher");
        watcher.ok(
            &mut core,
            "scene.apply",
            json!({"commands": [{"create": {"id": "menu", "kind": "rect",
                "parent": "root", "props": {"size": [100, 100],
                "color": [1, 1, 1, 1]}}}]}),
        );
        watcher.ok(&mut core, "events.subscribe", json!({"events": []}));
        let bad = json!({"dry_run": true,
            "events": [{"key": {"key": "NoSuchKey", "state": "pressed"}}]});
        let (_, message) = agent.fails(&mut core, "input.inject", bad);
        assert!(message.contains("NoSuchKey"), "{message}");
        let batch = json!({"events": [
            {"pointer_move": {"position": [50.0, 50.0]}},
            {"button": {"state": "pressed"}}
        ]});
        let mut dry = batch.clone();
        dry["dry_run"] = json!(true);
        agent.ok(&mut core, "input.inject", dry);
        let names = watcher.event_names(&mut core);
        assert!(
            !names.iter().any(|e| e.starts_with("pointer.")),
            "the dry run sends nothing: {names:?}"
        );
        agent.ok(&mut core, "input.inject", batch);
        let names = watcher.event_names(&mut core);
        assert!(names.iter().any(|e| e == "pointer.pressed"), "{names:?}");
    }

    /// A recording sends each stretch of a walk as a request of its own: the
    /// key of the person stays down from one to the next.
    #[test]
    fn a_held_key_stays_down_until_a_later_request_releases_it() {
        let mut core = Core::new();
        let grant = json!({"client": "agent", "capabilities": ["input.inject"]});
        core.admin().ok(&mut core, "grants.set", grant);
        let mut agent = core.named("agent");
        let mut down = |state: &str, hold: bool| {
            let key = json!({"key": {"key": "w", "state": state, "hold": hold}});
            agent.ok(&mut core, "input.inject", json!({"events": [key]}));
            let keyboard = core.state.seat.get_keyboard().expect("a keyboard");
            keyboard.pressed_keys().len()
        };
        assert_eq!(down("pressed", false), 0, "up at the end of the request");
        assert_eq!(down("pressed", true), 1, "held");
        assert_eq!(down("released", false), 0, "a later request releases it");
    }

    /// The watcher reports the button events of its rect at the origin.
    /// A second request releases it.
    /// Without hold the core releases the button at the end.
    #[test]
    fn a_held_button_stays_down_until_a_later_request_releases_it() {
        let mut core = Core::new();
        core.add_output("HDMI-1", (800, 600));
        let mut ctl = core.admin();
        let grant = json!({"client": "agent", "capabilities": ["input.inject"]});
        ctl.ok(&mut core, "grants.set", grant);
        let mut agent = core.named("agent");
        let mut watcher = core.named("watcher");
        watcher.ok(
            &mut core,
            "scene.apply",
            json!({"commands": [{"create": {"id": "menu", "kind": "rect",
                "parent": "root", "props": {"size": [100, 100],
                "color": [1, 1, 1, 1]}}}]}),
        );
        watcher.ok(&mut core, "events.subscribe", json!({"events": []}));
        agent.ok(
            &mut core,
            "input.inject",
            json!({"events": [{"pointer_move": {"position": [50.0, 50.0]}}]}),
        );
        watcher.event_names(&mut core);
        agent.ok(&mut core, "input.inject", button_press(true));
        let names = watcher.event_names(&mut core);
        assert!(names.iter().any(|e| e == "pointer.pressed"), "{names:?}");
        assert!(
            !names.iter().any(|e| e == "pointer.released"),
            "the held button stays down: {names:?}"
        );
        agent.ok(
            &mut core,
            "input.inject",
            json!({"events": [{"button": {"state": "released"}}]}),
        );
        let names = watcher.event_names(&mut core);
        assert!(names.iter().any(|e| e == "pointer.released"), "{names:?}");
        agent.ok(&mut core, "input.inject", button_press(false));
        let names = watcher.event_names(&mut core);
        assert!(names.iter().any(|e| e == "pointer.pressed"), "{names:?}");
        assert!(
            names.iter().any(|e| e == "pointer.released"),
            "the request ends its buttons: {names:?}"
        );
    }

    /// The watcher owns a child under a parent that doubles it and
    /// moves it, so node coordinates and screen coordinates differ.
    /// The middle of the node, read through the rects of the query.
    /// A move with neither position nor node and point fails.
    /// A move to a node that shows nowhere fails.
    #[test]
    fn a_node_point_lands_where_the_query_shows_the_rect() {
        let mut core = Core::new();
        core.add_output("HDMI-1", (800, 600));
        let mut ctl = core.admin();
        let grant = json!({"client": "agent", "capabilities": ["input.inject"]});
        ctl.ok(&mut core, "grants.set", grant);
        let mut agent = core.named("agent");
        let mut watcher = core.named("watcher");
        watcher.ok(
            &mut core,
            "scene.apply",
            json!({"commands": [
                {"create": {"id": "big", "kind": "group", "parent": "root",
                    "props": {"transform": {"scale": [2.0, 2.0],
                                            "translate": [40.0, 20.0]}}}},
                {"create": {"id": "child", "kind": "rect", "parent": "big",
                    "props": {"size": [100.0, 100.0], "color": [1, 1, 1, 1],
                              "transform": {"translate": [10.0, 20.0]}}}},
            ]}),
        );
        watcher.ok(&mut core, "events.subscribe", json!({"events": []}));
        let found = watcher.ok(&mut core, "scene.query", json!({"selector": "id:child"}));
        let rect: Vec<f64> = found[0]["rects"]["HDMI-1"]
            .as_array()
            .expect("a rect")
            .iter()
            .map(|v| v.as_f64().expect("a number"))
            .collect();
        agent.ok(
            &mut core,
            "input.inject",
            json!({"events": [
                {"pointer_move": {"node": "child", "point": [50.0, 50.0]}},
                {"button": {"state": "pressed"}}
            ]}),
        );
        let events = watcher.events_now(&mut core);
        let pressed = events
            .iter()
            .find(|e| e["params"]["event"] == json!("pointer.pressed"))
            .expect("the click lands on the child");
        let at: Vec<f64> = pressed["params"]["position"]
            .as_array()
            .expect("a position")
            .iter()
            .map(|v| v.as_f64().expect("a number"))
            .collect();
        assert_eq!(at, vec![rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0]);
        let (_, message) = agent.fails(
            &mut core,
            "input.inject",
            json!({"events": [{"pointer_move": {}}]}),
        );
        assert!(message.contains("position or node"), "{message}");
        let (_, message) = agent.fails(
            &mut core,
            "input.inject",
            json!({"events": [{"pointer_move": {"node": "gone", "point": [1.0, 1.0]}}]}),
        );
        assert!(message.contains("gone"), "{message}");
    }

    /// A node fixed to the overlay of DP-1 shows on that output only.
    /// The output that shows the node nowhere rejects the request.
    /// A point outside the box the node draws fails on its own output.
    /// The named output takes the pointer to the node there.
    #[test]
    fn a_node_point_is_sought_on_the_named_output_only() {
        let mut core = Core::new();
        core.add_output("HDMI-1", (800, 600));
        core.add_output("DP-1", (800, 600));
        let mut ctl = core.admin();
        let grant = json!({"client": "agent", "capabilities": ["input.inject"]});
        ctl.ok(&mut core, "grants.set", grant);
        let mut agent = core.named("agent");
        let mut watcher = core.named("watcher");
        watcher.ok(
            &mut core,
            "scene.apply",
            json!({"commands": [{"create": {"id": "badge", "kind": "rect",
                "parent": "screen:DP-1", "props": {"size": [100.0, 100.0],
                "color": [1, 1, 1, 1]}}}]}),
        );
        watcher.ok(&mut core, "events.subscribe", json!({"events": []}));
        let found = watcher.ok(&mut core, "scene.query", json!({"selector": "id:badge"}));
        let rect: Vec<f64> = found[0]["rects"]["DP-1"]
            .as_array()
            .expect("a rect on DP-1")
            .iter()
            .map(|v| v.as_f64().expect("a number"))
            .collect();
        let bad = json!({"pointer_move": {"node": "badge", "point": [10.0, 10.0],
                                          "output": "HDMI-1"}});
        let (_, message) = agent.fails(&mut core, "input.inject", json!({"events": [bad]}));
        assert!(message.contains("badge"), "{message}");
        let bad = json!({"pointer_move": {"node": "badge", "point": [150.0, 50.0],
                                          "output": "DP-1"}});
        let (_, message) = agent.fails(&mut core, "input.inject", json!({"events": [bad]}));
        assert!(message.contains("badge"), "{message}");
        let tap = json!({"pointer_move": {"node": "badge", "point": [10.0, 10.0],
                                          "output": "DP-1"}});
        agent.ok(
            &mut core,
            "input.inject",
            json!({"events": [tap, {"button": {"state": "pressed"}}]}),
        );
        let events = watcher.events_now(&mut core);
        let pressed = events
            .iter()
            .find(|e| e["params"]["event"] == json!("pointer.pressed"))
            .expect("the click lands on DP-1");
        let at: Vec<f64> = pressed["params"]["position"]
            .as_array()
            .expect("a position")
            .iter()
            .map(|v| v.as_f64().expect("a number"))
            .collect();
        assert_eq!(at, vec![rect[0] + 10.0, rect[1] + 10.0]);
    }

    /// A toplevel attached to a parent that doubles it: node
    /// coordinates and screen coordinates differ.
    #[test]
    fn a_node_point_of_a_surface_lands_where_the_query_shows_its_rect() {
        let mut core = Core::new();
        core.add_output("HDMI-1", (800, 600));
        let mut ctl = core.admin();
        let grant = json!({"client": "agent", "capabilities": ["input.inject"]});
        ctl.ok(&mut core, "grants.set", grant);
        let mut agent = core.named("agent");
        let mut windows = Wayland::connect(&mut core);
        let window = windows.toplevel(&mut core, "app");
        windows.attach(&mut core, &window, (100, 80));
        let mut watcher = core.named("watcher");
        watcher.ok(
            &mut core,
            "scene.apply",
            json!({"commands": [
                {"create": {"id": "big", "kind": "group", "parent": "root",
                    "props": {"transform": {"scale": [2.0, 2.0]}}}},
                {"attach": {"surface": "s1", "parent": "big"}},
            ]}),
        );
        watcher.ok(&mut core, "events.subscribe", json!({"events": []}));
        let found = watcher.ok(&mut core, "scene.query", json!({"selector": "id:s1"}));
        let rect: Vec<f64> = found[0]["rects"]["HDMI-1"]
            .as_array()
            .expect("a rect")
            .iter()
            .map(|v| v.as_f64().expect("a number"))
            .collect();
        agent.ok(
            &mut core,
            "input.inject",
            json!({"events": [
                {"pointer_move": {"node": "s1", "point": [30.0, 25.0]}},
                {"button": {"state": "pressed"}}
            ]}),
        );
        let events = watcher.events_now(&mut core);
        let pressed = events
            .iter()
            .find(|e| e["params"]["event"] == json!("pointer.pressed"))
            .expect("the click lands on the surface");
        let at: Vec<f64> = pressed["params"]["position"]
            .as_array()
            .expect("a position")
            .iter()
            .map(|v| v.as_f64().expect("a number"))
            .collect();
        assert_eq!(at, vec![rect[0] + 60.0, rect[1] + 50.0]);
    }

    fn us() -> Keys {
        let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
        let keymap = xkb::Keymap::new_from_names(
            &context,
            "",
            "pc105",
            "us",
            "",
            None,
            xkb::KEYMAP_COMPILE_NO_FLAGS,
        )
        .expect("the us keymap compiles");
        Keys::from_keymap(&keymap)
    }

    fn key(code: u32, state: KeyState) -> Step {
        Step::Key(Keycode::new(code + XKB_OFFSET), state, false)
    }

    /// A client with a US keymap and an enabled text input.
    /// Umlauts that the US keymap cannot reach.
    /// Without a text input the same text still needs the keymap.
    #[test]
    fn a_text_goes_as_one_commit_to_the_text_input_of_the_focus() {
        let mut core = Core::new();
        core.add_output("HDMI-1", (800, 600));
        let mut wayland = Wayland::connect(&mut core);
        let _window = wayland.toplevel(&mut core, "app");
        let mut wm = core.named("wm");
        wm.ok(
            &mut core,
            "scene.apply",
            json!({"commands": [
                {"attach": {"surface": "s1", "parent": "root"}},
                {"focus": {"surface": "s1"}},
            ]}),
        );
        wayland.enable_text_input(&mut core);
        let mut ctl = core.admin();
        let grant = json!({"client": "agent", "capabilities": ["input.inject"]});
        ctl.ok(&mut core, "grants.set", grant);
        let mut agent = core.named("agent");
        agent.ok(
            &mut core,
            "input.inject",
            json!({"events": [{"text": {"text": "Grüße äöüß"}}]}),
        );
        wayland.roundtrip(&mut core);
        assert_eq!(wayland.commits(), ["Grüße äöüß"]);
        wm.ok(
            &mut core,
            "scene.apply",
            json!({"commands": [{"focus": {"surface": null}}]}),
        );
        let node = json!({"events": [{"text": {"text": "ü"}}]});
        let (_, message) = agent.fails(&mut core, "input.inject", node);
        assert!(message.contains("the keymap cannot type 'ü'"), "{message}");
    }

    /// foot drops a text whose `done` counts fewer commits than it sent, as
    /// after a new size, when it says anew where its cursor stands.
    #[test]
    fn a_text_counts_the_commits_that_wait_in_the_socket() {
        let mut core = Core::new();
        core.add_output("HDMI-1", (800, 600));
        let mut wayland = Wayland::connect(&mut core);
        let _window = wayland.toplevel(&mut core, "app");
        let mut wm = core.named("wm");
        wm.ok(
            &mut core,
            "scene.apply",
            json!({"commands": [
                {"attach": {"surface": "s1", "parent": "root"}},
                {"focus": {"surface": "s1"}},
            ]}),
        );
        wayland.enable_text_input(&mut core);
        wayland.move_text_cursor();
        core.state
            .run_steps(&[Step::Commit("end".into(), Vec::new())]);
        wayland.roundtrip(&mut core);
        assert_eq!(wayland.commits(), ["end"]);
        assert_eq!(wayland.text_dones(), [2]);
    }

    /// Words that follow each other reach a terminal: it drops a commit that
    /// crosses its own request, and never a key. A held modifier would turn
    /// the keys into shortcuts, so the text then goes as one commit.
    #[test]
    fn a_text_of_the_keyboard_goes_as_keys_unless_a_modifier_is_down() {
        let mut core = Core::new();
        core.add_output("HDMI-1", (800, 600));
        let mut wayland = Wayland::connect(&mut core);
        let _window = wayland.toplevel(&mut core, "app");
        let mut wm = core.named("wm");
        wm.ok(
            &mut core,
            "scene.apply",
            json!({"commands": [
                {"attach": {"surface": "s1", "parent": "root"}},
                {"focus": {"surface": "s1"}},
            ]}),
        );
        wayland.enable_text_input(&mut core);
        let mut ctl = core.admin();
        let grant = json!({"client": "agent", "capabilities": ["input.inject"]});
        ctl.ok(&mut core, "grants.set", grant);
        let mut agent = core.named("agent");
        let mut say = |core: &mut Core, events: Value| {
            agent.ok(core, "input.inject", json!({"events": events}));
        };
        say(&mut core, json!([{"text": {"text": "ab"}}]));
        wayland.roundtrip(&mut core);
        assert_eq!(wayland.key_serials().len(), 4, "two keys down and up");
        assert!(wayland.commits().is_empty(), "{:?}", wayland.commits());
        say(&mut core, json!([{"text": {"text": "a\nb"}}]));
        let shift = json!({"key": {"key": "Shift_L", "state": "pressed", "hold": true}});
        say(&mut core, json!([shift, {"text": {"text": "ab"}}]));
        wayland.roundtrip(&mut core);
        assert_eq!(wayland.commits(), ["a\nb", "ab"]);
    }

    /// a is key 30, `Shift_L` 42, Return 28.
    #[test]
    fn text_types_with_shift_where_needed() {
        use KeyState::{Pressed, Released};
        let keys = us();
        assert_eq!(
            keys.text("aA\n").unwrap(),
            vec![
                key(30, Pressed),
                key(30, Released),
                key(42, Pressed),
                key(30, Pressed),
                key(30, Released),
                key(42, Released),
                key(28, Pressed),
                key(28, Released),
            ]
        );
        assert!(keys.text("é").is_err());
    }

    /// `Control_L` is key 29, t is key 20.
    #[test]
    fn a_shortcut_holds_its_modifiers() {
        use KeyState::{Pressed, Released};
        let keys = us();
        let binding: Binding = "Ctrl+t".parse().unwrap();
        assert_eq!(
            keys.shortcut(&binding).unwrap(),
            vec![
                key(29, Pressed),
                key(20, Pressed),
                key(20, Released),
                key(29, Released)
            ]
        );
    }

    /// `Super_L` is key 125, `Shift_L` 42 and the slash 53. A letter and a
    /// key that needs no Shift take none.
    #[test]
    fn a_shortcut_of_a_symbol_takes_the_shift_that_types_it() {
        use KeyState::{Pressed, Released};
        let keys = us();
        let pressed = |binding: &str| -> Vec<Step> {
            let steps = keys.shortcut(&binding.parse().unwrap()).unwrap();
            steps.into_iter().take(3).collect()
        };
        let question = [key(125, Pressed), key(42, Pressed), key(53, Pressed)];
        assert_eq!(pressed("Super+question"), question);
        let slash = [key(125, Pressed), key(53, Pressed), key(53, Released)];
        assert_eq!(pressed("Super+slash"), slash);
        let letter = [key(125, Pressed), key(18, Pressed), key(18, Released)];
        assert_eq!(pressed("Super+E"), letter);
    }

    #[test]
    fn keys_go_by_name_or_code() {
        let keys = us();
        assert_eq!(keys.named("Return").unwrap(), Keycode::new(36));
        assert_eq!(keys.named("return").unwrap(), Keycode::new(36));
        assert!(keys.named("NoSuchKey").is_err());
        assert_eq!(linux_key(28).unwrap(), Keycode::new(36));
        assert!(linux_key(0).is_err());
    }

    /// A rejected request shows nothing.
    /// A new injection moves the mark and starts the time again.
    #[test]
    fn a_mark_shows_injection_and_goes_after_half_a_second() {
        let mut core = Core::new();
        core.add_output("HDMI-1", (800, 600));
        let mut ctl = core.admin();
        let grant = json!({"client": "agent", "capabilities": ["input.inject"]});
        ctl.ok(&mut core, "grants.set", grant);
        let mut agent = core.named("agent");
        let bad = json!({"events": [{"key": {"key": "NoSuchKey", "state": "pressed"}}]});
        agent.fails(&mut core, "input.inject", bad);
        assert!(core.state.scene.node(INJECTION).is_none());
        agent.ok(
            &mut core,
            "input.inject",
            json!({"events": [{"pointer_move": {"position": [100.0, 80.0]}}]}),
        );
        let mark = core.state.scene.node(INJECTION).expect("the mark shows");
        assert_eq!(mark.parent.as_deref(), Some("screen:HDMI-1"));
        assert!(mark.owner.is_none(), "the mark belongs to the core");
        assert_eq!(
            mark.props.transform.apply(0.0, 0.0),
            (108.0, 88.0),
            "the mark sits next to the pointer"
        );
        core.advance(Duration::from_millis(400));
        agent.ok(
            &mut core,
            "input.inject",
            json!({"events": [{"pointer_move": {"position": [300.0, 200.0]}}]}),
        );
        core.advance(Duration::from_millis(400));
        let mark = core
            .state
            .scene
            .node(INJECTION)
            .expect("the mark stays with the last event");
        assert_eq!(mark.props.transform.apply(0.0, 0.0).0, 308.0);
        core.advance(Duration::from_millis(200));
        assert!(
            core.state.scene.node(INJECTION).is_none(),
            "the mark goes 500 ms after the last event"
        );
    }

    /// The mark draws above every node of the overlay, also above one
    /// that a client puts there after the mark showed (C13).
    #[test]
    fn no_overlay_node_of_a_client_covers_the_mark() {
        let mut core = Core::with_renderer();
        let output = core.add_output("test-1", (64, 48));
        let grant = json!({"client": "agent", "capabilities": ["input.inject"]});
        core.admin().ok(&mut core, "grants.set", grant);
        let mut agent = core.named("agent");
        let mut cover = core.named("cover");
        let to = json!({"events": [{"pointer_move": {"position": [10.0, 10.0]}}]});
        agent.ok(&mut core, "input.inject", to);
        let props = json!({"size": [64, 48], "color": [1.0, 0.0, 0.0, 1.0]});
        let create = json!({"id": "c", "kind": "rect", "parent": "screen:test-1", "props": props});
        cover.ok(
            &mut core,
            "scene.apply",
            json!({"commands": [{"create": create}]}),
        );
        let pixels = core.state.output_pixels(&output).unwrap();
        let pixel = |x: usize, y: usize| {
            let at = (y * pixels.width as usize + x) * 4;
            pixels.rgba[at..at + 4].to_vec()
        };
        assert_eq!(pixel(2, 2), [255, 0, 0, 255], "the cover draws");
        assert_eq!(pixel(22, 22), [255, 255, 0, 255], "the mark draws on top");
    }

    /// The mark draws in front of the cursor too: a large cursor surface
    /// of a client that sits on the mark does not cover it (C13).
    #[test]
    fn the_cursor_does_not_cover_the_mark() {
        use smithay::backend::renderer::element::{
            Element, Id, Kind,
            solid::{SolidColorBuffer, SolidColorRenderElement},
        };
        let mut core = Core::with_renderer();
        let output = core.add_output("test-1", (64, 48));
        let grant = json!({"client": "agent", "capabilities": ["input.inject"]});
        core.admin().ok(&mut core, "grants.set", grant);
        let mut agent = core.named("agent");
        let to = json!({"events": [{"pointer_move": {"position": [10.0, 10.0]}}]});
        agent.ok(&mut core, "input.inject", to);
        let buffer = SolidColorBuffer::new((64, 48), [1.0, 0.0, 0.0, 1.0]);
        let cursor = SolidColorRenderElement::from_buffer(&buffer, (0, 0), 1.0, 1.0, Kind::Cursor);
        let cursor_id: Id = cursor.id().clone();
        let state = &mut core.state;
        let view = crate::render::View::of(state, &output);
        let mut parts = crate::render::Parts {
            scene: &state.scene,
            windows: &state.windows,
            assets: &mut state.assets,
            lock: None,
            depth: 0,
        };
        let backend = state.backend.as_mut().unwrap();
        let ids = backend
            .with_gles(|gles| {
                let cursor = vec![crate::render::SceneElement::Solid(cursor)];
                crate::render::screen_elements(&mut parts, gles, &output, &view, cursor)
                    .iter()
                    .map(|e| e.id().clone())
                    .collect::<Vec<_>>()
            })
            .unwrap();
        let at = ids.iter().position(|id| *id == cursor_id);
        assert_eq!(at, Some(1), "the mark first, then the cursor");
    }

    #[test]
    fn the_list_of_held_keys_follows_presses_and_releases() {
        let mut down = Vec::new();
        note(&mut down, 1, true);
        note(&mut down, 2, true);
        note(&mut down, 1, false);
        note(&mut down, 2, true);
        assert_eq!(down, vec![2]);
    }
}
