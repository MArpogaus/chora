//! The settings of every look on a glass card: the rows of
//! [`chora_kit::rows`], drawn as the start card is. A choice is two words
//! in a well with the glass of a keycap behind the word that holds, the
//! volume a line with a knob, a step its name between two arrows. The card is the key sheet with other content:
//! it takes and gives the keyboard as that one does. The nodes are made
//! once per theme; [`paint`] sets what a change moves.

use chora_kit::{
    glass::{INNER_RADIUS, PANEL_RADIUS, Type, UNIT, WELL_RADIUS},
    rows::{
        Act, Control, List, Now, Row,
        places::{Places, share, sounding},
    },
    words::{Language, Word},
    zoom,
};
use chora_scene::{Border, Command, Easing, Event, InputMode, PropsUpdate, ipc::ClientError};

use crate::{
    Construct, NAME,
    config::Theme,
    glass::{Surface, face, keycaps, rect, surface, text},
    hud::{self, Look, Role},
    panes::update,
};

/// The group of the card.
pub const CARD: &str = "construct-settings";
const BTN_LEFT: u32 = 272;
/// Where the rows and their controls stand.
const PLACES: Places = Places {
    width: 480.0,
    side: 32.0,
    top: 88.0,
    pitch: 52.0,
    left: 216.0,
    control: 36.0,
    inset: 4.0,
    line: [100.0, 4.0],
    knob: 16.0,
};
/// The space from the card to its words, and to the fill of a row.
const PAD: f64 = 24.0;
const FILL: [f64; 2] = [PAD - UNIT, 48.0];
/// The height of the footer.
const FOOTER: f64 = 64.0;
/// The space between the line of the volume and its words.
const AIR: f64 = 12.0;
/// The button that mutes, and its word, in the ids of the nodes.
const MUTE: [&str; 2] = ["mute", "mute-word"];
/// The width of the button that mutes.
const MUTE_WIDTH: f64 = 72.0;
const TEXT: Role = face(Type::Text, 400);
const SMALL: Role = face(Type::Small, 400);

fn node(name: &str) -> String {
    format!("{CARD}-{name}")
}

fn part(row: Row, name: &str) -> String {
    format!("{CARD}-{}-{name}", row.id())
}

/// What the card shows.
struct Shown {
    now: Now,
    marked: Row,
    language: Language,
}

fn height() -> f64 {
    PLACES.bottom() + FOOTER
}

/// The top of a line of text in the middle of a row.
fn line_top(row: Row) -> f64 {
    PLACES.middle(row) - Type::Text.face().line / 2.0
}

/// A rect that takes the pointer.
fn grip(id: &str, place: [f64; 4], radius: f64, color: [f64; 4]) -> Command {
    let mut command = rect(id, CARD, place, radius, color);
    if let Command::Create { props, .. } = &mut command {
        props.input = Some(InputMode::Accept);
    }
    command
}

/// The box of the button that mutes, at the end of the row of the volume.
fn mute_button() -> [f64; 4] {
    let [_, y, _, height] = PLACES.track(Row::Sound);
    let x = PLACES.width - PLACES.side - MUTE_WIDTH;
    [x, y, MUTE_WIDTH, height]
}

/// The nodes of the control of a row.
fn control(look: &Look, row: Row, language: Language) -> Vec<Command> {
    let m = &look.glass;
    let y = line_top(row);
    let track = part(row, "track");
    let words = match row.control(language) {
        Control::Choice(words) => words,
        Control::Steps => return stepper(look, row),
        Control::Level => {
            let line = PLACES.line(1.0);
            let round =
                |name, place: [f64; 4], c| rect(&part(row, name), CARD, place, place[3] / 2.0, c);
            let level = part(row, "level");
            return vec![
                round("line", line, m.separator),
                round("fill", line, m.accent),
                round("knob", PLACES.knob(None), m.accent),
                grip(&track, PLACES.track(row), 0.0, [0.0; 4]),
                text(look, &level, CARD, (TEXT, ""), [PLACES.left, y], m.text),
                grip(&part(row, MUTE[0]), mute_button(), WELL_RADIUS, m.well),
                text(
                    look,
                    &part(row, MUTE[1]),
                    CARD,
                    (TEXT, ""),
                    [PLACES.left, y],
                    m.text,
                ),
            ];
        }
    };
    let mut thumb = rect(
        &part(row, "thumb"),
        CARD,
        PLACES.thumb(row, 0),
        WELL_RADIUS - PLACES.inset,
        m.cap,
    );
    if let Command::Create { props, .. } = &mut thumb {
        props.border = Some(Some(Border {
            width: 1.0,
            color: m.cap_edge,
        }));
    }
    let mut nodes = vec![grip(&track, PLACES.track(row), WELL_RADIUS, m.well), thumb];
    nodes.extend(words.into_iter().enumerate().map(|(i, word)| {
        let x = PLACES.word(row, i, look.size(TEXT, word, None)[0]);
        let id = part(row, &i.to_string());
        text(look, &id, CARD, (TEXT, word), [x, y], m.muted)
    }));
    nodes
}

/// The nodes of a name between two arrows in a well.
fn stepper(look: &Look, row: Row) -> Vec<Command> {
    let m = &look.glass;
    let y = line_top(row);
    let mut nodes = vec![grip(
        &part(row, "track"),
        PLACES.track(row),
        WELL_RADIUS,
        m.well,
    )];
    nodes.extend(["‹", "›"].into_iter().enumerate().map(|(i, arrow)| {
        let x = PLACES.arrow(row, i, look.size(TEXT, arrow, None)[0]);
        let id = part(row, &i.to_string());
        text(look, &id, CARD, (TEXT, arrow), [x, y], m.text)
    }));
    let id = part(row, "program");
    nodes.push(text(look, &id, CARD, (TEXT, ""), [PLACES.left, y], m.text));
    nodes
}

/// The updates of a row with steps: the name that holds, and the arrows of
/// the steps that there are.
fn steps(look: &Look, row: Row, shown: &Shown) -> Vec<Command> {
    let name = shown.now.name(row, shown.language);
    let x = PLACES.name(row, look.size(TEXT, name, None)[0]);
    let named = PropsUpdate {
        text: Some(name.to_owned()),
        ..PropsUpdate::at([x, line_top(row)])
    };
    let arrow = |right| PropsUpdate {
        visible: Some(shown.now.steps(row, right)),
        ..PropsUpdate::default()
    };
    [("program", named), ("0", arrow(false)), ("1", arrow(true))]
        .map(|(name, props)| update(&part(row, name), props))
        .into()
}

/// The nodes of the keys and words of the footer, in their order; a press on
/// the last one closes the card.
const FOOT: [&str; 3] = ["foot-Choose", "foot-Change", CLOSE];
const CLOSE: &str = "foot-Close";

/// The keys of the card and what they do, on one line under the rows.
fn footer(look: &Look, language: Language) -> Vec<Command> {
    let m = &look.glass;
    let words = match language {
        Language::En => ["Choose", "Change", "Close"],
        Language::De => ["Wählen", "Ändern", "Schließen"],
    };
    let keys: [&[&str]; 3] = [&["↑", "↓"], &["←", "→"], &["Esc"]];
    let top = PLACES.bottom() + UNIT;
    let divider = [PAD, top, 2.0f64.mul_add(-PAD, PLACES.width), 1.0];
    let mut nodes = vec![rect(&node("divider"), CARD, divider, 0.0, m.separator)];
    let mut x = PLACES.side;
    let mut last = x;
    for (word, (name, keys)) in words.into_iter().zip(FOOT.into_iter().zip(keys)) {
        let id = node(name);
        last = x;
        let keys: Vec<String> = keys.iter().map(|k| (*k).to_owned()).collect();
        let (caps, width) = keycaps(look, m, (&id, CARD), &keys, [x, top + 16.0]);
        nodes.extend(caps);
        x += width + UNIT;
        let id = format!("{id}-word");
        nodes.push(text(
            look,
            &id,
            CARD,
            (SMALL, word),
            [x, top + 18.0],
            m.muted,
        ));
        x += look.size(SMALL, word, None)[0].ceil() + PAD;
    }
    let place = [last - UNIT, top + 12.0, x - PAD + 2.0 * UNIT - last, 32.0];
    nodes.push(crate::command::click_target(
        &format!("{}-hit", node(CLOSE)),
        CARD,
        (place, UNIT),
        [0.0; 4],
    ));
    nodes
}

/// The glass of the card, the dense one of the window list: over a dark
/// window the plain one turned grey.
fn glass(look: &Look) -> chora_kit::glass::Material {
    crate::command::command_glass(look)
}

/// The card, made anew, centred in an output of `out`.
fn draw(look: &Look, shown: &Shown, [x, y]: [f64; 2]) -> Vec<Command> {
    let m = &glass(look);
    let size = [PLACES.width, height()];
    let mut nodes = surface(
        look,
        m,
        &Surface {
            id: CARD,
            parent: NAME,
            rect: [x, y, size[0], size[1]],
            radius: PANEL_RADIUS,
            strong: true,
            name: "settings-card",
            input: InputMode::Accept,
        },
    );
    let (head, lead) = match shown.language {
        Language::En => ("Settings", "For every view"),
        Language::De => ("Einstellungen", "Für alle Ansichten"),
    };
    let title = face(Type::Text, 500);
    nodes.push(text(
        look,
        &node("head"),
        CARD,
        (title, head),
        [PAD, PAD],
        m.text,
    ));
    let lead_at = [PAD, PAD + 28.0];
    nodes.push(text(
        look,
        &node("lead"),
        CARD,
        (SMALL, lead),
        lead_at,
        m.muted,
    ));
    let mark = PLACES.mark(Row::Look, FILL[0], FILL[1]);
    nodes.push(rect(&node("mark"), CARD, mark, INNER_RADIUS, m.hover));
    for row in Row::ALL {
        let name = row.name(shown.language);
        let at = [PLACES.side, line_top(row)];
        nodes.push(text(
            look,
            &part(row, "name"),
            CARD,
            (TEXT, name),
            at,
            m.text,
        ));
        nodes.extend(control(look, row, shown.language));
    }
    nodes.extend(footer(look, shown.language));
    nodes.extend(paint(look, shown, None));
    nodes
}

/// The updates that show the state: the fill of the row of the keys, the
/// thumbs behind the words that hold and the volume. What moves takes
/// `glide` milliseconds, if any.
fn paint(look: &Look, shown: &Shown, glide: Option<f64>) -> Vec<Command> {
    let m = &look.glass;
    let goes = |id: String, [x, y, ..]: [f64; 4]| {
        let props = PropsUpdate::at([x, y]);
        match glide {
            Some(duration) => Command::Animate {
                id,
                props,
                duration,
                easing: Easing::EaseOut,
            },
            None => Command::Update { id, props },
        }
    };
    let inked = |color| PropsUpdate {
        color: Some(color),
        ..PropsUpdate::default()
    };
    let mark = PLACES.mark(shown.marked, FILL[0], FILL[1]);
    let mut updates = vec![goes(node("mark"), mark)];
    let choices = |row: &Row| matches!(row.control(shown.language), Control::Choice(_));
    for row in Row::ALL.into_iter().filter(choices) {
        let chosen = shown.now.chosen(row);
        updates.push(goes(part(row, "thumb"), PLACES.thumb(row, chosen)));
        updates.extend([0, 1].map(|word| {
            let ink = if word == chosen { m.text } else { m.muted };
            update(&part(row, &word.to_string()), inked(ink))
        }));
    }
    updates.extend(slider(look, shown));
    let stepped = |row: &Row| row.control(shown.language) == Control::Steps;
    let stepped = Row::ALL.into_iter().filter(stepped);
    updates.extend(stepped.flat_map(|row| steps(look, row, shown)));
    updates
}

/// The updates of the volume: its line up to the knob, grey while muted,
/// its words, alone while there is no sound, and the button that mutes.
fn slider(look: &Look, shown: &Shown) -> Vec<Command> {
    let m = &look.glass;
    let volume = sounding(&shown.now);
    let (ink, mute) = if volume.is_some_and(|v| v.muted) {
        (m.muted, Word::Unmute)
    } else {
        (m.accent, Word::Mute)
    };
    let words = (shown.now.sound).map_or_else(String::new, |r| r.words(shown.language));
    let seen = PropsUpdate {
        visible: Some(volume.is_some()),
        ..PropsUpdate::default()
    };
    let mute = mute.text(shown.language);
    let [left, _, width, _] = mute_button();
    let middle = (width - look.size(TEXT, mute, None)[0]).mul_add(0.5, left);
    let mute = PropsUpdate {
        text: Some(mute.to_owned()),
        visible: seen.visible,
        ..PropsUpdate::at([middle.round(), line_top(Row::Sound)])
    };
    let [_, _, length, thick] = PLACES.line(share(volume));
    let [x, y, ..] = PLACES.knob(volume);
    let fill = PropsUpdate {
        size: Some([length, thick]),
        color: Some(ink),
        ..seen.clone()
    };
    let knob = PropsUpdate {
        color: Some(ink),
        visible: seen.visible,
        ..PropsUpdate::at([x, y])
    };
    let level = PropsUpdate {
        text: Some(words),
        ..PropsUpdate::at([PLACES.level(volume, AIR), line_top(Row::Sound)])
    };
    [
        ("line", seen.clone()),
        ("fill", fill),
        ("knob", knob),
        ("level", level),
        (MUTE[0], seen),
        (MUTE[1], mute),
    ]
    .map(|(name, props)| update(&part(Row::Sound, name), props))
    .into()
}

/// What a press on `node`, `x` from its left edge, asks for: one beside
/// the card closes it.
fn pressed(list: &mut List, node: &str, x: f64, now: &Now) -> Option<Act> {
    if node == part(Row::Sound, MUTE[0]) {
        list.point(Row::Sound);
        return list.key("Return", now);
    }
    match (Row::ALL.into_iter()).find(|row| part(*row, "track") == node) {
        Some(row) => (list.press(row, PLACES.share(row, x), now)).or(Some(Act::Moved)),
        None if node.starts_with(&self::node(CLOSE)) => Some(Act::Close),
        None if node.starts_with(CARD) => None,
        None => Some(Act::Close),
    }
}

/// Where the open settings stand on the output.
#[derive(Debug, Default)]
pub(crate) struct Spot {
    /// Their top left corner on an output of a size, and how many times
    /// their own size they show.
    at: [f64; 2],
    out: Option<[f64; 2]>,
    zoom: Option<f64>,
    /// The pointer of the press that acts now.
    pointer: Option<[f64; 2]>,
}

impl Construct {
    /// Shows the settings, or hides them when they show; the key list
    /// gives way to them.
    pub(crate) fn toggle_card(&mut self) -> Result<(), ClientError> {
        let window = self.a_window_has_keys();
        self.toggle_sheet(true, window)
    }

    fn shown_rows(&self, list: List) -> Shown {
        let dark = self.settings.value.theme() == Theme::Dark;
        let system = &self.settings.value.common.system;
        let terminal = &self.settings.value.terminal;
        Shown {
            now: Now::of(system, dark, self.doors.reading(), (terminal, list)),
            marked: list.marked(),
            language: Language::of_session(),
        }
    }

    /// The open card made anew: `fresh` fades it in, else it stands as it
    /// did, in the glass of now.
    pub(crate) fn draw_card(&mut self, fresh: bool) -> Result<(), ClientError> {
        let Some(list) = self.rows.filter(|_| self.help && self.active) else {
            return Ok(());
        };
        let need = [PLACES.width, height()].map(|side| side + 2.0 * UNIT);
        let zoom = zoom::fitting(self.zoom(), need, self.room(1.0));
        let at = self.card_place(zoom, fresh);
        let mut commands = Vec::new();
        if !self.rt.conn.query(&format!("id:{CARD}"))?.is_empty() {
            commands.push(Command::Remove {
                id: CARD.into(),
                to: None,
            });
        }
        commands.extend(self.fitted(|s| draw(&s.styled(), &s.shown_rows(list), at))?);
        zoom::enlarge(&mut commands, CARD, zoom);
        if fresh {
            let hidden = PropsUpdate {
                opacity: Some(0.0),
                ..PropsUpdate::default()
            };
            commands.push(update(CARD, hidden));
            commands.push(hud::fade(CARD, 1.0, hud::FADE_IN));
        }
        self.rt.conn.apply(commands)
    }

    /// The place of the card in its own units: in the middle of the output
    /// as it opens, and where it stood when it is made anew. A press that
    /// changes the text size keeps the row under the pointer.
    fn card_place(&mut self, zoom: f64, fresh: bool) -> [f64; 2] {
        let (out, size) = (self.room(1.0), [PLACES.width, height()]);
        let spot = &mut self.card_spot;
        if fresh || spot.out != Some(out) || (spot.pointer.is_none() && spot.zoom != Some(zoom)) {
            spot.at = [0, 1].map(|i| ((out[i] / zoom - size[i]) / 2.0).round() * zoom);
        } else if let (Some(pointer), Some(from)) = (spot.pointer, spot.zoom) {
            spot.at = zoom::held(spot.at, [from, zoom], pointer, [size, out]);
        }
        (spot.zoom, spot.out) = (Some(zoom), Some(out));
        spot.at.map(|side| side / zoom)
    }

    /// Shows the state on the open card.
    pub(crate) fn paint_card(&mut self) -> Result<(), ClientError> {
        let Some(list) = self.rows.filter(|_| self.help && self.active) else {
            return Ok(());
        };
        let moves = self.settings.value.common.system.effects.moves();
        let glide = moves.then_some(hud::FADE_OUT);
        let updates = paint(&self.styled(), &self.shown_rows(list), glide);
        self.rt.conn.try_apply(updates).map(drop)
    }

    /// The keys and the pointer on the open card, which takes every key;
    /// whether it took the event.
    pub(crate) fn card_input(&mut self, event: &Event) -> Result<bool, ClientError> {
        let Some(mut list) = self.rows.filter(|_| self.help) else {
            return Ok(false);
        };
        let accepts = self.rt.accepts_injected();
        let now = self.shown_rows(list).now;
        let act = match event {
            Event::PointerPressed {
                button: BTN_LEFT,
                node,
                local,
                .. // injected: look_pointer in the guard drops an injected press
            } if crate::input::look_pointer(event, accepts) => {
                pressed(&mut list, node, local[0], &now)
            }
            Event::PointerMoved { node, local, .. } // injected: as above
                if *node == part(Row::Sound, "track")
                    && crate::input::look_pointer(event, accepts) =>
            {
                list.press(Row::Sound, PLACES.share(Row::Sound, local[0]), &now)
            }
            _ => match crate::input::walk_key(event, accepts) {
                Some((key, modifiers, _)) if self.closes_card(key, modifiers) => Some(Act::Close),
                Some((key, ..)) => list.key(key, &now),
                None => return Ok(false),
            },
        };
        self.rows = Some(list);
        self.card_spot.pointer = self.card_pointer(event);
        let done = self.card_acts(act).map(|()| true);
        self.card_spot.pointer = None;
        done
    }

    /// Where on the output a press on the control of a row is.
    fn card_pointer(&self, event: &Event) -> Option<[f64; 2]> {
        let Event::PointerPressed {
            node, local, .. // injected: card_input drops an injected press first
        } = event
        else {
            return None;
        };
        let row = (Row::ALL.into_iter()).find(|row| part(*row, "track") == *node)?;
        let [left, top, ..] = PLACES.track(row);
        let place = [left + local[0], top + local[1]];
        let zoom = self.card_spot.zoom?;
        Some([0, 1].map(|i| place[i].mul_add(zoom, self.card_spot.at[i])))
    }

    /// Whether a key is the one that opens the settings.
    fn closes_card(&self, key: &str, modifiers: &[String]) -> bool {
        let own = crate::config::Action::System(chora_kit::actions::System::Settings);
        self.settings.value.action(key, modifiers) == Some(&own)
    }

    /// The open settings show what became of the microphone.
    pub(crate) fn card_follows(&mut self) -> Result<(), ClientError> {
        let list = self.rows.as_mut();
        if list.is_some_and(|list| list.follow(&self.helper)) {
            return self.paint_card();
        }
        Ok(())
    }

    /// Does what a key or a press asked for and shows it.
    fn card_acts(&mut self, act: Option<Act>) -> Result<(), ClientError> {
        match act {
            None => Ok(()),
            Some(Act::Close) => self.toggle_card(),
            Some(Act::Moved) => self.paint_card(),
            Some(Act::Change(change)) => {
                if let Err(why) = change.apply(self, |look| &look.mixer) {
                    crate::log::log_warn!("chora-construct: the setting: {why}");
                }
                self.rows = self.rows.map(|list| list.listen(&mut self.rt.conn));
                self.doors.changed(&self.mixer, std::time::Instant::now());
                self.paint_card()
            }
        }
    }
}

#[cfg(test)]
mod tests;
