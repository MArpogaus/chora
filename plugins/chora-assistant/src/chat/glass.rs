//! The glass chat of the construct HUD (spec, section 5): the column at
//! the right with the header of the helper, the transcript, the room of
//! the field and the key line. The person's messages stand at the right in
//! accent bubbles, the helper's under its name, its tool steps in `data`
//! with a check or an arc. Stop and Close are no buttons: the key line
//! names their keys, and a click on its words does the same.
#![allow(
    clippy::many_single_char_names,
    reason = "x, y, w, h of shapes, as SVG names them"
)]

use chora_draw::{
    text::wrap,
    theme::{Picture, Theme},
};
use chora_kit::{
    chat::{Line as Said, Measure, Role},
    glass::{CAPSULE, Material, PANEL_RADIUS, Type, caps},
    words::{self, Language, Word, say},
};
use chora_scene::{Command, InputMode, NodeKind, PropsUpdate};

use super::{
    Frame, Mode, Session,
    place::Place,
    view::{
        CHAT, CLOSE, HEADER_LINES, HINT, NEWER, OLDER, PICK, STOP, VIEW, capped, create, image,
        newest,
    },
};
use crate::glass::{Line, keycaps, paint, rect, shadow, surface};

/// A node of the key line that takes a click: its id, rect and words.
type Hit = (&'static str, [i32; 4], String);

/// The rect of the tint of the column over the blur.
const CHAT_GLASS: &str = "hud-chat-glass";

/// The shadow and the hairline of the column.
pub const SHADOW: &str = "hud-chat-shadow";
/// The height of the header, of the field with its margin and of the key
/// line; the padding at the sides.
const HEADER: f64 = 56.0;
const FIELD: f64 = 48.0;
const KEY_LINE: f64 = CAPSULE;
const PAD: f64 = 16.0;
/// The widest bubble of the person, and its padding.
const BUBBLE: f64 = 300.0;
const BUBBLE_PAD: [f64; 2] = [16.0, 8.0];
/// The gap between messages, and between a message and its steps.
const GAP: f64 = 16.0;
const STEP_GAP: f64 = 4.0;
/// A line of a message, the step of the wheel.
const LINE: f64 = 24.0;
/// The line of the words that there are more messages.
const WORDS: f64 = 24.0;

/// A message of the transcript: its role, its name and its text.
struct Message {
    role: Role,
    label: Option<String>,
    text: String,
}

/// The messages of the lines of the transcript, each line of a step on its
/// own.
fn messages(lines: Vec<Said>) -> Vec<Message> {
    let mut out: Vec<Message> = Vec::new();
    for line in lines {
        let continues = line.label.is_none()
            && matches!(line.role, Role::User | Role::Agent)
            && out.last().is_some_and(|m| m.role == line.role);
        match out.last_mut() {
            Some(last) if continues => {
                last.text.push('\n');
                last.text += &line.text;
            }
            _ => out.push(Message {
                role: line.role,
                label: line.label,
                text: line.text,
            }),
        }
    }
    out
}

/// A message laid out: its height, the gap above it and its SVG at a top,
/// with the lines that show between two heights.
struct Laid {
    height: f64,
    gap: f64,
    draw: Box<dyn Fn(f64, Seen) -> String>,
}

/// The part of the column where the transcript shows.
#[derive(Clone, Copy)]
struct Seen {
    top: f64,
    bottom: f64,
}

impl Seen {
    /// Whether a part of a message from `y` on shows.
    fn shows(self, y: f64, height: f64) -> bool {
        y + height > self.top && y < self.bottom
    }

    /// Whether a line of text from `y` on shows whole; one that is cut does
    /// not show.
    fn holds(self, y: f64, height: f64) -> bool {
        y >= self.top && y + height <= self.bottom
    }
}

/// The parts of the view that a frame and the session give.
struct Column<'a> {
    theme: &'a Theme,
    m: Material,
    w: f64,
    h: f64,
    /// The bottom of a card in the view, in its coordinates.
    under: Option<f64>,
}

impl Column<'_> {
    fn wrapped(&self, text: &str, role: Type, max: f64) -> Vec<String> {
        let measure = |line: &str| Line::new(line, role, self.m.text).width(self.theme);
        wrap(text, max, measure)
    }

    fn bubble(&self, text: &str) -> Laid {
        let lines = self.wrapped(text, Type::Text, BUBBLE - 2.0 * BUBBLE_PAD[0]);
        let ink = (lines.iter())
            .map(|l| Line::new(l, Type::Text, self.m.text).width(self.theme))
            .fold(0.0, f64::max);
        let bw = (ink + 2.0 * BUBBLE_PAD[0]).ceil();
        let bh = 24.0 * count(lines.len()) + 2.0 * BUBBLE_PAD[1];
        let (m, w) = (self.m, self.w);
        Laid {
            height: bh,
            gap: GAP,
            draw: Box::new(move |top, seen| {
                let x = w - PAD - bw;
                let mut svg = corners([x, top, bw, bh], [20.0, 20.0, 6.0, 20.0], m.bubble);
                for (k, line) in lines.iter().enumerate() {
                    let y = top + BUBBLE_PAD[1] + 24.0 * count(k);
                    if !seen.holds(y, 24.0) {
                        continue;
                    }
                    svg += &Line::new(line, Type::Text, m.text).at([x + BUBBLE_PAD[0], y], false);
                }
                svg
            }),
        }
    }

    fn helper(&self, label: Option<&str>, text: &str, role: Role) -> Laid {
        let lines = self.wrapped(text, Type::Text, self.w - 2.0 * PAD);
        let head = if label.is_some() { 20.0 } else { 0.0 };
        let height = head + 24.0 * count(lines.len());
        let (m, label) = (self.m, label.map(str::to_owned));
        let weight = if role == Role::Question { 500 } else { 400 };
        Laid {
            height,
            gap: GAP,
            draw: Box::new(move |top, seen| {
                let named = label.as_deref().filter(|_| seen.holds(top, head));
                let mut svg = named.map_or_else(String::new, |name| {
                    Line::new(name, Type::Label, m.muted).at([PAD, top], false)
                });
                for (k, line) in lines.iter().enumerate() {
                    let y = top + head + 24.0 * count(k);
                    if !seen.holds(y, 24.0) {
                        continue;
                    }
                    let text = Line::new(line, Type::Text, m.text).weight(weight);
                    svg += &text.at([PAD, y], false);
                }
                svg
            }),
        }
    }

    fn step(&self, text: &str, running: bool) -> Laid {
        let line = self
            .wrapped(text, Type::Data, self.w - 2.0 * PAD - 20.0)
            .into_iter()
            .next()
            .unwrap_or_default();
        let m = self.m;
        Laid {
            height: 20.0,
            gap: STEP_GAP,
            draw: Box::new(move |top, seen| {
                if !seen.holds(top, 20.0) {
                    return String::new();
                }
                let (x, y) = (PAD, top + 4.0);
                let icon = if running {
                    format!(
                        r#"<circle cx="{}" cy="{}" r="4.2" fill="none" stroke-width="1.6" stroke-dasharray="7 20" stroke-linecap="round" {}/>"#,
                        x + 6.0,
                        y + 6.0,
                        paint("stroke", m.accent)
                    )
                } else {
                    format!(
                        r#"<path d="M{} {}l2.3 2.3 4.7-5" fill="none" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" {}/>"#,
                        x + 2.5,
                        y + 6.2,
                        paint("stroke", m.muted)
                    )
                };
                icon + &Line::new(&line, Type::Data, m.muted).at([PAD + 20.0, top], false)
            }),
        }
    }

    fn note(&self, text: &str) -> Laid {
        let lines = self.wrapped(text, Type::Small, self.w - 2.0 * PAD);
        let height = 20.0 * count(lines.len());
        let m = self.m;
        Laid {
            height,
            gap: GAP,
            draw: Box::new(move |top, seen| {
                let mut svg = String::new();
                for (k, line) in lines.iter().enumerate() {
                    let y = top + 20.0 * count(k);
                    if !seen.holds(y, 20.0) {
                        continue;
                    }
                    svg += &Line::new(line, Type::Small, m.muted).at([PAD, y], false);
                }
                svg
            }),
        }
    }

    /// The top and the bottom of the transcript.
    fn room(&self) -> [f64; 2] {
        let top = self.under.map_or(HEADER + 1.0 + 8.0, |bottom| bottom + GAP);
        [top, self.h - KEY_LINE - FIELD - 8.0 - GAP]
    }

    /// The transcript in its room: from the top while it fits, else its end,
    /// and the wheel moves it by lines. Words at the right say that there are
    /// older messages above and newer ones below.
    fn transcript(
        &self,
        laid: &[Laid],
        (place, language): (&mut Place, Language),
        hint: bool,
    ) -> String {
        let [top, bottom] = self.room();
        let bottom = if hint { bottom - 28.0 } else { bottom };
        let total = height_of(laid);
        let mut lines = vec![(); lines_of(total, f64::ceil)];
        let fits = total <= bottom - top;
        let room = if fits {
            lines.len()
        } else {
            lines_of(bottom - top - 2.0 * WORDS, f64::floor).max(1)
        };
        place.cut(&mut lines, room, |()| false);
        place.drawn(room.min(lines.len()));
        if fits {
            return strip(laid, top, (Seen { top, bottom }, self.w));
        }
        let [older, newer] = place.hides();
        let words = self.words([older, newer], [top, bottom - WORDS], language);
        let seen = Seen {
            top: top + WORDS,
            bottom: if newer { bottom - WORDS } else { bottom },
        };
        let shown = (count(lines.len()) * LINE).min(total);
        words + &strip(laid, (seen.bottom - shown).min(seen.top), (seen, self.w))
    }

    /// The nodes that take the clicks on those words.
    fn turns(&self, hidden: [bool; 2], language: Language, hint: bool) -> Vec<Hit> {
        let [top, bottom] = self.room();
        let bottom = if hint { bottom - 28.0 } else { bottom };
        let words = [
            (OLDER, Word::OlderMessages, top),
            (NEWER, Word::NewerMessages, bottom - WORDS),
        ];
        let shown = words.into_iter().zip(hidden).filter(|(_, hidden)| *hidden);
        shown
            .map(|((id, word, y), _)| {
                let text = word.text(language);
                let width = Line::new(text, Type::Small, self.m.muted).width(self.theme);
                let rect = hit([self.w - PAD - width, y, width]);
                (id, rect, text.to_owned())
            })
            .collect()
    }

    /// The words that messages are hidden above and below, at the tops `at`.
    fn words(&self, [older, newer]: [bool; 2], at: [f64; 2], language: Language) -> String {
        [
            (older, Word::OlderMessages, at[0]),
            (newer, Word::NewerMessages, at[1]),
        ]
        .into_iter()
        .filter(|(hidden, ..)| *hidden)
        .map(|(_, word, y)| {
            Line::new(word.text(language), Type::Small, self.m.muted).at([self.w - PAD, y], true)
        })
        .collect()
    }
}

/// The height of messages one under the other, without the gap above the
/// first.
fn height_of(laid: &[Laid]) -> f64 {
    let gaps: f64 = laid.iter().skip(1).map(|item| item.gap).sum();
    gaps + laid.iter().map(|item| item.height).sum::<f64>()
}

/// A number of lines, for a height.
#[allow(clippy::cast_precision_loss, reason = "the lines of a chat")]
fn count(lines: usize) -> f64 {
    lines as f64
}

/// The lines of the transcript in a height, rounded by `round`.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the height of a transcript, never below 0"
)]
fn lines_of(height: f64, round: fn(f64) -> f64) -> usize {
    round(height.max(0.0) / LINE) as usize
}

/// The messages under each other from `y` on, as far as they show in a
/// column of width `w`.
fn strip(laid: &[Laid], mut y: f64, (seen, w): (Seen, f64)) -> String {
    let mut svg = String::new();
    for (k, item) in laid.iter().enumerate() {
        if k > 0 {
            y += item.gap;
        }
        if seen.shows(y, item.height) {
            svg += &(item.draw)(y, seen);
        }
        y += item.height;
    }
    let Seen { top, bottom } = seen;
    let high = bottom - top;
    format!(
        r#"<defs><clipPath id="room"><rect y="{top}" width="{w}" height="{high}"/></clipPath></defs><g clip-path="url(#room)">{svg}</g>"#
    )
}

/// A rounded rect with its own corners: top left, top right, bottom right,
/// bottom left.
fn corners([x, y, w, h]: [f64; 4], [a, b, c, d]: [f64; 4], fill: [f64; 4]) -> String {
    format!(
        r#"<path d="M{} {y}H{}A{b} {b} 0 0 1 {} {}V{}A{c} {c} 0 0 1 {} {}H{}A{d} {d} 0 0 1 {x} {}V{}A{a} {a} 0 0 1 {} {y}Z" {}/>"#,
        x + a,
        x + w - b,
        x + w,
        y + b,
        y + h - c,
        x + w - c,
        y + h,
        x + d,
        y + h - d,
        y + a,
        x + a,
        paint("fill", fill)
    )
}

/// The keys and the words of the key line, left and right, and the node
/// that a click on each takes; no keys while the field has no `keyboard`,
/// as they go to the look or a window then.
fn key_line(
    language: Language,
    keyboard: bool,
) -> [(Vec<String>, String, Option<&'static str>); 3] {
    let caps = |key| if keyboard { caps(key) } else { Vec::new() };
    [
        (caps("Return"), Word::Send.text(language).to_owned(), None),
        (
            caps("Ctrl+period"),
            Word::Stop.text(language).to_owned(),
            Some(STOP),
        ),
        (
            caps("Escape"),
            Word::Close.text(language).to_owned(),
            Some(CLOSE),
        ),
    ]
}

impl Session {
    /// The state word and the line of the helper of the header:
    /// `WORKING` and `Atlas · Tidy notes · 1 of 2`.
    fn glass_head(&self, language: Language) -> (String, String) {
        if !matches!(self.mode, Mode::Chat(_)) || self.offline {
            return (String::new(), self.header(language));
        }
        let word = words::state(self.state_said()).map_or_else(
            || self.state_said().to_owned(),
            |w| w.text(language).to_owned(),
        );
        let mut parts = vec![self.label()];
        if !self.status.task.is_empty() {
            parts.push(self.status.task.clone());
        }
        if let Some((step, steps)) = self.status.steps {
            let (step, steps) = (step.to_string(), steps.to_string());
            parts.push(say(
                language,
                Word::Step,
                &[("step", &step), ("steps", &steps)],
            ));
        }
        (word, parts.join(" · "))
    }

    /// The commands of a glass view, from nothing.
    pub(super) fn glass_commands(
        &mut self,
        theme: &mut Theme,
        frame: &Frame,
        language: Language,
    ) -> Vec<Command> {
        let [x, y, w, h] = frame.rect();
        let m = Material::of(frame.dark);
        let size = [f64::from(w), f64::from(h)];
        let hint = self.hint(language);
        let entries = self.entries(language);
        let (picture, hits, shown) = self.glass_picture(theme, frame, (language, hint.is_some()));
        let mut commands = vec![
            Command::Create {
                id: VIEW.into(),
                kind: NodeKind::Group,
                parent: format!("screen:{}", frame.output),
                props: PropsUpdate::at([x, y]),
            },
            create(
                SHADOW,
                VIEW,
                image(
                    shadow(theme, size, PANEL_RADIUS, &m, false),
                    [-crate::glass::REACH, -crate::glass::REACH],
                    "",
                    InputMode::Pass,
                ),
            ),
        ];
        commands.extend(crate::glass::backdrop(
            (CHAT_GLASS, VIEW),
            [0.0, 0.0, size[0], size[1]],
            (PANEL_RADIUS, true),
            (&m, true),
        ));
        let path = theme.render(&picture);
        commands.push(create(
            CHAT,
            VIEW,
            image(path, [0, 0], &shown, InputMode::Accept),
        ));
        commands.extend(hint.map(|hint| hint_node(theme, &hint, size, &m)));
        commands.extend(click_nodes(theme, hits, &entries, w));
        commands
    }

    /// The picture of the column, the nodes of the key line that take a
    /// click, and the words that it shows.
    fn glass_picture(
        &mut self,
        theme: &Theme,
        frame: &Frame,
        (language, hint): (Language, bool),
    ) -> (Picture, Vec<Hit>, String) {
        let [_, y, w, h] = frame.rect();
        let column = Column {
            theme,
            m: Material::of(frame.dark),
            w: f64::from(w),
            h: f64::from(h),
            under: frame.card.map(|[_, cy, _, ch]| f64::from(cy + ch - y)),
        };
        let wide = |_: char| 0.0_f32;
        let measure = Measure {
            max: 1.0e9,
            font: 1,
            width: &wide,
        };
        let said = messages(self.lines(language, &measure));
        let running = self.status.state == "working";
        let last_step = said.iter().rposition(|m| m.role == Role::Tool);
        let laid: Vec<Laid> = (said.iter().enumerate())
            .map(|(k, m)| match m.role {
                Role::User => column.bubble(&m.text),
                Role::Tool | Role::Plan => column.step(&m.text, running && Some(k) == last_step),
                Role::Notice => column.note(&m.text),
                Role::Agent | Role::Question => column.helper(m.label.as_deref(), &m.text, m.role),
            })
            .collect();
        let mut body = surface([column.w, column.h], PANEL_RADIUS, &column.m, true);
        let (header, ring, who) = self.glass_header(&column, frame, language);
        body += &header;
        body += &column.transcript(&laid, (&mut self.place, language), hint);
        let [room_top, _] = column.room();
        for (n, entry) in (0..).zip(&self.entries(language)) {
            let top = room_top + 40.0 * f64::from(n);
            body += &Line::new(entry, Type::Text, column.m.text).at([PAD, top + 8.0], false);
        }
        let (keys, mut hits) = glass_keys(&column, language, self.keyboard);
        hits.extend(column.turns(self.place.hides(), language, hint));
        body += &keys;
        let mut picture = Picture::new(w, h).svg(body);
        if let Some((sheet, id)) = ring {
            #[allow(clippy::cast_possible_truncation, reason = "a few pixels")]
            let top = ((HEADER - 24.0) / 2.0) as i32;
            picture = picture.element(sheet, id, [16, top, 24, 24]);
        }
        let (word, _) = self.glass_head(language);
        let said = said.into_iter().map(|m| m.text);
        let shown = newest(
            std::iter::once(word)
                .chain(who)
                .filter(|part| !part.is_empty())
                .collect(),
            said.filter(|part| !part.is_empty()).collect(),
        );
        (picture, hits, shown)
    }

    fn glass_header(
        &self,
        column: &Column<'_>,
        frame: &Frame,
        language: Language,
    ) -> (
        String,
        Option<(chora_draw::theme::Sheet, &'static str)>,
        Vec<String>,
    ) {
        let m = &column.m;
        let (word, who) = self.glass_head(language);
        let mut svg = String::new();
        let mut text_x = PAD;
        let ring = frame.ring.filter(|_| !word.is_empty()).map(|sheet| {
            let state = crate::assistant::context_state(&self.status.state);
            let id = if column.theme.size(sheet, state).is_some() {
                state
            } else {
                "idle"
            };
            (sheet, id)
        });
        if ring.is_some() {
            text_x += 24.0 + 8.0;
        }
        let width = |line: &str| Line::new(line, Type::Small, m.muted).width(column.theme);
        let mut shown = Vec::new();
        if word.is_empty() {
            let room = column.w - PAD - text_x;
            let lines = who_lines(column.theme, &who, room);
            let top =
                (HEADER - WHO_LINE * f64::from(u32::try_from(lines.len()).unwrap_or(1))) / 2.0;
            for (n, line) in (0_u32..).zip(&lines) {
                let at = [text_x, top + WHO_LINE * f64::from(n)];
                svg += &Line::new(line, Type::Small, m.muted).at(at, false);
                let high = at[1] >= 0.0 && at[1] + WHO_LINE <= HEADER;
                shown.push(super::view::as_shown(line, room, high, width));
            }
        } else {
            let label = Line::new(&word, Type::Label, m.text);
            svg += &label.at([text_x, (HEADER - 16.0) / 2.0], false);
            let room = column.w - PAD - (text_x + label.width(column.theme) + PAD);
            let line = capped(&who, room, 1, width).concat();
            svg += &Line::new(&line, Type::Small, m.muted)
                .at([column.w - PAD, (HEADER - WHO_LINE) / 2.0], true);
            shown.push(super::view::as_shown(&line, room, true, width));
        }
        svg += &rect([8.0, HEADER, column.w - 16.0, 1.0], 0.0, m.separator);
        (svg, ring, shown)
    }
}

/// The height of a line of the header in the small type.
const WHO_LINE: f64 = 20.0;

/// The lines of the header without a state word: it wraps at its words
/// in `room` into [`HEADER_LINES`].
fn who_lines(theme: &Theme, who: &str, room: f64) -> Vec<String> {
    capped(who, room, HEADER_LINES, |line| {
        Line::new(line, Type::Small, Material::of(false).muted).width(theme)
    })
}

/// The key line at the bottom of the column, and the nodes that take a
/// click on its words: id, rect and words. A word that neither a key nor a
/// click does is left out.
fn glass_keys(column: &Column<'_>, language: Language, keyboard: bool) -> (String, Vec<Hit>) {
    let m = &column.m;
    let top = column.h - KEY_LINE + 4.0;
    let mut svg = String::new();
    let mut hits = Vec::new();
    let line = key_line(language, keyboard);
    let mut x = PAD;
    let gap = if keyboard { 6.0 } else { 0.0 };
    let place = |keys: &[String], word: &str, at: f64, svg: &mut String| -> f64 {
        let (caps_svg, caps_w) = keycaps(column.theme, keys, [at, top], m);
        *svg += &caps_svg;
        let label = Line::new(word, Type::Small, m.muted);
        *svg += &label.at([at + caps_w + gap, top + 2.0], false);
        caps_w + gap + label.width(column.theme)
    };
    for (keys, word, id) in line[..2]
        .iter()
        .filter(|(_, _, id)| keyboard || id.is_some())
    {
        let width = place(keys, word, x, &mut svg);
        if let Some(id) = id {
            hits.push((*id, hit([x, top, width]), word.clone()));
        }
        x += width + 16.0;
    }
    let (keys, word, id) = &line[2];
    let right_w = {
        let caps_w = crate::glass::keycaps_width(column.theme, keys, m);
        caps_w + gap + Line::new(word, Type::Small, m.muted).width(column.theme)
    };
    let right = column.w - PAD - right_w.ceil();
    place(keys, word, right, &mut svg);
    if let Some(id) = id {
        hits.push((*id, hit([right, top, right_w]), word.clone()));
    }
    (svg, hits)
}

/// The node of the line that typing does not answer, above the field.
fn hint_node(theme: &mut Theme, hint: &str, size: [f64; 2], m: &Material) -> Command {
    let line = Line::new(hint, Type::Small, m.muted);
    #[allow(clippy::cast_possible_truncation, reason = "a line of a chat")]
    let width = (size[0] - 2.0 * PAD) as i32;
    let picture = Picture::new(width, 20).svg(line.at([0.0, 0.0], false));
    #[allow(clippy::cast_possible_truncation, reason = "a line of a chat")]
    let top = (size[1] - KEY_LINE - FIELD - 8.0 - 28.0) as i32;
    let path = theme.render(&picture);
    create(HINT, VIEW, image(path, [16, top], hint, InputMode::Pass))
}

/// The clear nodes that take the clicks of the key line and of the entries
/// of the list.
fn click_nodes(theme: &mut Theme, hits: Vec<Hit>, entries: &[String], w: i32) -> Vec<Command> {
    let mut commands = Vec::new();
    for (id, [hx, hy, hw, hh], label) in hits {
        let blank = theme.render(&Picture::new(hw, hh));
        commands.push(create(
            id,
            VIEW,
            image(blank, [hx, hy], &label, InputMode::Accept),
        ));
    }
    #[allow(clippy::cast_possible_truncation, reason = "a row of a chat")]
    let room_top = (HEADER + 9.0) as i32;
    for (n, entry) in (0..).zip(entries) {
        let blank = theme.render(&Picture::new(w - 32, 40));
        let id = format!("{PICK}{}", n + 1);
        let at = [16, room_top + 40 * n];
        commands.push(create(
            &id,
            VIEW,
            image(blank, at, entry, InputMode::Accept),
        ));
    }
    commands
}

/// The rect of a hit area of the key line around content at `x`, `top`,
/// `width`.
#[allow(clippy::cast_possible_truncation, reason = "a few hundred pixels")]
fn hit([x, top, width]: [f64; 3]) -> [i32; 4] {
    [
        (x - 4.0).floor() as i32,
        (top - 4.0).floor() as i32,
        (width + 8.0).ceil() as i32,
        32,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lines_of_a_message_join_and_each_step_stands_alone() {
        let line = |role, label: Option<&str>, text: &str| Said {
            role,
            label: label.map(str::to_owned),
            text: text.into(),
        };
        let joined = messages(vec![
            line(Role::User, Some("You"), "Please tidy"),
            line(Role::User, None, "the notes"),
            line(Role::Agent, Some("Atlas"), "I read notes.txt."),
            line(Role::Tool, None, "Read notes.txt"),
            line(Role::Tool, None, "Sort 14 items"),
        ]);
        let texts: Vec<&str> = joined.iter().map(|m| m.text.as_str()).collect();
        assert_eq!(
            texts,
            [
                "Please tidy\nthe notes",
                "I read notes.txt.",
                "Read notes.txt",
                "Sort 14 items"
            ]
        );
    }

    #[test]
    fn the_key_line_names_return_ctrl_period_and_esc() {
        let line = key_line(Language::En, true);
        assert_eq!(line[0].0, ["Enter"]);
        assert_eq!(line[1].0, ["Ctrl", "."]);
        assert_eq!(line[2].0, ["Esc"]);
        assert_eq!((line[1].2, line[2].2), (Some(STOP), Some(CLOSE)));
    }

    /// A click beside the chat gives the keys to the look: `Esc Close`
    /// stood there, and Escape closed nothing.
    #[test]
    fn the_key_line_names_no_key_that_the_field_does_not_get() {
        let line = key_line(Language::En, false);
        assert!(line.iter().all(|(keys, ..)| keys.is_empty()), "{line:?}");
        assert_eq!((line[1].2, line[2].2), (Some(STOP), Some(CLOSE)));
    }

    #[test]
    fn the_glass_header_says_no_helper_and_a_waiting_question_whole_in_its_lines() {
        let (theme, _, cache) = crate::tests::loaded("glass-no-helper");
        for area in [[0, 0, 1280, 770], [0, 0, 1024, 738]] {
            let frame = Frame {
                output: "HEADLESS-1".into(),
                size: [area[2], area[3] + 30],
                area,
                look: chora_kit::hud::Chat {
                    style: chora_kit::hud::ChatStyle::Glass,
                    anchor: Some(chora_kit::hud::Anchor::Right),
                    width: Some(480),
                    margin: 32,
                    ..chora_kit::hud::Chat::default()
                },
                slot: None,
                clear: Vec::new(),
                tip: None,
                field: 36,
                ring: None,
                dark: false,
                scale: 1,
                percent: 100,
                card: None,
                lift: 0,
            };
            let room = f64::from(frame.rect()[2]) - 2.0 * PAD;
            for (language, card) in [Language::En, Language::De]
                .into_iter()
                .flat_map(|language| {
                    [
                        (language, None),
                        (language, Some(crate::chat::Where::Figure)),
                    ]
                })
            {
                let mut session = Session::new();
                session.mode = Mode::List(Vec::new(), None);
                session.card = card;
                let whole = session.header(language);
                let (_, _, shown) = session.glass_picture(&theme, &frame, (language, false));
                let lines: Vec<&str> = shown.lines().collect();
                assert_eq!(lines.join(" "), whole);
                assert!(f64::from(u32::try_from(lines.len()).unwrap_or(0)) * 20.0 <= HEADER);
                for line in lines {
                    let width =
                        Line::new(line, Type::Small, Material::of(false).muted).width(&theme);
                    assert!(width <= room, "{line} is {width} wide in {room}");
                }
            }
        }
        let _ = std::fs::remove_dir_all(cache);
    }

    /// The words of a transcript in a room of ten lines, after steps of the
    /// wheel.
    fn shows(place: &mut Place, texts: &[String], steps: &[i32]) -> String {
        let (theme, _, cache) = crate::tests::loaded("glass-room");
        let column = Column {
            theme: &theme,
            m: Material::of(false),
            w: 480.0,
            h: HEADER + 25.0 + 10.0 * LINE + KEY_LINE + FIELD + 8.0,
            under: None,
        };
        let laid: Vec<Laid> = (texts.iter())
            .map(|text| column.helper(None, text, Role::Agent))
            .collect();
        let mut svg = column.transcript(&laid, (place, Language::En), false);
        for step in steps {
            place.go(*step);
            svg = column.transcript(&laid, (place, Language::En), false);
        }
        let _ = std::fs::remove_dir_all(cache);
        svg
    }

    fn numbered(lines: usize) -> String {
        let lines: Vec<String> = (1..=lines).map(|n| format!("line-{n}.")).collect();
        lines.join("\n")
    }

    /// An answer taller than the room showed nothing at all: it shows its
    /// end, and the wheel goes to its start and back.
    #[test]
    fn a_long_answer_shows_its_end_and_the_wheel_goes_to_its_start() {
        let texts = [numbered(40)];
        let mut place = Place::default();
        let end = shows(&mut place, &texts, &[]);
        assert!(
            end.contains("line-40.") && !end.contains("line-9."),
            "{end}"
        );
        assert!(end.contains("Older messages") && !end.contains("Newer messages"));
        let start = shows(&mut place, &texts, &[-1; 20]);
        assert!(start.contains("line-1.") && !start.contains("line-40."));
        assert!(!start.contains("Older messages") && start.contains("Newer messages"));
        let back = shows(&mut place, &texts, &[1; 20]);
        assert_eq!(back, end);
    }

    /// The core refuses a drawing whose words are longer than the meta data
    /// of a node takes: a chat of more than a thousand characters stood
    /// still. The head and the newest messages stay.
    #[test]
    fn the_words_of_a_long_chat_fit_the_meta_data() {
        let head = vec!["LISTENING".to_owned(), "atlas".to_owned()];
        let said = |n: usize| -> Vec<String> { (0..n).map(|k| format!("message {k}")).collect() };
        assert_eq!(newest(head.clone(), said(1)), "LISTENING\natlas\nmessage 0");
        let words = newest(head.clone(), said(500));
        assert!(words.len() <= chora_scene::MAX_META_VALUE && words.len() > 1000);
        assert!(words.starts_with("LISTENING\natlas\n") && words.ends_with("message 499"));
        let one = newest(head, vec!["old".into(), "\u{e4}".repeat(3000)]);
        assert!(!one.contains("old"));
        let kept = &chora_scene::text_meta(one)["text"];
        assert!(kept.contains("\u{e4}") && kept.len() <= chora_scene::MAX_META_VALUE);
    }

    /// The end of the transcript fills its room; without older messages it
    /// stands at the top and the wheel does nothing.
    #[test]
    fn the_end_of_the_transcript_fills_the_room() {
        let texts = [numbered(20), "last".into()];
        let shown = shows(&mut Place::default(), &texts, &[]);
        assert!(shown.contains("line-20.") && shown.contains("last"));
        assert!(!shown.contains("line-9.") && shown.contains("Older messages"));
        let short = shows(&mut Place::default(), &[numbered(4), "last".into()], &[-3]);
        assert!(short.contains("line-1.") && !short.contains("messages"));
    }

    fn glass_frame(area: [i32; 4], width: u32) -> Frame {
        Frame {
            output: "HEADLESS-1".into(),
            size: [area[2], area[3] + 30],
            area,
            look: chora_kit::hud::Chat {
                style: chora_kit::hud::ChatStyle::Glass,
                anchor: Some(chora_kit::hud::Anchor::Right),
                width: Some(width),
                margin: 32,
                ..chora_kit::hud::Chat::default()
            },
            slot: None,
            clear: Vec::new(),
            tip: None,
            field: 36,
            ring: None,
            dark: false,
            scale: 1,
            percent: 100,
            card: None,
            lift: 0,
        }
    }

    fn small_width(theme: &Theme, line: &str) -> f64 {
        Line::new(line, Type::Small, Material::of(false).muted).width(theme)
    }

    #[test]
    fn the_glass_header_without_a_state_word_keeps_two_lines_at_the_narrowest_width() {
        let (theme, _, cache) = crate::tests::loaded("glass-narrow");
        let areas = [[0, 0, 1280, 770], [0, 0, 1024, 738]];
        let cases = areas.iter().flat_map(|&area| {
            [240, 480].into_iter().flat_map(move |width| {
                [Language::En, Language::De]
                    .into_iter()
                    .flat_map(move |language| {
                        [
                            (area, width, language, false),
                            (area, width, language, true),
                        ]
                    })
            })
        });
        for (area, width, language, offline) in cases {
            let frame = glass_frame(area, width);
            let room = f64::from(frame.rect()[2]) - 2.0 * PAD;
            let mut session = Session::new();
            session.mode = Mode::List(Vec::new(), None);
            session.offline = offline;
            let (_, _, shown) = session.glass_picture(&theme, &frame, (language, false));
            let lines: Vec<&str> = shown.lines().collect();
            let case = format!("{width} {language:?} {offline}");
            assert!(lines.len() <= 2, "{case}: {lines:?}");
            let widest = lines
                .iter()
                .map(|l| small_width(&theme, l))
                .fold(0.0, f64::max);
            assert!(
                widest <= room,
                "{case}: {lines:?} is {widest} wide in {room}"
            );
            let whole = session.header(language);
            let cut = lines.last().is_some_and(|l| l.ends_with('\u{2026}'));
            assert!(lines.join(" ") == whole || cut, "{case}: {lines:?}");
        }
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn a_long_prompt_keeps_the_name_and_ends_the_task_beside_the_glass_state_word() {
        let (theme, _, cache) = crate::tests::loaded("glass-long-prompt");
        let mut prompt = String::from("Read this first.\nThen ");
        while prompt.chars().count() < 1800 {
            prompt.push_str("Please tidy the notes folder and sort every item by its date.\n");
        }
        for area in [[0, 0, 1280, 770], [0, 0, 1024, 738]] {
            for width in [240, 480] {
                let frame = glass_frame(area, width);
                let mut session = Session::new();
                session.mode = Mode::Chat("coder".into());
                session.status.state = "working".into();
                session.status.task = prompt.clone();
                let (word, _) = session.glass_head(Language::En);
                let (_, _, shown) = session.glass_picture(&theme, &frame, (Language::En, false));
                let lines: Vec<&str> = shown.lines().collect();
                let case = format!("{width} {area:?}");
                assert_eq!(lines.len(), 2, "{case}: {lines:?}");
                assert_eq!(lines[0], word, "{case}");
                assert!(lines[1].starts_with("coder · "), "{case}: {}", lines[1]);
                assert!(lines[1].ends_with('\u{2026}'), "{case}: {}", lines[1]);
                let word_w = Line::new(&word, Type::Label, Material::of(false).text).width(&theme);
                let room = f64::from(frame.rect()[2]) - 3.0 * PAD - word_w;
                let wide = small_width(&theme, lines[1]);
                assert!(wide <= room, "{case}: {wide} wide in {room}");
            }
        }
        let _ = std::fs::remove_dir_all(cache);
    }
}
