//! The view of the chat: the panel with the header and the lines, the
//! hint above the field, the buttons and the entries of the list, drawn
//! from the `chat:` values of the folder. Text is at least 14 pixels.

use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
};

use super::{
    Colours, Frame, Mode, Session, colours,
    face::{self, Face},
    rgba,
};
use chora_draw::{
    bubble::Style,
    text::{Font, Text},
    theme::{Picture, Theme},
};
use chora_kit::{
    chat::{Line, Measure, Role},
    hud::{Chat as Look, ChatForm, ChatStyle, IdleStop},
    words::{Language, Word},
};
use chora_scene::{
    Command, InputMode, MAX_META_VALUE, NodeKind, PropsUpdate, Transform, text_meta,
};

/// The group of the view under `screen:OUTPUT`.
pub const VIEW: &str = "hud-chat-view";
/// The panel of the view: header and transcript.
pub const CHAT: &str = "hud-chat";
/// The hint line above the field.
pub const HINT: &str = "hud-chat-hint";
/// The tail of the balloon where it leans out of the box to the figure.
pub const TAIL_NODE: &str = "hud-chat-tail";
/// The row that opens the chat.
pub const ROW: &str = "hud-row-chat";
/// The button that stops the running prompt.
pub const STOP: &str = "hud-chat-stop";
/// The button that closes the chat.
pub const CLOSE: &str = "hud-chat-close";
/// The Send button of the XP form, right of the field.
pub const SEND: &str = "hud-chat-send";
/// The words that there are older messages above; a click shows them.
pub const OLDER: &str = "hud-chat-older";
/// The words that there are newer messages below; a click goes to the end.
pub const NEWER: &str = "hud-chat-newer";
/// The prefix of the entries of the list: `hud-chat-pick-1`, ...
pub const PICK: &str = "hud-chat-pick-";

pub const PAD: i32 = 14;
pub const LINE: i32 = 20;
pub const GAP: i32 = 6;
const BUTTON: [i32; 2] = [88, 28];
/// The height of a row of the list of helpers in the margin of a client:
/// a line of its grid.
const MARGIN_ROW: i32 = 28;
/// The room of the number of a row of the list: the label column of mc.
#[allow(clippy::cast_possible_truncation, reason = "a width of a few pixels")]
const NUMBER_ROOM: i32 = chora_kit::hud::LABEL_COLUMN as i32;
/// How far below the top of a line of the grid the baseline stands.
const MARGIN_BASELINE: i32 = 19;
/// The label of the button that closes the chat, which mc sets at the
/// right end of the head of the chat; Stop stands left of it.
const CLOSE_LABEL: &str = "Esc  Close";
/// The space between Stop and that label.
const STOP_GAP: i32 = 14;
/// Half a line of the grid: the gap between a card and the hint under it.
const HALF_ROW: i32 = MARGIN_ROW / 2;
const INDENT: i32 = 12;

/// The XP form: the rows of the header, the rule under it, the top of the
/// transcript and the sizes of the push buttons and the close box.
const XP_HEAD_Y: i32 = 10;
const XP_RULE_Y: i32 = 58;
const XP_BODY_TOP: i32 = 69;
const XP_STOP: [i32; 2] = [56, 21];
pub const XP_SEND: [i32; 2] = [64, 28];
const XP_CLOSE: i32 = 21;
const XP_GAP: i32 = 8;
const XP_RULE: [u8; 3] = [216, 213, 176];
const XP_GREY: [u8; 3] = [77, 77, 77];
/// The same two in the flat dark palette of the helper.
const XP_RULE_DARK: [u8; 3] = [80, 80, 90];
const XP_GREY_DARK: [u8; 3] = [170, 170, 180];
const XP_HOVER: [u8; 3] = [248, 179, 48];

/// How far below the top of a glass chat a card stands: where it stands
/// under the island, which the chat replaces.
const GLASS_CARD_TOP: i32 = 48;

/// The number of the entry that a press on `node` picks, if it is one.
#[must_use]
pub fn pick_of(node: &str) -> Option<usize> {
    node.strip_prefix(PICK)?.parse().ok()
}

/// Whether a press on `node` that a program made counts for nothing: every
/// button of the chat. Stop, Send, Close, the entries of the list, and the
/// rows that open the chat or a helper.
#[must_use]
pub fn refuses_injected(node: &str) -> bool {
    [STOP, SEND, CLOSE, ROW].contains(&node)
        || pick_of(node).is_some()
        || crate::rows::helper_of(node).is_some()
}

/// The top-left corner of a card inside the view, a gap above the hint of
/// the field (`hint` is the room it takes, 0 for none) and against its
/// right edge.
#[must_use]
pub fn card_origin(frame: &Frame, size: [i32; 2], hint: i32) -> [i32; 2] {
    let [x, y, w, h] = frame.rect();
    if frame.look.style == ChatStyle::Glass {
        return [x + w - size[0], y + GLASS_CARD_TOP];
    }
    let [ax, ay, aw, ah] = frame.area;
    let left = x + w - card_inset(frame) - size[0];
    let top = if in_margin(frame) {
        y + h - field_room(frame) - MARGIN_ROW - HALF_ROW - size[1]
    } else {
        y + h - field_room(frame) - hint - GAP - size[1]
    };
    [
        left.clamp(ax, (ax + aw - size[0]).max(ax)),
        top.clamp(ay, (ay + ah - size[1]).max(ay)),
    ]
}

/// The gap between a card and the edges of a view that is a balloon,
/// whose outline the card leaves whole.
fn card_inset(frame: &Frame) -> i32 {
    if frame.tail().is_some() { PAD } else { 0 }
}

/// The gap between the field and the edges of a view that is a balloon or
/// has round corners.
#[must_use]
pub fn field_inset(frame: &Frame) -> i32 {
    let rounded = frame.look.radius.is_some_and(|r| r > 0);
    if frame.tail().is_some() || rounded {
        PAD
    } else {
        0
    }
}

/// The room at the bottom of the view that the field takes, with its
/// inset and a gap above it.
fn field_room(frame: &Frame) -> i32 {
    let gap = if in_margin(frame) { 0 } else { GAP };
    frame.field + field_inset(frame) + gap
}

/// The widest card inside the view.
#[must_use]
pub fn card_width(frame: &Frame) -> i32 {
    frame.rect()[2] - 2 * card_inset(frame)
}

fn look_id(look: &Look) -> u64 {
    let mut hasher = DefaultHasher::new();
    format!("{look:?}").hash(&mut hasher);
    hasher.finish()
}

/// The style of the panel and of a box in it.
pub fn style_of(look: &Look, colours: Colours) -> Style {
    let radius = match look.style {
        ChatStyle::Plain => look.radius.map_or(0, |r| i32::try_from(r).unwrap_or(0)),
        ChatStyle::Bubble => super::BALLOON_RADIUS,
        ChatStyle::Glass => 14,
    };
    Style {
        fill: colours.fill,
        border: colours.border,
        text: colours.text,
        radius,
        tail: 0,
        ..Style::default()
    }
}

/// A row of the view: its text, font, colour and indent; `read` is text
/// that a person reads, which a look with a face sets in it.
pub struct Row {
    text: String,
    font: Font,
    colour: [u8; 3],
    indent: i32,
    read: bool,
    starts: bool,
}

/// Keeps the newest `keep` rows, so that the transcript scrolls by whole
/// messages: the first row that stays is a speaker's line. A cut through a
/// message goes on to the next message, and the end of a message that
/// fills the view alone is shown under its speaker's line.
fn keep_newest(rows: &mut Vec<Row>, keep: usize) {
    let cut = rows.len().saturating_sub(keep);
    if cut == 0 || keep == 0 || rows[cut].starts {
        rows.drain(..cut);
        return;
    }
    if let Some(next) = rows[cut..].iter().position(|row| row.starts) {
        rows.drain(..cut + next);
        return;
    }
    let Some(speaker) = rows[..cut].iter().rposition(|row| row.starts) else {
        rows.drain(..cut);
        return;
    };
    if keep < 2 {
        rows.drain(..cut);
        return;
    }
    rows.drain(speaker + 1..=cut);
    rows.drain(..speaker);
    let extra = rows.len().saturating_sub(keep);
    rows.drain(1..=extra);
}

fn rows_of(lines: &[Line], colours: Colours, regular_notice: bool) -> Vec<Row> {
    let mut rows = Vec::new();
    for line in lines {
        if let Some(label) = &line.label {
            rows.push(Row {
                text: label.clone(),
                font: Font::Body,
                colour: colours.name,
                indent: 0,
                read: false,
                starts: true,
            });
        }
        let (font, indent) = match line.role {
            Role::Notice if regular_notice => (Font::Body, 0),
            Role::Question | Role::Notice => (Font::BodyBold, 0),
            Role::Tool | Role::Plan => (Font::Body, INDENT),
            Role::User | Role::Agent => (Font::Body, 0),
        };
        rows.push(Row {
            text: line.text.clone(),
            font,
            colour: colours.text,
            indent,
            read: matches!(line.role, Role::User | Role::Agent),
            starts: false,
        });
    }
    rows
}

/// The colours of a button that takes no press: the ink halfway to the
/// fill.
fn dimmed(colours: Colours) -> Colours {
    let half = |ink: u8, fill: u8| {
        u8::try_from(u16::midpoint(u16::from(ink), u16::from(fill))).unwrap_or(ink)
    };
    let mix = |ink: [u8; 3]| {
        [
            half(ink[0], colours.fill[0]),
            half(ink[1], colours.fill[1]),
            half(ink[2], colours.fill[2]),
        ]
    };
    Colours {
        text: mix(colours.text),
        border: mix(colours.border),
        ..colours
    }
}

fn button(theme: &mut Theme, label: &str, colours: Colours) -> String {
    let [w, h] = BUTTON;
    let plain = style_of(&Look::default(), colours);
    let style = Style {
        radius: colours.radius.map_or(4, |r| (r - 2).max(0)),
        fill: colours.well.unwrap_or(plain.fill),
        ..plain
    };
    let picture = Picture::new(w, h)
        .svg(style.shape([w, h], 0))
        .text(Text::new(label, Font::BodyBold, rgba(colours.text), [0, 0, w, h]).centered());
    theme.render(&picture)
}

/// The props of an image at a point, with the words that it shows in its
/// meta `text`.
pub fn image(path: String, at: [i32; 2], meta: &str, input: InputMode) -> PropsUpdate {
    PropsUpdate {
        image: Some(path),
        transform: Some(Transform::translate(
            f64::from(at[0]),
            f64::from(at[1]),
            0.0,
        )),
        opacity: Some(1.0),
        visible: Some(true),
        input: Some(input),
        meta: Some(text_meta(meta)),
        ..PropsUpdate::default()
    }
}

/// A command that creates an image node.
pub fn create(id: &str, parent: &str, props: PropsUpdate) -> Command {
    Command::Create {
        id: id.into(),
        kind: NodeKind::Image,
        parent: parent.into(),
        props,
    }
}

/// The height of a row of the list of helpers.
fn list_row(margin: bool) -> i32 {
    if margin { MARGIN_ROW } else { LINE }
}

/// The width of the bar that marks the item under the pointer.
pub const MARK: [i32; 2] = [2, 20];
/// The gap between that bar and its item.
pub const MARK_GAP: i32 = 12;

/// The id of the mark of an item.
#[must_use]
pub fn mark_id(item: &str) -> String {
    format!("{item}-mark")
}

/// The id of the item that a mark belongs to, for a node of the host that
/// shows a mark while the pointer is over it.
#[must_use]
pub fn marked(node: &str) -> Option<String> {
    let known = [STOP, CLOSE, SEND, crate::card::YES, crate::card::NO];
    (known.contains(&node) || pick_of(node).is_some()).then(|| mark_id(node))
}

/// A bar, hidden, that shows left of an item at `at` while the pointer is
/// over it: the one focus mark of mc.
pub fn bar(id: &str, parent: &str, at: [i32; 2], ink: [u8; 3]) -> Command {
    let props = PropsUpdate {
        transform: Some(Transform::translate(
            f64::from(at[0] - MARK_GAP - MARK[0]),
            f64::from(at[1]),
            0.0,
        )),
        size: Some(MARK.map(f64::from)),
        color: Some(unit(ink)),
        opacity: Some(0.0),
        visible: Some(true),
        input: Some(InputMode::Pass),
        ..PropsUpdate::default()
    };
    Command::Create {
        id: mark_id(id),
        kind: NodeKind::Rect,
        parent: parent.into(),
        props,
    }
}

/// A frame of 2 pixels around a button at `at`, hidden, that shows while
/// the pointer is over the button.
pub fn frame(id: &str, parent: &str, (at, size): ([i32; 2], [i32; 2]), ink: [u8; 3]) -> Command {
    let props = PropsUpdate {
        transform: Some(Transform::translate(
            f64::from(at[0]),
            f64::from(at[1]),
            0.0,
        )),
        size: Some(size.map(f64::from)),
        color: Some([0.0; 4]),
        border: Some(Some(chora_scene::Border {
            width: 2.0,
            color: unit(ink),
        })),
        opacity: Some(0.0),
        visible: Some(true),
        input: Some(InputMode::Pass),
        ..PropsUpdate::default()
    };
    Command::Create {
        id: mark_id(id),
        kind: NodeKind::Rect,
        parent: parent.into(),
        props,
    }
}

/// An opaque colour as the scene takes it.
fn unit([r, g, b]: [u8; 3]) -> [f64; 4] {
    [
        f64::from(r) / 255.0,
        f64::from(g) / 255.0,
        f64::from(b) / 255.0,
        1.0,
    ]
}

/// Shows the mark of `node` where `commands` create it, so that a view or a
/// card drawn again under the pointer keeps its mark.
pub fn keep_mark(commands: &mut [Command], node: &str) {
    let wanted = mark_id(node);
    for command in commands {
        if let Command::Create { id, props, .. } = command
            && *id == wanted
        {
            props.opacity = Some(1.0);
        }
    }
}

/// The command that shows or hides a mark.
#[must_use]
pub fn show_mark(mark: &str, shown: bool) -> Command {
    Command::Update {
        id: mark.into(),
        props: PropsUpdate {
            opacity: Some(if shown { 1.0 } else { 0.0 }),
            ..PropsUpdate::default()
        },
    }
}

/// The buttons of the view, left to right: Close in every view, so that a
/// person who uses only the mouse can always leave; Stop only in a chat. A
/// view in the margin of a client has no Close: the client has it in its
/// head of the chat.
fn buttons(mode: &Mode, column: bool) -> &'static [(&'static str, Word)] {
    match (mode, column) {
        (Mode::Chat(_), false) => &[(STOP, Word::Stop), (CLOSE, Word::Close)],
        (Mode::Chat(_), true) => &[(STOP, Word::Stop)],
        (_, false) => &[(CLOSE, Word::Close)],
        (_, true) => &[],
    }
}

/// The buttons of the view that show: Stop only as `stops` says, which is
/// while something runs or where a grey one stands at rest.
fn shown_buttons(
    buttons: &'static [(&'static str, Word)],
    stops: bool,
) -> impl Iterator<Item = &'static (&'static str, Word)> {
    buttons.iter().filter(move |(id, _)| *id != STOP || stops)
}

/// Whether the view stands in the margin of a client: a plain view in a
/// slot, which has no header of its own, since the client names the helper.
fn in_margin(frame: &Frame) -> bool {
    frame.slot.is_some() && frame.look.style == ChatStyle::Plain
}

/// What a view shows, laid out.
struct Parts {
    rect: [i32; 4],
    face: Option<Face>,
    row_h: i32,
    margin: bool,
    inset: i32,
    header: String,
    hint: Vec<String>,
    rows: Vec<Row>,
    /// The words that rows are hidden above and below, with their widths.
    hidden: [Option<(&'static str, i32)>; 2],
    list: Vec<String>,
    buttons: &'static [(&'static str, Word)],
    running: bool,
    /// Whether Stop shows, at rest a grey one.
    stops: bool,
    top_row: i32,
    body_top: i32,
    field_room: i32,
    xp: Option<XpParts>,
}

/// What the XP form adds to a view: the second line of the header, the
/// height of the field for the Send button, and whether a question waits,
/// which greys Send.
struct XpParts {
    head: String,
    sub: String,
    stop: bool,
    field: i32,
    waits: bool,
    /// The flat dark palette of the shared helper.
    dark: bool,
}

/// The width of a character in the text of the view, a little over what
/// it is, so that a wrapped line is never wider than its room.
fn measured<'a>(theme: &'a Theme, face: Option<&'a Face>) -> impl Fn(char) -> f32 + 'a {
    let cache = std::cell::RefCell::new(std::collections::HashMap::new());
    move |c| {
        *cache.borrow_mut().entry(c).or_insert_with(|| {
            let width = face.map_or_else(|| face::sans_advance(theme, c), |f| f.advance(theme, c));
            width * 1.02
        })
    }
}

/// How many of `rows` rows from `start` on the output end above the card
/// at `card_top`, with a gap: the newest stay.
fn rows_above(card_top: Option<i32>, start: i32, (rows, row_h): (usize, i32), gap: i32) -> usize {
    let Some(top) = card_top else {
        return rows;
    };
    let fit = (top - gap - start).max(0) / row_h;
    rows.min(usize::try_from(fit).unwrap_or(0))
}

/// The top of a hint of `lines` lines above the field in a view `h` high: a
/// gap above the room that the field takes.
fn hint_top(h: i32, field_room: i32, lines: i32, (row, gap): (i32, i32)) -> i32 {
    h - field_room - lines * row - gap
}

/// The room that a hint takes above the field, with its gap.
fn hint_room(hint: &[String], (row, gap): (i32, i32)) -> i32 {
    if hint.is_empty() {
        return 0;
    }
    i32::try_from(hint.len()).unwrap_or(1) * row + gap
}

/// Where Stop stands in the margin column: on the head line of the chat,
/// which is the line above the box of the view, left of `Esc  Close`,
/// which is `close` wide and ends at the edge of the column `w` wide.
fn stop_at(w: i32, close: i32, width: i32) -> [i32; 2] {
    [w - close - STOP_GAP - width, -MARGIN_ROW]
}

/// The height of a line of a hint and the gap above it: a line of the grid
/// and no gap in the margin column.
fn hint_lines_of(margin: bool) -> (i32, i32) {
    if margin { (MARGIN_ROW, 0) } else { (LINE, GAP) }
}

/// The lines of a hint: it wraps at its words and is never cut.
fn hint_lines(theme: &Theme, hint: &str, width: i32) -> Vec<String> {
    chora_draw::text::wrap(hint, f64::from(width), |line| {
        theme.text_width(line, Font::Body)
    })
}

/// The rectangle of the view: a balloon of the figure as high as its
/// content, up to its most, its bottom at the tail; any other view as it
/// is.
fn fitted(frame: &Frame, [x, y, w, h]: [i32; 4], content: i32) -> [i32; 4] {
    if frame.tail().is_none() {
        return [x, y, w, h];
    }
    let high = content.min(h);
    [x, y + h - high, w, high]
}

/// The rows of the transcript that stay above a question card.
pub(super) const CARD_ROWS: i32 = 3;

/// The top of the row of buttons and the top of the transcript, under a
/// header that always has the room of [`HEADER_LINES`], so that neither
/// moves when the header changes. The buttons stand at the end of its first
/// line, in a narrow chat ([`beside_buttons`]) in a row under it.
pub(super) fn tops(margin: bool, xp: bool, width: i32) -> (i32, i32) {
    let under = PAD + LINE * i32::try_from(HEADER_LINES).unwrap_or(2) + GAP;
    match (margin, xp) {
        (true, _) => (0, 0),
        (false, true) => (XP_HEAD_Y, XP_BODY_TOP),
        (false, false) if beside_buttons(width, 2) >= HEADER_ROOM => {
            (PAD + (LINE - BUTTON[1]) / 2, under)
        }
        (false, false) => (under, under + BUTTON[1] + GAP),
    }
}

/// The least width of a header that has its buttons beside it.
const HEADER_ROOM: i32 = 140;

/// The width that `buttons` leave the header in their line.
fn beside_buttons(width: i32, buttons: i32) -> i32 {
    width - 2 * PAD - buttons * (BUTTON[0] + GAP)
}

/// The width of the header of a chat: the whole one, or what the buttons in
/// its line leave.
fn header_room(top_row: i32, width: i32, buttons: usize) -> i32 {
    if top_row > PAD {
        return width - 2 * PAD;
    }
    beside_buttons(width, i32::try_from(buttons).unwrap_or(2))
}

/// The most lines that the header of a chat takes in any look.
pub(super) const HEADER_LINES: usize = 2;

/// The lines of a header: it wraps at its words into [`HEADER_LINES`].
fn header_lines(theme: &Theme, header: &str, width: i32) -> String {
    capped(header, f64::from(width), HEADER_LINES, |line| {
        theme.text_width(line, Font::BodyBold)
    })
    .join("\n")
}

/// Text in at most `most` lines of `room`: it wraps at its words, its
/// line breaks count as spaces, and when it is longer the last line ends
/// in an ellipsis where the room ends. It lays out no more than the
/// line after the last one shown.
pub(super) fn capped(
    text: &str,
    room: f64,
    most: usize,
    width: impl Fn(&str) -> f64,
) -> Vec<String> {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let most = most.max(1);
    let mut lines = chora_draw::text::wrap_most(&flat, room, most + 1, &width);
    if lines.len() > most {
        let rest = lines.split_off(most - 1);
        lines.push(as_shown(&rest[..2].join(" "), room, true, &width));
    }
    lines
}

/// A line as the meta of its node names it: whole when it fits its room
/// and `high`, its band, lies inside its area; else cut where the room
/// ends and closed with an ellipsis, or only the ellipsis when its band
/// leaves the area, so that a test that reads the meta sees the cut.
pub(super) fn as_shown(line: &str, room: f64, high: bool, width: impl Fn(&str) -> f64) -> String {
    if !high {
        return "\u{2026}".to_owned();
    }
    if width(line) <= room {
        return line.to_owned();
    }
    let mut cut = line.to_owned();
    while !cut.is_empty() && width(&format!("{cut}\u{2026}")) > room {
        cut.pop();
    }
    format!("{cut}\u{2026}")
}

impl Session {
    /// The lines of the hint. In the margin of a client the card names
    /// its keys itself, and a list without an entry says why here, since
    /// the view has no header there.
    fn hint_of(
        &self,
        theme: &Theme,
        (language, margin): (Language, bool),
        width: i32,
    ) -> Vec<String> {
        let empty = matches!(&self.mode, Mode::List(picks, _) if picks.is_empty());
        (self.hint(language))
            .filter(|_| self.card != Some(crate::chat::Where::Chat))
            .or_else(|| (margin && empty).then(|| self.header(language)))
            .map(|hint| hint_lines(theme, &hint, width))
            .unwrap_or_default()
    }

    /// The room under the rows: the field, the hint and the card, each
    /// with its gap, which is half a line above the card in the margin.
    fn room_below(&self, frame: &Frame, hint: &[String]) -> i32 {
        let margin = in_margin(frame);
        let card = match self.card_room() {
            0 => 0,
            room if margin => room - GAP + HALF_ROW,
            room => room,
        };
        field_room(frame) + hint_room(hint, hint_lines_of(margin)) + card
    }

    /// The room that the hint of the field takes in a view of `frame`.
    #[must_use]
    pub fn hint_room(&self, theme: &Theme, frame: &Frame, language: Language) -> i32 {
        let width = frame.rect()[2] - 2 * PAD;
        let hint = self.hint(language);
        hint.filter(|_| self.card != Some(crate::chat::Where::Chat))
            .map_or(0, |hint| {
                hint_room(
                    &hint_lines(theme, &hint, width),
                    hint_lines_of(in_margin(frame)),
                )
            })
    }

    fn parts(&mut self, theme: &Theme, frame: &Frame, language: Language) -> Parts {
        let colours = colours(&frame.look);
        let rect = frame.rect();
        let face = Face::of(&frame.look);
        let row_h = face.as_ref().map_or(LINE, Face::line);
        let margin = in_margin(frame);
        let inset = if margin { 0 } else { PAD };
        let measure = Measure {
            max: f32::from(u16::try_from(rect[2] - 2 * inset).unwrap_or(0)),
            font: look_id(&frame.look),
            width: &measured(theme, face.as_ref()),
        };
        let lines = self.lines(language, &measure);
        let hint = self.hint_of(theme, (language, margin), rect[2] - 2 * inset);
        let list = self.entries(language);
        let buttons = buttons(&self.mode, margin);
        let stops = self.running() || frame.look.idle_stop == IdleStop::Grey;
        let xp =
            (frame.look.form == ChatForm::Xp && !margin).then(|| self.xp_parts(frame, language));
        let (top_row, body_top) = tops(margin, xp.is_some(), rect[2]);
        let room = header_room(top_row, rect[2], shown_buttons(buttons, stops).count());
        let header = match &xp {
            Some(xp) => xp.head.clone(),
            None if margin => String::new(),
            None => header_lines(theme, &self.header(language), room),
        };
        let below = self.room_below(frame, &hint);
        let listed = list_row(margin) * i32::try_from(list.len()).unwrap_or(0);
        let room = usize::try_from((rect[3] - body_top - listed - below) / row_h).unwrap_or(0);
        let mut rows = rows_of(&lines, colours, xp.is_some());
        (self.place).cut(&mut rows, room.saturating_sub(1), |row| row.starts);
        let more = usize::from(self.place.hides()[1]);
        keep_newest(&mut rows, room.saturating_sub(more));
        let content =
            body_top + listed + row_h * i32::try_from(rows.len() + more).unwrap_or(0) + GAP + below;
        let rect = fitted(frame, rect, content);
        let gap = if margin { HALF_ROW } else { GAP };
        let first = rect[1] + body_top + listed;
        let above = rows_above(self.card_top(), first, (rows.len() + more, row_h), gap);
        keep_newest(&mut rows, above.saturating_sub(more));
        self.place.drawn(rows.len());
        let hidden = hidden_words(theme, self.place.hides(), language);
        Parts {
            rect,
            face: face.clone(),
            row_h,
            margin,
            inset,
            header,
            hint,
            rows,
            hidden,
            list,
            buttons,
            running: self.running(),
            stops,
            top_row,
            body_top,
            field_room: field_room(frame),
            xp,
        }
    }

    fn xp_parts(&self, frame: &Frame, language: Language) -> XpParts {
        let (head, sub) = self.header_xp(language);
        XpParts {
            head,
            sub,
            stop: matches!(self.mode, Mode::Chat(_)),
            field: frame.field,
            waits: self.question_waits(),
            dark: frame.dark,
        }
    }

    /// The commands that draw the view again, from nothing: the old view
    /// goes first. `top` is true when the group of the card exists; it is
    /// raised above the view.
    pub fn commands(
        &mut self,
        theme: &mut Theme,
        frame: &Frame,
        (language, top): (Language, bool),
    ) -> Vec<Command> {
        let mut commands = Vec::new();
        if self.drawn.take().is_some() {
            commands.push(Command::Remove {
                id: VIEW.into(),
                to: None,
            });
        }
        if !self.is_open() {
            return commands;
        }
        if frame.look.style == ChatStyle::Glass {
            commands.extend(self.glass_commands(theme, frame, language));
            if top {
                commands.push(Command::Move {
                    id: crate::card::TOP.into(),
                    parent: None,
                    index: None,
                });
            }
            self.drawn = Some(frame.output.clone());
            return commands;
        }
        let parts = self.parts(theme, frame, language);
        let colours = colours(&frame.look);
        commands.extend(panel(theme, frame, &parts, colours));
        commands.extend(extras(theme, &parts, colours, language));
        if top {
            commands.push(Command::Move {
                id: crate::card::TOP.into(),
                parent: None,
                index: None,
            });
        }
        self.drawn = Some(frame.output.clone());
        commands
    }
}

/// The node of the glow around a glass chat.
pub const GLOW: &str = "hud-chat-glow";
/// How far the glow of a glass chat reaches (rule 6 of the construct
/// style), and its corner radius.
const GLOW_REACH: i32 = 16;
const GLASS_RADIUS: i32 = 12;
/// The opacity of the glow of a glass chat before it is blurred.
const GLOW_ALPHA: f64 = 0.2;

/// The shape of a glass panel: the fill at the opacity of glass, so that
/// what is behind shows a little, and a hairline.
fn glass([w, h]: [i32; 2], colours: Colours) -> String {
    let [fr, fg, fb] = colours.fill;
    let [er, eg, eb] = colours.border;
    let alpha = chora_kit::hud::GLASS_ALPHA;
    format!(
        r#"<rect x="0.5" y="0.5" width="{}" height="{}" rx="{GLASS_RADIUS}" fill="rgb({fr},{fg},{fb})" fill-opacity="{alpha}" stroke="rgb({er},{eg},{eb})" stroke-width="1"/>"#,
        w - 1,
        h - 1
    )
}

/// The glow of a glass panel as a picture that is `GLOW_REACH` larger on
/// each side: the colour falls to nothing within that reach.
fn glow(theme: &mut Theme, [width, height]: [i32; 2], colour: [u8; 3]) -> String {
    let reach = GLOW_REACH;
    let [red, green, blue] = colour;
    let body = format!(
        r#"<defs><filter id="chat-glow" x="-10%" y="-10%" width="120%" height="120%"><feGaussianBlur stdDeviation="{}"/></filter></defs><rect x="{reach}" y="{reach}" width="{width}" height="{height}" rx="{GLASS_RADIUS}" fill="rgb({red},{green},{blue})" fill-opacity="{GLOW_ALPHA}" filter="url(#chat-glow)"/>"#,
        reach / 3
    );
    theme.render(&Picture::new(width + 2 * reach, height + 2 * reach).svg(body))
}

/// The page of a view in the margin of a client: its fill, no box.
fn page_shape([w, h]: [i32; 2], colours: Colours) -> String {
    let [red, green, blue] = colours.fill;
    format!(r#"<rect width="{w}" height="{h}" fill="rgb({red},{green},{blue})"/>"#)
}

/// A word as a link in the margin: text in the colour of the names, with no
/// box, that takes the click.
fn link(theme: &mut Theme, label: &str, colours: Colours) -> (String, [i32; 2]) {
    let w = theme.text_pixels(label, Font::Body);
    let picture = Picture::new(w, MARGIN_ROW).text(Text::new(
        label,
        Font::Body,
        rgba(colours.name),
        [0, 0, w, MARGIN_ROW],
    ));
    (theme.render(&picture), [w, MARGIN_ROW])
}

/// The outline of the view: glass, or a box, with a tail at the figure
/// when the view is its balloon.
fn shape_of(frame: &Frame, size: [i32; 2], colours: Colours) -> String {
    if frame.look.style == ChatStyle::Glass {
        return glass(size, colours);
    }
    let tail = frame.tail();
    let style = Style {
        tail: tail.map_or(0, |_| crate::config::TAIL),
        ..style_of(&frame.look, colours)
    };
    style.shape(size, tail.unwrap_or(0))
}

/// The tail of the balloon that leans out of its box to the head of the
/// figure, as a node of its own that takes no press.
fn lean_node(
    theme: &mut Theme,
    frame: &Frame,
    size: [i32; 2],
    colours: Colours,
) -> Option<Command> {
    let tail = frame
        .tail()
        .filter(|_| frame.look.style != ChatStyle::Glass)?;
    let style = Style {
        tail: crate::config::TAIL,
        ..style_of(&frame.look, colours)
    };
    let lean = style.lean(size, tail)?;
    let picture = Picture::new(lean.size[0], lean.size[1]).svg(lean.svg);
    let props = image(theme.render(&picture), lean.at, "", InputMode::Pass);
    Some(create(TAIL_NODE, VIEW, props))
}

/// The rows of the transcript on the picture of the view: the messages in
/// the face of the look where it has one, the rest in the sans.
fn rows_picture(mut picture: Picture, parts: &Parts, w: i32) -> Picture {
    let below_list =
        parts.body_top + list_row(parts.margin) * i32::try_from(parts.list.len()).unwrap_or(0);
    for (n, row) in (0..).zip(&parts.rows) {
        let y = below_list + n * parts.row_h;
        let face = parts.face.as_ref().filter(|_| row.read);
        picture = if let Some(face) = face {
            let y = if parts.margin {
                y + face.lift(MARGIN_BASELINE, parts.row_h)
            } else {
                y
            };
            picture.svg(face.element(&row.text, [parts.inset + row.indent, y], row.colour))
        } else {
            let at = [
                parts.inset + row.indent,
                y,
                w - parts.inset - row.indent,
                parts.row_h,
            ];
            picture.text(Text::new(&row.text, row.font, rgba(row.colour), at))
        };
    }
    picture
}

/// The words that messages are hidden above and below, with their widths.
fn hidden_words(
    theme: &Theme,
    [older, newer]: [bool; 2],
    language: Language,
) -> [Option<(&'static str, i32)>; 2] {
    [(older, Word::OlderMessages), (newer, Word::NewerMessages)].map(|(on, word)| {
        let text = word.text(language);
        on.then(|| (text, theme.text_pixels(text, Font::Body)))
    })
}

/// Where the words stand that the transcript goes on, with the node of
/// their click: at the right end of the first row, which holds a name, and
/// in the row under the last one.
fn hidden_places(parts: &Parts) -> Vec<(&'static str, &'static str, [i32; 4])> {
    let after = i32::try_from(parts.rows.len()).unwrap_or(0);
    let place = |(hidden, (id, n)): (&Option<(&'static str, i32)>, (&'static str, i32))| {
        let (text, wide) = (*hidden)?;
        let left = parts.rect[2] - parts.inset - wide;
        let top = parts.body_top + n * parts.row_h;
        Some((id, text, [left, top, wide, parts.row_h]))
    };
    let nodes = [(OLDER, 0), (NEWER, after)];
    parts.hidden.iter().zip(nodes).filter_map(place).collect()
}

/// The words that the transcript goes on, on the picture of the view.
fn hidden_picture(picture: Picture, parts: &Parts, colours: Colours) -> Picture {
    let places = hidden_places(parts).into_iter();
    places.fold(picture, |picture, (_, text, at)| {
        picture.text(Text::new(text, Font::Body, rgba(colours.name), at))
    })
}

/// The clear nodes over those words that take their clicks.
fn hidden_commands(theme: &mut Theme, parts: &Parts) -> Vec<Command> {
    let places = hidden_places(parts).into_iter();
    places
        .map(|(id, text, [x, y, w, h])| {
            let blank = theme.render(&Picture::new(w, h));
            create(id, VIEW, image(blank, [x, y], text, InputMode::Accept))
        })
        .collect()
}

/// The rows of the list of helpers on the picture of the view: the number
/// in `name`, the words in the text colour.
fn list_picture(mut picture: Picture, parts: &Parts, (w, colours): (i32, Colours)) -> Picture {
    let row = list_row(parts.margin);
    for (n, entry) in (0..).zip(&parts.list) {
        let top = parts.body_top + n * row + (row - LINE) / 2;
        let (number, words) = entry.split_once("  ").unwrap_or(("", entry));
        let at = [parts.inset, top, NUMBER_ROOM, LINE];
        picture = picture.text(Text::new(number, Font::Body, rgba(colours.name), at));
        let at = [
            parts.inset + NUMBER_ROOM,
            top,
            w - 2 * parts.inset - NUMBER_ROOM,
            LINE,
        ];
        picture = picture.text(Text::new(words, Font::Body, rgba(colours.text), at));
    }
    picture
}

/// The header of the XP form: the name in bold and the state word after
/// an em dash, the task and the step in grey on the second line, and the
/// rule under them. The lines end before the close box, and before Stop
/// in a chat.
fn xp_header(
    theme: &Theme,
    mut picture: Picture,
    xp: &XpParts,
    (w, colours): (i32, Colours),
) -> Picture {
    let header = xp.head.as_str();
    let stop = if xp.stop { XP_STOP[0] + XP_GAP } else { 0 };
    let room = w - 2 * PAD - (stop + XP_CLOSE + XP_GAP);
    let (name, rest) = header
        .split_once(" \u{2014} ")
        .map_or((header, String::new()), |(name, rest)| {
            (name, format!(" \u{2014} {rest}"))
        });
    let name_w = theme.text_pixels(name, Font::BodyBold);
    picture = picture.text(Text::new(
        name,
        Font::BodyBold,
        rgba(colours.text),
        [PAD, XP_HEAD_Y, room.min(name_w + 2), LINE],
    ));
    if !rest.is_empty() {
        picture = picture.text(Text::new(
            &rest,
            Font::Body,
            rgba(colours.text),
            [PAD + name_w, XP_HEAD_Y, (room - name_w).max(0), LINE],
        ));
    }
    if !xp.sub.is_empty() {
        picture = picture.text(Text::new(
            &xp.sub,
            Font::Body,
            rgba(if xp.dark { XP_GREY_DARK } else { XP_GREY }),
            [PAD, XP_HEAD_Y + LINE, room, LINE],
        ));
    }
    let [r, g, b] = if xp.dark { XP_RULE_DARK } else { XP_RULE };
    picture.svg(format!(
        r#"<rect x="{PAD}" y="{XP_RULE_Y}" width="{}" height="1" fill="rgb({r},{g},{b})"/>"#,
        w - 2 * PAD
    ))
}

/// The colours of XP's push button and close box: the top and the bottom
/// of the face, the rim, the cross and the words; the flat dark palette of
/// the helper has its own.
struct XpFace {
    top: &'static str,
    bottom: &'static str,
    rim: &'static str,
    cross: &'static str,
    ink: [u8; 3],
}

const XP_FACE: XpFace = XpFace {
    top: "#FFFFFF",
    bottom: "#E3E1D7",
    rim: "#003C74",
    cross: "#1B3B7A",
    ink: [0, 0, 0],
};

const XP_FACE_DARK: XpFace = XpFace {
    top: "#4A4A52",
    bottom: "#36363C",
    rim: "#8CB4EB",
    cross: "#EBEBF0",
    ink: [235, 235, 240],
};

const fn xp_face(dark: bool) -> &'static XpFace {
    if dark { &XP_FACE_DARK } else { &XP_FACE }
}

/// XP's push button: white to `#E3E1D7` with a rim of `#003C74`; greyed it
/// is flat, with a pale rim and grey words.
fn xp_push(
    theme: &mut Theme,
    label: &str,
    [w, h]: [i32; 2],
    (enabled, dark): (bool, bool),
) -> String {
    let face = xp_face(dark);
    let (fill, rim, ink) = match (enabled, dark) {
        (true, _) => ("url(#face)", face.rim, face.ink),
        (false, false) => ("#F5F4EA", "#C9C7BA", [172, 168, 153]),
        (false, true) => ("#2B2B2F", "#55555C", [120, 120, 128]),
    };
    let (top, bottom) = (face.top, face.bottom);
    let shape = format!(
        r#"<defs><linearGradient id="face" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{top}"/><stop offset="1" stop-color="{bottom}"/></linearGradient></defs><rect x="0.5" y="0.5" width="{}" height="{}" rx="3" fill="{fill}" stroke="{rim}"/>"#,
        w - 1,
        h - 1
    );
    let picture = Picture::new(w, h)
        .svg(shape)
        .text(Text::new(label, Font::Body, rgba(ink), [0, 0, w, h]).centered());
    theme.render(&picture)
}

/// The close box of the XP form: a small square with a rim of `#003C74`
/// and a cross.
fn xp_close(theme: &mut Theme, dark: bool) -> String {
    let size = XP_CLOSE;
    let XpFace {
        top,
        bottom,
        rim,
        cross,
        ..
    } = *xp_face(dark);
    let shape = format!(
        r#"<defs><linearGradient id="face" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{top}"/><stop offset="1" stop-color="{bottom}"/></linearGradient></defs><rect x="0.5" y="0.5" width="{}" height="{}" rx="2" fill="url(#face)" stroke="{rim}"/><path d="M6.5 6.5L14.5 14.5M14.5 6.5L6.5 14.5" stroke="{cross}" stroke-width="1.6"/>"#,
        size - 1,
        size - 1
    );
    theme.render(&Picture::new(size, size).svg(shape))
}

/// The buttons of the XP form: Stop, greyed while no prompt runs, and the
/// close box in the header, Send right of the field, greyed while a
/// question waits or no helper answers.
fn xp_extras(theme: &mut Theme, parts: &Parts, xp: &XpParts, language: Language) -> Vec<Command> {
    let [_, _, w, h] = parts.rect;
    let mut commands = Vec::new();
    let mut add = |id: &str, path: String, at: [i32; 2], size: [i32; 2], word: Word, live: bool| {
        let input = if live {
            InputMode::Accept
        } else {
            InputMode::Pass
        };
        commands.push(create(
            id,
            VIEW,
            image(path, at, word.text(language), input),
        ));
        commands.push(frame(id, VIEW, (at, size), XP_HOVER));
    };
    let close_at = [w - PAD - XP_CLOSE, XP_HEAD_Y];
    add(
        CLOSE,
        xp_close(theme, xp.dark),
        close_at,
        [XP_CLOSE, XP_CLOSE],
        Word::Close,
        true,
    );
    let answers = parts.buttons.iter().any(|(id, _)| *id == STOP);
    if answers && parts.stops {
        let live = parts.running;
        let at = [close_at[0] - XP_GAP - XP_STOP[0], parts.top_row];
        let path = xp_push(theme, Word::Stop.text(language), XP_STOP, (live, xp.dark));
        add(STOP, path, at, XP_STOP, Word::Stop, live);
    }
    let live = answers && !xp.waits;
    let at = [
        w - PAD - XP_SEND[0],
        h - PAD - xp.field + (xp.field - XP_SEND[1]) / 2,
    ];
    let path = xp_push(theme, Word::Send.text(language), XP_SEND, (live, xp.dark));
    add(SEND, path, at, XP_SEND, Word::Send, live);
    commands
}

/// The words of a chat for its meta data: its head, and as many of the
/// newest lines or messages as the meta data takes, but at least one.
pub fn newest(head: Vec<String>, mut said: Vec<String>) -> String {
    let head_bytes: usize = head.iter().map(|line| line.len() + 1).sum();
    let mut room = MAX_META_VALUE.saturating_sub(head_bytes);
    let fits = said.iter().rev().take_while(|line| {
        let left = room.checked_sub(line.len() + 1);
        room = left.unwrap_or(0);
        left.is_some()
    });
    let kept = fits.count().max(1).min(said.len());
    let mut lines = head;
    lines.extend(said.split_off(said.len() - kept));
    lines.join("\n")
}

/// The words that the panel shows, a line each, as its meta names them.
fn shown_lines(theme: &Theme, parts: &Parts, w: i32) -> String {
    let room = f64::from(w - 2 * PAD);
    let head = (1..).zip(parts.header.lines()).map(|(n, line)| {
        if parts.xp.is_some() {
            line.to_owned()
        } else {
            let high = PAD + n * LINE <= parts.rect[3];
            as_shown(line, room, high, |l| theme.text_width(l, Font::BodyBold))
        }
    });
    let sub = (parts.xp.as_ref())
        .map(|xp| xp.sub.clone())
        .filter(|s| !s.is_empty());
    let rows = parts.rows.iter().map(|row| row.text.clone());
    let hidden = parts.hidden.iter().flatten();
    let hidden = hidden.map(|(text, _)| (*text).to_owned());
    newest(head.chain(sub).collect(), rows.chain(hidden).collect())
}

fn panel(theme: &mut Theme, frame: &Frame, parts: &Parts, colours: Colours) -> Vec<Command> {
    let [x, y, w, h] = parts.rect;
    let is_glass = frame.look.style == ChatStyle::Glass;
    let tail = frame.tail();
    let shape = if parts.margin {
        page_shape([w, h], colours)
    } else {
        shape_of(frame, [w, h], colours)
    };
    let halo = frame
        .look
        .glow
        .filter(|_| is_glass)
        .map(|colour| glow(theme, [w, h], colour));
    let below = tail.map_or(0, |_| crate::config::TAIL);
    let mut picture = Picture::new(w, h + below).svg(shape);
    if let Some(xp) = &parts.xp {
        picture = xp_header(theme, picture, xp, (w, colours));
    } else {
        for (n, line) in (0..).zip(parts.header.lines()) {
            picture = picture.text(Text::new(
                line,
                Font::BodyBold,
                rgba(colours.text),
                [PAD, PAD + n * LINE, w - 2 * PAD, LINE],
            ));
        }
    }
    picture = rows_picture(picture, parts, w);
    picture = hidden_picture(picture, parts, colours);
    picture = list_picture(picture, parts, (w, colours));
    let shown = shown_lines(theme, parts, w);
    let rendered = theme.render(&picture);
    let group = PropsUpdate::at([x, y]);
    let view = Command::Create {
        id: VIEW.into(),
        kind: NodeKind::Group,
        parent: format!("screen:{}", frame.output),
        props: group,
    };
    let halo = halo.map(|path| {
        let at = [-GLOW_REACH, -GLOW_REACH];
        create(GLOW, VIEW, image(path, at, "", InputMode::Pass))
    });
    let chat = create(
        CHAT,
        VIEW,
        image(rendered, [0, 0], &shown, InputMode::Accept),
    );
    let lean = (!parts.margin)
        .then(|| lean_node(theme, frame, [w, h], colours))
        .flatten();
    std::iter::once(view)
        .chain(halo)
        .chain([chat])
        .chain(lean)
        .collect()
}

/// The hint line above the field.
fn hint_commands(theme: &mut Theme, parts: &Parts, colours: Colours) -> Vec<Command> {
    if parts.hint.is_empty() {
        return Vec::new();
    }
    let [_, _, w, h] = parts.rect;
    let (hint_row, hint_gap) = hint_lines_of(parts.margin);
    let lines = i32::try_from(parts.hint.len()).unwrap_or(1);
    let size = [w - 2 * parts.inset, lines * hint_row];
    let mut picture = Picture::new(size[0], size[1]);
    for (n, line) in (0..).zip(&parts.hint) {
        let at = [0, n * hint_row, size[0], hint_row];
        picture = picture.text(Text::new(line, Font::Body, rgba(colours.text), at));
    }
    let path = theme.render(&picture);
    let at = [
        parts.inset,
        hint_top(h, parts.field_room, lines, (hint_row, hint_gap)),
    ];
    let text = parts.hint.join(" ");
    vec![create(HINT, VIEW, image(path, at, &text, InputMode::Pass))]
}

/// The entries of the list of helpers: a blank that takes the press and
/// the bar that marks the one under the pointer.
fn list_commands(theme: &mut Theme, parts: &Parts, colours: Colours) -> Vec<Command> {
    let w = parts.rect[2];
    let row = list_row(parts.margin);
    let mut commands = Vec::new();
    for (n, entry) in (0..).zip(&parts.list) {
        let blank = theme.render(&Picture::new(w - 2 * parts.inset, row));
        let at = [parts.inset, parts.body_top + n * row];
        let id = format!("{PICK}{}", n + 1);
        commands.push(create(
            &id,
            VIEW,
            image(blank, at, entry, InputMode::Accept),
        ));
        let bar_at = [at[0], at[1] + (row - MARK[1]) / 2];
        commands.push(bar(&id, VIEW, bar_at, colours.text));
    }
    commands
}

/// The buttons of a plain view: Stop and Close in boxes, or links in the
/// margin of a client.
fn plain_buttons(
    theme: &mut Theme,
    parts: &Parts,
    colours: Colours,
    language: Language,
) -> Vec<Command> {
    let w = parts.rect[2];
    let close = theme.text_pixels(CLOSE_LABEL, Font::Body);
    let mut commands = Vec::new();
    let shown: Vec<_> = shown_buttons(parts.buttons, parts.stops).collect();
    for (n, (id, word)) in (0..).zip(&shown) {
        let idle = *id == STOP && !parts.running;
        let colours = if idle { dimmed(colours) } else { colours };
        let input = if idle {
            InputMode::Pass
        } else {
            InputMode::Accept
        };
        let label = word.text(language);
        let (path, at) = if parts.margin {
            let (path, [width, _]) = link(theme, label, colours);
            (path, stop_at(w, close, width))
        } else {
            let from_right = i32::try_from(shown.len()).unwrap_or(1) - n;
            let at = [
                w - PAD - from_right * BUTTON[0] - (from_right - 1) * GAP,
                parts.top_row,
            ];
            (button(theme, label, colours), at)
        };
        commands.push(create(id, VIEW, image(path, at, label, input)));
        commands.push(if parts.margin {
            let rest = (MARGIN_ROW - MARK[1]) / 2;
            bar(id, VIEW, [at[0], at[1] + rest], colours.text)
        } else {
            frame(id, VIEW, (at, BUTTON), colours.text)
        });
    }
    commands
}

fn extras(theme: &mut Theme, parts: &Parts, colours: Colours, language: Language) -> Vec<Command> {
    let mut commands = hint_commands(theme, parts, colours);
    commands.extend(match &parts.xp {
        Some(xp) => xp_extras(theme, parts, xp, language),
        None => plain_buttons(theme, parts, colours, language),
    });
    commands.extend(list_commands(theme, parts, colours));
    commands.extend(hidden_commands(theme, parts));
    commands
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(role: Role, text: &str) -> Line {
        Line {
            role,
            label: None,
            text: text.into(),
        }
    }

    fn colours() -> Colours {
        super::colours(&Look::default())
    }

    #[test]
    fn a_spoken_sentence_is_regular_in_the_xp_form_and_bold_elsewhere() {
        let lines = [line(Role::Notice, "The notes are ready.")];
        assert_eq!(rows_of(&lines, colours(), true)[0].font, Font::Body);
        assert_eq!(rows_of(&lines, colours(), false)[0].font, Font::BodyBold);
    }

    #[test]
    fn a_message_of_an_agent_never_takes_the_style_of_a_question() {
        let lines = [
            line(Role::Agent, "Question from Atlas: allow?"),
            line(Role::Question, "Write notes.txt?"),
        ];
        let rows = rows_of(&lines, colours(), false);
        assert_eq!(rows[0].font, Font::Body);
        assert_eq!(rows[1].font, Font::BodyBold);
        assert_eq!(rows[0].indent, 0);
    }

    #[test]
    fn close_shows_in_the_list_and_in_the_chat_and_stop_only_in_the_chat() {
        let list = Mode::List(Vec::new(), None);
        assert_eq!(buttons(&list, false), [(CLOSE, Word::Close)]);
        let chat = Mode::Chat("atlas".into());
        assert_eq!(
            buttons(&chat, false),
            [(STOP, Word::Stop), (CLOSE, Word::Close)]
        );
        assert_eq!(
            buttons(&chat, true),
            [(STOP, Word::Stop)],
            "the margin has the Close"
        );
        assert_eq!(buttons(&list, true), []);
    }

    #[test]
    fn a_balloon_is_as_high_as_its_content_up_to_its_most() {
        let (theme, _, cache) = crate::tests::loaded("balloon-height");
        let mut frame = Frame {
            output: "HEADLESS-1".into(),
            size: [1280, 720],
            area: [0, 0, 1280, 690],
            look: Look {
                style: ChatStyle::Bubble,
                width: Some(340),
                ..Look::default()
            },
            slot: None,
            clear: Vec::new(),
            tip: Some([1144, 560]),
            field: 36,
            ring: None,
            dark: false,
            scale: 1,
            percent: 100,
            card: None,
            lift: 0,
        };
        let most = frame.rect();
        let mut session = Session::new();
        session.agent_said("Atlas is writing your notes.");
        let short = session.parts(&theme, &frame, Language::En).rect;
        assert!(short[3] < most[3] / 2, "{short:?} in {most:?}");
        assert_eq!(
            short[1] + short[3],
            most[1] + most[3],
            "the tail stays at the head"
        );
        session.agent_said(&"many words ".repeat(400));
        let full = session.parts(&theme, &frame, Language::En).rect;
        assert_eq!(full, most, "it grows up to its most");
        frame.field = 100;
        session.agent_said("Atlas is writing your notes.");
        let four = session.parts(&theme, &frame, Language::En).rect;
        assert_eq!(
            four[3] - short[3],
            100 - 36,
            "the balloon grows with its field"
        );
        frame.tip = None;
        assert_eq!(
            session.parts(&theme, &frame, Language::En).rect,
            frame.rect(),
            "a panel keeps its size"
        );
        let _ = std::fs::remove_dir_all(cache);
    }

    /// In the margin the card holds the line that typing does not answer,
    /// so no hint of the same words stands outside it, above the field.
    #[test]
    fn the_typing_line_stands_in_the_card_and_not_above_the_field() {
        let (theme, _, cache) = crate::tests::loaded("margin-typing");
        let frame = Frame {
            output: "HEADLESS-1".into(),
            size: [1280, 800],
            area: [0, 0, 1280, 800],
            look: Look::default(),
            slot: Some([944, 92, 336, 700]),
            clear: Vec::new(),
            tip: None,
            field: 28,
            ring: None,
            dark: false,
            scale: 1,
            percent: 100,
            card: None,
            lift: 0,
        };
        assert!(in_margin(&frame), "a slot in the plain look is the margin");
        let mut session = Session::new();
        session.mode = Mode::Chat("Atlas".into());
        session.status.state = "question".into();
        session.question_asked();
        assert_eq!(session.card, Some(crate::chat::Where::Chat));
        assert!(session.hint(Language::En).is_some(), "the model has it");
        let hint = session.parts(&theme, &frame, Language::En).hint;
        assert!(hint.is_empty(), "outside the card: {hint:?}");
        let _ = std::fs::remove_dir_all(cache);
    }

    /// xp-14: the capture of the question in xp showed "Typing does not
    /// answer." below the card and above the field. The test above reads the
    /// margin; this one reads what the balloon of xp draws: no hint of those
    /// words stands outside the card (the card holds them, see card.rs).
    #[test]
    fn no_hint_of_the_typing_line_stands_under_the_card_of_the_xp_balloon() {
        let (theme, _, cache) = crate::tests::loaded("xp-typing");
        let frame = xp_frame(36);
        let mut session = Session::new();
        session.mode = Mode::Chat("atlas".into());
        session.status.state = "question".into();
        session.question_asked();
        let size = [336, 170];
        let origin = card_origin(
            &frame,
            size,
            session.hint_room(&theme, &frame, Language::En),
        );
        session.card_shown(origin[1], size[1]);
        assert_eq!(session.card, Some(crate::chat::Where::Chat));
        let parts = session.parts(&theme, &frame, Language::En);
        let drawn = parts.hint.join(" ");
        assert!(
            !drawn.contains("Typing does not answer"),
            "the line stands below the card: {drawn:?}"
        );
        let _ = std::fs::remove_dir_all(cache);
    }

    fn row(text: &str, starts: bool) -> Row {
        Row {
            text: text.into(),
            font: Font::Body,
            colour: [0; 3],
            indent: 0,
            read: !starts,
            starts,
        }
    }

    fn texts(rows: &[Row]) -> Vec<&str> {
        rows.iter().map(|row| row.text.as_str()).collect()
    }

    #[test]
    fn the_transcript_scrolls_by_whole_messages() {
        let all = || {
            vec![
                row("You", true),
                row("Tidy my notes.", false),
                row("Atlas", true),
                row("I read 14 notes", false),
                row("and made 5 days.", false),
                row("Moving them", false),
            ]
        };
        let mut rows = all();
        keep_newest(&mut rows, 6);
        assert_eq!(rows.len(), 6, "nothing cut");
        let mut rows = all();
        keep_newest(&mut rows, 5);
        assert_eq!(texts(&rows)[0], "Atlas", "the cut leaves no orphan line");
        let mut rows = all();
        keep_newest(&mut rows, 2);
        assert_eq!(
            texts(&rows),
            ["Atlas", "Moving them"],
            "the end of a long message stands under its speaker"
        );
        let mut rows = all();
        keep_newest(&mut rows, 3);
        assert_eq!(texts(&rows), ["Atlas", "and made 5 days.", "Moving them"]);
    }

    #[test]
    fn the_rows_end_above_the_card_where_it_stands() {
        assert_eq!(rows_above(None, 100, (10, LINE), GAP), 10, "no card");
        assert_eq!(
            rows_above(Some(100 + 3 * LINE + GAP), 100, (10, LINE), GAP),
            3
        );
        assert_eq!(
            rows_above(Some(100 + 3 * LINE + GAP - 1), 100, (10, LINE), GAP),
            2,
            "no half row"
        );
        assert_eq!(rows_above(Some(50), 100, (10, LINE), GAP), 0);
    }

    #[test]
    fn stop_stands_on_the_head_line_left_of_close_and_the_hint_on_the_grid() {
        let [x, y] = stop_at(336, 70, 30);
        assert_eq!(y, -MARGIN_ROW, "the line of the head, 28 above the box");
        assert_eq!(x + 30 + STOP_GAP + 70, 336, "it ends before Esc Close");
        for lines in 1..4 {
            let at = hint_top(756, 28, lines, hint_lines_of(true));
            assert_eq!(
                at % MARGIN_ROW,
                0,
                "{lines} lines start on a line of the grid"
            );
        }
        assert_eq!(hint_room(&["a".into()], hint_lines_of(true)), MARGIN_ROW);
    }

    #[test]
    fn the_hint_stands_above_the_field_whatever_its_height() {
        let look = Look::default();
        for field in [36, 56, 92, 200] {
            let frame = Frame {
                output: "HEADLESS-1".into(),
                size: [1280, 800],
                area: [0, 0, 1280, 800],
                look: look.clone(),
                slot: Some([888, 98, 336, 674]),
                clear: Vec::new(),
                tip: None,
                field,
                ring: None,
                dark: false,
                scale: 1,
                percent: 100,
                card: None,
                lift: 0,
            };
            let h = frame.rect()[3];
            let end = hint_top(h, field_room(&frame), 1, hint_lines_of(true)) + MARGIN_ROW;
            assert!(end <= h - field, "{end} meets the field of {field} in {h}");
        }
    }

    fn idle_frame(idle_stop: IdleStop) -> Frame {
        Frame {
            output: "HEADLESS-1".into(),
            size: [1280, 800],
            area: [0, 0, 1280, 770],
            look: Look {
                style: ChatStyle::Bubble,
                width: Some(340),
                idle_stop,
                ..Look::default()
            },
            slot: None,
            clear: Vec::new(),
            tip: Some([1144, 560]),
            field: 36,
            ring: None,
            dark: false,
            scale: 1,
            percent: 100,
            card: None,
            lift: 0,
        }
    }

    fn stop_of(idle_stop: IdleStop) -> Option<(InputMode, bool)> {
        let (mut theme, _, cache) = crate::tests::loaded("idle-stop");
        let frame = idle_frame(idle_stop);
        let mut session = Session::new();
        session.mode = Mode::Chat("atlas".into());
        let parts = session.parts(&theme, &frame, Language::En);
        assert!(!parts.running);
        let commands = extras(
            &mut theme,
            &parts,
            super::super::colours(&frame.look),
            Language::En,
        );
        let _ = std::fs::remove_dir_all(cache);
        commands.iter().find_map(|command| match command {
            Command::Create { id, props, .. } if id == STOP => {
                Some((props.input.expect("an input mode"), true))
            }
            _ => None,
        })
    }

    #[test]
    fn stop_is_grey_and_takes_no_press_when_no_prompt_runs_if_the_look_says_so() {
        assert_eq!(stop_of(IdleStop::Grey), Some((InputMode::Pass, true)));
        assert_eq!(stop_of(IdleStop::Hide), None);
    }

    #[test]
    fn a_dimmed_button_is_halfway_to_the_fill() {
        let colours = Colours {
            fill: [255, 255, 255],
            text: [0, 0, 0],
            name: [0, 0, 0],
            border: [0, 0, 0],
            well: None,
            radius: None,
        };
        assert_eq!(dimmed(colours).text, [127, 127, 127]);
        assert_eq!(dimmed(colours).fill, [255, 255, 255]);
    }

    fn xp_frame(field: i32) -> Frame {
        Frame {
            look: Look {
                form: ChatForm::Xp,
                ..idle_frame(IdleStop::Grey).look
            },
            field,
            ..idle_frame(IdleStop::Grey)
        }
    }

    fn created<'a>(commands: &'a [Command], wanted: &str) -> Option<&'a PropsUpdate> {
        commands.iter().find_map(|command| match command {
            Command::Create { id, props, .. } if id == wanted => Some(props),
            _ => None,
        })
    }

    fn xp_commands(test: &str, waits: bool, running: bool) -> (Parts, Vec<Command>) {
        xp_drawn(test, Mode::Chat("atlas".into()), waits, running)
    }

    fn xp_drawn(test: &str, mode: Mode, waits: bool, running: bool) -> (Parts, Vec<Command>) {
        let (mut theme, _, cache) = crate::tests::loaded(test);
        let frame = xp_frame(36);
        let mut session = Session::new();
        session.mode = mode;
        if waits {
            session.question_asked();
        }
        let mut parts = session.parts(&theme, &frame, Language::En);
        parts.running = running;
        let commands = extras(
            &mut theme,
            &parts,
            super::super::colours(&frame.look),
            Language::En,
        );
        let _ = std::fs::remove_dir_all(cache);
        (parts, commands)
    }

    #[test]
    fn the_xp_header_shows_a_notice_whole_in_its_two_lines() {
        let (theme, _, cache) = crate::tests::loaded("xp-notice");
        let frame = xp_frame(36);
        let room = f64::from(frame.rect()[2] - 2 * PAD - XP_CLOSE - XP_GAP);
        for language in [Language::En, Language::De] {
            for offline in [false, true] {
                let mut session = Session::new();
                session.mode = Mode::List(Vec::new(), None);
                session.offline = offline;
                let whole = session.header(language);
                let parts = session.parts(&theme, &frame, language);
                let xp = parts.xp.expect("the XP form");
                assert_eq!(format!("{} {}", xp.head, xp.sub), whole);
                let head = theme.text_width(&xp.head, Font::BodyBold);
                let sub = theme.text_width(&xp.sub, Font::Body);
                assert!(head <= room, "{} is {head} wide in {room}", xp.head);
                assert!(sub <= room, "{} is {sub} wide in {room}", xp.sub);
            }
        }
        let _ = std::fs::remove_dir_all(cache);
    }

    #[allow(clippy::cast_possible_truncation, reason = "a place of a few pixels")]
    fn at(props: &PropsUpdate) -> [i32; 2] {
        let m = props.transform.as_ref().expect("a place").matrix();
        [m[12].round() as i32, m[13].round() as i32]
    }

    #[test]
    fn the_xp_form_has_a_close_box_a_stop_button_and_a_send_button_in_their_places() {
        let (parts, commands) = xp_commands("xp-places", false, true);
        let [_, _, w, h] = parts.rect;
        let close = created(&commands, CLOSE).expect("a close box");
        assert_eq!(at(close), [w - PAD - XP_CLOSE, XP_HEAD_Y]);
        let stop = created(&commands, STOP).expect("Stop");
        assert_eq!(
            at(stop)[1],
            at(close)[1],
            "Stop and the close box share a top"
        );
        assert_eq!(XP_STOP[1], XP_CLOSE, "and a height");
        assert_eq!(at(stop)[0] + XP_STOP[0] + XP_GAP, at(close)[0]);
        assert_eq!(stop.input, Some(InputMode::Accept));
        let send = created(&commands, SEND).expect("Send");
        assert_eq!(at(send)[0] + XP_SEND[0] + PAD, w);
        assert!(at(send)[1] + XP_SEND[1] <= h - PAD);
        assert_eq!(send.input, Some(InputMode::Accept));
    }

    /// The field keeps the room of Send in every mode, so Send stands there
    /// too, or the field ends short of the edge of the balloon.
    #[test]
    fn in_the_xp_form_send_is_grey_while_no_helper_answers() {
        let (parts, commands) = xp_drawn("xp-none", Mode::List(Vec::new(), None), false, false);
        assert!(created(&commands, STOP).is_none());
        let send = created(&commands, SEND).expect("Send");
        assert_eq!(at(send)[0] + XP_SEND[0] + PAD, parts.rect[2]);
        assert_eq!(send.input, Some(InputMode::Pass));
    }

    #[test]
    fn in_the_xp_form_stop_is_grey_when_idle_and_send_is_grey_while_a_question_waits() {
        let (_, idle) = xp_commands("xp-idle", false, false);
        assert_eq!(
            created(&idle, STOP).and_then(|p| p.input),
            Some(InputMode::Pass)
        );
        assert_eq!(
            created(&idle, SEND).and_then(|p| p.input),
            Some(InputMode::Accept)
        );
        let (_, asked) = xp_commands("xp-asked", true, true);
        assert_eq!(
            created(&asked, SEND).and_then(|p| p.input),
            Some(InputMode::Pass)
        );
        assert_eq!(
            created(&asked, CLOSE).and_then(|p| p.input),
            Some(InputMode::Accept)
        );
    }

    #[test]
    fn the_card_of_a_question_stands_a_gap_above_the_field_when_no_hint_shows() {
        let (theme, _, cache) = crate::tests::loaded("card-band");
        let frame = xp_frame(36);
        let mut session = Session::new();
        session.mode = Mode::Chat("atlas".into());
        session.agent_said("The notes are ready.");
        session.question_asked();
        let size = [336, 170];
        let origin = card_origin(&frame, size, 0);
        session.card_shown(origin[1], size[1]);
        assert_eq!(session.hint(Language::En), None, "no hint in this state");
        let parts = session.parts(&theme, &frame, Language::En);
        let field_top = parts.rect[1] + parts.rect[3] - card_inset(&frame) - frame.field;
        let band = field_top - (origin[1] + size[1]);
        assert!(band <= 2 * GAP, "{band} px between the card and the field");
        assert!(
            origin[1] >= parts.rect[1],
            "the card stands inside the balloon: {origin:?} in {:?}",
            parts.rect
        );
        let _ = std::fs::remove_dir_all(cache);
    }

    /// The card stands above the field where the field really is, also in a
    /// view with round corners, whose field keeps clear of its edges.
    #[test]
    fn the_card_of_a_question_covers_no_field() {
        let balloon = xp_frame(36);
        for (radius, tip) in [(None, None), (Some(8), None), (Some(8), balloon.tip)] {
            let mut frame = balloon.clone();
            frame.look.radius = radius;
            frame.tip = tip;
            let origin = card_origin(&frame, [336, 170], 0);
            let place = crate::chat::field_place_for(&frame, None, None);
            let below = i32::try_from(place["margin"][2].as_i64().unwrap()).unwrap();
            let field_top = frame.size[1] - below - frame.field;
            let gap = field_top - (origin[1] + 170);
            assert!(
                (GAP..=2 * GAP).contains(&gap),
                "{gap} at {radius:?}, {tip:?}"
            );
        }
    }

    #[test]
    fn a_balloon_on_a_small_work_area_grows_to_hold_the_card_under_its_header() {
        let (theme, _, cache) = crate::tests::loaded("card-small");
        let frame = Frame {
            area: [0, 0, 640, 372],
            tip: Some([572, 330]),
            scale: 2,
            percent: 100,
            ..xp_frame(36)
        };
        let mut session = Session::new();
        session.mode = Mode::Chat("atlas".into());
        session.agent_said("I will write notes.txt now.");
        session.question_asked();
        let size = [312, 167];
        let frame = Frame {
            lift: size[1] + GAP,
            ..frame
        };
        let hint = session.hint_room(&theme, &frame, Language::En);
        let origin = card_origin(&frame, size, hint);
        session.card_shown(origin[1], size[1]);
        let parts = session.parts(&theme, &frame, Language::En);
        assert!(
            origin[1] >= parts.rect[1] + parts.body_top,
            "the card at {origin:?} covers the header of the balloon {:?}",
            parts.rect
        );
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn the_xp_header_leaves_room_for_the_buttons_and_the_rows_start_under_its_rule() {
        let (parts, _) = xp_commands("xp-header", false, true);
        assert_eq!(parts.top_row, XP_HEAD_Y);
        assert!(parts.body_top > XP_RULE_Y);
        assert!(parts.xp.is_some());
    }

    #[test]
    fn an_empty_list_in_the_margin_of_a_client_says_that_no_helper_is_set_up() {
        let (theme, _, cache) = crate::tests::loaded("margin-none");
        let frame = Frame {
            look: Look {
                style: ChatStyle::Plain,
                ..idle_frame(IdleStop::Grey).look
            },
            slot: Some([900, 100, 340, 600]),
            ..idle_frame(IdleStop::Grey)
        };
        let mut session = Session::new();
        session.mode = Mode::List(Vec::new(), None);
        let parts = session.parts(&theme, &frame, Language::En);
        assert_eq!(parts.header, "", "the client has the head");
        let hint = parts.hint.join(" ");
        assert!(hint.starts_with("No helper is set up."), "{hint}");
        session.mode = Mode::List(vec![crate::chat::Pick::Project("demo".into())], None);
        let parts = session.parts(&theme, &frame, Language::En);
        assert!(parts.hint.is_empty(), "{:?}", parts.hint);
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn a_glass_view_names_its_header_in_the_meta_of_its_node() {
        let (mut theme, _, cache) = crate::tests::loaded("glass-header");
        let frame = Frame {
            look: Look {
                style: ChatStyle::Glass,
                ..idle_frame(IdleStop::Grey).look
            },
            ..idle_frame(IdleStop::Grey)
        };
        let mut session = Session::new();
        session.mode = Mode::List(Vec::new(), None);
        let commands = session.glass_commands(&mut theme, &frame, Language::En);
        let text = created(&commands, CHAT).and_then(|props| props.meta.as_ref());
        let text = text.map(|meta| meta["text"].clone()).unwrap_or_default();
        assert!(text.starts_with("No helper is set up"), "{text}");
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn every_button_of_the_chat_refuses_a_press_of_a_program() {
        for node in [
            STOP,
            SEND,
            "hud-chat-pick-2",
            ROW,
            CLOSE,
            "hud-row-chat-helper",
        ] {
            assert!(refuses_injected(node), "{node}");
        }
        assert!(!refuses_injected(HINT), "the hint is no button");
    }

    #[test]
    fn the_plain_header_says_no_helper_and_a_waiting_question_whole_in_its_lines() {
        let (theme, _, cache) = crate::tests::loaded("plain-no-helper");
        for area in [[0, 0, 1280, 770], [0, 0, 1024, 738]] {
            let frame = Frame {
                area,
                size: [area[2], area[3] + 30],
                look: Look::default(),
                tip: None,
                ..idle_frame(IdleStop::Hide)
            };
            let room = f64::from(frame.rect()[2] - 2 * PAD);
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
                let parts = session.parts(&theme, &frame, language);
                let lines: Vec<&str> = parts.header.lines().collect();
                assert_eq!(lines.join(" "), whole);
                for line in &lines {
                    let width = theme.text_width(line, Font::BodyBold);
                    assert!(width <= room, "{line} is {width} wide in {room}");
                }
                let end = f64::from(frame.rect()[2] - PAD - BUTTON[0] - GAP - PAD);
                let widest = lines.iter().map(|l| theme.text_width(l, Font::BodyBold));
                let widest = widest.fold(0.0, f64::max);
                let below = PAD + LINE * i32::try_from(lines.len()).unwrap_or(1) + GAP;
                assert!(
                    parts.top_row >= below || widest <= end,
                    "{lines:?} lies under Close at {}",
                    parts.top_row
                );
            }
        }
        let _ = std::fs::remove_dir_all(cache);
    }

    /// Whether the words of older and of newer messages take a click.
    fn turns(session: &mut Session, theme: &mut Theme, frame: &Frame) -> [bool; 2] {
        let commands = session.commands(theme, frame, (Language::En, false));
        [OLDER, NEWER].map(|node| {
            commands.iter().any(|command| match command {
                Command::Create { id, props, .. } => {
                    id == node && props.input == Some(InputMode::Accept)
                }
                _ => false,
            })
        })
    }

    /// The words that messages are hidden above and below look like
    /// buttons, and are: older messages, view by view, and the newest at
    /// once.
    #[test]
    fn the_words_of_hidden_messages_take_a_click_in_every_style() {
        let (mut theme, _, cache) = crate::tests::loaded("hidden-words");
        let mut frames = plain_frames();
        frames.extend(frames.clone().into_iter().map(|mut frame| {
            frame.look.style = ChatStyle::Glass;
            frame
        }));
        frames.push(xp_frame(28));
        let entries: Vec<serde_json::Value> = (1..=80)
            .map(|n| serde_json::json!({"seq": n, "role": "agent", "text": format!("no {n}")}))
            .collect();
        for frame in frames {
            let case = format!("{:?} {:?}", frame.look.style, frame.look.width);
            let mut session = chat_session("x");
            (session.transcript).apply(&serde_json::json!({"seq": 80, "entries": entries}));
            assert_eq!(
                turns(&mut session, &mut theme, &frame),
                [true, false],
                "{case}"
            );
            assert!(session.turned(true), "{case}");
            assert_eq!(
                turns(&mut session, &mut theme, &frame),
                [true, true],
                "{case}"
            );
            assert!(session.turned(false), "{case}");
        }
        let _ = std::fs::remove_dir_all(cache);
    }

    fn long_prompt() -> String {
        let words = "Please tidy the notes folder and sort every item by its date";
        let mut prompt = String::from("Read this first.\nThen ");
        while prompt.chars().count() < 1800 {
            prompt.push_str(words);
            prompt.push_str(".\n");
        }
        prompt
    }

    fn chat_session(task: &str) -> Session {
        let mut session = Session::new();
        session.mode = Mode::Chat("coder".into());
        session.status.state = "working".into();
        session.status.task = task.into();
        session
    }

    fn plain_frames() -> Vec<Frame> {
        let styles = [ChatStyle::Plain, ChatStyle::Bubble];
        let widths = [None, Some(240)];
        let areas = [[0, 0, 1280, 770], [0, 0, 1024, 738]];
        let mut frames = Vec::new();
        for (style, width, area) in product(&styles, &widths, &areas) {
            frames.push(Frame {
                area,
                size: [area[2], area[3] + 30],
                look: Look {
                    style,
                    width,
                    ..Look::default()
                },
                ..idle_frame(IdleStop::Hide)
            });
        }
        frames
    }

    fn product<A: Copy, B: Copy, C: Copy>(a: &[A], b: &[B], c: &[C]) -> Vec<(A, B, C)> {
        a.iter()
            .flat_map(|&x| {
                b.iter()
                    .flat_map(move |&y| c.iter().map(move |&z| (x, y, z)))
            })
            .collect()
    }

    #[test]
    fn a_long_prompt_keeps_the_header_of_every_plain_look_at_two_lines() {
        let (theme, _, cache) = crate::tests::loaded("plain-long-prompt");
        let prompt = long_prompt();
        let named = chat_session("x").header(Language::En);
        let named = named.trim_end_matches('x');
        for frame in plain_frames() {
            let case = format!(
                "{:?} {:?} {:?}",
                frame.look.style, frame.look.width, frame.area
            );
            let room = f64::from(frame.rect()[2] - 2 * PAD);
            let mut idle = Session::new();
            idle.mode = Mode::List(Vec::new(), None);
            let two = idle.parts(&theme, &frame, Language::En);
            assert_eq!(two.header.lines().count(), 2, "{case}");
            let parts = chat_session(&prompt).parts(&theme, &frame, Language::En);
            let lines: Vec<&str> = parts.header.lines().collect();
            assert!(lines.len() <= 2, "{case}: {} lines", lines.len());
            assert!(lines.join(" ").starts_with(named), "{case}: {lines:?}");
            assert!(
                lines.last().is_some_and(|l| l.ends_with('\u{2026}')),
                "{case}"
            );
            let widest = lines.iter().map(|l| theme.text_width(l, Font::BodyBold));
            let widest = widest.fold(0.0, f64::max);
            assert!(
                widest <= room,
                "{case}: {lines:?} is {widest} wide in {room}"
            );
            assert_eq!(parts.top_row, two.top_row, "{case}: Stop and Close move");
            assert_eq!(parts.body_top, two.body_top, "{case}: the transcript moves");
            assert!(parts.top_row + BUTTON[1] < parts.rect[3], "{case}");
        }
        let _ = std::fs::remove_dir_all(cache);
    }

    /// A pasted blob without spaces costs the lines that show, not the
    /// whole paste: the width is measured a bounded number of times.
    #[test]
    fn a_long_paste_without_spaces_is_measured_only_for_the_lines_shown() {
        let blob = "x".repeat(20_000);
        let calls = std::cell::Cell::new(0_usize);
        let lines = capped(&blob, 200.0, HEADER_LINES, |line| {
            calls.set(calls.get() + 1);
            7.0 * f64::from(u32::try_from(line.chars().count()).unwrap_or(u32::MAX))
        });
        assert_eq!(lines.len(), HEADER_LINES);
        assert!(lines[1].ends_with('\u{2026}'), "{lines:?}");
        assert!(calls.get() < 500, "{} width calls", calls.get());
    }

    /// Close stands in the line of the title, and no title runs under it or
    /// under Stop; a narrow chat keeps the buttons in a row of their own.
    #[test]
    fn the_buttons_stand_in_the_line_of_the_title_and_cover_none_of_it() {
        let (theme, _, cache) = crate::tests::loaded("plain-title-line");
        for frame in plain_frames() {
            let width = frame.rect()[2];
            let parts = chat_session(&long_prompt()).parts(&theme, &frame, Language::En);
            let widest = parts
                .header
                .lines()
                .map(|l| theme.text_width(l, Font::BodyBold));
            let end = f64::from(PAD) + widest.fold(0.0, f64::max);
            let stop = f64::from(width - PAD - 2 * BUTTON[0] - GAP);
            let narrow = width < 300;
            assert_eq!(parts.top_row > PAD, narrow, "{width} wide");
            assert!(narrow || end <= stop, "{end} runs under Stop at {stop}");
        }
        let _ = std::fs::remove_dir_all(cache);
    }

    /// Stop, Close and the transcript stand still when a run starts or
    /// its step count appears: the header keeps two lines of room.
    #[test]
    fn stop_and_close_keep_their_row_for_no_task_a_short_task_and_a_long_one() {
        let (theme, _, cache) = crate::tests::loaded("plain-fixed-header");
        let mut stepped = chat_session("Tidy notes");
        stepped.status.steps = Some((3, 5));
        let mut sessions = [
            chat_session(""),
            chat_session("Tidy notes"),
            stepped,
            chat_session(&long_prompt()),
        ];
        for frame in plain_frames() {
            let case = format!(
                "{:?} {:?} {:?}",
                frame.look.style, frame.look.width, frame.area
            );
            let rows: Vec<(i32, i32)> = (sessions.iter_mut())
                .map(|s| s.parts(&theme, &frame, Language::En))
                .map(|p| (p.top_row, p.body_top))
                .collect();
            assert!(rows.iter().all(|r| *r == rows[0]), "{case}: {rows:?}");
        }
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn the_meta_calls_a_header_line_cut_at_the_bottom_not_whole() {
        let (theme, _, cache) = crate::tests::loaded("plain-cut-bottom");
        let mut session = Session::new();
        session.mode = Mode::List(Vec::new(), None);
        let frame = Frame {
            look: Look::default(),
            tip: None,
            ..idle_frame(IdleStop::Hide)
        };
        let mut parts = session.parts(&theme, &frame, Language::En);
        let lines: Vec<String> = parts.header.lines().map(str::to_owned).collect();
        assert_eq!(lines.len(), 2);
        parts.rect[3] = PAD + LINE + LINE / 2;
        let shown = shown_lines(&theme, &parts, parts.rect[2]);
        let shown: Vec<&str> = shown.lines().collect();
        assert_eq!(shown[0], lines[0]);
        assert_ne!(
            shown[1], lines[1],
            "a line cut at the bottom is called whole"
        );
        assert!(shown[1].ends_with('\u{2026}'), "{}", shown[1]);
        let _ = std::fs::remove_dir_all(cache);
    }
}
