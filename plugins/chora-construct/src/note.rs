//! A note: a pane of the construct itself with a title and a text, such as
//! a fact that a helper pins into the space with `pane.note` (D76). It is a
//! pane as any other: it moves, takes a seat of a cylinder, the camera
//! flies into it, and it burns. Its words are text nodes, which any client
//! can read.

use super::{
    ClientError, Command, Construct, InputMode, NodeKind, Pane, PaneFile, PropsUpdate, RpcError,
};
use super::{Transform, create, update};
use crate::hud::{FADE_IN, Look, Role, fade};

use serde::Deserialize;
use serde_json::{Value, json};

/// The font sizes of the title and the text, and the edge around them, in
/// units of a hundredth of the width of the note.
const TITLE_SIZE: f64 = 7.2;
const TEXT_SIZE: f64 = 5.6;
const EDGE: f64 = 8.0;
/// The height of a line, in its font size.
const LINE: f64 = 1.3;
/// The most characters of the title and of the text.
const MOST: [usize; 2] = [120, 1200];

/// Refuses words that are too long for a note.
pub(crate) fn check(title: &str, text: &str) -> Result<(), String> {
    for (what, words, most) in [("title", title, MOST[0]), ("text", text, MOST[1])] {
        if words.chars().count() > most {
            return Err(format!("{what}: over {most} characters"));
        }
    }
    Ok(())
}

/// Parameters of `pane.note`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AddNote {
    title: String,
    #[serde(default)]
    text: String,
    /// The cylinder that the note takes the next free seat of.
    #[serde(default)]
    onto: Option<String>,
}

/// A text of a note: its node, its size, weight and place.
struct Line<'a> {
    role: &'static str,
    text: &'a str,
    size: f64,
    weight: u16,
    y: f64,
}

/// The two texts of a note of `size`: the title, and the text under its
/// last line, as large as it fits.
fn lines<'a>(look: &Look<'_>, size: [f64; 2], [title, text]: [&'a str; 2]) -> [Line<'a>; 2] {
    let unit = size[0] / 100.0;
    let inner = size[0] - 2.0 * EDGE * unit;
    let top = 1.4 * EDGE * unit;
    let title_size = TITLE_SIZE * unit;
    let high = rows(look, (title, 600), title_size, inner) * title_size * LINE;
    let y = top + high + 0.5 * EDGE * unit;
    let room = size[1] - y - 0.5 * EDGE * unit;
    let mut text_size = TEXT_SIZE * unit;
    while text_size > 4.0 && rows(look, (text, 400), text_size, inner) * text_size * LINE > room {
        text_size *= 0.95;
    }
    [
        Line {
            role: "title",
            text: title,
            size: title_size,
            weight: 600,
            y: top,
        },
        Line {
            role: "text",
            text,
            size: text_size,
            weight: 400,
            y,
        },
    ]
}

/// How many lines `text` takes at `size` within `inner`.
fn rows(look: &Look<'_>, (text, weight): (&str, u16), size: f64, inner: f64) -> f64 {
    let kind = chora_kit::glass::Type::Text;
    let role = Role::Face(kind, weight);
    let scale = size / kind.face().size;
    let wrap = inner / scale;
    let [_, one] = look.size(role, "x", None);
    let [_, high] = look.size(role, text, Some(wrap));
    (high / one.max(1.0)).round().max(1.0)
}

/// The fill of a note and its words, for a pane of `size`. They fade in
/// with a group of their own: the frames of the camera and of a turning
/// cylinder update the pane, its mirror image and the source, and an update
/// ends the animation of its node.
pub(crate) fn nodes(look: &Look<'_>, pane: &Pane, words: [&str; 2]) -> Vec<Command> {
    let Some(card) = pane.texture() else {
        return Vec::new();
    };
    let fill = PropsUpdate {
        size: Some(pane.size),
        color: Some(look.glass.opaque().strong),
        radius: Some(look.style.radius),
        input: Some(InputMode::Accept),
        ..PropsUpdate::default()
    };
    let whole = PropsUpdate {
        size: Some(pane.size),
        ..PropsUpdate::default()
    };
    let clear = PropsUpdate {
        opacity: Some(0.0),
        ..PropsUpdate::default()
    };
    let comes = format!("{}-comes", pane.source);
    let mut commands = vec![
        create(&pane.source, NodeKind::Group, &pane.node(), whole),
        create(&comes, NodeKind::Group, &pane.source, clear),
        create(&card, NodeKind::Rect, &comes, fill),
    ];
    commands.extend(lines(look, pane.size, words).map(|line| {
        let props = PropsUpdate {
            family: Some(look.style.font.clone()),
            line_height: Some(LINE),
            weight: Some(line.weight),
            text: Some(if line.text.is_empty() { " " } else { line.text }.into()),
            input: Some(InputMode::Pass),
            ..of_line(look, pane.size, &line)
        };
        create(
            &format!("{}-{}", pane.source, line.role),
            NodeKind::Text,
            &comes,
            props,
        )
    }));
    commands.push(fade(&comes, 1.0, FADE_IN));
    commands
}

/// The name of a note after its title, in the letters that the selector of
/// a node takes: `One scene` is `one-scene`.
fn handle(title: &str) -> String {
    let words = title.split(|c: char| !c.is_ascii_alphanumeric());
    let words: Vec<_> = words.filter(|w| !w.is_empty()).collect();
    if words.is_empty() {
        return "note".into();
    }
    words.join("-").to_ascii_lowercase()
}

/// The place, the size and the colour of a line on a note of `size`.
fn of_line(look: &Look<'_>, size: [f64; 2], line: &Line<'_>) -> PropsUpdate {
    let edge = EDGE * size[0] / 100.0;
    PropsUpdate {
        transform: Some(Transform::translate(edge, line.y, 0.0)),
        font_size: Some(line.size),
        max_width: Some(size[0] - 2.0 * edge),
        color: Some(look.glass.text),
        ..PropsUpdate::default()
    }
}

impl Construct {
    /// `pane.note`: a pane with a title and a text, in the view as a new
    /// window comes, or with `onto` on the next seat of that cylinder,
    /// which turns it to the person.
    pub(crate) fn note_method(&mut self, note: AddNote) -> Result<Value, ClientError> {
        let refuse = |why: String| ClientError::Rpc(RpcError::new(RpcError::INVALID_PARAMS, why));
        if !self.active {
            return Err(refuse("no construct shows; construct.load first".into()));
        }
        check(&note.title, &note.text).map_err(refuse)?;
        let onto = (note.onto.as_deref()).map(|name| {
            self.cylinder_named(Some(name))
                .and_then(|k| self.free_seat(k))
        });
        let onto = onto.transpose()?;
        let size = self.seat_size();
        let spot = if let Some(seat) = onto {
            self.seat_place(seat)
        } else {
            let at =
                (self.place(None, size, true)).ok_or_else(|| refuse(crate::NO_ROOM.to_owned()))?;
            (at, self.yaw_at(None, at))
        };
        let pane = self.note_pane([note.title, note.text], size, spot);
        let name = pane.name.clone();
        let nodes = self.fitted(|s| s.pane_nodes(&pane))?;
        self.rt.conn.apply(nodes)?;
        self.panes.push(pane);
        if let Some(seat) = onto {
            self.sit(&name, seat, size);
            self.show_seat(seat);
        }
        self.show_new_pane(None)?;
        Ok(json!({"name": name, "seat": onto.map(|(_, i)| i)}))
    }

    /// The note of a construct file.
    pub(crate) fn show_note(&mut self, file: &PaneFile) -> Result<(), ClientError> {
        let words = [&file.title, &file.text].map(|w| w.clone().unwrap_or_default());
        let size = file.size.unwrap_or_else(|| self.seat_size());
        let at = self.place(file.at, size, true).unwrap_or_default();
        let mut pane = self.note_pane(words, size, (at, self.yaw_at(Some(file), at)));
        pane.placed = file.placed;
        let nodes = self.fitted(|s| s.pane_nodes(&pane))?;
        self.rt.conn.apply(nodes)?;
        self.panes.push(pane);
        self.show_new_pane(Some(file))
    }

    fn note_pane(
        &self,
        [title, text]: [String; 2],
        size: [f64; 2],
        (at, yaw): ([f64; 2], f64),
    ) -> Pane {
        let name = self.label(&handle(&title));
        Pane {
            source: format!("construct-words-{name}"),
            name,
            content: crate::Content::Note { title, text },
            at,
            yaw,
            size,
            taken: false,
            attached: true,
            placed: false,
        }
    }

    /// The words of the notes in the size of their pane and the colours of
    /// the glass of now: of the pane `only`, else of all.
    pub(crate) fn note_words(&mut self, only: Option<usize>) -> Result<Vec<Command>, ClientError> {
        self.fitted(|s| {
            let look = s.styled();
            let fill = PropsUpdate {
                color: Some(look.glass.opaque().strong),
                ..PropsUpdate::default()
            };
            let mut commands = Vec::new();
            for (i, pane) in s.panes.iter().enumerate() {
                let crate::Content::Note { title, text } = &pane.content else {
                    continue;
                };
                let Some(card) = pane.texture().filter(|_| only.is_none_or(|k| k == i)) else {
                    continue;
                };
                commands.push(update(&card, fill.clone()));
                for line in lines(&look, pane.size, [title, text]) {
                    let id = format!("{}-{}", pane.source, line.role);
                    commands.push(update(&id, of_line(&look, pane.size, &line)));
                }
            }
            commands
        })
    }
}
