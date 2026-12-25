//! The card of the shared settings: the rows of [`chora_kit::rows`] on the
//! glass of the key list, in the middle of the current output. A choice is
//! two words on a track with a thumb behind the word that holds, the volume
//! a slider with its words. The nodes are made once; [`paint`] sets every
//! colour, word and place that a change moves.

use std::{collections::HashMap, time::Instant};

use crate::{
    Tiling, dress,
    keys::{self, Face, color, create, text},
    theme::{Colors, Scheme, channels},
};
use chora_kit::{
    actions::perform::Host,
    rows::{Act, List, Now, Row},
    volume::Reading,
    words::Language,
};
use chora_scene::{Border, Command, InputMode, NodeKind, PropsUpdate, ipc::ClientError};

/// The group of the card.
pub const CARD: &str = "tiling-settings";
/// The width of the panel and the space at its sides.
const WIDTH: f64 = 480.0;
const SIDE: f64 = 24.0;
/// The top of the first row and the distance of the rows.
const TOP: f64 = 68.0;
const PITCH: f64 = 48.0;
/// The space below the last row, with the line that opens the file.
const BOTTOM: f64 = 60.0;
/// The height of a control, and of the mark around a row.
const CONTROL: f64 = 32.0;
const MARK: f64 = 44.0;
/// Where the controls stand and how wide a choice is.
const LEFT: f64 = 216.0;
const CHOICE: f64 = WIDTH - SIDE - LEFT;
/// The length and the height of the track of the volume, and its knob.
const TRACK: f64 = 164.0;
const LINE: f64 = 6.0;
const KNOB: f64 = 16.0;
/// The inset of the thumb in its track.
const INSET: f64 = 2.0;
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
}

/// What the card shows, and how.
struct Shown<'a> {
    now: Now,
    marked: Row,
    colors: &'a Colors,
    language: Language,
}

fn node(name: &str) -> String {
    format!("{CARD}-{name}")
}

fn part(row: Row, name: &str) -> String {
    format!("{CARD}-{}-{name}", row.id())
}

fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// The middle of a row in the panel.
fn middle(i: usize) -> f64 {
    PITCH.mul_add(count(i), TOP + PITCH / 2.0)
}

fn size() -> [f64; 2] {
    [WIDTH, PITCH.mul_add(count(Row::ALL.len()), TOP + BOTTOM)]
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

/// The nodes of the control of a row whose middle is `y`.
fn control(row: Row, body: &str, y: f64, shown: &Shown) -> Vec<Command> {
    let face = |x: f64| Face::new([x, y - TEXT / 2.0], 14.0, 400, channels(&shown.colors.text));
    let top = y - CONTROL / 2.0;
    let Some(words) = row.words(shown.language) else {
        let line = |name, width, height| {
            let place = [LEFT, y - height / 2.0, width, height];
            rect(&part(row, name), body, place, height / 2.0)
        };
        let track = grip(&part(row, "track"), body, [LEFT, top, TRACK, CONTROL], 0.0);
        return vec![
            line("line", TRACK, LINE),
            line("fill", TRACK, LINE),
            line("knob", KNOB, KNOB),
            track,
            text(&part(row, "level"), body, "", &face(LEFT + TRACK + 16.0)),
        ];
    };
    let half = [CHOICE / 2.0 - INSET, 2.0f64.mul_add(-INSET, CONTROL)];
    let mut nodes = vec![
        grip(&part(row, "track"), body, [LEFT, top, CHOICE, CONTROL], 8.0),
        rect(
            &part(row, "thumb"),
            body,
            [LEFT + INSET, top + INSET, half[0], half[1]],
            6.0,
        ),
    ];
    nodes.extend(words.iter().enumerate().map(|(i, word)| {
        let x = (CHOICE / 2.0).mul_add(count(i), LEFT + SIDE);
        text(&part(row, &i.to_string()), body, word, &face(x))
    }));
    nodes
}

/// The nodes of the card, invisible, under the screen root `parent`.
fn draw(parent: &str, output: [f64; 2], shown: &Shown) -> Vec<Command> {
    let origin = keys::origin(output, size());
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
            &node("scrim"),
            NodeKind::Rect,
            CARD,
            keys::scrim(output, shown.colors),
        ),
        keys::glass(&node("panel"), CARD, origin, size(), shown.colors),
        create(&body, NodeKind::Group, CARD, PropsUpdate::at(origin)),
        text(
            &node("title"),
            &body,
            title,
            &Face::new([SIDE, 20.0], 20.0, 600, ink),
        ),
        text(
            &node("hint"),
            &body,
            hint,
            &Face::new([LEFT, 26.0], 14.0, 400, ink),
        ),
        rect(
            &node("mark"),
            &body,
            [SIDE / 2.0, TOP, WIDTH - SIDE, MARK],
            10.0,
        ),
    ];
    for (i, row) in Row::ALL.into_iter().enumerate() {
        let y = middle(i);
        let face = Face::new([SIDE, y - TEXT / 2.0], 14.0, 400, ink);
        nodes.push(text(
            &part(row, "name"),
            &body,
            row.name(shown.language),
            &face,
        ));
        nodes.extend(control(row, &body, y, shown));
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
    let cap = [SIDE, y - KNOB / 2.0 - 2.0];
    vec![
        grip(
            &node("file"),
            body,
            [SIDE / 2.0, y - MARK / 2.0, WIDTH - SIDE, MARK],
            10.0,
        ),
        rect(
            &node("file-cap"),
            body,
            [cap[0], cap[1], KNOB + 6.0, KNOB + 4.0],
            6.0,
        ),
        text(&node("file-key"), body, "E", &face(SIDE + 6.0)),
        text(&node("file-words"), body, words, &face(SIDE + 36.0)),
    ]
}

/// Puts each word of a choice in the middle of its half, by the `widths`
/// that the renderer reports for the text nodes.
fn centre(widths: &HashMap<String, f64>) -> Vec<Command> {
    let mut moves = Vec::new();
    for (n, row) in Row::ALL.into_iter().enumerate() {
        for i in 0..2 {
            let id = part(row, &i.to_string());
            let Some(width) = widths.get(&id) else {
                continue;
            };
            let half = CHOICE / 2.0;
            let x = half.mul_add(count(i), LEFT) + (half - width) / 2.0;
            let props = PropsUpdate::at([x.round(), middle(n) - TEXT / 2.0]);
            moves.push(Command::Update { id, props });
        }
    }
    moves
}

fn inked(rgb: &str) -> PropsUpdate {
    PropsUpdate {
        color: Some(color(channels(rgb), 1.0)),
        ..PropsUpdate::default()
    }
}

/// The updates of the slider: a level fills the track up to the knob, a
/// muted one in the colour of the line, and without sound only the words
/// show.
fn slider(shown: &Shown) -> Vec<Command> {
    let row = Row::Sound;
    let level = match shown.now.sound {
        Some(Reading::Level(volume)) => Some(volume),
        _ => None,
    };
    let share = level.map_or(0.0, |v| f64::from(v.percent.min(100)) / 100.0);
    let words = (shown.now.sound).map_or_else(String::new, |r| r.words(shown.language));
    let c = shown.colors;
    let ink = if level.is_some_and(|v| v.muted) {
        &c.muted
    } else {
        &c.accent
    };
    let y = Row::ALL.iter().position(|r| *r == row).map_or(0.0, middle);
    let while_level = |props: PropsUpdate| PropsUpdate {
        visible: Some(level.is_some()),
        ..props
    };
    let bar = PropsUpdate {
        size: Some([(TRACK * share).max(LINE), LINE]),
        ..inked(ink)
    };
    let knob = PropsUpdate {
        transform: PropsUpdate::at([(TRACK - KNOB).mul_add(share, LEFT), y - KNOB / 2.0]).transform,
        ..inked(ink)
    };
    let x = if level.is_some() {
        LEFT + TRACK + 16.0
    } else {
        LEFT
    };
    let words = PropsUpdate {
        text: Some(words),
        transform: PropsUpdate::at([x, y - TEXT / 2.0]).transform,
        ..inked(&c.text)
    };
    [
        ("line", while_level(inked(&c.line))),
        ("fill", while_level(bar)),
        ("knob", while_level(knob)),
        ("level", words),
    ]
    .map(|(name, props)| Command::Update {
        id: part(row, name),
        props,
    })
    .into()
}

/// The updates of the colours that only the theme changes.
fn tones(c: &Colors) -> Vec<Command> {
    let scrim = PropsUpdate {
        size: None,
        ..keys::scrim([0.0; 2], c)
    };
    let words = ["title", "hint", "file-key", "file-words"].map(node);
    let names = Row::ALL.map(|row| part(row, "name"));
    let mut tones = vec![
        (node("scrim"), scrim),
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
    for (i, row) in Row::ALL.into_iter().enumerate() {
        let y = middle(i);
        if row == shown.marked {
            let ring = PropsUpdate {
                transform: PropsUpdate::at([SIDE / 2.0, y - MARK / 2.0]).transform,
                border: Some(Some(Border {
                    width: 2.0,
                    color: color(channels(&c.accent), 1.0),
                })),
                ..PropsUpdate::default()
            };
            updates.push(dress::change(node("mark"), ring, glide));
        }
        if row == Row::Sound {
            updates.extend(slider(shown));
            continue;
        }
        let chosen = shown.now.chosen(row);
        let x = (CHOICE / 2.0 - INSET).mul_add(count(chosen), LEFT + INSET);
        let thumb = PropsUpdate {
            transform: PropsUpdate::at([x, y - CONTROL / 2.0 + INSET]).transform,
            ..inked(&c.accent)
        };
        updates.push(Command::Update {
            id: part(row, "track"),
            props: inked(&c.surface_2),
        });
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
    let width = if row == Row::Sound { TRACK } else { CHOICE };
    Some((row, x / width))
}

impl Tiling {
    /// What holds now, for the rows.
    fn now(&self) -> Now {
        let system = &self.settings.value.common.system;
        Now {
            dark: self.scheme == Scheme::Ink,
            twelve: system.clock.hours == Some(12),
            motion: system.effects.moves(),
            sound: self.card.as_ref().and_then(|card| card.sound),
        }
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
        let Some((output, size)) = self.wm.current_output() else {
            return Ok(());
        };
        self.volume.refresh();
        self.card = Some(Card {
            list: List::default(),
            sound: None,
            check: Instant::now(),
        });
        let nodes = self.shown().map(|shown| {
            let mut nodes = draw(&format!("screen:{output}"), size, &shown);
            nodes.extend(paint(&shown, None));
            nodes
        });
        if self.apply_report(nodes.unwrap_or_default())? {
            let moves = centre(&self.text_widths());
            self.apply(moves)?;
        }
        self.raise_sheet(CARD)
    }

    /// The width that the renderer gave each text node, by its id.
    fn text_widths(&mut self) -> HashMap<String, f64> {
        let nodes = self.query("kind:text").unwrap_or_default();
        let width = |n: &serde_json::Value| {
            let rect = n["rects"].as_object()?.values().next()?;
            Some((n["id"].as_str()?.to_owned(), rect.get(2)?.as_f64()?))
        };
        nodes.iter().filter_map(width).collect()
    }

    /// Shows the state on the open card; does nothing without one.
    pub(super) fn paint_card(&mut self) -> Result<(), ClientError> {
        let glide = self.wm.config.animates().then_some(dress::FADE);
        let Some(updates) = self.shown().map(|shown| paint(&shown, glide)) else {
            return Ok(());
        };
        self.apply(updates)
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
        let act = self.card.as_mut().and_then(|card| card.list.key(key, &now));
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
        x: f64,
        drags: bool,
    ) -> Result<(), ClientError> {
        if id == node("scrim") && !drags {
            return self.hide_sheets();
        }
        if id == node("file") && !drags {
            return self.edit_file();
        }
        let Some((row, share)) = hit(id, x).filter(|(row, _)| !drags || *row == Row::Sound) else {
            return Ok(());
        };
        let now = self.now();
        let act = (self.card.as_mut()).and_then(|card| card.list.press(row, share, &now));
        self.card_acts(act.or(Some(Act::Moved)))
    }

    /// Does what a key or a press asked for and shows it.
    fn card_acts(&mut self, act: Option<Act>) -> Result<(), ClientError> {
        match act {
            None => Ok(()),
            Some(Act::Close) => self.hide_sheets(),
            Some(Act::Moved) => self.paint_card(),
            Some(Act::Change(change)) => {
                let file = self.settings.file().to_owned();
                if let Err(why) = change.apply(&file, &mut self.rt.conn, &self.volume) {
                    crate::log::log_warn!("chora-tiling: the setting: {why}");
                }
                self.take_sound()?;
                self.paint_card()
            }
        }
    }
}

#[cfg(test)]
mod tests;
