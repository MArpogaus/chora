//! The modes of the view on the cube (K4, `docs/cube-modes.md`): in use
//! mode the front face fills the view and takes the input; in navigate
//! mode the cube stands back, the construct has the keyboard, and the
//! person turns the cube or steps into a face. The chips at the bottom
//! right, above the taskbar of the face, are the visible way: STEP BACK
//! in use mode, TURN LEFT, TURN RIGHT and STEP IN in navigate mode. `crate::view` holds the
//! model; this file draws it and takes its input.

use super::{
    Action, BTN_LEFT, ClientError, Command, Construct, Duration, FLY_MS, FLY_OUT_MS, Grab,
    InputMode, LOOK, NAME, NodeKind, Own, PropsUpdate, Query, RpcError, System, create, cube,
    faces::{self, Health},
    input::walk_key,
};
use crate::view::{Act, Mode, View};
use chora_kit::{
    words::{Language, Word},
    zoom,
};
use chora_scene::{Event, ipc::PressState};

use serde_json::{Value, json};

/// The group of the chips, and the prefix of a chip.
pub(crate) const MODES: &str = "construct-modes";
const CHIP: &str = "construct-mode-";
/// The turn keys of the cube, the one cube of chora (DB12).
const TURN_KEYS: [(&str, i32); 2] = [("Ctrl+Alt+Left", -1), ("Ctrl+Alt+Right", 1)];
/// The event of the window manager of the cube while its window
/// switcher shows; the switcher needs the binding of the step back.
pub(crate) const SWITCHER: &str = "xp.switcher";
/// The event of the window manager of the cube when the floating
/// windows of an output change (`chora_kit::float`).
pub(crate) const FLOATING: &str = "xp.floating";
/// The prefix of the desktop icons of the window manager of the cube.
const ICON: &str = "xp-icon-";
/// The room that the chips leave for a taskbar that the construct
/// cannot see yet.
const BAR: f64 = 40.0;
/// The chip that opens a cube while none is open: the visible way in.
/// The chips in the order of the screen, from the left.
const CHIPS: [Word; 4] = [
    Word::StepBack,
    Word::TurnLeft,
    Word::TurnRight,
    Word::StepIn,
];

/// Who does an act. Only a person moves the keyboard (principle 11): a
/// method or the voice leaves it where it is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum By {
    Person,
    Method,
}

/// The name of a chip in its node id.
fn chip_name(word: Word) -> &'static str {
    match word {
        Word::StepBack => "step-back",
        Word::TurnLeft => "turn-left",
        Word::TurnRight => "turn-right",
        _ => "step-in",
    }
}

fn chip_id(word: Word) -> String {
    format!("{CHIP}{}", chip_name(word))
}

/// The node of the chip of a word, which a hint of the cube takes.
pub(crate) fn chip_node(word: Word) -> String {
    chip_id(word)
}

/// Whether a node is a chip of the modes.
pub(crate) fn is_chip(node: &str) -> bool {
    node.starts_with(CHIP) && !node.ends_with("-text")
}

/// The act of a chip.
fn chip_act(word: Word) -> Act {
    match word {
        Word::StepBack => Act::StepBack,
        Word::TurnLeft => Act::Turn(-1),
        Word::TurnRight => Act::Turn(1),
        _ => Act::StepIn,
    }
}

/// The text of a chip: the word in capitals, an arrow beside a turn, and
/// the key of the step back while the construct holds it; the step
/// back is the one chip of use mode.
fn chip_text(word: Word, language: Language, step_back: Option<&str>) -> String {
    let text = word.text(language).to_owned();
    match (word, step_back) {
        (Word::StepBack, Some(key)) => format!("{text}  {}", key.replace("Escape", "Esc")),
        (Word::TurnLeft, _) => format!("\u{2190} {text}"),
        (Word::TurnRight, _) => format!("{text} \u{2192}"),
        _ => text,
    }
}

/// The name of a mode in an answer.
fn mode_name(mode: Mode) -> &'static str {
    match mode {
        Mode::Use => "use",
        Mode::Navigate => "navigate",
    }
}

/// The bindings that the construct holds for a cube: the turn keys, and
/// in use mode `step_back`, unless the window switcher of the faces
/// shows and needs it.
fn cube_bindings(mode: Mode, switching: bool, step_back: Option<&String>) -> Vec<(String, Grab)> {
    let mut wanted: Vec<(String, Grab)> = (TURN_KEYS.iter())
        .map(|(binding, by)| ((*binding).to_owned(), Grab::Turn(*by)))
        .collect();
    if let Some(binding) = step_back.filter(|_| mode == Mode::Use && !switching) {
        wanted.push((binding.clone(), Grab::StepBack));
    }
    wanted
}

/// The chips that show: those of the mode, and none while the camera is
/// in a pane, where the keys of the cube do not hold.
fn chips_of(view: View, flown: bool) -> &'static [Word] {
    if flown || view.mode() == Mode::Use {
        &[]
    } else {
        view.controls()
    }
}

/// The right edge of the chips in the row `[top, bottom]` of a view
/// `width` wide: left of the desktop icons in the right half that reach
/// into the row.
fn clear_right(width: f64, [top, bottom]: [f64; 2], icons: &[[f64; 4]]) -> f64 {
    (icons.iter())
        .filter(|[x, y, w, h]| x + w > width / 2.0 && *y < bottom && y + h > top)
        .map(|[x, ..]| *x)
        .fold(width, f64::min)
}

/// The refusal of a method of the cube while none is open.
pub(crate) fn no_cube() -> ClientError {
    ClientError::Rpc(RpcError::rejected("no cube is open; cube.open first"))
}

impl Construct {
    /// The texts of the chips, in the order of `CHIPS`.
    fn chip_texts(&self) -> Vec<(Word, String)> {
        let language = Language::of_session();
        let key = self.cube.as_ref().and_then(cube::Host::step_back_key);
        (CHIPS.into_iter())
            .map(|word| (word, chip_text(word, language, key)))
            .collect()
    }

    /// Creates the chips of a new cube, hidden, and shows those of its
    /// mode.
    pub(crate) fn open_modes(&mut self) -> Result<(), ClientError> {
        let mut commands = vec![create(MODES, NodeKind::Group, NAME, PropsUpdate::default())];
        for (word, text) in self.chip_texts() {
            commands.extend(self.styled().chip(&chip_id(word), MODES, &text));
        }
        self.hints.chips_zoom = 1.0;
        self.rt.conn.try_apply(commands)?;
        self.regrab()?;
        self.draw_help(false)?;
        self.draw_modes()
    }

    /// Removes the chips of a cube that went, and shows OPEN CUBE again.
    pub(crate) fn close_modes(&mut self) -> Result<(), ClientError> {
        self.rt.conn.try_apply(vec![Command::Remove {
            id: MODES.into(),
            to: None,
        }])?;
        self.regrab()?;
        self.draw_help(false)?;
        self.pane_input()?;
        Ok(())
    }

    /// Stood back, the windows of the panes take no pointer input: a
    /// press on a pane moves it, as on a floating plane. Else they take
    /// it.
    pub(crate) fn pane_input(&mut self) -> Result<(), ClientError> {
        let stood_back = (self.cube.as_ref()).is_some_and(|c| c.view().mode() == Mode::Navigate);
        let input = if stood_back {
            InputMode::Pass
        } else {
            InputMode::Accept
        };
        let commands = (self.panes.iter())
            .filter(|p| p.attached)
            .map(|p| {
                super::update(
                    &p.node(),
                    PropsUpdate {
                        input: Some(input),
                        ..PropsUpdate::default()
                    },
                )
            })
            .collect();
        self.rt.conn.try_apply(commands).map(drop)
    }

    /// The top of the taskbar of the front face on the screen: the chips
    /// stay above it. Before the window manager drew it, a guess.
    fn bar_top(&mut self) -> Result<f64, ClientError> {
        let Some(output) = self.cube.as_ref().map(cube::Host::front_output) else {
            return Ok(self.lens.h);
        };
        let selector = format!("id:{}-panel-{output}", self.face_manager());
        let bars: Vec<Value> = (self.rt.conn).call("scene.query", Query::new(&selector))?;
        let top = bars
            .first()
            .and_then(|bar| bar["rects"][&output][1].as_f64());
        Ok(top.unwrap_or(self.lens.h - BAR))
    }

    /// The boxes of the desktop icons of the window manager on the front
    /// face, in use mode, where the face shows at 1:1 on the screen.
    fn face_icons(&mut self) -> Result<Vec<[f64; 4]>, ClientError> {
        let Some(output) = (self.cube.as_ref())
            .filter(|c| c.view().forwards())
            .map(cube::Host::front_output)
        else {
            return Ok(Vec::new());
        };
        let images: Vec<Value> = (self.rt.conn).call("scene.query", Query::new("kind:image"))?;
        let icon = |node: &Value| {
            let id = node["id"].as_str()?;
            let r = node["rects"]
                .get(&output)
                .filter(|_| id.starts_with(ICON))?;
            Some([0, 1, 2, 3].map(|i| r.get(i).and_then(Value::as_f64).unwrap_or(0.0)))
        };
        Ok(images.iter().filter_map(icon).collect())
    }

    /// Places the chips of the mode at the bottom right, above the
    /// taskbar of the face, where they cover no title band and no button
    /// of a window, and hides the others; none while the camera is in a
    /// pane. Also after the output changed.
    /// They stay left of the desktop icons in their row. The chips that
    /// the hint bar holds, or fades out, are its own.
    pub(crate) fn draw_modes(&mut self) -> Result<(), ClientError> {
        self.pane_input()?;
        let flown = self.flown.is_some();
        let Some(shown) = self.cube.as_ref().map(|c| chips_of(c.view(), flown)) else {
            return Ok(());
        };
        let texts = self.chip_texts();
        let in_hints = shown.contains(&Word::StepIn) || self.hints.holds_chips();
        let zoom = self.zoom();
        let (width, bottom) = (self.lens.w / zoom, self.bar_top()? / zoom);
        let mut icons = self.face_icons()?;
        icons.iter_mut().flatten().for_each(|side| *side /= zoom);
        let mut commands = self.fitted(|s| {
            let look = s.styled();
            let mut right = clear_right(width, look.chip_row(bottom), &icons);
            let mut commands = Vec::new();
            for (word, text) in texts.iter().rev() {
                if in_hints && *word != Word::StepBack {
                    continue;
                }
                let show = shown.contains(word);
                let (chip, used) = look.place_chip(&chip_id(*word), text, [right, bottom], show);
                commands.extend(chip);
                right -= if show { used } else { 0.0 };
            }
            commands
        })?;
        let before = std::mem::replace(&mut self.hints.chips_zoom, zoom);
        if (before - zoom).abs() > f64::EPSILON {
            commands.push(super::update(MODES, PropsUpdate::at([0.0, 0.0])));
            zoom::enlarge(&mut commands, MODES, zoom);
        }
        self.rt.conn.try_apply(commands)?;
        self.hints.stale = true;
        self.draw_hints()
    }

    /// The bindings of the cube: the turn keys in both modes, and the
    /// fly-out binding in use mode, which steps back from the face. The
    /// step back gives its binding up while the window switcher of the
    /// faces shows, which cancels with it. A binding that another client
    /// holds is logged, and the chips still work.
    pub(crate) fn grab_cube_keys(&mut self) {
        let Some(host) = &self.cube else {
            return;
        };
        let step_back = self.flown.is_none().then_some(&self.settings.value.fly_out);
        let wanted = cube_bindings(host.view().mode(), host.switching, step_back);
        let mut step_back = None;
        for (binding, action) in wanted {
            let is_step_back = matches!(action, Grab::StepBack);
            let grabbed = (binding.parse().map_err(|e| format!("{e}")))
                .and_then(|parsed| self.rt.grab(parsed, action).map_err(|e| e.to_string()));
            match grabbed {
                Ok(true) if is_step_back => step_back = Some(binding),
                Ok(_) => {}
                Err(err) => crate::log::log_warn!("chora-construct: the cube key {binding}: {err}"),
            }
        }
        if let Some(host) = self.cube.as_mut() {
            host.set_step_back_key(step_back);
        }
        if let Err(err) = self.draw_modes() {
            crate::log::log_warn!("chora-construct: the chips of the cube: {err}");
        }
    }

    /// Holds the binding of the step back, which a cube that stands back
    /// has no use for, ahead of a step in: a press in between waits for it.
    pub(crate) fn hold_step_back(&mut self) {
        let held = (self
            .settings
            .value
            .fly_out
            .parse()
            .map_err(|e| format!("{e}")))
        .and_then(|b| self.rt.grab(b, Grab::StepBack).map_err(|e| e.to_string()));
        if let Err(err) = held {
            crate::log::log_warn!("chora-construct: the step back: {err}");
        }
    }

    /// The turn keys while a cylinder stands and no cube has them.
    pub(crate) fn grab_cylinder_keys(&mut self) {
        if self.cube.is_some() || self.cylinders.is_empty() {
            return;
        }
        for (binding, by) in TURN_KEYS {
            let grabbed = (binding.parse().map_err(|e| format!("{e}")))
                .and_then(|b| self.rt.grab(b, Grab::Turn(by)).map_err(|e| e.to_string()));
            if let Err(err) = grabbed {
                crate::log::log_warn!("chora-construct: the turn key {binding}: {err}");
            }
        }
    }

    /// The step of the person out of a pane, by the fly-out key or the
    /// hint `Step back`: the camera leaves the pane, and with a cube open
    /// the person stands back from it in every case, also when the pane
    /// was flown into from a face, so one state follows every pane, where
    /// the bar names the way into a face (co-79). Out of a window that the
    /// person types into where it stands, the walk gets the keyboard.
    pub(crate) fn step_out(&mut self) -> Result<(), ClientError> {
        if self.typed_into().is_some() {
            return self.keyboard_back();
        }
        let from_pane = self.in_pane();
        self.fly_out()?;
        if from_pane && self.cube_in_use() {
            return self.mode_act(Act::StepBack, By::Person);
        }
        Ok(())
    }

    /// Does an act on the view of the cube, by a chip, a key, the voice
    /// or a method. An act that the mode has no use for does nothing. A
    /// step back from inside a pane flies out of the pane first, also
    /// while the camera is still gliding into it, as right after a pull
    /// (co-80c r10): the key of the cube holds the step back then.
    pub(crate) fn mode_act(&mut self, act: Act, by: By) -> Result<(), ClientError> {
        if let Act::Turn(turns) = act {
            return self.turn_cube(turns, None, by == By::Person).map(drop);
        }
        if self.cube.is_none() {
            return Err(no_cube());
        }
        if act == Act::StepBack && self.in_pane() {
            self.fly_out()?;
        }
        let changed =
            (self.cube.as_mut()).is_some_and(|host| host.act(act, chora_kit::clock::now()));
        if !changed {
            return Ok(());
        }
        if act == Act::StepBack {
            self.go_to_the_overlook();
            self.make_way()?;
        }
        if act == Act::StepIn {
            if by == By::Person {
                self.give_the_keyboard_back();
            }
            let home = self.cube.as_ref().map(cube::Host::home);
            self.stride = None;
            if let Some(home) = home.filter(|home| *home != self.pose) {
                self.glide_to(home, FLY_MS, None);
            }
        } else if by == By::Person {
            self.take_the_keyboard()?;
        }
        self.regrab()?;
        self.draw_modes()?;
        self.frame()
    }

    /// The camera steps back from the cube, on a curve round it from a pane
    /// that it leaves, which is the pane ahead there as well (co-85).
    fn go_to_the_overlook(&mut self) {
        let Some(to) = self.cube.as_ref().map(|host| host.overlook(&self.lens)) else {
            return;
        };
        let leaves = self.glide.take().is_some_and(|glide| glide.zoom.is_some());
        self.stride = None;
        self.glide_to(to, FLY_OUT_MS, None);
        if let Some(glide) = self.glide.as_mut() {
            glide.smooth = true;
        }
        if leaves {
            self.shape_flight(false);
            self.stepped_out = self.stepped_out.take().map(|(pane, _)| (pane, to));
        }
    }

    /// The methods `view.step_back` and `view.step_in`.
    pub(crate) fn mode_method(&mut self, act: Act) -> Result<Value, RpcError> {
        let failed = |err| match err {
            ClientError::Rpc(err) => err,
            err => RpcError::rejected(err.to_string()),
        };
        self.mode_act(act, By::Method).map_err(failed)?;
        Ok(json!({"mode": self.cube.as_ref().map(|c| mode_name(c.view().mode()))}))
    }

    /// The construct takes the keyboard for the keys of navigate mode,
    /// because the person stepped back, and notes the window that had it;
    /// with none having it, the window of a pane that is noted stays.
    pub(crate) fn take_the_keyboard(&mut self) -> Result<(), ClientError> {
        let window = self.focused_surface()?;
        let kept = (self.cube.as_ref())
            .and_then(cube::Host::noted_window)
            .is_some_and(|noted| self.own_window(noted));
        if let Some(host) = &mut self.cube
            && !(window.is_none() && kept)
        {
            host.note_focus(window);
        }
        self.walk_keys = true;
        self.rt.conn.apply(the_keyboard_to_the_look())
    }

    /// The window that had the keyboard before the step back gets it
    /// again, through its window manager, when the person steps in and
    /// the face of then is at the front again. Else, also when that window
    /// closed meanwhile, the look of the face gets it at the end of the
    /// flight. A step in by a method moves no keyboard.
    pub(crate) fn give_the_keyboard_back(&mut self) {
        let Some(host) = self.cube.as_mut() else {
            return;
        };
        let noted = host.take_focus();
        let given = noted.is_some_and(|surface| self.activate_in_face(&surface));
        if let Some(host) = self.cube.as_mut().filter(|_| !given) {
            host.owes_keys = true;
        }
    }

    /// The look of the face that the person stepped into takes the
    /// keyboard, once the flight has ended and the look is up: what the
    /// person types must not end in the walk behind the face, nor in a window
    /// of the space there, nor with nobody. Not when the person went on into
    /// a pane before that: its window has the keyboard.
    pub(crate) fn keys_to_the_face(&mut self) -> Result<(), ClientError> {
        let (flies, left) = (self.glide.is_some(), self.in_pane());
        let Some(host) = (self.cube.as_mut()).filter(|host| host.owes_keys) else {
            return Ok(());
        };
        if left || host.view().mode() != Mode::Use {
            host.owes_keys = false;
            return Ok(());
        }
        if flies || host.steps() || !host.works() {
            return Ok(());
        }
        if self.help || self.list.is_some() || self.chat_types {
            return Ok(());
        }
        host.owes_keys = false;
        let own = (self.core_focus.as_deref()).is_some_and(|window| self.own_window(window));
        if !self.walk_had_keys && !own && self.has_keys("*")? {
            return Ok(());
        }
        self.rt
            .conn
            .apply(vec![Command::FocusNode { node: None }])?;
        let call = json!({"client": self.face_manager(), "method": "activate", "params": {}});
        let taken: Result<Value, _> =
            (self.rt.conn).call_within("methods.call", call, super::float::ANSWER);
        let Err(err) = taken else {
            return Ok(());
        };
        crate::log::log_warn!("chora-construct: the keyboard of the face: {err}");
        self.rt.conn.apply(the_keyboard_to_the_look())
    }

    /// The window of a face gets the keyboard, through the window manager
    /// of the faces; answers whether that has the window.
    pub(crate) fn activate_in_face(&mut self, surface: &str) -> bool {
        self.activate_by(&self.face_manager(), surface)
    }

    /// The window manager `manager` gives its window `surface` the keyboard;
    /// answers whether it did.
    pub(crate) fn activate_by(&mut self, manager: &str, surface: &str) -> bool {
        let call = json!({"client": manager, "method": "activate",
            "params": {"surface": surface}});
        let wait = super::float::ANSWER;
        let activated: Result<Value, _> = (self.rt.conn).call_within("methods.call", call, wait);
        if let Err(err) = &activated {
            crate::log::log_warn!("chora-construct: the focus after the step in: {err}");
        }
        activated.is_ok()
    }

    /// The window switcher of the faces shows or went: the binding of
    /// the step back goes to it, or comes back.
    fn switcher(&mut self, shown: bool) -> Result<(), ClientError> {
        match &mut self.cube {
            Some(host) if host.switching != shown => host.switching = shown,
            _ => return Ok(()),
        }
        self.regrab()
    }

    /// The act of a key that the look node got. In navigate mode F1 shows
    /// the keys, Escape closes the cube, the other keys of the view act
    /// and the rest go on to the walk, and so do all of them while the
    /// person looks at something else than the cube. In use
    /// mode the keys of the walk do nothing, so that the face stays at
    /// 1:1; the keys that open something go on.
    fn key_act(&self, view: View, key: &str, modifiers: &[String]) -> Option<Pressed> {
        if view.mode() == Mode::Navigate && self.cube_ahead().is_none() {
            return None;
        }
        let front_failed = self.cube.as_ref().is_some_and(cube::Host::front_failed);
        if front_failed && key == "Return" {
            return Some(Pressed::Retry);
        }
        if view.mode() == Mode::Navigate && modifiers.is_empty() {
            match key {
                "F1" => return Some(Pressed::Help),
                "Escape" => return Some(Pressed::Close),
                _ => {}
            }
        }
        if let Some(act) = view.key(key).filter(|_| modifiers.is_empty()) {
            return Some(Pressed::Act(act));
        }
        let opens = self
            .settings
            .value
            .action(key, modifiers)
            .is_some_and(|action| match action {
                Action::System(system) => *system == System::Terminal || system.in_every_look(),
                Action::Look(own) => *own == Own::Windows,
            });
        (view.mode() == Mode::Use && !opens).then_some(Pressed::Nothing)
    }

    /// The act of a press of the left button on a chip, or on a face in
    /// navigate mode while the cube rests. An injected press does
    /// nothing, as for the other controls.
    fn press_act(
        &mut self,
        view: View,
        node: &str,
        (at, injected): ([f64; 2], bool),
    ) -> Option<Pressed> {
        let chip = CHIPS.into_iter().find(|w| chip_id(*w) == node);
        let face = cube::face_of(node).filter(|_| view.mode() == Mode::Navigate);
        let pressed = press_of(chip, face, injected && !self.rt.accepts_injected())?;
        if let (Pressed::Face(face), Some(host)) = (&pressed, &mut self.cube) {
            let window = cube::press_window(node, host.rests());
            host.press(*face, window, at);
            return Some(Pressed::Nothing);
        }
        Some(pressed)
    }

    /// The pointer moved during a press on a face: the cube follows the
    /// hand, also when the press began on a floating window. An injected move ends the press: it is not the hand of the
    /// person. `time` is the time of the input of the move.
    fn drag_act(
        &mut self,
        node: &str,
        (at, injected): ([f64; 2], bool),
        time: Duration,
    ) -> Result<Option<Pressed>, ClientError> {
        if cube::face_of(node).is_none() {
            return Ok(None);
        }
        let ignored = injected && !self.rt.accepts_injected();
        let width = self.lens.w;
        let now = chora_kit::clock::now();
        let Some(host) = &mut self.cube else {
            return Ok(None);
        };
        if ignored {
            host.forget_press(now);
            return Ok(Some(Pressed::Nothing));
        }
        match host.drag(at, width, time) {
            cube::Dragged::Yaw(_) => {
                self.frame()?;
                self.sync_float()?;
            }
            cube::Dragged::Pull(window) => {
                host.forget_press(now);
                self.pull_plane(&window, at)?;
            }
            cube::Dragged::Nothing => {}
        }
        Ok(Some(Pressed::Nothing))
    }

    /// The release of a press on a face: a click steps into the face,
    /// when the cube rests in navigate mode. Not an injected release.
    /// `time` is the time of the input of the release.
    fn release_act(
        &mut self,
        view: View,
        node: &str,
        injected: bool,
        time: Duration,
    ) -> Option<Pressed> {
        let hit = cube::face_of(node)?;
        let ignored = injected && !self.rt.accepts_injected();
        let face = self
            .cube
            .as_mut()?
            .release(chora_kit::clock::now(), time)
            .filter(|_| !ignored);
        if view.mode() == Mode::Use && !ignored && self.failed_face(hit) {
            return Some(Pressed::Retry);
        }
        let rests = view.mode() == Mode::Navigate && !view.turning();
        Some(
            face.filter(|_| rests)
                .map_or(Pressed::Nothing, Pressed::Face),
        )
    }

    /// What a step in on a face that failed to start does instead: it
    /// tries again.
    fn retrying(&self, pressed: Option<Pressed>) -> Option<Pressed> {
        let front_failed = self.cube.as_ref().is_some_and(cube::Host::front_failed);
        match pressed {
            Some(Pressed::Act(Act::StepIn)) if front_failed => Some(Pressed::Retry),
            Some(Pressed::Face(face)) if self.failed_face(face) => Some(Pressed::Retry),
            other => other,
        }
    }

    /// Whether the window manager of a face failed to start.
    fn failed_face(&self, face: usize) -> bool {
        let failed = |host: &cube::Host| matches!(host.health_of(face), Health::Failed(_));
        self.cube.as_ref().is_some_and(failed)
    }

    /// The act of a press or a release on the card of a failed face: the
    /// release tries again, an injected one outside a test session not.
    ///
    fn card_act(&self, event: &Event) -> Option<Pressed> {
        match event {
            Event::PointerPressed { node, button, .. } // injected: the press only takes the card; its release checks the flag
                if *button == BTN_LEFT && node.starts_with(faces::CARD) =>
            {
                Some(Pressed::Nothing)
            }
            Event::PointerReleased {
                node,
                button,
                injected,
                ..
            } if *button == BTN_LEFT && node.starts_with(faces::CARD) => {
                let ignored = *injected && !self.rt.accepts_injected();
                Some(if ignored {
                    Pressed::Nothing
                } else {
                    Pressed::Retry
                })
            }
            _ => None,
        }
    }

    /// The pointer came over a face or left it: the edge of the face
    /// under the pointer is lit in navigate mode.
    fn hover_act(&mut self, node: &str, over: bool) -> Result<bool, ClientError> {
        let Some(face) = cube::face_of(node) else {
            return Ok(false);
        };
        let Some(host) = &mut self.cube else {
            return Ok(false);
        };
        let now = if over {
            Some(face)
        } else {
            host.hover().filter(|hovered| *hovered != face)
        };
        if host.set_hover(now) {
            self.frame()?;
            self.draw_hints()?;
        }
        Ok(true)
    }

    /// The input of the modes, before the walk gets it: a grabbed key of
    /// the cube, a plain key, a click on a chip, and a click on a face
    /// in navigate mode. Answers whether the event was for the modes.
    ///
    pub(crate) fn modes_input(&mut self, event: &Event) -> Result<bool, ClientError> {
        let Some(view) = self.cube.as_ref().map(cube::Host::view) else {
            return Ok(false);
        };
        if let Some(done) = self.manager_event(event) {
            return done.map(|()| true);
        }
        if self.press_on_a_pane(event)? {
            return Ok(true);
        }
        let card = self.card_act(event);
        let walked = walk_key(event, self.rt.accepts_injected());
        let pressed = match event {
            _ if card.is_some() => card,
            Event::InputKey {
                binding,
                state: PressState::Pressed,
                .. // injected: the runtime drops an injected binding key unless it accepts them
            } => match self.rt.action(binding) {
                Some(&Grab::StepBack) => Some(Pressed::Act(Act::StepBack)),
                Some(&Grab::Turn(by)) => Some(Pressed::Act(Act::Turn(by))),
                _ => None,
            },
            _ if walked.is_some() => {
                walked.and_then(|(key, modifiers, _)| self.key_act(view, key, modifiers))
            }
            Event::PointerEntered { node, .. } => return self.hover_act(node, true), // injected: Construct::event drops an injected pointer event first
            Event::PointerLeft { node } => return self.hover_act(node, false),
            _ => self.pointer_act(view, event)?,
        };
        match self.retrying(pressed) {
            Some(Pressed::Retry) => self.retry_cube()?,
            Some(Pressed::Act(act)) => self.mode_act(act, By::Person)?,
            Some(Pressed::Face(face)) => self.step_into(face)?,
            Some(Pressed::Help) => self.toggle_help()?,
            Some(Pressed::Close) => self.close_cube()?,
            Some(Pressed::Nothing) => {}
            None => return Ok(false),
        }
        Ok(true)
    }

    /// The act of a press of the left button, of a move during it and of
    /// its release.
    fn pointer_act(&mut self, view: View, event: &Event) -> Result<Option<Pressed>, ClientError> {
        Ok(match event {
            Event::PointerPressed {
                node,
                button,
                position,
                injected,
                ..
            } if *button == BTN_LEFT => self.press_act(view, node, (*position, *injected)),
            Event::PointerMoved {
                node,
                position,
                injected,
                time,
                ..
            } => self.drag_act(node, (*position, *injected), cube::input_time(*time))?,
            Event::PointerReleased {
                node,
                button,
                injected,
                time,
                ..
            } if *button == BTN_LEFT => {
                self.release_act(view, node, *injected, cube::input_time(*time))
            }
            _ => None,
        })
    }

    /// Stood back, a press on a pane starts to move it, as a plain drag
    /// on a floating plane pulls a window out: a drop over a face gives
    /// the window back. On the empty space any pane under the pointer
    /// takes the press, on a face only a pane nearer than the face.
    /// A press on the name of a pane is for that pane.
    /// Whether it took the press.
    pub(crate) fn press_on_a_pane(&mut self, event: &Event) -> Result<bool, ClientError> {
        let mode = self.cube.as_ref().map(|c| c.view().mode());
        if mode != Some(Mode::Navigate) {
            return Ok(false);
        }
        let Event::PointerPressed {
            node,
            button,
            position,
            injected,
            ..
        } = event
        else {
            return Ok(false);
        };
        let pane = if *node == LOOK || self.is_card(node) {
            self.name_at(*position).or_else(|| self.pane_at(*position))
        } else if cube::face_of(node).is_some() {
            self.pane_before_cube(*position)
        } else {
            None
        };
        if *button != BTN_LEFT || pane.is_none() {
            return Ok(false);
        }
        if *injected && !self.rt.accepts_injected() {
            return Ok(true);
        }
        self.press(*position, true)?;
        Ok(true)
    }

    /// The pane under a point of the output that is nearer than the front
    /// face of the cube.
    pub(crate) fn pane_before_cube(&self, at: [f64; 2]) -> Option<usize> {
        let face = self.cube.as_ref()?.front_depth(&self.pose);
        self.pane_at(at)
            .filter(|&i| super::space::depth(&self.pose, self.panes[i].at) < face)
    }

    /// An event that the window manager of the cube emitted: its window
    /// switcher shows or went, or the floating windows of an output
    /// changed. None for another event.
    fn manager_event(&mut self, event: &Event) -> Option<Result<(), ClientError>> {
        let Event::Emitted {
            event,
            client,
            data,
        } = event
        else {
            return None;
        };
        if *client != self.face_manager() {
            return None;
        }
        match event.as_str() {
            SWITCHER => Some(self.switcher(data["shown"].as_bool().unwrap_or(false))),
            FLOATING => {
                let floated = serde_json::from_value(data.clone());
                Some(floated.map_or(Ok(()), |f| self.floated(f)))
            }
            _ => None,
        }
    }

    /// Steps into a face: the cube turns to it first when another one is
    /// at the front.
    pub(crate) fn step_into(&mut self, face: usize) -> Result<(), ClientError> {
        let by = self.cube.as_ref().map_or(0, |c| c.turns_to(face));
        if by != 0 {
            self.turn_cube(by, None, false)?;
        }
        self.mode_act(Act::StepIn, By::Person)
    }
}

/// What a press of the left button on a chip or on a face does; none
/// for another node. A press that the construct must ignore, as an
/// injected one outside a test session, does nothing.
fn press_of(chip: Option<Word>, face: Option<usize>, ignored: bool) -> Option<Pressed> {
    match (chip, face) {
        (None, None) => None,
        _ if ignored => Some(Pressed::Nothing),
        (Some(word), _) => Some(Pressed::Act(chip_act(word))),
        (None, Some(face)) => Some(Pressed::Face(face)),
    }
}

/// What a key or a press of the left button does to the view.
#[derive(Debug, PartialEq, Eq)]
enum Pressed {
    Act(Act),
    Face(usize),
    /// F1 stood back: no program is there to take it.
    Help,
    /// Escape stood back: the way out of the cube.
    Close,
    Retry,
    Nothing,
}

/// The commands that give the keyboard to the look node of the
/// construct: first no surface has the focus, so that the window manager
/// of the window that had it draws it inactive and holds it no more (I3).
pub(crate) fn the_keyboard_to_the_look() -> Vec<Command> {
    vec![
        chora_kit::wm::focus::release(),
        Command::FocusNode {
            node: Some(LOOK.into()),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step_back_bound(mode: Mode, switching: bool) -> bool {
        let key = "Alt+Escape".to_owned();
        let wanted = cube_bindings(mode, switching, Some(&key));
        let turns = wanted.iter().filter(|(_, g)| matches!(g, Grab::Turn(_)));
        assert_eq!(turns.count(), 2, "the turn keys are bound in every state");
        (wanted.iter()).any(|(b, g)| b == "Alt+Escape" && matches!(g, Grab::StepBack))
    }

    /// The step back focuses no surface before the look node takes the
    /// keyboard, so that the window manager of the window that had it
    /// learns that it lost it (I3).
    #[test]
    fn the_step_back_takes_the_focus_from_the_window() {
        let commands = serde_json::to_value(the_keyboard_to_the_look()).unwrap();
        let expected = json!([{"focus": {"surface": null}}, {"focus_node": {"node": LOOK}}]);
        assert_eq!(commands, expected);
    }

    #[test]
    fn the_step_back_binding_goes_to_the_window_switcher_while_it_shows() {
        assert!(step_back_bound(Mode::Use, false));
        assert!(
            !step_back_bound(Mode::Use, true),
            "the switcher cancels with it"
        );
        assert!(
            !step_back_bound(Mode::Navigate, false),
            "stood back already"
        );
    }

    #[test]
    fn an_ignored_press_does_nothing_on_a_chip_and_on_a_face() {
        let chip = Some(Word::TurnLeft);
        assert_eq!(press_of(chip, None, true), Some(Pressed::Nothing));
        assert_eq!(press_of(None, Some(1), true), Some(Pressed::Nothing));
        assert_eq!(press_of(None, None, true), None, "another node");
        let turn = Pressed::Act(Act::Turn(-1));
        assert_eq!(press_of(chip, None, false), Some(turn), "to the left");
        let right = Pressed::Act(Act::Turn(1));
        assert_eq!(press_of(Some(Word::TurnRight), Some(0), false), Some(right));
        assert_eq!(press_of(None, Some(2), false), Some(Pressed::Face(2)));
    }

    #[test]
    fn the_chips_stay_left_of_the_desktop_icons_in_their_row() {
        let bin = [1202.0, 684.0, 78.0, 70.0];
        assert!((clear_right(1280.0, [722.0, 762.0], &[bin]) - 1202.0).abs() < 1e-9);
        let above = [1202.0, 500.0, 78.0, 70.0];
        let left = [0.0, 700.0, 78.0, 70.0];
        let free = clear_right(1280.0, [722.0, 762.0], &[above, left]);
        assert!(
            (free - 1280.0).abs() < 1e-9,
            "no icon in the row at the right"
        );
    }

    #[test]
    fn no_chip_shows_while_the_camera_is_in_a_pane() {
        let mut view = View::default();
        assert_eq!(chips_of(view, false), [], "use mode has no corner chip");
        assert_eq!(chips_of(view, true), []);
        view.act(Act::StepBack);
        assert_eq!(chips_of(view, false).len(), 3);
        assert_eq!(chips_of(view, true), [], "navigate mode too");
    }

    #[test]
    fn a_chip_names_its_key_or_its_way() {
        let text = |word| chip_text(word, Language::En, Some("Alt+Escape"));
        assert_eq!(chip_text(Word::StepBack, Language::En, None), "Step back");
        assert_eq!(text(Word::StepBack), "Step back  Alt+Esc");
        assert_eq!(text(Word::TurnLeft), "\u{2190} Turn left");
        assert_eq!(text(Word::TurnRight), "Turn right \u{2192}");
        assert_eq!(text(Word::StepIn), "Step in");
    }
}
