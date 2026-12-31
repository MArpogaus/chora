//! The card of the shared settings: the rows of [`chora_kit::rows`] on the
//! glass of the key list, in the middle of the current output. A choice is
//! two words on a track with a thumb behind the word that holds, the volume
//! a slider with its words, a step its name between two arrows. The nodes are made once; [`paint`] sets every
//! colour, word and place that a change moves.

use std::{collections::HashMap, time::Instant};

use crate::{
    Tiling, dress,
    keys::{self, Face, color, create, text},
    theme::{Colors, Scheme, channels},
};
use chora_kit::{
    actions::perform::Host,
    rows::{
        Act, Control, List, Now, Row,
        places::{Places, share, sounding},
    },
    runtime,
    volume::Reading,
    words::{Language, Word},
    zoom::{self, enlarge},
};
use chora_scene::{
    Border, Command, InputMode, NodeKind, PropsUpdate,
    ipc::{ClientError, RpcError},
};

use serde::Deserialize;
use serde_json::Value;

/// The group of the card.
pub const CARD: &str = "tiling-settings";
/// Where the rows and their controls stand.
const PLACES: Places = Places {
    width: 480.0,
    side: 24.0,
    top: 68.0,
    pitch: 48.0,
    left: 216.0,
    control: 32.0,
    inset: 2.0,
    line: [104.0, 6.0],
    knob: 16.0,
};
/// The space below the last row, with the line that opens the file.
const BOTTOM: f64 = 60.0;
/// The mark around a row: its space to the sides, and its height.
const MARK: [f64; 2] = [12.0, 44.0];
/// The word of the name in a row with steps in the ids of the nodes.
const PROGRAM: &str = "program";
/// The space between the line of the volume and its words.
const AIR: f64 = 12.0;
/// The button that mutes, and its word, in the ids of the nodes.
const MUTE: [&str; 2] = ["mute", "mute-word"];
/// The width of the button that mutes.
const MUTE_WIDTH: f64 = 68.0;
/// The height of a line of 14 px text.
const TEXT: f64 = 17.0;
/// How often the open card asks for the volume.
const AGAIN: std::time::Duration = std::time::Duration::from_millis(500);

/// The open card.
pub struct Card {
    list: List,
    sound: Option<Reading>,
    /// When it asks for the volume again.
    pub check: Instant,
    /// The names that stand in the middle of the rows with steps, and
    /// whether the button beside the volume has the word of a muted one;
    /// none while there is no button.
    centred: (Vec<String>, Option<bool>),
    /// How many times its own size the card shows.
    zoom: f64,
    /// The size of the output that it stands on, in its own units, and where
    /// the room beside the chat starts there and how wide it is, in pixels.
    room: [f64; 2],
    side: [f64; 2],
    /// Its place on the output, and the pointer of the last press on a row,
    /// which a new text size keeps there.
    at: [f64; 2],
    pointer: Option<[f64; 2]>,
}

impl Card {
    /// The corner of the card in its units on an output of the size `room`
    /// in them, `zoom` times as large, in the room `side` beside the chat: in
    /// the middle as it opens and on an output of another size, else around
    /// the pointer of the last press, or its own middle, as far as there is
    /// room.
    fn stand(&mut self, room: [f64; 2], zoom: f64, side: [f64; 2]) -> [f64; 2] {
        let [left, wide] = side;
        let full = room.map(|side| side * zoom);
        let before = self.room.map(|side| side * self.zoom);
        let same = [0, 1].map(|i| (before[i] - full[i]).abs() < 0.5);
        self.at = if same == [true; 2] {
            let middle = [0, 1].map(|i| size()[i].mul_add(self.zoom / 2.0, self.at[i]));
            let [x, y] = self.pointer.unwrap_or(middle);
            let [left, top] = [left + keys::EDGE * zoom, keys::BAR_CLEARANCE * zoom];
            let from = [self.at[0] - left, self.at[1] - top];
            let sizes = [size(), [wide - 2.0 * keys::EDGE * zoom, full[1] - top]];
            let [x, y] = zoom::held(from, [self.zoom, zoom], [x - left, y - top], sizes);
            [x + left, y + top]
        } else {
            let [x, y] = keys::origin([wide / zoom, room[1]], size());
            [x.mul_add(zoom, left), y * zoom]
        };
        (self.room, self.zoom, self.side) = (room, zoom, side);
        self.at.map(|side| side / zoom)
    }
}

/// Parameters of `tiling.show_settings`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ShowSettings {
    #[serde(default)]
    row: Option<String>,
}

/// What the card shows, and how.
struct Shown<'a> {
    now: Now,
    marked: Row,
    colors: &'a Colors,
    language: Language,
}

impl Shown<'_> {
    /// The names that hold in the rows with steps.
    fn names(&self) -> Vec<String> {
        let name = |row| self.now.name(row, self.language).to_owned();
        stepped().map(name).collect()
    }
}

fn node(name: &str) -> String {
    format!("{CARD}-{name}")
}

fn part(row: Row, name: &str) -> String {
    format!("{CARD}-{}-{name}", row.id())
}

/// The y of a line of text in the middle of a row.
fn line_top(row: Row) -> f64 {
    PLACES.middle(row) - TEXT / 2.0
}

fn size() -> [f64; 2] {
    [PLACES.width, PLACES.bottom() + BOTTOM]
}

/// A rect at a place and of a size, which lets the pointer through;
/// [`paint`] gives it its colour.
fn rect(id: &str, body: &str, [x, y, w, h]: [f64; 4], radius: f64) -> Command {
    let props = PropsUpdate {
        size: Some([w, h]),
        color: Some([0.0; 4]),
        radius: Some(radius),
        input: Some(InputMode::Pass),
        ..PropsUpdate::at([x, y])
    };
    create(id, NodeKind::Rect, body, props)
}

/// A [`rect`] that takes the pointer.
fn grip(id: &str, body: &str, place: [f64; 4], radius: f64) -> Command {
    let mut command = rect(id, body, place, radius);
    if let Command::Create { props, .. } = &mut command {
        props.input = Some(InputMode::Accept);
    }
    command
}

/// The nodes of the control of a row.
fn control(row: Row, body: &str, shown: &Shown) -> Vec<Command> {
    let ink = channels(&shown.colors.text);
    let face = |x: f64| Face::new([x, line_top(row)], 14.0, 400, ink);
    let track = part(row, "track");
    let word = |(i, word): (usize, &str)| {
        let x = place(row, &i.to_string(), 0.0);
        text(&part(row, &i.to_string()), body, word, &face(x))
    };
    match row.control(shown.language) {
        Control::Level => {
            let line = PLACES.line(1.0);
            let round = |name, place: [f64; 4]| rect(&part(row, name), body, place, place[3] / 2.0);
            vec![
                round("line", line),
                round("fill", line),
                round("knob", PLACES.knob(None)),
                grip(&track, body, PLACES.track(row), 0.0),
                text(&part(row, "level"), body, "", &face(PLACES.left)),
                grip(&part(row, MUTE[0]), body, mute_button(), 8.0),
                text(&part(row, MUTE[1]), body, "", &face(mute_button()[0])),
            ]
        }
        Control::Choice(words) => {
            let mut nodes = vec![
                grip(&track, body, PLACES.track(row), 8.0),
                rect(&part(row, "thumb"), body, PLACES.thumb(row, 0), 6.0),
            ];
            nodes.extend(words.into_iter().enumerate().map(word));
            nodes
        }
        Control::Steps => {
            let mut nodes = vec![grip(&track, body, PLACES.track(row), 8.0)];
            nodes.extend(["‹", "›"].into_iter().enumerate().map(word));
            let name = shown.now.name(row, shown.language);
            let x = place(row, PROGRAM, 0.0);
            nodes.push(text(&part(row, PROGRAM), body, name, &face(x)));
            nodes
        }
    }
}

/// The box of the button that mutes, at the end of the row of the volume.
fn mute_button() -> [f64; 4] {
    let [_, y, _, height] = PLACES.track(Row::Sound);
    let x = PLACES.width - PLACES.side - MUTE_WIDTH;
    [x, y, MUTE_WIDTH, height]
}

/// The x of a word on the track of a row that is `width` wide: a word of a
/// choice, an arrow, the name between two arrows, or the word that mutes.
fn place(row: Row, name: &str, width: f64) -> f64 {
    let i = usize::from(name == "1");
    match row.control(Language::En) {
        Control::Steps if name == PROGRAM => PLACES.name(row, width),
        Control::Steps => PLACES.arrow(row, i, width),
        _ if row == Row::Sound => ((MUTE_WIDTH - width).mul_add(0.5, mute_button()[0])).round(),
        _ => PLACES.word(row, i, width),
    }
}

/// The nodes of the card, invisible, under the screen root `parent`.
fn draw(parent: &str, [output, origin]: [[f64; 2]; 2], shown: &Shown) -> Vec<Command> {
    let body = node("body");
    let hidden = PropsUpdate {
        opacity: Some(0.0),
        ..PropsUpdate::default()
    };
    let ink = channels(&shown.colors.text);
    let (title, hint) = match shown.language {
        Language::En => ("Settings", "For every view · Esc closes"),
        Language::De => ("Einstellungen", "Für alle Ansichten · Esc schließt"),
    };
    let mut nodes = vec![
        create(CARD, NodeKind::Group, parent, hidden),
        create(
            &node("shade"),
            NodeKind::Rect,
            CARD,
            keys::shade(output, shown.colors),
        ),
        create(
            &node("scrim"),
            NodeKind::Rect,
            CARD,
            keys::scrim(output, 1.0),
        ),
        keys::glass(&node("panel"), CARD, origin, size(), shown.colors),
        create(&body, NodeKind::Group, CARD, PropsUpdate::at(origin)),
        text(
            &node("title"),
            &body,
            title,
            &Face::new([PLACES.side, 20.0], 20.0, 600, ink),
        ),
        text(
            &node("hint"),
            &body,
            hint,
            &Face::new([PLACES.left, 26.0], 14.0, 400, ink),
        ),
        rect(
            &node("mark"),
            &body,
            PLACES.mark(Row::Look, MARK[0], MARK[1]),
            10.0,
        ),
    ];
    for row in Row::ALL {
        let face = Face::new([PLACES.side, line_top(row)], 14.0, 400, ink);
        nodes.push(text(
            &part(row, "name"),
            &body,
            row.name(shown.language),
            &face,
        ));
        nodes.extend(control(row, &body, shown));
    }
    nodes.extend(file_door(&body, shown));
    nodes
}

/// The last line: the key and the words that open the file of tiling.
fn file_door(body: &str, shown: &Shown) -> Vec<Command> {
    let y = size()[1] - BOTTOM / 2.0;
    let words = match shown.language {
        Language::En => "Edit the settings of tiling itself",
        Language::De => "Die Einstellungen von tiling bearbeiten",
    };
    let ink = channels(&shown.colors.text);
    let face = |x: f64| Face::new([x, y - TEXT / 2.0], 14.0, 400, ink);
    let [air, height] = MARK;
    let side = PLACES.side;
    vec![
        grip(
            &node("file"),
            body,
            [
                air,
                y - height / 2.0,
                2.0f64.mul_add(-air, PLACES.width),
                height,
            ],
            10.0,
        ),
        rect(&node("file-cap"), body, [side, y - 10.0, 22.0, 20.0], 6.0),
        text(&node("file-key"), body, "E", &face(side + 6.0)),
        text(&node("file-words"), body, words, &face(side + 36.0)),
    ]
}

/// Puts each word on a track in the middle of its part, by the `widths`
/// that the renderer reports for the text nodes.
fn centre(widths: &HashMap<String, f64>) -> Vec<Command> {
    let words = Row::ALL
        .into_iter()
        .flat_map(|row| [(row, "0"), (row, "1")]);
    words
        .chain(stepped().map(|row| (row, PROGRAM)))
        .chain([(Row::Sound, MUTE[1])])
        .filter_map(|(row, name)| {
            let id = part(row, name);
            let x = place(row, name, *widths.get(&id)?);
            let props = PropsUpdate::at([x, line_top(row)]);
            Some(Command::Update { id, props })
        })
        .collect()
}

/// The update `props` with the top left of a box.
fn placed([x, y, ..]: [f64; 4], props: PropsUpdate) -> PropsUpdate {
    PropsUpdate {
        transform: PropsUpdate::at([x, y]).transform,
        ..props
    }
}

fn inked(rgb: &str) -> PropsUpdate {
    PropsUpdate {
        color: Some(color(channels(rgb), 1.0)),
        ..PropsUpdate::default()
    }
}

/// The updates of the slider: a level fills the track up to the knob, a
/// muted one in the colour of the line, a button mutes, and without sound
/// only the words show.
fn slider(shown: &Shown) -> Vec<Command> {
    let row = Row::Sound;
    let volume = sounding(&shown.now);
    let words = (shown.now.sound).map_or_else(String::new, |r| r.words(shown.language));
    let c = shown.colors;
    let (ink, mute) = if volume.is_some_and(|v| v.muted) {
        (&c.muted, Word::Unmute)
    } else {
        (&c.accent, Word::Mute)
    };
    let while_level = |props: PropsUpdate| PropsUpdate {
        visible: Some(volume.is_some()),
        ..props
    };
    let [_, _, length, thick] = PLACES.line(share(volume));
    let bar = PropsUpdate {
        size: Some([length, thick]),
        ..inked(ink)
    };
    let words = PropsUpdate {
        text: Some(words),
        transform: PropsUpdate::at([PLACES.level(volume, AIR), line_top(row)]).transform,
        ..inked(&c.text)
    };
    let mute = PropsUpdate {
        text: Some(mute.text(shown.language).to_owned()),
        ..inked(&c.text)
    };
    [
        ("line", while_level(inked(&c.line))),
        ("fill", while_level(bar)),
        ("knob", while_level(placed(PLACES.knob(volume), inked(ink)))),
        ("level", words),
        (MUTE[0], while_level(inked(&c.surface_2))),
        (MUTE[1], while_level(mute)),
    ]
    .map(|(name, props)| Command::Update {
        id: part(row, name),
        props,
    })
    .into()
}

/// The rows with steps.
fn stepped() -> impl Iterator<Item = Row> {
    let steps = |row: &Row| row.control(Language::En) == Control::Steps;
    Row::ALL.into_iter().filter(steps)
}

/// The updates of a row with steps: the name that holds, and the arrows of
/// the steps that there are.
fn steps(row: Row, shown: &Shown) -> Vec<Command> {
    let c = shown.colors;
    let name = PropsUpdate {
        text: Some(shown.now.name(row, shown.language).to_owned()),
        ..inked(&c.text)
    };
    let arrow = |right| {
        let there = shown.now.steps(row, right);
        PropsUpdate {
            visible: Some(there),
            ..inked(&c.text)
        }
    };
    [
        ("track", inked(&c.surface_2)),
        (PROGRAM, name),
        ("0", arrow(false)),
        ("1", arrow(true)),
    ]
    .map(|(name, props)| Command::Update {
        id: part(row, name),
        props,
    })
    .into()
}

/// The updates of the colours that only the theme changes.
fn tones(c: &Colors) -> Vec<Command> {
    let shade = PropsUpdate {
        size: None,
        ..keys::shade([0.0; 2], c)
    };
    let words = ["title", "hint", "file-key", "file-words"].map(node);
    let names = Row::ALL.map(|row| part(row, "name"));
    let mut tones = vec![
        (node("shade"), shade),
        (node("panel"), keys::tint(c)),
        (node("file-cap"), inked(&c.surface_2)),
    ];
    tones.extend((words.into_iter().chain(names)).map(|id| (id, inked(&c.text))));
    (tones.into_iter())
        .map(|(id, props)| Command::Update { id, props })
        .collect()
}

/// The updates that show the state: the mark around the row of the keys,
/// the thumbs behind the words that hold, the slider. What moves takes
/// `glide` milliseconds, if any.
fn paint(shown: &Shown, glide: Option<f64>) -> Vec<Command> {
    let c = shown.colors;
    let mut updates = tones(c);
    let ring = PropsUpdate {
        border: Some(Some(Border {
            width: 2.0,
            color: color(channels(&c.accent), 1.0),
        })),
        ..placed(
            PLACES.mark(shown.marked, MARK[0], MARK[1]),
            PropsUpdate::default(),
        )
    };
    updates.push(dress::change(node("mark"), ring, glide));
    updates.extend(slider(shown));
    updates.extend(stepped().flat_map(|row| steps(row, shown)));
    let choices = |row: &Row| matches!(row.control(shown.language), Control::Choice(_));
    for row in Row::ALL.into_iter().filter(choices) {
        let chosen = shown.now.chosen(row);
        updates.push(Command::Update {
            id: part(row, "track"),
            props: inked(&c.surface_2),
        });
        let thumb = placed(PLACES.thumb(row, chosen), inked(&c.accent));
        updates.push(dress::change(part(row, "thumb"), thumb, glide));
        updates.extend([0, 1].map(|word| Command::Update {
            id: part(row, &word.to_string()),
            props: inked(if word == chosen {
                &c.on_accent
            } else {
                &c.text
            }),
        }));
    }
    updates
}

/// The row whose control the pointer pressed, and the share of its width.
fn hit(id: &str, x: f64) -> Option<(Row, f64)> {
    let row = Row::ALL.into_iter().find(|r| part(*r, "track") == id)?;
    Some((row, PLACES.share(row, x)))
}

impl Tiling {
    /// What holds now, for the rows.
    fn now(&self) -> Now {
        let system = &self.settings.value.common.system;
        let sound = self.card.as_ref().and_then(|card| card.sound);
        let dark = (system.appearance.dark).unwrap_or(self.scheme == Scheme::Ink);
        let list = self.card.as_ref().map(|card| card.list);
        Now::of(system, dark, sound, ("foot", list.unwrap_or_default()))
    }

    /// What the card shows, if it is open.
    fn shown(&self) -> Option<Shown<'_>> {
        Some(Shown {
            now: self.now(),
            marked: self.card.as_ref()?.list.marked(),
            colors: &self.colors,
            language: Language::of_session(),
        })
    }

    /// Whether the card shows, and holds the keyboard.
    pub(super) fn card_open(&self) -> bool {
        self.open.contains(CARD)
    }

    /// Shows the shared settings when they are hidden, and hides them when
    /// they show.
    pub(super) fn toggle_card(&mut self) -> Result<(), ClientError> {
        if self.card_open() {
            return self.hide_sheets();
        }
        self.hide_sheets()?;
        self.volume.refresh();
        self.card = Some(Card {
            list: List::open(&mut self.rt.conn),
            sound: None,
            check: Instant::now(),
            centred: (Vec::new(), None),
            room: [0.0; 2],
            side: [0.0; 2],
            zoom: 1.0,
            at: [0.0; 2],
            pointer: None,
        });
        self.show_card()
    }

    /// The name of the current output, its size in the units of the card,
    /// how many times its own size the card shows, and the room beside the
    /// chat.
    fn card_room(&self) -> Option<(String, [f64; 2], f64, [f64; 2])> {
        let (output, full) = self.wm.current_output()?;
        let side = self.wm.beside_panel()?;
        let wanted = self.settings.value.common.system.appearance.zoom();
        let zoom = zoom::fitting(wanted, keys::needs(size()), [side[1], full[1]]);
        Some((output, full.map(|side| side / zoom), zoom, side))
    }

    /// Draws the card on the current output and gives it the keyboard.
    fn show_card(&mut self) -> Result<(), ClientError> {
        let Some((output, room, zoom, side)) = self.card_room() else {
            self.card = None;
            return Ok(());
        };
        let origin = (self.card.as_mut()).map_or([0.0; 2], |card| card.stand(room, zoom, side));
        let nodes = self.shown().map(|shown| {
            let mut nodes = draw(&format!("screen:{output}"), [room, origin], &shown);
            enlarge(&mut nodes, CARD, zoom);
            nodes.extend(paint(&shown, None));
            nodes
        });
        self.lay_out(nodes.unwrap_or_default())?;
        self.raise_sheet(CARD)
    }

    /// Draws the open card again after a change of the settings: anew in
    /// another text size, on an output of another size or beside a chat that
    /// changed its width, with the mark where it was.
    pub(super) fn redraw_card(&mut self) -> Result<(), ClientError> {
        let now = (self.card_room()).map(|(_, room, zoom, side)| (room, zoom, side));
        if self
            .card
            .as_ref()
            .map(|card| (card.room, card.zoom, card.side))
            == now
        {
            return self.paint_card();
        }
        let Some(card) = self.card.take() else {
            return Ok(());
        };
        self.hide_sheets()?;
        self.card = Some(card);
        self.show_card()
    }

    /// The method `show_settings`: shows the shared settings or hides them.
    /// With a row they show with that row chosen, also when they show
    /// already.
    pub(super) fn show_settings(&mut self, params: Value) -> Result<(), RpcError> {
        let ShowSettings { row } = runtime::params(params)?;
        let Some(name) = row else {
            return self.toggle_card().map_err(RpcError::rejected);
        };
        let row = Row::ALL.into_iter().find(|row| row.id() == name);
        let row = row
            .ok_or_else(|| RpcError::invalid_params(format!("the settings have no row {name}")))?;
        self.show_row(row).map_err(RpcError::rejected)
    }

    fn show_row(&mut self, row: Row) -> Result<(), ClientError> {
        if !self.card_open() {
            self.toggle_card()?;
        }
        if let Some(card) = self.card.as_mut() {
            card.list.point(row);
        }
        self.paint_card()
    }

    /// The words of now that stand in the middle of their parts and change.
    fn centred(&self) -> (Vec<String>, Option<bool>) {
        let now = self.now();
        let names = self.shown().map(|shown| shown.names()).unwrap_or_default();
        let muted = sounding(&now).map(|v| v.muted);
        (names, muted)
    }

    /// Applies the commands and puts the words in the middle of their parts.
    fn lay_out(&mut self, commands: Vec<Command>) -> Result<(), ClientError> {
        if self.apply_report(commands)? {
            let zoom = self.card.as_ref().map_or(1.0, |card| card.zoom);
            let moves = centre(&self.text_widths(zoom));
            self.apply(moves)?;
        }
        let centred = self.centred();
        if let Some(card) = self.card.as_mut() {
            card.centred = centred;
        }
        Ok(())
    }

    /// The width that the renderer gave each text node, by its id, in the
    /// units of a sheet that shows `zoom` times its own size.
    pub(super) fn text_widths(&mut self, zoom: f64) -> HashMap<String, f64> {
        let nodes = self.query("kind:text").unwrap_or_default();
        let width = |n: &serde_json::Value| {
            let rect = n["rects"].as_object()?.values().next()?;
            Some((n["id"].as_str()?.to_owned(), rect.get(2)?.as_f64()? / zoom))
        };
        nodes.iter().filter_map(width).collect()
    }

    /// Shows the state on the open card; does nothing without one.
    pub(super) fn paint_card(&mut self) -> Result<(), ClientError> {
        let glide = self.wm.config.animates().then_some(dress::FADE);
        let Some(shown) = self.shown() else {
            return Ok(());
        };
        let updates = paint(&shown, glide);
        let centred = self.centred();
        if (self.card.as_ref()).is_some_and(|card| card.centred == centred) {
            return self.apply(updates);
        }
        self.lay_out(updates)
    }

    /// Asks for the volume while the card is open and shows a new level.
    pub(super) fn follow_card(&mut self, now: Instant) -> Result<(), ClientError> {
        let Some(card) = self.card.as_mut().filter(|card| now >= card.check) else {
            return Ok(());
        };
        card.check = now + AGAIN;
        self.take_sound()?;
        self.volume.refresh();
        Ok(())
    }

    /// Shows what the mixer said since the last look at it.
    fn take_sound(&mut self) -> Result<(), ClientError> {
        let Some(reading) = self.volume.take() else {
            return Ok(());
        };
        let Some(card) = self.card.as_mut() else {
            return Ok(());
        };
        if card.sound.replace(reading) == Some(reading) {
            return Ok(());
        }
        self.paint_card()
    }

    /// A key on the open card.
    pub(super) fn card_key(&mut self, key: &str) -> Result<(), ClientError> {
        if key == "e" {
            return self.edit_file();
        }
        let now = self.now();
        let act = self.card.as_mut().and_then(|card| {
            card.pointer = None;
            card.list.key(key, &now)
        });
        self.card_acts(act)
    }

    /// Closes the card and opens the file of tiling in the editor.
    fn edit_file(&mut self) -> Result<(), ClientError> {
        self.hide_sheets()?;
        Host::run(self, "chora-tiling --launch settings")
    }

    /// The pointer pressed the node `id` of the card at `x`, or moved there
    /// while it `drags`: only the volume follows a drag.
    pub(super) fn card_pressed(
        &mut self,
        id: &str,
        [x, y]: [f64; 2],
        drags: bool,
    ) -> Result<(), ClientError> {
        if id == node("file") && !drags {
            return self.edit_file();
        }
        let act = self.card_act(id, x, drags);
        if let (Some(card), Some((row, _))) = (self.card.as_mut(), hit(id, x)) {
            let [left, top, ..] = PLACES.track(row);
            let place = [left + x, top + y];
            card.pointer = Some([0, 1].map(|i| place[i].mul_add(card.zoom, card.at[i])));
        }
        self.card_acts(act)
    }

    /// What a press or a drag on a node of the card asks for.
    fn card_act(&mut self, id: &str, x: f64, drags: bool) -> Option<Act> {
        let now = self.now();
        let list = &mut self.card.as_mut()?.list;
        if id == part(Row::Sound, MUTE[0]) && !drags {
            list.point(Row::Sound);
            return list.key("Return", &now);
        }
        let (row, share) = hit(id, x).filter(|(row, _)| !drags || *row == Row::Sound)?;
        list.press(row, share, &now).or(Some(Act::Moved))
    }

    /// The open card shows what became of the microphone.
    pub(super) fn card_follows(&mut self) -> Result<(), ClientError> {
        let card = self.card.as_mut();
        if card.is_some_and(|card| card.list.follow(&self.helper)) {
            return self.paint_card();
        }
        Ok(())
    }

    /// Does what a key or a press asked for and shows it.
    fn card_acts(&mut self, act: Option<Act>) -> Result<(), ClientError> {
        match act {
            None => Ok(()),
            Some(Act::Close) => self.hide_sheets(),
            Some(Act::Moved) => self.paint_card(),
            Some(Act::Change(change)) => {
                if let Err(why) = change.apply(self, |look| &look.volume) {
                    crate::log::log_warn!("chora-tiling: the setting: {why}");
                }
                if let Some(card) = self.card.as_mut() {
                    card.list = card.list.listen(&mut self.rt.conn);
                }
                self.take_sound()?;
                self.paint_card()
            }
        }
    }
}

#[cfg(test)]
mod tests;
