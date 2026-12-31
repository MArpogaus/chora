//! The hint bar at the bottom of the output: which hints stand there, the
//! capsule with their keys and words, the label of the front face above it,
//! and the pointer on them. What a hint looks like is in `hints`.

use super::{ClientError, Command, Construct, Duration, Instant, NAME, PropsUpdate, Value};
use chora_kit::zoom;

impl Construct {
    /// When the time of the hints ends; never while the cube turns or a
    /// hand holds it, as the time stands still then.
    pub(crate) fn hint_deadline(&self) -> Option<Instant> {
        let turning = self.cube.as_ref().is_some_and(crate::cube::Host::turning);
        self.hints.until.filter(|_| !turning)
    }

    /// The window manager whose pane fills the screen, with the output of
    /// the pane; empty in the pane of a program and on the way into a pane.
    fn manager_on_screen(&self) -> [String; 2] {
        let pane = (self.flown.as_ref())
            .and_then(|flown| self.panes.iter().find(|p| p.source == flown.surface));
        match pane.map(|p| (&p.content, &p.source)) {
            Some((crate::Content::Manager { manager }, output)) => {
                [manager.clone(), output.clone()]
            }
            _ => <[String; 2]>::default(),
        }
    }

    /// Notes where the camera stands, for [`Self::emit_view`]: in a pane, or
    /// in a face of the cube, from its arrival there until it leaves.
    fn look_around(&mut self) {
        let flown = self.in_pane();
        let command = self.help || self.list.is_some();
        let face = if flown {
            self.manager_on_screen()
        } else {
            let in_face = |c: &&crate::cube::Host| {
                c.view().mode() == crate::view::Mode::Use && !c.steps() && !command
            };
            (self.cube.as_ref().filter(in_face))
                .map(|c| [c.client().to_owned(), c.front_output()])
                .unwrap_or_default()
        };
        if flown != self.hints.flown || face != self.hints.face {
            self.hints.announce = true;
        }
        (self.hints.flown, self.hints.face) = (flown, face);
    }

    /// The set of hints that applies now, and the hint of the pointer,
    /// none while a command surface, a question or a moving pane hides
    /// them. A change of the camera into or out of a pane starts the time
    /// of its hints, which runs from the arrival in the pane: a program that
    /// fills the screen shows no way out of its own (owner 12-25). A face
    /// of the cube has the bar of its look and shows none (dm-1). While the cube turns the time stands still: a held
    /// act reads the same pose twice and a screen-fixed capsule that
    /// rests between the two reads moves (I2).
    fn hint_set(&mut self) -> Option<crate::hints::Set> {
        use crate::hints::{FLOWN, Set, WALK};
        let now = Instant::now();
        let flown = self.in_pane();
        let in_face = self.cube_in_use();
        let engaged = flown || in_face;
        self.hints.announce |= !self.hints.started;
        let entering = flown && self.glide.is_some();
        if !self.hints.started || engaged != self.hints.engaged || entering {
            self.hints.started = true;
            self.hints.until = Some(now + if engaged { FLOWN } else { WALK });
        }
        self.hints.engaged = engaged;
        self.hints.stays &= !engaged && self.typed_into().is_none();
        if self.hint_deadline().is_some_and(|t| t <= now) {
            self.hints.until = None;
        }
        let stood_back = self.cube_shown().is_some_and(|c| !c.view().forwards());
        let busy = self.shows_start()
            || self.list.is_some()
            || self.help
            || self.asked
            || self.moving.is_some()
            || (self.glide.is_some() && !self.flying_into())
            || self
                .cube
                .as_ref()
                .is_some_and(crate::cube::Host::hides_hints)
            || self.effects.animating();
        if busy || !self.active {
            return None;
        }
        if self.overview.is_some() {
            return Some(Set::Overview);
        }
        if self.typed_into().is_some() {
            return Some(Set::Window);
        }
        if self.nothing_in_sight() {
            return Some(Set::Walk);
        }
        if !engaged && self.cylinder_ahead().is_some() {
            return Some(Set::Cylinder);
        }
        if stood_back && !flown && self.cube_ahead().is_some() {
            return Some(Set::Cube);
        }
        if engaged {
            return (flown && self.hints.until.is_some()).then_some(Set::Flown);
        }
        let shows = self.hints.until.is_some() || self.hints.low || self.hints.stays;
        (shows && (stood_back || self.cube_shown().is_none())).then_some(Set::Walk)
    }

    /// The caps of the key of an action: a one-letter key if it has one,
    /// else the shortest chord, so that `Super T` names the terminal and
    /// not `Super Return` (co-88).
    pub(crate) fn keys_of(&self, action: impl Into<crate::config::Action>) -> Vec<String> {
        let action = action.into();
        (self.settings.value.common.bindings.iter())
            .filter(|(_, bound)| **bound == action)
            .min_by_key(|(key, _)| key.chars().count())
            .map_or_else(Vec::new, |(k, _)| crate::glass::chord(k))
    }

    /// The chord of the list of all keys, one everywhere that names it: the
    /// bound key that works now (`hints::keys_chord`).
    pub(crate) fn help_chord(&self) -> Vec<String> {
        crate::hints::keys_chord(&self.settings.value.common.bindings, |key| {
            self.rt.holds(key)
        })
    }

    /// The hints of a set that have room in the bar; while the person
    /// types into the chat, only those of the keys that still work.
    fn hint_items(&self, set: crate::hints::Set) -> Vec<crate::hints::Item> {
        let width = self.hint_room().width;
        let mut hints = self.hints_of(set);
        hints.retain(|item| !self.chat_types || crate::hints::works_beside_text(&item.keys));
        crate::hints::fitting(&self.styled(), hints, width)
    }

    /// The hints of a set, with the keys of the settings.
    fn hints_of(&self, set: crate::hints::Set) -> Vec<crate::hints::Item> {
        use crate::{
            glass::chord,
            hints::{HINT, Item, Set},
        };
        use chora_kit::words::{Language, Word};
        let language = Language::of_session();
        let item = |keys: Vec<String>, word: Word, hit: &str| Item {
            keys,
            word: word.text(language).to_owned(),
            keys_last: false,
            hit: format!("{HINT}{hit}"),
            chip: false,
        };
        match set {
            Set::Walk => self.walk_items(language),
            Set::Window => self.window_items(language),
            Set::Flown => {
                let out = chord(&self.settings.value.fly_out);
                vec![item(out, Word::StepBack, "step-back")]
            }
            Set::Cube => {
                let mut hints = self.cube_hints(language);
                hints.push(item(chord("Escape"), Word::Close, "close-cube"));
                hints.extend(self.pane_hints(language));
                hints.push(item(self.help_chord(), Word::AllKeys, "keys"));
                hints
            }
            Set::Overview => {
                let [next, back] = crate::hints::overview_words(language).map(str::to_owned);
                vec![
                    item(chord("Return"), Word::FlyIn, "fly-marked"),
                    Item {
                        word: next,
                        ..item(chord("Tab"), Word::WindowsHint, "next")
                    },
                    Item {
                        word: back,
                        ..item(chord("Escape"), Word::Close, "overview")
                    },
                    item(self.help_chord(), Word::AllKeys, "keys"),
                ]
            }
            Set::Cylinder => {
                let mut hints = vec![item(chord("Ctrl+Alt+Left"), Word::TurnLeft, "turn-left")];
                if self.pane_ahead().is_some() {
                    let key = self.keys_of(crate::config::Own::FlyIn);
                    hints.push(item(key, Word::FlyIn, "fly-in"));
                }
                hints.push(Item {
                    keys_last: true,
                    ..item(chord("Ctrl+Alt+Right"), Word::TurnRight, "turn-right")
                });
                hints.push(item(chord("Escape"), Word::Close, "close-cylinder"));
                hints.push(item(self.help_chord(), Word::AllKeys, "keys"));
                hints
            }
        }
    }

    /// The hints of a window that the person types into where it stands.
    fn window_items(&self, language: chora_kit::words::Language) -> Vec<crate::hints::Item> {
        use crate::hints::{HINT, Item};
        use chora_kit::{actions::System, words::Word};
        let item = |keys: Vec<String>, word: Word, hit: &str| Item {
            keys,
            word: word.text(language).to_owned(),
            keys_last: false,
            hit: format!("{HINT}{hit}"),
            chip: false,
        };
        let back = crate::glass::chord(&self.settings.value.fly_out);
        let into = self
            .put_in_hint(language)
            .or_else(|| self.give_hint(language));
        [
            item(back, Word::Walk, "step-back"),
            item(Vec::new(), Word::FlyIn, "fly-to"),
            item(self.keys_of(System::Close), Word::Close, "close"),
        ]
        .into_iter()
        .chain(into)
        .chain([item(self.help_chord(), Word::AllKeys, "keys")])
        .collect()
    }

    /// The hints of the walk (`hints::walking`), with the keys of the
    /// settings.
    fn walk_items(&self, language: chora_kit::words::Language) -> Vec<crate::hints::Item> {
        use crate::{
            config::Own,
            hints::{HINT, Item, Walking},
        };
        use chora_kit::{actions::System, words::Word};
        let key = |action: Own| self.keys_of(action);
        let item = |keys: Vec<String>, word: Word, hit: &str| Item {
            keys,
            word: word.text(language).to_owned(),
            keys_last: false,
            hit: format!("{HINT}{hit}"),
            chip: false,
        };
        let walk: Vec<String> = [Own::Forward, Own::Left, Own::Back, Own::Right]
            .into_iter()
            .flat_map(key)
            .collect();
        let ahead = self.pane_ahead().is_some();
        let cube = self.cube_window().is_some();
        let beside = self.face_manager_elsewhere();
        let mut hints = crate::hints::walking(self.panes.len(), ahead, cube);
        if self.nothing_in_sight() {
            hints.insert(1, Walking::Home);
        }
        (hints.into_iter())
            .filter_map(|hint| {
                Some(match hint {
                    Walking::IntoFace if beside => return self.give_hint(language),
                    Walking::IntoFace => return self.put_in_hint(language),
                    Walking::Cube if beside => return None,
                    Walking::Walk => item(walk.clone(), Word::Walk, "walk"),
                    Walking::Home => Item {
                        word: Own::Home.words().to_owned(),
                        ..item(key(Own::Home), Word::Walk, "home")
                    },
                    Walking::FlyIn => item(key(Own::FlyIn), Word::FlyIn, "fly-in"),
                    Walking::Windows => item(key(Own::Windows), Word::WindowsHint, "windows"),
                    Walking::Cube => item(key(Own::Cube), Word::Cube, "cube"),
                    Walking::Terminal => Item {
                        word: crate::hints::terminal_word(language).to_owned(),
                        ..item(self.keys_of(System::Terminal), Word::Walk, "terminal")
                    },
                    Walking::Keys => item(self.help_chord(), Word::AllKeys, "keys"),
                })
            })
            .collect()
    }

    /// The hints of the cube stood back besides its own: the click that
    /// flies into a pane beside the cube (co-64), and the pull key, named
    /// wherever it acts, with or without a pane beside (co-70).
    fn pane_hints(&self, language: chora_kit::words::Language) -> Vec<crate::hints::Item> {
        use crate::hints::{HINT, Item, click_caps};
        let mut hints = Vec::new();
        if self.pane_beside() {
            hints.push(Item {
                keys: click_caps(language),
                word: chora_kit::words::Word::FlyIn.text(language).to_owned(),
                keys_last: false,
                hit: format!("{HINT}click-pane"),
                chip: false,
            });
        }
        hints.extend(self.put_in_hint(language));
        hints.extend(self.pull_out_hint(language));
        hints
    }

    /// The hint `Super Alt 2 Into face`, wherever the give key of the face
    /// manager puts the window of a pane into the face at the front
    /// (`pane_to_face`, co-79): the one key into a face out of a pane.
    fn put_in_hint(&self, language: chora_kit::words::Language) -> Option<crate::hints::Item> {
        use crate::hints::{HINT, Item, back_word, give_key_of, put_word};
        let window = self.pane_to_face()?;
        let key = give_key_of(&self.face_manager())?;
        let back = self.put_back_of(crate::pull::Back::Put) == Some(window.as_str());
        Some(Item {
            keys: crate::glass::chord(key),
            word: if back {
                back_word(language)
            } else {
                put_word(language)
            }
            .into(),
            keys_last: false,
            hit: format!("{HINT}put-in"),
            chip: false,
        })
    }

    /// The hint `Super Alt 2 To XP` while the face manager runs beside
    /// the construct with no cube (`pane_to_manager`, co-79 r8): the give
    /// key gives the window of the pane to it, where it runs.
    fn give_hint(&self, language: chora_kit::words::Language) -> Option<crate::hints::Item> {
        use crate::hints::{HINT, Item, give_key_of, give_word};
        self.pane_to_manager()?;
        let to = self.face_manager();
        let key = give_key_of(&to)?;
        Some(Item {
            keys: crate::glass::chord(key),
            word: give_word(language, &crate::names::manager_name(&to)),
            keys_last: false,
            hit: format!("{HINT}give-to"),
            chip: false,
        })
    }

    /// The window that the give key of the face manager puts into the
    /// face at the front: stood back, with every face up, the window with
    /// the keyboard, else the one noted at the step back, when it is the
    /// window of a pane, which the pull key cannot give (co-68). A pane is
    /// on no face, so its window stays noted after a turn (co-80c r10).
    /// The hint and the key ask the same (co-79).
    pub(crate) fn put_window(&self) -> Option<String> {
        let host = self.cube.as_ref()?;
        let stood_back = host.view().mode() == crate::view::Mode::Navigate;
        if !stood_back || !host.works() {
            return None;
        }
        let noted = host.noted_window().map(String::from);
        (self.core_focus.clone().or(noted)).filter(|window| self.own_window(window))
    }

    /// The window of a pane that the give key of the face manager puts
    /// into the face at the front (co-79 r7): stood back the one of
    /// `put_window`; in a pane its window; stepped out of a pane with no
    /// cube open the one of `cube_window`, for which the key opens the
    /// cube first. While a put waits, its window, so that the key keeps
    /// it (r8). None while the face manager runs beside the construct
    /// with no cube, as no cube can start then (`pane_to_manager`, r8).
    /// The hint and the key ask the same.
    pub(crate) fn pane_to_face(&self) -> Option<String> {
        if self.face_manager_elsewhere() {
            return None;
        }
        let waiting = || self.put_waiting();
        (waiting())
            .or_else(|| self.put_window())
            .or_else(|| self.pane_window())
    }

    /// The window `surface` of the construct when the key to the window
    /// manager `to` has to open the cube for it: `to` is the face manager
    /// and does not run, so that a give is refused.
    pub(crate) fn cube_for(&self, surface: Option<String>, to: &str) -> Option<String> {
        let opens = self.cube.is_none() && to == self.face_manager();
        surface.filter(|w| opens && !self.face_manager_elsewhere() && self.own_window(w))
    }

    /// The window of the put that waits (`put_pane`), out of the panes.
    pub(crate) fn put_waiting(&self) -> Option<String> {
        let put = self.cube.as_ref()?.put_later.as_ref()?;
        (!self.in_pane()).then(|| put.surface.clone())
    }

    /// The window of a pane that the give key of the face manager gives
    /// to it while it runs beside the construct with no cube, as a client
    /// of its own or in a manager pane (co-79 r8): the window of the pane
    /// the camera is in, or the one with the keyboard after a step out.
    /// The hint and the key ask the same.
    pub(crate) fn pane_to_manager(&self) -> Option<String> {
        self.face_manager_elsewhere().then(|| self.pane_window())?
    }

    /// The window of the pane the camera is in, else, with no cube open,
    /// the one of `cube_window`.
    fn pane_window(&self) -> Option<String> {
        let flown = (self.flown.as_ref()).map(|f| f.surface.clone());
        let flown = flown.filter(|window| self.own_window(window));
        flown.or_else(|| self.cube_window())
    }

    /// Whether the face manager runs with no cube open: in a manager pane
    /// or as a client that the construct did not start (`clients`). A cube
    /// cannot start beside it (`open_cube`), so the give key gives to it.
    pub(crate) fn face_manager_elsewhere(&self) -> bool {
        let manager = self.face_manager();
        self.cube.is_none() && (self.has_manager(&manager) || self.clients.contains(&manager))
    }

    /// The window that the key of the cube, `Super C Cube` in the walk,
    /// leads into a face: with no cube open and the camera out of the
    /// panes, the window of a pane that has the keyboard, as after
    /// `Alt+Escape` out of it. The cube that the key opens stands back with
    /// that window noted, so `put_window` names it there (co-79).
    pub(crate) fn cube_window(&self) -> Option<String> {
        if self.cube.is_some() || self.in_pane() {
            return None;
        }
        (self.core_focus.clone()).filter(|window| self.own_window(window))
    }

    /// The hint `Super Alt 4 Pull out`, in every set where the key acts
    /// (`pull_acts`): stood back (co-70) and stepped into a face with the
    /// keyboard in its window (co-79); never in a pane (co-68).
    fn pull_out_hint(&self, language: chora_kit::words::Language) -> Option<crate::hints::Item> {
        use crate::hints::{HINT, Item, back_word, pull_key, pull_word};
        let back = self.pull_back();
        self.pull_acts().then(|| Item {
            keys: crate::glass::chord(pull_key()),
            word: if back {
                back_word(language)
            } else {
                pull_word(language)
            }
            .into(),
            keys_last: false,
            hit: format!("{HINT}pull-out"),
            chip: false,
        })
    }

    /// Whether the pull key acts now: it gives the window with the
    /// keyboard, else the one noted at the step back, to the construct,
    /// and a pane window is the construct's already, so the key does
    /// nothing there; the hint is told only where it acts (co-68).
    pub(crate) fn pull_acts(&self) -> bool {
        self.pull_window().is_some()
    }

    /// The window that the pull key gives to the construct: the one with
    /// the keyboard, else the one noted at the step back, when it is no
    /// pane's (`pull_acts`).
    fn pull_window(&self) -> Option<String> {
        let noted = (self.cube.as_ref()).and_then(crate::cube::Host::noted_focus);
        (self.core_focus.clone().or(noted)).filter(|window| !self.own_window(window))
    }

    /// Whether the pull key puts back the window that the person just
    /// moved from a pane into a face (co-80b): its hint reads `Put back`.
    pub(crate) fn pull_back(&self) -> bool {
        let window = self.pull_window();
        window.is_some() && self.put_back_of(crate::pull::Back::Pull) == window.as_deref()
    }

    /// Whether the give key of the face manager puts back the window that
    /// the person just pulled out of a face (co-80b).
    fn put_back_told(&self) -> bool {
        let window = self.pane_to_face();
        window.is_some() && self.put_back_of(crate::pull::Back::Put) == window.as_deref()
    }

    /// The hints of the cube stood back: the turn keys, and Return, which
    /// steps in or, while the face ahead failed, tries again.
    fn cube_hints(&self, language: chora_kit::words::Language) -> Vec<crate::hints::Item> {
        use crate::{glass::chord, hints::Item};
        use chora_kit::words::Word;
        let chip = |keys: Vec<String>, word: Word, last: bool| Item {
            keys,
            word: word.text(language).to_owned(),
            keys_last: last,
            hit: crate::modes::chip_node(word),
            chip: true,
        };
        let failed = self
            .cube
            .as_ref()
            .is_some_and(crate::cube::Host::front_failed);
        let middle = Item {
            word: crate::hints::middle_word(language, failed),
            ..chip(chord("Return"), Word::StepIn, false)
        };
        vec![
            chip(chord("Ctrl+Alt+Left"), Word::TurnLeft, false),
            middle,
            chip(chord("Ctrl+Alt+Right"), Word::TurnRight, true),
        ]
    }

    /// What the hints of a set depend on besides the set: they are drawn
    /// anew when it changes.
    fn hint_stamp(&self, set: Option<crate::hints::Set>) -> usize {
        match set {
            Some(crate::hints::Set::Cylinder) => usize::from(self.pane_ahead().is_some()),
            Some(crate::hints::Set::Walk) => {
                (((self.panes.len().min(2) * 2 + usize::from(self.pane_ahead().is_some())) * 2
                    + usize::from(self.cube_window().is_some()))
                    * 2
                    + usize::from(self.face_manager_elsewhere()))
                    * 2
                    + usize::from(self.nothing_in_sight())
            }
            _ => {
                ((((self.cube_stamp() * 2 + usize::from(self.pane_beside())) * 2
                    + usize::from(self.pull_acts()))
                    * 2
                    + usize::from(self.pane_to_face().is_some()))
                    * 2
                    + usize::from(self.pane_to_manager().is_some()))
                    * 4
                    + usize::from(self.pull_back()) * 2
                    + usize::from(self.put_back_told())
            }
        }
    }

    /// Tells `construct.view` with where the camera stands: in a pane, or
    /// in a face of the cube, and the window manager that fills the screen.
    fn emit_view(&mut self) {
        let face = self.hints.face.each_ref().map(String::as_str);
        let view = chora_kit::hud::view_event(NAME, self.hints.flown, face);
        if let Err(err) = self.rt.conn.call::<_, Value>("events.emit", view) {
            crate::log::log_warn!("chora-construct: emit the view: {err}");
        }
    }

    /// Tells the view again to a HUD host that came up after the last
    /// change, from the hints of the last look at the camera.
    pub(crate) fn tell_view(&mut self) -> Result<(), ClientError> {
        self.draw_hints()?;
        self.emit_view();
        Ok(())
    }

    /// The hints anew when their set or the hint of the pointer changed.
    pub(crate) fn draw_hints(&mut self) -> Result<(), ClientError> {
        if self.output.is_none() {
            return Ok(());
        }
        self.draw_doors()?;
        self.draw_start()?;
        self.draw_face_card()?;
        let turning = self
            .cube
            .as_ref()
            .is_some_and(crate::cube::Host::hides_hints);
        self.look_around();
        let set = self.hint_set_at_rest(turning);
        self.hint_hover = self.hint_hover.take().filter(|_| set.is_some());
        if std::mem::take(&mut self.hints.announce) {
            self.emit_view();
        }
        let stamp = self.hint_stamp(set);
        let wanted = set.map(|s| (s, self.hovered_hint(), stamp));
        let gone = (self.hints.goes)
            .take_if(|goes| set.is_some() || chora_kit::clock::now() >= *goes)
            .is_some();
        let mut commands = if gone { self.hints_gone() } else { Vec::new() };
        if wanted == self.hints.shown && !std::mem::take(&mut self.hints.stale) {
            if !commands.is_empty() {
                self.rt.conn.apply(commands)?;
            }
            self.follow_label()?;
            return self.turn_dots();
        }
        self.hints.label = None;
        if let Some((had, ..)) = self.hints.shown.take() {
            commands.extend(self.leave_hints(had, set));
        }
        if set != Some(crate::hints::Set::Cube)
            && !self.cube.as_ref().is_some_and(crate::cube::Host::turning)
        {
            self.hints.kept = None;
        }
        if let Some(set) = set {
            let (items, named) = self.capsule_items(set, turning);
            let hover = self.hovered_hint();
            commands.extend(self.hint_capsule(set, &items, hover.as_deref())?);
            if set == crate::hints::Set::Cube {
                let corner = crate::hints::origin(&self.styled(), &items, self.hint_room());
                commands.extend(self.face_label(corner, named)?);
                commands.push(Command::Move {
                    id: crate::modes::MODES.into(),
                    parent: None,
                    index: None,
                });
            }
            let zoom = self.zoom();
            for root in [crate::hints::HINTS, crate::hints::HITS] {
                zoom::enlarge(&mut commands, root, zoom);
            }
        }
        self.hints.shown = wanted;
        self.hints.weights.clear();
        self.rt.conn.apply(commands)?;
        self.turn_dots()
    }

    /// The commands that take the hints `had` off the screen for `set`:
    /// without a next set they fade out and take no click from the start.
    fn leave_hints(
        &mut self,
        had: crate::hints::Set,
        set: Option<crate::hints::Set>,
    ) -> Vec<Command> {
        use crate::hints::{HINTS, HITS, Set, remove};
        let of_cube = had == Set::Cube && self.cube.is_some();
        let mut commands = vec![remove(HITS)];
        if set.is_none() {
            let time = Duration::from_secs_f64(crate::hud::FADE_OUT / 1000.0);
            self.hints.goes = Some(chora_kit::clock::now() + time);
            commands.push(crate::hud::fade(HINTS, 0.0, crate::hud::FADE_OUT));
            if of_cube {
                commands.push(crate::hud::fade(
                    crate::modes::MODES,
                    0.0,
                    crate::hud::FADE_OUT,
                ));
            }
            return commands;
        }
        commands.push(remove(HINTS));
        if of_cube && set != Some(Set::Cube) {
            commands.extend(self.hidden_chips());
        }
        commands
    }

    /// The commands that end the fade of the hints: they go, and the group
    /// of the chips stands whole again with its chips hidden.
    fn hints_gone(&self) -> Vec<Command> {
        let mut commands = vec![crate::hints::remove(crate::hints::HINTS)];
        if self.cube.is_some() {
            commands.extend(self.hidden_chips());
            let whole = PropsUpdate {
                opacity: Some(1.0),
                visible: Some(true),
                ..PropsUpdate::default()
            };
            commands.push(crate::update(crate::modes::MODES, whole));
        }
        commands
    }

    fn hidden_chips(&self) -> Vec<Command> {
        let language = chora_kit::words::Language::of_session();
        crate::hints::hide_chips(&self.cube_hints(language))
    }

    /// The set of the hint bar at this look: while the cube moves the
    /// set on the screen stays, so that a held turn leaves the bar on its
    /// pixel; at the rest the set of now stands. A step into a face takes
    /// it from the start, as the face fills the screen then.
    fn hint_set_at_rest(&mut self, turning: bool) -> Option<crate::hints::Set> {
        let into_face =
            |c: &crate::cube::Host| c.steps() && c.view().mode() == crate::view::Mode::Use;
        if self.cube.as_ref().is_some_and(into_face) {
            None
        } else if turning {
            self.hints.shown.clone().map(|(shown, _, _)| shown)
        } else {
            self.hint_set()
        }
    }

    /// The words of the capsule of `set` at this look: while the cube
    /// moves the bar keeps its last words, at the rest the words of now
    /// stand and are kept for the next move.
    fn capsule_items(
        &mut self,
        set: crate::hints::Set,
        turning: bool,
    ) -> (Vec<crate::hints::Item>, usize) {
        if set == crate::hints::Set::Cube {
            return self.cube_draw_items(self.hint_items(set));
        }
        let items = self.hint_items(set);
        if turning {
            return (self.hints.rest_kept.clone().unwrap_or(items), 0);
        }
        self.hints.rest_kept = Some(items.clone());
        (items, 0)
    }

    /// The items and the named face of the cube hints: while the cube
    /// turns the draws keep the items of the rest, so that a held turn
    /// leaves the capsule on its pixel; the label names the face nearest
    /// to the front, where a release of the hand ends.
    fn cube_draw_items(
        &mut self,
        items: Vec<crate::hints::Item>,
    ) -> (Vec<crate::hints::Item>, usize) {
        let turning = self.cube.as_ref().is_some_and(crate::cube::Host::turning);
        let face = self.cube.as_ref().map_or(0, crate::cube::Host::label_face);
        let items = crate::hints::cube_draw(self.hints.kept.as_ref(), items, turning);
        if !turning {
            self.hints.kept = Some(items.clone());
        }
        (items, face)
    }

    /// The room of the bar beside an open chat.
    fn hint_room(&self) -> crate::hints::Room {
        let zoom = self.zoom();
        crate::hints::Room::of(self.room(zoom), self.chat.map(|left| left / zoom))
    }

    /// The chat of the HUD host opened, moved or closed: the bar keeps
    /// clear of it, and the walk has the keyboard again when it closed.
    pub(crate) fn chat_told(&mut self, data: &Value) -> Result<(), ClientError> {
        let left = data["rect"][0].as_f64().filter(|_| data["open"] == true);
        if left != self.chat {
            let opens = self.chat.is_none();
            self.chat = left;
            if opens {
                self.close_overlays()?;
            }
            self.hints.stale = true;
            self.draw_hints()?;
        }
        if data["open"] == false {
            self.chat_types = false;
            return self.keyboard_back();
        }
        Ok(())
    }

    /// The capsule of the hints of `set`: the glass, the hits and the
    /// words of the chips; over a program or a face the dark glass. The
    /// chip that rests over any face has the lifted tint, so its keycaps
    /// keep the contrast over a light face.
    fn hint_capsule(
        &mut self,
        set: crate::hints::Set,
        items: &[crate::hints::Item],
        hover: Option<&str>,
    ) -> Result<Vec<Command>, ClientError> {
        let over = set == crate::hints::Set::Flown;
        let mut room = self.hint_room();
        let gone = self.chips_without(set, items);
        if over {
            room.bottom -= crate::hints::LIFT;
        }
        self.fitted(|s| {
            let base = s.styled();
            let look = if over {
                crate::hints::over_content(&base)
            } else {
                base
            };
            let mut commands = gone.clone();
            commands.extend(crate::hints::draw(&look, items, room, hover, over));
            let places = crate::hints::places(&look, items, room);
            for (item, at) in items.iter().zip(places).filter(|(i, _)| i.chip) {
                commands.push(crate::hints::chip_word(&look, item, at));
            }
            commands
        })
    }

    /// The commands that hide the chips of the cube that its bar has no
    /// room or no use for: their words are nodes of the cube, not of the bar.
    fn chips_without(&self, set: crate::hints::Set, items: &[crate::hints::Item]) -> Vec<Command> {
        if set != crate::hints::Set::Cube || self.cube.is_none() {
            return Vec::new();
        }
        let mut chips = self.cube_hints(chora_kit::words::Language::of_session());
        chips.retain(|chip| items.iter().all(|item| item.hit != chip.hit));
        crate::hints::hide_chips(&chips)
    }

    /// The hint with the hover fill: the one under the pointer, or Step
    /// in while the pointer lights the edge of a face.
    fn hovered_hint(&self) -> Option<String> {
        let lit = self
            .cube
            .as_ref()
            .is_some_and(crate::cube::Host::lights_edge);
        let step_in = crate::modes::chip_node(chora_kit::words::Word::StepIn);
        crate::hints::hovered(self.hint_hover.as_deref(), lit, &step_in)
    }

    /// The cube, unless the person looks at a cylinder or away from the
    /// cube, or is on the way there.
    pub(crate) fn cube_ahead(&self) -> Option<&crate::cube::Host> {
        (self.cube.as_ref()).filter(|_| self.cylinder_ahead().is_none() && self.cube_in_sight())
    }

    /// Whether some of the cube is on the screen where the camera stands,
    /// or goes to.
    pub(crate) fn cube_in_sight(&self) -> bool {
        (self.cube.as_ref())
            .and_then(|host| host.screen_box(&self.lens, &self.target()))
            .is_some_and(|b| b[0] < self.lens.w && b[2] > 0.0)
    }

    /// What the hints of the cube show of its face: the face that the
    /// label names, whether it failed, and whether the cube turns; nothing
    /// while the turn keys go to a cylinder.
    fn cube_stamp(&self) -> usize {
        let Some(host) = self.cube_ahead() else {
            return 1 << 16;
        };
        let face = host.label_face();
        let failed = matches!(host.health_of(face), crate::faces::Health::Failed(_));
        (face * 2 + usize::from(failed)) * 2 + usize::from(host.turning())
    }

    /// While the cube turns, the dots of the label fill with the turn:
    /// the dot of the face before the angle loses what the next one gains.
    fn turn_dots(&mut self) -> Result<(), ClientError> {
        let shown = matches!(self.hints.shown, Some((crate::hints::Set::Cube, ..)));
        let weights = (self.cube_ahead())
            .filter(|c| shown && c.turning() && c.works())
            .map(crate::cube::Host::dot_weights);
        let Some(weights) = weights else {
            self.hints.weights.clear();
            return Ok(());
        };
        if weights == self.hints.weights {
            return Ok(());
        }
        let commands = crate::hints::dot_updates(&self.styled().glass, &weights);
        self.hints.weights = weights;
        self.rt.conn.apply(commands)
    }

    /// The face label under the front face of the cube stood back: the
    /// face `named`, which the draws keep while the cube turns, and it
    /// hangs under the middle of the projected bottom edge of that face.
    /// Its capsule has room for the name of every face, so that a turn that
    /// names the next face leaves it on its pixel.
    pub(crate) fn face_label(
        &mut self,
        [hx, hy]: [f64; 2],
        named: usize,
    ) -> Result<Vec<Command>, ClientError> {
        use chora_kit::words::{Language, Word, say};
        let Some(host) = self.cube_ahead() else {
            return Ok(Vec::new());
        };
        let Some(anchor) = host.label_anchor(&self.lens, &self.pose, self.room(self.zoom())) else {
            return Ok(Vec::new());
        };
        let faces = host.front_face().1;
        let language = Language::of_session();
        let manager = host.manager_name().to_owned();
        let failed = |i: usize| matches!(host.health_of(i), crate::faces::Health::Failed(_));
        let hollow: Vec<bool> = (0..faces).map(failed).collect();
        let (face, count) = ((named + 1).to_string(), faces.to_string());
        let words = if hollow.get(named) == Some(&true) {
            crate::faces::label_words(language).to_owned()
        } else {
            say(language, Word::Face, &[("face", &face), ("faces", &count)])
        };
        let at = [anchor[0] - hx, anchor[1] - hy];
        let (commands, width) = self.fitted(|s| {
            let look = s.styled();
            let title = crate::names::face_title(&manager, named, faces);
            let said = (title.as_str(), format!("\u{b7} {words}"));
            let own = crate::hints::face_label_width(&look, (said.0, &said.1), faces);
            let width = (0..faces)
                .map(|i| {
                    let title = crate::names::face_title(&manager, i, faces);
                    crate::hints::face_label_width(&look, (&title, &said.1), faces)
                })
                .fold(own, f64::max);
            let place = (at, width);
            let drawn =
                crate::hints::face_label(&look, (said.0, &said.1), (named, faces), place, &hollow);
            (drawn, width)
        })?;
        self.hints.label = Some(crate::hints::Label {
            width,
            corner: [hx, hy],
            at: crate::hints::face_label_place(width, at),
        });
        Ok(commands)
    }

    /// The face label follows the front face of the cube: where the face
    /// has gone since the label was drawn, it moves.
    fn follow_label(&mut self) -> Result<(), ClientError> {
        let (Some(label), Some(host)) = (self.hints.label, self.cube.as_ref()) else {
            return Ok(());
        };
        let Some(anchor) = host.label_anchor(&self.lens, &self.pose, self.room(self.zoom())) else {
            return Ok(());
        };
        let at = crate::hints::face_label_place(
            label.width,
            [anchor[0] - label.corner[0], anchor[1] - label.corner[1]],
        );
        if at.iter().zip(label.at).all(|(a, b)| (a - b).abs() < 0.5) {
            return Ok(());
        }
        self.hints.label = Some(crate::hints::Label { at, ..label });
        self.rt.conn.apply(vec![crate::hints::face_label_move(at)])
    }

    /// A person may type on into nothing: the keys walk, while a pane has
    /// the frame. The hints that say so stay until [`Self::strip_goes`] or
    /// until a window has the keyboard.
    pub(crate) fn strip_stays(&mut self) -> Result<(), ClientError> {
        if self.hints.stays || self.pane_ahead().is_none() {
            return Ok(());
        }
        self.hints.stays = true;
        self.draw_hints()
    }

    /// The person clicked or walks on purpose: the hints go after their time.
    pub(crate) fn strip_goes(&mut self) {
        if std::mem::take(&mut self.hints.stays) {
            self.hints.until = Some(Instant::now() + crate::hints::WALK);
        }
    }

    /// A key that the walk hears: a letter may be meant for a window, an
    /// arrow is not.
    pub(crate) fn strip_hears(&mut self, text: Option<&str>) -> Result<(), ClientError> {
        match text {
            Some(text) if text.chars().any(char::is_control) => {}
            Some(_) => return self.strip_stays(),
            None => self.strip_goes(),
        }
        Ok(())
    }

    /// The y on the screen where the band of the hints begins.
    pub(crate) fn hints_top(&self) -> f64 {
        crate::hints::BOTTOM.mul_add(-self.zoom(), self.lens.h)
    }

    /// The pointer rests low or not: the hints of the walk follow it.
    pub(crate) fn hint_pointer(&mut self, y: f64) -> Result<(), ClientError> {
        let low = y >= self.hints_top();
        if low == self.hints.low {
            return Ok(());
        }
        self.hints.low = low;
        if !low && self.hints.until.is_none() {
            self.hints.until = Some(Instant::now() + Duration::from_millis(300));
        }
        self.draw_hints()
    }

    /// A click on a hint does its act.
    pub(crate) fn hint_press(&mut self, node: &str) -> Result<bool, ClientError> {
        let Some(name) = node.strip_prefix(crate::hints::HINT) else {
            return Ok(false);
        };
        match name {
            "fly-in" => self.act(crate::config::Own::FlyIn),
            "home" => self.act(crate::config::Own::Home),
            "fly-to" => {
                if let Some(i) = self.typed_into() {
                    self.fly_in(i)?;
                }
            }
            "fly-marked" => _ = self.overview_key("Return", &[])?,
            "next" => _ = self.overview_key("Tab", &[])?,
            "overview" => self.toggle_overview()?,
            "close" => self.close_focused()?,
            "close-cube" => self.close_cube()?,
            "close-cylinder" => self.close_ahead()?,
            "turn-left" => self.turn_ahead(-1)?,
            "turn-right" => self.turn_ahead(1)?,
            "terminal" => self.start_terminal(),
            "windows" => self.open_list()?,
            "keys" => self.toggle_help()?,
            "step-back" if self.flown.is_none() && self.cube.is_some() => {
                self.mode_act(crate::view::Act::StepBack, crate::modes::By::Person)?;
            }
            "step-back" => self.step_out()?,
            "cube" => self.cube_key(),
            "click-pane" => self.fly_in_beside()?,
            "pull-out" => self.give_key("construct")?,
            "put-in" => self.give_key(&self.face_manager())?,
            _ => {}
        }
        Ok(true)
    }

    /// The pointer came over a hint or left it.
    pub(crate) fn hint_hovered(&mut self, node: &str, over: bool) -> Result<bool, ClientError> {
        let hint = node.starts_with(crate::hints::HINT)
            || (self
                .hints
                .shown
                .as_ref()
                .is_some_and(|(s, _, _)| *s == crate::hints::Set::Cube)
                && crate::modes::is_chip(node));
        if !hint {
            return Ok(false);
        }
        let now = over.then(|| node.to_owned());
        if now == self.hint_hover || (!over && self.hint_hover.as_deref() != Some(node)) {
            return Ok(true);
        }
        self.hint_hover = now;
        self.draw_hints()?;
        Ok(true)
    }
}
