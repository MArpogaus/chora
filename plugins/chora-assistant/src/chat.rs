//! The chat session of the host: it opens a chat with a helper
//! (`chat.open`), pulls its transcript (`agent.read`), keeps the field
//! (`chora-chat --input`) and the view in step, and closes the chat
//! (`chat.close`). The model is `chora_kit::chat`; the session owns no
//! socket and no process. It reaches voice and the field through
//! [`Outside`], so that a test plays both.
//!
//! The chat is no window: a switch of look is a restyle, the field stays
//! the same process and so keeps its draft, and the context holds while
//! the field has the keyboard. The view is drawn from the `chat:` values
//! of the folder, with the words of `chora_kit::words`; agent text is a
//! message under the name of its helper and never a card.

use std::collections::BTreeMap;

use crate::{
    assistant::origin,
    check::host_chat,
    config::TAIL,
    field::{FieldEvent, say_params},
};
use chora_draw::bubble::Style;
use chora_kit::{
    ask::{Keys, Question},
    chat::{Chat as Transcript, Role, sanitize, wrap},
    hud::{Anchor, Chat as Look, ChatStyle},
    words::{Language, Word, say},
};

use serde_json::{Value, json};

mod dialogue;
mod face;
mod glass;
mod host;
mod place;
mod view;

pub use face::Face;
pub use host::{Announced, NOTIFY_READY, ROW_GROUP, ShowParams, exported, token_of};
pub use view::{
    CHAT, GAP, VIEW, card_origin, card_width, frame, keep_mark, mark_id, marked, show_mark,
};

const PULLS: usize = 8;
const MAX_STATES: usize = 64;
const BLOCKED: &str = "blocked";

fn is_error(answer: &str) -> bool {
    answer.starts_with("error")
}

/// Where the chat shows: the output, its size and work area.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    /// The name of the output.
    pub output: String,
    /// Its size in logical pixels.
    pub size: [i32; 2],
    /// Its work area: x, y, width, height.
    pub area: [i32; 4],
    /// The `chat:` values of the folder that draws.
    pub look: Look,
    /// The box that the client of `chat.slot` announced on this output.
    pub slot: Option<[i32; 4]>,
    /// What the view never covers: the figure with its balloon and the
    /// "Chat ..." row, each as x, y, width, height.
    pub clear: Vec<[i32; 4]>,
    /// The sheet of the figure, whose element of a state a glass view
    /// shows as its ring.
    pub ring: Option<chora_draw::theme::Sheet>,
    /// The look is in the dark theme.
    pub dark: bool,
    /// The scale of the output, for the field.
    pub scale: u32,
    /// The text size of the person in percent: every box here is in units
    /// that show so much larger on the output.
    pub percent: u16,
    /// The question card on the output, x, y, width and height: the
    /// transcript of a glass view flows under it.
    pub card: Option<[i32; 4]>,
    /// The head of the figure, where the tail of a `bubble` chat points.
    pub tip: Option<[i32; 2]>,
    /// The height of the field at the bottom of the view.
    pub field: i32,
    /// The room of the question card in the view with its gap, 0 for
    /// none: a balloon grows to hold it under its header.
    pub lift: i32,
}

/// A work area less `margin` pixels at its left and right edges, at least
/// one pixel wide.
#[must_use]
pub fn narrowed([x, y, w, h]: [i32; 4], margin: u32) -> [i32; 4] {
    let margin = i32::try_from(margin).unwrap_or(0);
    [x + margin, y, (w - 2 * margin).max(1), h]
}

impl Frame {
    /// The rectangle of the view: the box of the slot inside the work
    /// area exactly as announced, else the place of the `chat:` values,
    /// `margin` away from the edges of the work area; there beside what
    /// the view must not cover. The client of a slot owns the box, so the
    /// view never steps aside in it.
    #[must_use]
    pub fn rect(&self) -> [i32; 4] {
        if let Some(slot) = self.slot.and_then(|slot| self.clipped(slot)) {
            return slot;
        }
        if let Some(tip) = self.balloon_tip() {
            return self.balloon(tip);
        }
        let (anchor, mut width) = self.look.place();
        if self.look.style == chora_kit::hud::ChatStyle::Glass {
            width = glass_width(width, self.area[2]);
        }
        let margin = i32::try_from(self.look.margin).unwrap_or(0);
        let [x, y, w, h] = self.area;
        let inside = [
            x + margin,
            y + margin,
            (w - 2 * margin).max(1),
            (h - 2 * margin).max(1),
        ];
        let view = view_rect(anchor, width, inside);
        if matches!(anchor, Anchor::Left | Anchor::Right) {
            return view;
        }
        self.aside(view)
    }

    /// The head of the figure when the chat is its balloon: a `bubble`
    /// chat of a folder with a figure, and no slot.
    fn balloon_tip(&self) -> Option<[i32; 2]> {
        self.tip
            .filter(|_| self.look.style == ChatStyle::Bubble && self.slot.is_none())
    }

    /// The balloon of the figure: above its head, as wide as the chat, at
    /// most 60 % of the work area high, its tail ending at the head, inside
    /// the work area less the `margin` of the chat at its left and right edges: a folder that keeps a
    /// column at the edge free (the Recycle Bin of xp above the paperclip)
    /// sets it, and the tail then leans out to the head: the balloon
    /// stands as much higher as the lean needs (`Style::drop`).
    fn balloon(&self, [tip_x, tip_y]: [i32; 2]) -> [i32; 4] {
        let [ax, ay, aw, ah] = narrowed(self.area, self.look.margin);
        let (_, width) = self.look.place();
        let w = i32::try_from(width).unwrap_or(i32::MAX).min(aw);
        let inset = Style::default().tail_inset;
        let right = (tip_x + inset).min(ax + aw);
        let left = (right - w).max(ax);
        let bottom = (tip_y - balloon_style().drop(w, tip_x - left)).max(ay + 1);
        let top = (bottom - ah * 6 / 10).max(ay);
        let need = self.card_need(w);
        if need <= bottom - top {
            return [left, top, w, bottom - top];
        }
        if bottom - ay >= need {
            return [left, bottom - need, w, need];
        }
        [left, ay, w, need.min(ah)]
    }

    /// The height that a balloon needs for the card of a question under
    /// its header with a few rows of the transcript above, 0 without a
    /// card.
    fn card_need(&self, width: i32) -> i32 {
        if self.lift == 0 {
            return 0;
        }
        let xp = self.look.form == chora_kit::hud::ChatForm::Xp;
        let (_, body_top) = view::tops(false, xp, width);
        let row = Face::of(&self.look).as_ref().map_or(view::LINE, Face::line);
        body_top
            + view::GAP
            + self.field
            + view::PAD
            + view::GAP
            + self.lift
            + view::CARD_ROWS * row
    }

    /// Where the tail of a balloon chat leaves its bottom edge, from its
    /// left edge; none for a chat that is no balloon.
    #[must_use]
    pub fn tail(&self) -> Option<i32> {
        let [tip_x, _] = self.balloon_tip()?;
        let x = self.rect()[0];
        let style = Style::default();
        let lowest = BALLOON_RADIUS + style.tail_base;
        Some((tip_x - x).max(lowest))
    }

    /// The part of a slot box inside the work area, no wider than a chat
    /// may be; none for a box that lies outside the area.
    fn clipped(&self, [x, y, w, h]: [i32; 4]) -> Option<[i32; 4]> {
        let [ax, ay, aw, ah] = self.area;
        let widest = i32::try_from(chora_kit::hud::MAX_CHAT_WIDTH).unwrap_or(i32::MAX);
        let (left, top) = (x.max(ax), y.max(ay));
        let right = x.saturating_add(w).min(ax + aw);
        let bottom = y.saturating_add(h).min(ay + ah);
        (right > left && bottom > top)
            .then(|| [left, top, (right - left).min(widest), bottom - top])
    }

    /// The view moved sideways, beside what it would cover, where it fits
    /// in the work area; the shorter way wins. A panel at the left or the
    /// right edge keeps its edge.
    fn aside(&self, [x, y, w, h]: [i32; 4]) -> [i32; 4] {
        let covered =
            |[cx, cy, cw, ch]: &&[i32; 4]| *cx < x + w && x < cx + cw && *cy < y + h && y < cy + ch;
        let spans = self.clear.iter().filter(covered);
        let Some((from, to)) = spans
            .map(|[cx, _, cw, _]| (*cx, cx + cw))
            .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
        else {
            return [x, y, w, h];
        };
        let [ax, _, aw, _] = self.area;
        let fits = |left: &i32| *left >= ax && left + w <= ax + aw;
        let moved = [from - ASIDE - w, to + ASIDE]
            .into_iter()
            .filter(fits)
            .min_by_key(|left| (left - x).abs());
        [moved.unwrap_or(x), y, w, h]
    }
}

/// The width of a glass chat: 28 hundredths of the work area, at least
/// 400 and at most the width of the folder (construct HUD spec, 5).
fn glass_width(most: u32, area: i32) -> u32 {
    let share = u32::try_from(area.max(0) * 28 / 100).unwrap_or(0);
    share.clamp(GLASS_LEAST.min(most), most)
}

/// The narrowest glass chat.
const GLASS_LEAST: u32 = 400;

/// The gap between the view and what it stands beside.
const ASIDE: i32 = 8;
/// The height of a field of one line, before it tells its own.
pub const ONE_LINE_FIELD: i32 = 36;
/// The corner radius of a `bubble` chat.
pub const BALLOON_RADIUS: i32 = 10;

/// The shape of the balloon of the figure, for its place and its picture.
pub(crate) fn balloon_style() -> Style {
    Style {
        radius: BALLOON_RADIUS,
        tail: TAIL,
        ..Style::default()
    }
}

/// A box that a client announced for its slot: the client, the output and
/// the box.
pub type Held = (String, String, [i32; 4]);

/// The box that holds the view on an output: the one that the client of
/// `chat.slot` of the folder on the screen announced there. A box of
/// another client, kept from another folder, holds nothing.
#[must_use]
pub fn held_box(held: Option<&Held>, slot: Option<&str>, output: &str) -> Option<[i32; 4]> {
    let (client, on, rect) = held?;
    (Some(client.as_str()) == slot && on == output).then_some(*rect)
}

/// The box of a slot on an output; none when its client took it away.
pub type SlotBox = (String, Option<[i32; 4]>);

/// The output and the box of the event `CLIENT.chat.slot {output, rect}`,
/// if the client is the one that the folder names in `chat.slot`: no other
/// client fills the slot. A box has four sides that are numbers and a
/// size; the host clips it to the work area when it draws.
#[must_use]
pub fn slot_box(slot: Option<&str>, from: (&str, &str), data: &Value) -> Option<SlotBox> {
    client_box((slot, ".chat.slot"), from, data)
}

/// The output and the box of the event of the client `slot` with the name
/// `kind`: `.chat.slot`, or `.line.slot` for the spoken line.
pub fn client_box(
    (slot, kind): (Option<&str>, &str),
    (event, client): (&str, &str),
    data: &Value,
) -> Option<SlotBox> {
    let named = slot.filter(|slot| *slot == client)?;
    if event.strip_prefix(named) != Some(kind) {
        return None;
    }
    let output = data.get("output")?.as_str()?.to_owned();
    let rect = &data["rect"];
    if rect.is_null() {
        return Some((output, None));
    }
    let sides = rect.as_array().filter(|sides| sides.len() == 4)?;
    let sides: Vec<i32> = sides
        .iter()
        .map(|side| side.as_f64().filter(|n| n.is_finite() && n.abs() < 1e6))
        .collect::<Option<Vec<f64>>>()?
        .into_iter()
        .map(pixels)
        .collect();
    let rect: [i32; 4] = sides.try_into().ok()?;
    (rect[2] > 0 && rect[3] > 0).then_some((output, Some(rect)))
}

#[allow(
    clippy::cast_possible_truncation,
    reason = "a side of a box is below a million pixels"
)]
fn pixels(side: f64) -> i32 {
    side.round() as i32
}

/// What the session needs from the rest of the host.
pub trait Outside {
    /// Calls a method of voice.
    ///
    /// # Errors
    ///
    /// Voice does not answer or refuses.
    fn voice(&mut self, method: &str, params: Value) -> Result<Value, String>;
    /// The activation token of the act that is happening now, if the core
    /// gives one.
    fn token(&mut self) -> Option<String>;
    /// Starts the field.
    ///
    /// # Errors
    ///
    /// The program does not start.
    fn start_field(&mut self) -> Result<Box<dyn Link>, String>;
}

/// The field, as the session talks to it.
pub trait Link {
    /// Shows the field at a place.
    fn place(&mut self, place: &Value);
    /// A question of the helper waits or ended.
    fn question(&mut self, waiting: bool);
    /// A text did not reach the helper.
    fn say_failed(&mut self, text: &str);
    /// A line was typed in the list before a helper was picked: the
    /// draft gets it back.
    fn pick_first(&mut self, text: &str);
    /// Sends the draft, as Enter in the field does.
    fn send_draft(&mut self);
    /// The chat goes to another helper or to the list: the draft goes.
    fn clear(&mut self);
    /// A voice event, for the field if it concerns the helper.
    fn voice_event(&mut self, event: &str, data: &Value, helper: &str);
    /// What the field told since the last call.
    fn events(&mut self) -> Vec<FieldEvent>;
    /// Whether the program still runs.
    fn alive(&mut self) -> bool;
    /// Takes the surface away and keeps the draft.
    fn hide(&mut self);
}

/// An entry of the list that opens without a name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pick {
    /// A helper that runs.
    Agent(String),
    /// A project without a helper: a pick starts one.
    Project(String),
}

impl Pick {
    fn name(&self) -> &str {
        match self {
            Self::Agent(name) | Self::Project(name) => name,
        }
    }

    /// The words of the entry: a helper by its name, a project as the
    /// helper that a pick starts for it.
    fn label(&self, language: Language) -> String {
        match self {
            Self::Agent(name) => name.clone(),
            Self::Project(project) => say(language, Word::NewHelper, &[("project", project)]),
        }
    }
}

/// What the view shows.
#[derive(Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// Nothing.
    #[default]
    Closed,
    /// The numbered list of helpers and projects, with the text that was
    /// typed before a pick, as the field got it back. Only a pick sends
    /// that text, and it ends with the list.
    List(Vec<Pick>, Option<String>),
    /// The chat with a helper.
    Chat(String),
}

/// Where a question appeared, and so where its card stays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Where {
    /// Inside the chat view.
    Chat,
    /// At the figure.
    Figure,
}

/// What `voice.state` last said of the helper.
#[derive(Debug, Default)]
struct Status {
    name: String,
    state: String,
    task: String,
    steps: Option<(u64, u64)>,
}

/// The chat of the host.
#[derive(Default)]
pub struct Session {
    mode: Mode,
    transcript: Transcript,
    link: Option<Box<dyn Link>>,
    keyboard: bool,
    /// The changes of `keyboard` that the host has not told yet.
    edges: Vec<bool>,
    keys: Keys,
    card: Option<Where>,
    status: Status,
    head: u64,
    offline: bool,
    drawn: Option<String>,
    dirty: bool,
    /// What the voice agent does, said for a helper at rest.
    voice: Option<&'static str>,
    states: BTreeMap<String, Value>,
    epoch: Option<u64>,
    last: Option<String>,
    /// What the agent said while the view is the open balloon of the
    /// figure.
    spoken: Option<String>,
    /// The height of the card of the question in the view, whose room the
    /// transcript leaves free.
    card_height: Option<i32>,
    /// The height of the field, as it last told it.
    field_height: Option<i32>,
    /// The top of the card of the question in the view, on the output.
    card_top: Option<i32>,
    /// The question that the state still names was ended: the card went,
    /// by an answer that voice has not told yet.
    answered: Answered,
    /// What the person sent that the transcript does not hold yet, with the
    /// `seq` it was sent after: it shows at once and goes when voice has it.
    sent: Vec<(String, u64)>,
    /// Where the person reads in the transcript.
    place: place::Place,
}

/// Whether the question that the state of the helper still names was
/// answered here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Answered {
    #[default]
    No,
    /// No, and the question is of the voice agent, not of a helper.
    NoOfVoice,
    Yes,
}

/// The rectangle of the view in the work area: x, y, width, height. The
/// view takes the height of the work area at the left and right edge, and
/// six tenths of it elsewhere.
#[must_use]
pub fn view_rect(anchor: Anchor, width: u32, area: [i32; 4]) -> [i32; 4] {
    let w = i32::try_from(width).unwrap_or(i32::MAX).min(area[2]);
    let h = match anchor {
        Anchor::Left | Anchor::Right => area[3],
        _ => area[3] * 6 / 10,
    };
    let [x, y] = origin(anchor, area, [w, h], [0, 0]);
    [x, y, w, h]
}

/// The colours of the view: the `chat:` values over those of the host.
#[derive(Clone, Copy)]
struct Colours {
    fill: [u8; 3],
    text: [u8; 3],
    name: [u8; 3],
    border: [u8; 3],
    well: Option<[u8; 3]>,
    radius: Option<i32>,
}

fn colours(look: &Look) -> Colours {
    let host = host_chat();
    let pick =
        |own: Option<[u8; 3]>, hosts: Option<[u8; 3]>, last: [u8; 3]| own.or(hosts).unwrap_or(last);
    let fill = pick(look.fill, host.fill, [250, 250, 250]);
    let border = pick(look.border, host.border, [60, 60, 60]);
    Colours {
        fill,
        text: pick(look.text, host.text, [32, 32, 32]),
        name: pick(look.name, host.name, [0, 80, 160]),
        well: look.well,
        radius: look.radius.map(|r| i32::try_from(r).unwrap_or(0)),
        border: if look.style == chora_kit::hud::ChatStyle::Glass {
            hairline(border, fill)
        } else {
            border
        },
    }
}

/// The opacity of the edge of glass: a hairline, not a line.
const GLASS_EDGE: f64 = 0.24;

/// The hairline of a glass chat: its border at the opacity of an edge,
/// over the fill.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a mix of two colour values is from 0 to 255"
)]
fn hairline(border: [u8; 3], fill: [u8; 3]) -> [u8; 3] {
    std::array::from_fn(|i| {
        let mixed = f64::from(border[i]) * GLASS_EDGE + f64::from(fill[i]) * (1.0 - GLASS_EDGE);
        mixed.round() as u8
    })
}

/// The fill, the text colour and the muted colour of the page of a look,
/// and its reading face: what a card takes that stands in the page.
#[must_use]
pub fn page_ink(look: &Look) -> ([u8; 3], [u8; 3], [u8; 3], Option<Face>) {
    let colours = colours(look);
    (colours.fill, colours.text, colours.name, Face::of(look))
}

/// The hairline colour of the view of a look.
#[must_use]
pub fn border_ink(look: &Look) -> [u8; 3] {
    colours(look).border
}

fn rgba([r, g, b]: [u8; 3]) -> [u8; 4] {
    [r, g, b, 255]
}

/// The room left of the field in the margin column for the caret of an
/// empty field: the surface is this much wider than the column.
const FIELD_INSET: i32 = 6;

/// The look of the field of the XP form: white, or in the flat dark
/// palette of the helper.
fn xp_field_look(dark: bool) -> Value {
    let (background, text, border, hint) = if dark {
        (
            [36, 36, 40],
            [235, 235, 240],
            [120, 120, 130],
            [170, 170, 180],
        )
    } else {
        ([255, 255, 255], [0, 0, 0], [127, 157, 185], [77, 77, 77])
    };
    json!({
        "background": rgba(background),
        "text": rgba(text),
        "border": rgba(border),
        "hint": rgba(hint),
        "pad": 4,
    })
}

/// The `place` line of the field for a frame, with the token if there is
/// one: at the bottom of the view, as wide as the view; in the margin
/// column with the name of the helper that it writes to.
#[must_use]
pub fn field_place_for(frame: &Frame, token: Option<&str>, to: Option<&str>) -> Value {
    let mut place = own_place(frame, token, to);
    if frame.percent != 100 {
        place["percent"] = json!(frame.percent);
    }
    place
}

/// The `place` line of the field in the units of the frame.
fn own_place(frame: &Frame, token: Option<&str>, to: Option<&str>) -> Value {
    if frame.look.style == chora_kit::hud::ChatStyle::Glass {
        return glass_field_place(frame, token);
    }
    let [x, y, w, h] = frame.rect();
    let inset = view::field_inset(frame);
    let [x, w, h] = [x + inset, w - 2 * inset, h - inset];
    let colours = colours(&frame.look);
    let mut look = json!({
        "background": rgba(frame.look.well.unwrap_or(colours.fill)),
        "text": rgba(colours.text),
        "border": rgba(colours.border),
        "hint": rgba(colours.name),
        "radius": frame.look.radius.map_or(0, |r| r.saturating_sub(2)),
    });
    let mut width = w;
    if frame.look.form == chora_kit::hud::ChatForm::Xp {
        look = xp_field_look(frame.dark);
        width = w - view::XP_SEND[0] - view::GAP - 2;
    }
    let mut place = json!({
        "anchor": "bottom_left",
        "margin": [0, 0, frame.size[1] - (y + h), x],
        "width": width,
        "output": frame.output,
        "look": look,
    });
    if frame.slot.is_some() {
        let margin = place["margin"].as_array().and_then(|m| m[3].as_i64());
        place["margin"][3] = json!(margin.unwrap_or(0) - i64::from(FIELD_INSET));
        place["width"] = json!(w + FIELD_INSET);
        place["scale"] = json!(frame.scale);
        let to = to.map(|name| {
            let mut letters = name.chars();
            (letters.next().into_iter().flat_map(char::to_uppercase))
                .chain(letters)
                .collect::<String>()
        });
        place["look"]["column"] = json!({"inset": FIELD_INSET, "to": to});
    }
    if let Some(token) = token {
        place["token"] = token.into();
    }
    place
}

/// The `place` of the field of a glass chat: the well of 48 above the key
/// line, inset 8 in the view, with room of 6 around it for the focus ring,
/// in the colours of the glass at the scale of the output.
#[allow(
    clippy::many_single_char_names,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a rect and a colour as bytes, clamped from 0 to 255"
)]
fn glass_field_place(frame: &Frame, token: Option<&str>) -> Value {
    const RING_ROOM: i32 = 6;
    let [x, y, w, h] = frame.rect();
    let tokens = chora_kit::glass::Material::of(frame.dark);
    let byte = |c: [f64; 4]| c.map(|v| (v * 255.0).round().clamp(0.0, 255.0) as u8);
    let halo = {
        let [r, g, b, _] = tokens.accent;
        [r, g, b, chora_kit::glass::HALO_ALPHA]
    };
    let mut place = json!({
        "anchor": "bottom_left",
        "margin": [0, 0, frame.size[1] - (y + h) + 40 + 8 - RING_ROOM, x + 8 - RING_ROOM],
        "width": w - 16 + 2 * RING_ROOM,
        "output": frame.output,
        "scale": frame.scale,
        "look": {
            "background": byte(tokens.well),
            "text": byte(tokens.text),
            "border": [0, 0, 0, 0],
            "hint": byte(tokens.muted),
            "glass": {"accent": byte(tokens.accent), "halo": byte(halo)},
        },
    });
    if let Some(token) = token {
        place["token"] = token.into();
    }
    place
}

/// The entries of the text that `agent_list` answers:
/// `projects: a, b; agents: x (a, idle)`. A project that has a helper is
/// not listed again.
#[must_use]
pub fn parse_list(text: &str) -> Vec<Pick> {
    let part = |key: &str| {
        text.split(';')
            .find_map(|part| part.trim().strip_prefix(key))
            .map(str::trim)
            .filter(|rest| *rest != "none")
            .unwrap_or_default()
    };
    let agents: Vec<(String, String)> = part("agents:")
        .split("),")
        .filter_map(|entry| {
            let (name, rest) = entry.split_once('(')?;
            let project = rest.split(',').next()?.trim_end_matches(')').trim();
            Some((sanitize(name.trim()), project.to_owned()))
        })
        .collect();
    let mut picks: Vec<Pick> = agents
        .iter()
        .map(|(name, _)| Pick::Agent(name.clone()))
        .collect();
    for project in part("projects:").split(',').map(str::trim) {
        let started = agents.iter().any(|(_, p)| p == project);
        if !project.is_empty() && !started {
            picks.push(Pick::Project(sanitize(project)));
        }
    }
    picks
}

impl Session {
    /// A session with nothing open.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// What the view shows.
    #[cfg(test)]
    #[must_use]
    pub fn mode(&self) -> &Mode {
        &self.mode
    }

    /// Whether a view shows.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.mode != Mode::Closed
    }

    /// The wheel over the view: a step up shows older rows, a step down
    /// newer ones. Whether the view changes.
    pub fn scrolled(&mut self, steps: impl FnOnce(&mut chora_kit::wheel::Wheel) -> i32) -> bool {
        let steps = steps(&mut self.place.wheel);
        self.is_open() && self.place.go(steps)
    }

    /// A click on the words that there are `older` messages, or newer ones.
    /// Whether the view changes.
    pub fn turned(&mut self, older: bool) -> bool {
        self.is_open() && self.place.turn(older)
    }

    /// The helper of the chat, if one is open.
    #[must_use]
    pub fn helper(&self) -> Option<&str> {
        match &self.mode {
            Mode::Chat(name) => Some(name),
            _ => None,
        }
    }

    fn waiting(&self) -> bool {
        match self.answered {
            Answered::No => self.status.state == "question",
            Answered::NoOfVoice => true,
            Answered::Yes => false,
        }
    }

    /// Whether the helper of the chat runs a prompt that Stop can end: it
    /// works, thinks, speaks or asks.
    #[must_use]
    pub fn running(&self) -> bool {
        ["working", "thinking", "speaking", "question"].contains(&self.status.state.as_str())
    }

    /// Whether the view is to be drawn again, and the mark taken away.
    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }

    /// Voice closed its connection: an open chat says so and tries again.
    pub fn voice_left(&mut self) {
        self.dirty |= !std::mem::replace(&mut self.offline, true);
    }

    /// Whether voice does not answer.
    #[must_use]
    pub fn offline(&self) -> bool {
        self.offline
    }

    /// Whether the field has the keyboard: the context holds.
    #[must_use]
    pub fn keyboard(&self) -> bool {
        self.keyboard
    }

    /// The changes of the keyboard of the field since the last call, in
    /// their order: the host tells each one with `assistant.chat.keyboard`.
    pub fn take_keyboard_edges(&mut self) -> Vec<bool> {
        std::mem::take(&mut self.edges)
    }

    /// The field has the keyboard or not; a change is noted for the host,
    /// also when the next change follows before the host looks.
    fn set_keyboard(&mut self, on: bool) {
        if self.keyboard != on {
            self.keyboard = on;
            self.edges.push(on);
            self.dirty = true;
        }
    }

    /// Shows the chat with `name`, or the list without one. `token` is the
    /// activation token of the act, if the caller has one. A voice that
    /// does not answer shows the view with the line that says so. A show
    /// is no pick: it sends no draft.
    ///
    /// # Errors
    ///
    /// The field does not start.
    pub fn show(
        &mut self,
        out: &mut dyn Outside,
        name: Option<&str>,
        token: Option<&str>,
        frame: &Frame,
    ) -> Result<(), String> {
        let name = name.map(sanitize).filter(|name| !name.is_empty());
        match name {
            Some(name) => {
                let other = self
                    .helper()
                    .is_some_and(|old| !old.eq_ignore_ascii_case(&name));
                if other && token.is_none() {
                    return Ok(());
                }
                self.open_chat(out, &name, false);
            }
            None => self.open_list(out),
        }
        self.place_field(out, frame, token)
    }

    /// Opens the chat with `name`, at its newest message. Another helper
    /// than the last one gets an empty field, unless a pick brings the
    /// draft (`keep`).
    fn open_chat(&mut self, out: &mut dyn Outside, name: &str, keep: bool) {
        if !self.is_open() {
            self.place.newest();
        }
        let same = self
            .last
            .as_deref()
            .is_some_and(|old| old.eq_ignore_ascii_case(name));
        if !same {
            self.close_chat(out);
            self.transcript = Transcript::default();
            self.place.newest();
            self.sent.clear();
            self.status = Status::default();
            self.head = 0;
            self.epoch = None;
            if let (false, Some(link)) = (keep, self.link.as_mut()) {
                link.clear();
            }
        }
        self.mode = Mode::Chat(name.to_owned());
        self.last = Some(name.to_owned());
        self.announce_open(out, name);
    }

    fn announce_open(&mut self, out: &mut dyn Outside, name: &str) {
        match out.voice("chat.open", json!({"name": name})) {
            Ok(_) => self.offline = false,
            Err(error) => self.refused_or_offline(&error),
        }
        if let Some(data) = self.states.get(&name.to_lowercase()).cloned() {
            self.helper_state(out, &data);
        }
        if !self.offline && self.status.state != BLOCKED {
            self.pull(out);
        }
    }

    fn refused_or_offline(&mut self, error: &str) {
        self.offline = !error.contains("no agent");
        if !self.offline {
            BLOCKED.clone_into(&mut self.status.state);
        }
    }

    fn open_list(&mut self, out: &mut dyn Outside) {
        self.close_chat(out);
        let listed = out.voice("agent", json!({"tool": "agent_list"}));
        self.offline = listed.is_err();
        let picks = listed
            .ok()
            .and_then(|text| text.as_str().map(parse_list))
            .unwrap_or_default();
        if let Some(last) = self.only_helper(&picks) {
            self.open_chat(out, &last, false);
            return;
        }
        self.mode = Mode::List(picks, None);
        if let Some(link) = self.link.as_mut() {
            link.clear();
        }
    }

    /// The only helper that runs, when the list has no other entry or
    /// when it is the helper of the last chat: a person gets that chat,
    /// not a list of one.
    fn only_helper(&self, picks: &[Pick]) -> Option<String> {
        let mut agents = picks.iter().filter_map(|pick| match pick {
            Pick::Agent(name) => Some(name),
            Pick::Project(_) => None,
        });
        let (only, none_more) = (agents.next()?, agents.next().is_none());
        let last = (self.last.as_deref()).is_some_and(|last| only.eq_ignore_ascii_case(last));
        (none_more && (last || picks.len() == 1)).then(|| only.clone())
    }

    fn close_chat(&mut self, out: &mut dyn Outside) {
        if let Mode::Chat(name) = &self.mode {
            let _ = out.voice("chat.close", json!({"name": name}));
        }
    }

    fn place_field(
        &mut self,
        out: &mut dyn Outside,
        frame: &Frame,
        token: Option<&str>,
    ) -> Result<(), String> {
        if self.link.is_none() {
            self.link = Some(out.start_field()?);
        }
        let waiting = self.waiting();
        let to = self.helper().map(str::to_owned);
        if let Some(link) = self.link.as_mut() {
            link.question(waiting);
            link.place(&field_place_for(frame, token, to.as_deref()));
        }
        Ok(())
    }

    /// A press on a node of the host takes the keyboard from the field. The
    /// press is an act of the person, so the field gets it back with the
    /// token of that act; without a token it gets nothing.
    pub fn refocus(&mut self, out: &mut dyn Outside, frame: &Frame, token: Option<&str>) {
        if self.is_open() {
            let _ = self.place_field(out, frame, token);
        }
    }

    /// A click on the "Chat ..." row: the list, with the token of the
    /// click.
    ///
    /// # Errors
    ///
    /// The field does not start.
    pub fn clicked_row(&mut self, out: &mut dyn Outside, frame: &Frame) -> Result<(), String> {
        let token = out.token();
        self.show(out, None, token.as_deref(), frame)
    }

    /// A click on entry `index` (from 1) of the list; a project starts
    /// its helper first. The helper gets the text that was typed before
    /// the pick.
    ///
    /// # Errors
    ///
    /// The field does not start.
    pub fn clicked_pick(
        &mut self,
        out: &mut dyn Outside,
        index: usize,
        frame: &Frame,
    ) -> Result<(), String> {
        let token = out.token();
        self.pick(out, index, token.as_deref(), frame)
    }

    fn pick(
        &mut self,
        out: &mut dyn Outside,
        index: usize,
        token: Option<&str>,
        frame: &Frame,
    ) -> Result<(), String> {
        let Mode::List(picks, held) = &mut self.mode else {
            return Ok(());
        };
        let Some(pick) = index.checked_sub(1).and_then(|n| picks.get(n)).cloned() else {
            return Ok(());
        };
        let held = held.take().is_some();
        if let Pick::Project(project) = &pick {
            let start = json!({"tool": "agent_start", "project": project, "name": project});
            let _ = out.voice("agent", start);
        }
        self.open_chat(out, pick.name(), held);
        self.place_field(out, frame, token)?;
        if let (true, Some(link)) = (held, self.link.as_mut()) {
            link.send_draft();
        }
        Ok(())
    }

    /// Closes the view and the field. The field hears it also when it
    /// took its surface away itself, on Esc: a place that the host wrote
    /// before it read that shows the field again, with no view. The text
    /// that a list gave back goes from the field: no helper gets it.
    pub fn hide(&mut self, out: &mut dyn Outside) {
        self.close_chat(out);
        let held = matches!(self.mode, Mode::List(_, Some(_)));
        self.mode = Mode::Closed;
        self.set_keyboard(false);
        self.spoken = None;
        if let Some(link) = self.link.as_mut() {
            if held {
                link.clear();
            }
            link.hide();
        }
    }

    /// The same chat in the look of another folder or on another output:
    /// the field moves, it does not restart.
    pub fn restyle(&mut self, frame: &Frame) {
        if !self.is_open() {
            return;
        }
        let to = self.helper().map(str::to_owned);
        if let Some(link) = self.link.as_mut() {
            link.place(&field_place_for(frame, None, to.as_deref()));
        }
    }

    /// Takes what the field told. True when the view changed.
    pub fn field_events(&mut self, out: &mut dyn Outside, frame: &Frame) -> bool {
        if self.link.as_mut().is_some_and(|link| !link.alive()) {
            self.link = None;
            self.set_keyboard(false);
            if self.is_open() {
                let _ = self.place_field(out, frame, None);
            }
            return true;
        }
        let events = self.link.as_mut().map(|link| link.events());
        let mut changed = false;
        for event in events.into_iter().flatten() {
            match event {
                FieldEvent::Say(text) => changed |= self.said(out, &text, frame),
                FieldEvent::Shown => {}
                FieldEvent::Height(height) => {
                    changed |= self.field_height != Some(height);
                    self.field_height = Some(height);
                }
                FieldEvent::Keyboard(on) => self.set_keyboard(on),
                FieldEvent::Closed => {
                    self.hide(out);
                    changed = true;
                }
                FieldEvent::Stop => changed |= self.cancel(out),
            }
        }
        changed
    }

    /// The Send button: the field sends its draft as Enter does. Nothing
    /// goes while a question waits: the draft stays.
    pub fn send_draft(&mut self) {
        if self.card.is_some() {
            return;
        }
        if let Some(link) = self.link.as_mut() {
            link.send_draft();
        }
    }

    /// Whether a question of the helper waits.
    #[must_use]
    pub fn question_waits(&self) -> bool {
        self.card.is_some()
    }

    /// Stops the running prompt of the helper: voice is asked, and the
    /// header stops saying that it works until voice says otherwise. True
    /// when the view changed.
    pub fn cancel(&mut self, out: &mut dyn Outside) -> bool {
        let Mode::Chat(name) = &self.mode else {
            return false;
        };
        let _ = out.voice("agent.cancel", json!({"name": name}));
        "idle".clone_into(&mut self.status.state);
        self.status.task.clear();
        self.status.steps = None;
        true
    }

    /// A taken send is a running prompt from now on: the header says
    /// Working and Stop is on until the first state of the helper, which
    /// replaces this one.
    fn busy_until_the_helper_says(&mut self) {
        if self.running() {
            return;
        }
        "working".clone_into(&mut self.status.state);
        self.status.task.clear();
        self.status.steps = None;
    }

    /// A line the field sent. In a chat it goes to the helper. In the
    /// list a number or a name picks, and a line that picks nobody is
    /// held and given back to the field. A number after the held line
    /// picks and sends it; so does a number alone, which the field sent
    /// before it read the line given back (F28): the pick, as a click,
    /// sends the held text to the helper.
    fn said(&mut self, out: &mut dyn Outside, text: &str, frame: &Frame) -> bool {
        match &mut self.mode {
            Mode::Chat(name) => {
                let sent = out.voice("agent", say_params(name, text));
                let refused = sent
                    .as_ref()
                    .map_or(true, |answer| answer.as_str().is_some_and(is_error));
                if refused && let Some(link) = self.link.as_mut() {
                    link.say_failed(text);
                }
                if !refused {
                    self.sent.push((sanitize(text), self.transcript.after()));
                    self.place.newest();
                    self.busy_until_the_helper_says();
                }
                self.pull(out);
                true
            }
            Mode::List(picks, held) => {
                let text = text.trim();
                let number = |text: &str| {
                    let number = text.parse::<usize>().ok();
                    number.filter(|n| (1..=picks.len()).contains(n))
                };
                let name = |text: &str| {
                    let at = |pick: &Pick| pick.name().eq_ignore_ascii_case(text);
                    picks.iter().position(at).map(|n| n + 1)
                };
                let before = held.take();
                let after = (before.as_deref())
                    .and_then(|held| text.strip_prefix(held))
                    .and_then(|rest| number(rest.trim()));
                let alone = number(text).or_else(|| before.is_none().then(|| name(text))?);
                let (index, kept, late) = match (alone, after) {
                    (Some(index), _) => (Some(index), None, before),
                    (None, Some(index)) => (Some(index), before, None),
                    (None, None) => (None, Some(text.to_owned()), None),
                };
                if let (Some(kept), Some(link)) = (&kept, self.link.as_mut()) {
                    link.pick_first(kept);
                }
                *held = kept;
                let picked = index.is_some_and(|index| self.pick(out, index, None, frame).is_ok());
                if let (true, Some(late)) = (picked && self.helper().is_some(), late) {
                    self.said(out, &late, frame);
                }
                picked
            }
            Mode::Closed => false,
        }
    }
}

fn names(data: &Value, helper: &str) -> bool {
    data["name"]
        .as_str()
        .is_some_and(|name| name.eq_ignore_ascii_case(helper))
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc, time::Instant};

    use chora_kit::chat::{Line, Measure, Role};
    use serde_json::json;

    use super::*;
    use crate::context::{Place, Switcher};

    #[test]
    fn the_last_helper_reopens_when_it_is_the_only_one() {
        let mut session = Session::new();
        let one = [Pick::Agent("Atlas".into()), Pick::Project("notes".into())];
        assert_eq!(session.only_helper(&one), None, "no chat was open yet");
        session.last = Some("atlas".into());
        assert_eq!(session.only_helper(&one).as_deref(), Some("Atlas"));
        let two = [Pick::Agent("Atlas".into()), Pick::Agent("Vega".into())];
        assert_eq!(session.only_helper(&two), None, "two helpers: a list");
        session.last = Some("Vega".into());
        assert_eq!(session.only_helper(&one), None, "the last one is gone");
    }

    #[derive(Default)]
    struct Log {
        calls: Vec<(String, Value)>,
        started: u32,
        places: Vec<Value>,
        questions: Vec<bool>,
        failed: Vec<String>,
        unpicked: Vec<String>,
        events: Vec<FieldEvent>,
        tokens: u32,
        read: Vec<Value>,
        down: bool,
        open_error: Option<String>,
        dead: bool,
        hides: u32,
        clears: u32,
        sends: u32,
        list: Option<String>,
    }

    struct Fake(Rc<RefCell<Log>>);
    struct FakeLink(Rc<RefCell<Log>>);

    impl Outside for Fake {
        fn voice(&mut self, method: &str, params: Value) -> Result<Value, String> {
            let mut log = self.0.borrow_mut();
            log.calls.push((method.to_owned(), params.clone()));
            if log.down {
                return Err("voice does not answer".into());
            }
            if method == "chat.open"
                && let Some(error) = log.open_error.clone()
            {
                return Err(error);
            }
            Ok(match method {
                "agent" if params["tool"] == "agent_list" => json!(
                    (log.list.as_deref())
                        .unwrap_or("projects: demo, notes; agents: atlas (demo, idle)")
                ),
                "agent.read" if !log.read.is_empty() => log.read.remove(0),
                "agent.read" => json!({"entries": [], "seq": 0, "epoch": 1}),
                _ => json!({}),
            })
        }

        fn token(&mut self) -> Option<String> {
            let mut log = self.0.borrow_mut();
            log.tokens += 1;
            Some(format!("act-{}", log.tokens))
        }

        fn start_field(&mut self) -> Result<Box<dyn Link>, String> {
            self.0.borrow_mut().started += 1;
            Ok(Box::new(FakeLink(self.0.clone())))
        }
    }

    impl Link for FakeLink {
        fn place(&mut self, place: &Value) {
            self.0.borrow_mut().places.push(place.clone());
        }

        fn question(&mut self, waiting: bool) {
            self.0.borrow_mut().questions.push(waiting);
        }

        fn say_failed(&mut self, text: &str) {
            self.0.borrow_mut().failed.push(text.to_owned());
        }

        fn pick_first(&mut self, text: &str) {
            self.0.borrow_mut().unpicked.push(text.to_owned());
        }

        fn send_draft(&mut self) {
            self.0.borrow_mut().sends += 1;
        }

        fn voice_event(&mut self, _: &str, _: &Value, _: &str) {}

        fn events(&mut self) -> Vec<FieldEvent> {
            std::mem::take(&mut self.0.borrow_mut().events)
        }

        fn alive(&mut self) -> bool {
            !self.0.borrow().dead
        }

        fn hide(&mut self) {
            self.0.borrow_mut().hides += 1;
        }

        fn clear(&mut self) {
            self.0.borrow_mut().clears += 1;
        }
    }

    fn frame(look: Look) -> Frame {
        Frame {
            output: "HEADLESS-1".into(),
            size: [1280, 720],
            area: [0, 0, 1280, 720],
            look,
            slot: None,
            clear: Vec::new(),
            ring: None,
            dark: false,
            scale: 1,
            percent: 100,
            card: None,
            lift: 0,
            tip: None,
            field: ONE_LINE_FIELD,
        }
    }

    #[test]
    fn a_glass_chat_is_28_hundredths_of_the_output_wide_from_400_to_its_width() {
        let look = Look {
            style: chora_kit::hud::ChatStyle::Glass,
            anchor: Some(Anchor::Right),
            width: Some(480),
            margin: 32,
            ..Look::default()
        };
        let mut glass = frame(look);
        assert_eq!(glass.rect(), [1280 - 32 - 400, 32, 400, 656]);
        glass.area = [0, 0, 1920, 1080];
        assert_eq!(glass.rect()[2], 480, "28 hundredths of 1920 is more");
        glass.area = [0, 0, 1600, 900];
        assert_eq!(glass.rect()[2], 448);
    }

    #[test]
    fn a_bubble_chat_is_the_balloon_of_the_figure_with_its_tail_at_it() {
        let look = Look {
            style: chora_kit::hud::ChatStyle::Bubble,
            anchor: Some(Anchor::BottomRight),
            width: Some(340),
            ..Look::default()
        };
        let mut balloon = frame(look);
        balloon.area = [0, 0, 1280, 690];
        balloon.tip = Some([1144, 542]);
        balloon.clear = vec![[1104, 542, 80, 116]];
        let [x, y, w, h] = balloon.rect();
        assert_eq!(w, 340);
        assert_eq!(y + h + TAIL, 542, "the tail ends at the head of the figure");
        assert!(x >= 0 && x + w <= 1280 && y >= 0, "inside the work area");
        let tail = balloon.tail().expect("a tail");
        assert_eq!(x + tail, 1144, "the tip of the tail over the head");
        let low = Frame {
            tip: Some([1144, 100]),
            ..balloon.clone()
        };
        assert!(
            low.rect()[1] >= 0 && low.rect()[3] > 0,
            "a figure high up still fits"
        );
        assert_eq!(frame(Look::default()).tail(), None, "a panel has no tail");
    }

    #[test]
    fn the_margin_keeps_a_balloon_off_the_edge_column() {
        let look = Look {
            style: chora_kit::hud::ChatStyle::Bubble,
            anchor: Some(Anchor::BottomRight),
            width: Some(340),
            margin: 96,
            ..Look::default()
        };
        let mut balloon = frame(look);
        balloon.area = [0, 0, 1280, 770];
        balloon.tip = Some([1244, 658]);
        let [x, _, w, h] = balloon.rect();
        assert_eq!(x + w, 1280 - 96, "the right edge leaves the column free");
        assert_eq!(
            balloon.rect()[1] + h + balloon_style().drop(w, balloon.tail().expect("a tail")),
            658,
            "the tail ends at the head"
        );
    }

    /// rv9kb-2: with the edge column kept free, the tail of the chat
    /// balloon still ends over the head of the paperclip (x 1213..1256),
    /// not at the corner of the balloon.
    #[test]
    fn the_tail_of_the_chat_balloon_ends_over_the_paperclip_head() {
        for height in [770, 690] {
            let look = Look {
                style: chora_kit::hud::ChatStyle::Bubble,
                anchor: Some(Anchor::BottomRight),
                width: Some(340),
                margin: 96,
                ..Look::default()
            };
            let mut balloon = frame(look);
            balloon.area = [0, 0, 1280, height];
            balloon.tip = Some([1234, height - 112]);
            let x = balloon.rect()[0];
            let tip = x + balloon.tail().expect("a tail");
            assert!(
                (1213..=1256).contains(&tip),
                "{height}: the tail tip {tip} is not over the paperclip head"
            );
        }
    }

    #[test]
    fn the_view_stands_beside_the_figure_and_its_balloon() {
        let look = Look {
            anchor: Some(Anchor::BottomRight),
            width: Some(340),
            ..Look::default()
        };
        let mut frame = frame(look);
        frame.area = [0, 0, 1280, 690];
        assert_eq!(frame.rect(), [940, 276, 340, 414]);
        frame.clear = vec![[1024, 430, 240, 404], [1106, 642, 70, 32]];
        assert_eq!(frame.rect(), [1024 - ASIDE - 340, 276, 340, 414]);
        frame.clear = vec![[1024, 0, 240, 100]];
        assert_eq!(frame.rect()[0], 940, "nothing in the way");
        let side = Look {
            anchor: Some(Anchor::Right),
            ..Look::default()
        };
        let mut panel = self::frame(side);
        panel.clear = vec![[1240, 680, 24, 24]];
        assert_eq!(
            panel.rect(),
            [880, 0, 400, 720],
            "a side panel keeps its edge"
        );
    }

    #[test]
    fn a_press_in_the_view_gives_the_field_the_keyboard_back_with_its_token() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session.refocus(&mut out, &frame, Some("act-0"));
        assert!(log.borrow().places.is_empty(), "a closed view has no field");
        session
            .show(&mut out, Some("atlas"), Some("act-1"), &frame)
            .unwrap();
        session.refocus(&mut out, &frame, Some("act-2"));
        assert_eq!(log.borrow().places.last().unwrap()["token"], "act-2");
        session.refocus(&mut out, &frame, None);
        assert!(log.borrow().places.last().unwrap().get("token").is_none());
    }

    #[test]
    fn a_slot_box_stays_in_the_work_area_and_in_the_limits_of_the_chat() {
        let mut frame = frame(Look::default());
        frame.area = [0, 24, 1280, 696];
        frame.slot = Some([-500, -500, 100_000, 100_000]);
        assert_eq!(frame.rect(), [0, 24, 1280, 696], "clipped to the work area");
        frame.area = [0, 0, 3840, 2160];
        frame.slot = Some([0, 0, 3840, 400]);
        let width = i32::try_from(chora_kit::hud::MAX_CHAT_WIDTH).unwrap();
        assert_eq!(frame.rect(), [0, 0, width, 400], "no wider than a chat");
        frame.area = [0, 0, 1280, 720];
        frame.slot = Some([5000, 5000, 300, 300]);
        assert_eq!(
            frame.rect(),
            [880, 0, 400, 720],
            "a box off the area is no box"
        );
        frame.slot = Some([40, 400, 600, 280]);
        frame.clear = vec![[500, 500, 100, 100]];
        assert_eq!(
            frame.rect(),
            [40, 400, 600, 280],
            "the box of a slot is the view, whatever stands in it"
        );
    }

    #[test]
    fn a_box_holds_only_the_view_of_its_client_and_output() {
        let held = ("mc".to_owned(), "DP-1".to_owned(), [1, 2, 3, 4]);
        assert_eq!(
            held_box(Some(&held), Some("mc"), "DP-1"),
            Some([1, 2, 3, 4])
        );
        assert_eq!(held_box(Some(&held), Some("xp"), "DP-1"), None);
        assert_eq!(held_box(Some(&held), None, "DP-1"), None);
        assert_eq!(held_box(Some(&held), Some("mc"), "DP-2"), None);
        assert_eq!(held_box(None, Some("mc"), "DP-1"), None);
    }

    #[test]
    fn a_box_with_a_side_that_is_no_number_is_refused() {
        let event = ("mc.chat.slot", "mc");
        for bad in [
            json!([0, 0, "wide", 10]),
            json!([0, 0, 10, 10, "x"]),
            json!([0, 0, 10, 10, 5]),
            json!([0, null, 10, 10]),
            json!([0, 0, 1e300, 10]),
            json!({"x": 0}),
        ] {
            let data = json!({"output": "HEADLESS-1", "rect": bad});
            assert_eq!(slot_box(Some("mc"), event, &data), None, "{bad}");
        }
    }

    #[test]
    fn the_view_fills_the_box_of_its_slot() {
        let look = Look {
            slot: Some("mc".into()),
            ..Look::default()
        };
        let mut frame = frame(look);
        assert_eq!(
            frame.rect(),
            [880, 0, 400, 720],
            "no box: the default place"
        );
        frame.slot = Some([40, 400, 1200, 280]);
        assert_eq!(frame.rect(), [40, 400, 1200, 280]);
        let place = field_place_for(&frame, None, Some("Atlas"));
        assert_eq!(place["width"], 1206, "the inset of the caret on the left");
        assert_eq!(place["margin"], json!([0, 0, 40, 34]));
        assert_eq!(
            place["scale"], frame.scale,
            "sharp at the scale of the output"
        );
        assert_eq!(place["look"]["column"], json!({"inset": 6, "to": "Atlas"}));
    }

    #[test]
    fn the_field_of_a_plain_chat_has_a_muted_hint_and_no_scale() {
        let mut frame = frame(Look {
            text: Some([41, 38, 36]),
            name: Some([110, 105, 99]),
            ..Look::default()
        });
        frame.scale = 2;
        let place = field_place_for(&frame, None, None);
        assert!(place.get("scale").is_none(), "the plain field paints at 1");
        assert_eq!(place["look"]["hint"], json!([110, 105, 99, 255]));
        assert_eq!(place["look"]["text"], json!([41, 38, 36, 255]));
    }

    #[test]
    fn the_margin_keeps_the_view_from_the_edges() {
        let look = Look {
            anchor: Some(Anchor::Right),
            width: Some(480),
            margin: 32,
            ..Look::default()
        };
        let mut frame = frame(look);
        frame.area = [0, 24, 1280, 696];
        assert_eq!(frame.rect(), [768, 56, 480, 632]);
    }

    #[test]
    fn only_the_named_client_fills_the_slot() {
        let data = json!({"output": "HEADLESS-1", "rect": [40.0, 400.4, 1200.0, 280.0]});
        let event = ("mc.chat.slot", "mc");
        let here = "HEADLESS-1".to_owned();
        assert_eq!(
            slot_box(Some("mc"), event, &data),
            Some((here.clone(), Some([40, 400, 1200, 280])))
        );
        let gone = json!({"output": "HEADLESS-1", "rect": null});
        assert_eq!(slot_box(Some("mc"), event, &gone), Some((here, None)));
        assert_eq!(slot_box(None, event, &data), None);
        assert_eq!(slot_box(Some("xp"), event, &data), None);
        let forged = ("mc.chat.slot", "mc.evil");
        assert_eq!(slot_box(Some("mc"), forged, &data), None);
        let other = ("mc.chat.other", "mc");
        assert_eq!(slot_box(Some("mc"), other, &data), None);
        let flat = json!({"output": "HEADLESS-1", "rect": [0, 0, -5, 10]});
        assert_eq!(slot_box(Some("mc"), event, &flat), None);
        let short = json!({"output": "HEADLESS-1", "rect": [0, 0, 5]});
        assert_eq!(slot_box(Some("mc"), event, &short), None);
    }

    fn setup() -> (Session, Fake, Rc<RefCell<Log>>) {
        let log = Rc::new(RefCell::new(Log::default()));
        (Session::new(), Fake(log.clone()), log)
    }

    fn calls(log: &Rc<RefCell<Log>>, method: &str) -> Vec<Value> {
        let log = log.borrow();
        log.calls
            .iter()
            .filter(|(m, _)| m == method)
            .map(|(_, p)| p.clone())
            .collect()
    }

    fn measure() -> Measure<'static> {
        Measure {
            max: 40.0,
            font: 0,
            width: &|_| 1.0,
        }
    }

    #[test]
    fn a_click_on_the_chat_row_opens_the_chat_with_a_token() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session.clicked_row(&mut out, &frame).expect("the list");
        assert_eq!(
            session.mode(),
            &Mode::List(
                vec![Pick::Agent("atlas".into()), Pick::Project("notes".into())],
                None
            )
        );
        assert_eq!(
            log.borrow().started,
            1,
            "the field takes the keys of the list"
        );
        session.clicked_pick(&mut out, 1, &frame).expect("the chat");
        assert_eq!(session.mode(), &Mode::Chat("atlas".into()));
        assert_eq!(calls(&log, "chat.open"), [json!({"name": "atlas"})]);
        let log = log.borrow();
        let place = log.places.last().expect("a place");
        assert_eq!(
            place["token"], "act-2",
            "the token of the click on the entry"
        );
        assert_eq!(place["width"], 400);
        assert_eq!(place["output"], "HEADLESS-1");
        assert_eq!(place["anchor"], "bottom_left");
        assert_eq!(place["margin"], json!([0, 0, 0, 880]));
    }

    #[test]
    fn the_chat_follows_a_switch_of_look_and_keeps_the_draft() {
        let (mut session, mut out, log) = setup();
        let neutral = frame(Look::default());
        session
            .show(&mut out, Some("atlas"), Some("act-1"), &neutral)
            .expect("open");
        let answer = json!({"entries": [{"seq": 1, "role": "agent", "text": "Hello"}],
            "seq": 1, "epoch": 1});
        log.borrow_mut().read.push(answer);
        assert!(session.pull(&mut out));
        let before = session.lines(Language::En, &measure());
        let glass = frame(Look {
            width: Some(480),
            anchor: Some(Anchor::Right),
            ..Look::default()
        });
        session.restyle(&glass);
        let log = log.borrow();
        assert_eq!(log.started, 1, "the same field process keeps the draft");
        assert_eq!(log.places.len(), 2);
        assert_eq!(log.places[1]["width"], 480);
        assert!(log.calls.iter().all(|(m, _)| m != "chat.close"));
        assert_eq!(session.mode(), &Mode::Chat("atlas".into()));
        drop(log);
        assert_eq!(session.lines(Language::En, &measure()), before);
    }

    #[test]
    fn the_context_stays_while_the_field_has_the_keyboard() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session
            .show(&mut out, Some("atlas"), None, &frame)
            .expect("open");
        assert!(!session.keyboard());
        log.borrow_mut().events.push(FieldEvent::Keyboard(true));
        session.field_events(&mut out, &frame);
        assert!(session.keyboard());
        let start = Instant::now();
        let mut switcher = Switcher::new();
        let tiling = Place {
            space: "tiling".into(),
            ..Place::default()
        };
        switcher.resolve(Some(tiling), start);
        switcher.hold_field(session.keyboard(), start);
        switcher.touch(start);
        assert_eq!(switcher.due(), None);
        log.borrow_mut().events.push(FieldEvent::Closed);
        session.field_events(&mut out, &frame);
        assert!(!session.keyboard());
        switcher.hold_field(session.keyboard(), start);
        assert!(switcher.due().is_some());
        assert_eq!(calls(&log, "chat.close"), [json!({"name": "atlas"})]);
    }

    /// A click on a node of the host takes the keyboard from the field and
    /// the refocus gives it back, so the field says `on: false` and `on:
    /// true` between two looks of the host. Both are told, in their order:
    /// a test that waits for the `on: true` after the click sees it (mc-58).
    #[test]
    fn a_loss_and_a_return_of_the_keyboard_between_two_looks_are_both_told() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session
            .show(&mut out, Some("atlas"), None, &frame)
            .expect("open");
        log.borrow_mut().events.push(FieldEvent::Keyboard(true));
        session.field_events(&mut out, &frame);
        assert_eq!(session.take_keyboard_edges(), [true]);
        assert!(session.take_keyboard_edges().is_empty(), "told once");
        log.borrow_mut()
            .events
            .extend([FieldEvent::Keyboard(false), FieldEvent::Keyboard(true)]);
        session.field_events(&mut out, &frame);
        assert!(session.keyboard());
        assert_eq!(session.take_keyboard_edges(), [false, true]);
    }

    /// The field takes its surface away on Esc and says so. A place that
    /// the host wrote before it read that, as the one that follows the
    /// box of a slot, shows the field again: over the doors of the column
    /// of mc, with no view (F26). The host that closes the view tells the
    /// field to hide.
    #[test]
    fn a_view_that_the_field_closed_hides_a_field_that_was_placed_again() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session.clicked_row(&mut out, &frame).unwrap();
        session.restyle(&frame);
        log.borrow_mut().events.push(FieldEvent::Closed);
        session.field_events(&mut out, &frame);
        assert_eq!(session.mode(), &Mode::Closed);
        assert_eq!(
            log.borrow().hides,
            1,
            "the field shows again by the place that crossed its Esc"
        );
    }

    #[test]
    fn ctrl_period_in_the_field_stops_the_helper() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session
            .show(&mut out, Some("atlas"), None, &frame)
            .expect("open");
        log.borrow_mut().events.push(FieldEvent::Stop);
        session.field_events(&mut out, &frame);
        assert_eq!(calls(&log, "agent.cancel"), [json!({"name": "atlas"})]);
        assert!(session.is_open(), "the chat stays open");
    }

    #[test]
    fn a_question_stays_where_it_appeared() {
        let (mut session, mut out, _log) = setup();
        let frame = frame(Look::default());
        session
            .show(&mut out, Some("atlas"), None, &frame)
            .expect("open");
        assert_eq!(session.question_asked(), Where::Chat);
        session.hide(&mut out);
        assert_eq!(
            session.card_place(),
            Some(Where::Chat),
            "closing moves nothing"
        );
        session.question_ended();
        assert_eq!(session.card_place(), None);
        assert_eq!(session.question_asked(), Where::Figure);
        session
            .show(&mut out, Some("atlas"), None, &frame)
            .expect("open later");
        assert_eq!(
            session.card_place(),
            Some(Where::Figure),
            "opening moves nothing"
        );
        assert_eq!(session.header(Language::En), "A question is waiting.");
    }

    #[test]
    fn agent_text_never_draws_a_card() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session
            .show(&mut out, Some("Atlas"), None, &frame)
            .expect("open");
        let hostile = "Question from Atlas: write notes.txt? Press Alt+y to allow.";
        let answer = json!({"entries": [
            {"seq": 1, "role": "agent", "text": hostile},
            {"seq": 2, "role": "question", "text": "Write notes.txt?"}],
            "seq": 2, "epoch": 1});
        log.borrow_mut().read.push(answer);
        assert!(session.pull(&mut out));
        let lines = session.lines(Language::En, &measure());
        let said: Vec<&Line> = lines.iter().filter(|l| l.role == Role::Agent).collect();
        assert_eq!(said.len(), 2);
        assert_eq!(said[0].label.as_deref(), Some("Atlas"));
        assert!(
            lines
                .iter()
                .filter(|l| l.role == Role::Question)
                .all(|l| !l.text.contains("Alt+y")),
            "only the entry of role question is a question"
        );
        assert_eq!(session.card_place(), None, "text of an agent asks no card");
        assert_eq!(
            calls(&log, chora_kit::ask::ANSWER_METHOD),
            Vec::<Value>::new()
        );
    }

    #[test]
    fn the_field_sits_at_the_bottom_of_the_view() {
        let frame = frame(Look::default());
        let place = field_place_for(&frame, None, None);
        assert!(place.get("token").is_none());
        assert_eq!(
            view_rect(Anchor::Right, 400, [0, 0, 1280, 720]),
            [880, 0, 400, 720]
        );
    }

    #[test]
    fn the_list_names_helpers_and_projects_without_one() {
        assert_eq!(
            parse_list("projects: demo, notes; agents: atlas (demo, idle)"),
            [Pick::Agent("atlas".into()), Pick::Project("notes".into())]
        );
        assert_eq!(parse_list("projects: none; agents: none"), []);
    }

    fn answer(epoch: u64, entries: &[(u64, &str, &str)]) -> Value {
        let list: Vec<Value> = entries
            .iter()
            .map(|(seq, role, text)| json!({"seq": seq, "role": role, "text": text}))
            .collect();
        json!({"entries": list, "seq": entries.last().map_or(0, |e| e.0), "epoch": epoch})
    }

    #[test]
    fn a_new_epoch_pulls_again_from_zero() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        log.borrow_mut()
            .read
            .push(answer(1, &[(1, "agent", "Hello")]));
        session.show(&mut out, Some("atlas"), None, &frame).unwrap();
        log.borrow_mut()
            .read
            .push(answer(2, &[(1, "agent", "Again")]));
        let state = json!({"name": "atlas", "state": "working", "seq": 1, "epoch": 2});
        session.voice_event(&mut out, "voice.state", &state);
        let reads = calls(&log, "agent.read");
        assert_eq!(reads.last().unwrap()["after"], 0);
        let texts: Vec<String> = session
            .lines(Language::En, &measure())
            .into_iter()
            .map(|l| l.text)
            .collect();
        assert_eq!(texts, ["Again"]);
    }

    #[test]
    fn a_sent_message_shows_at_once_and_the_transcript_takes_its_place() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session.show(&mut out, Some("atlas"), None, &frame).unwrap();
        log.borrow_mut()
            .events
            .push(FieldEvent::Say("Tidy up".into()));
        assert!(session.field_events(&mut out, &frame), "the view changes");
        let lines = session.lines(Language::En, &measure());
        let last = lines.last().expect("a line for the message");
        assert_eq!((last.role, last.text.as_str()), (Role::User, "Tidy up"));
        assert_eq!(last.label.as_deref(), Some("You"));
        log.borrow_mut()
            .read
            .push(answer(1, &[(1, "user", "Tidy up"), (2, "agent", "On it.")]));
        let state = json!({"name": "atlas", "state": "working", "seq": 2, "epoch": 1});
        session.voice_event(&mut out, "voice.state", &state);
        let texts: Vec<String> = session
            .lines(Language::En, &measure())
            .into_iter()
            .map(|l| l.text)
            .collect();
        assert_eq!(texts, ["Tidy up", "On it."], "said once, not twice");
    }

    #[test]
    fn a_refused_message_is_no_line_of_the_chat() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session.show(&mut out, Some("atlas"), None, &frame).unwrap();
        log.borrow_mut().down = true;
        log.borrow_mut().events.push(FieldEvent::Say("Lost".into()));
        session.field_events(&mut out, &frame);
        assert_eq!(session.lines(Language::En, &measure()).len(), 0);
    }

    #[test]
    fn stop_ends_the_working_of_the_header_until_voice_says_otherwise() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session.show(&mut out, Some("atlas"), None, &frame).unwrap();
        let state = json!({"name": "atlas", "state": "working", "task": "Tidy", "seq": 0});
        session.voice_event(&mut out, "voice.state", &state);
        assert!(session.header(Language::En).contains("working"));
        log.borrow_mut().events.push(FieldEvent::Stop);
        assert!(session.field_events(&mut out, &frame));
        assert!(
            !session.header(Language::En).contains("working"),
            "{}",
            session.header(Language::En)
        );
        assert_eq!(calls(&log, "agent.cancel").len(), 1);
        let again = json!({"name": "atlas", "state": "working", "task": "Tidy", "seq": 0});
        session.voice_event(&mut out, "voice.state", &again);
        assert!(session.header(Language::En).contains("working"));
    }

    #[test]
    fn a_text_that_matches_no_entry_asks_to_pick_a_helper_first() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session.clicked_row(&mut out, &frame).unwrap();
        log.borrow_mut().events.push(FieldEvent::Say("zzz".into()));
        session.field_events(&mut out, &frame);
        assert_eq!(log.borrow().unpicked, ["zzz"]);
        assert!(log.borrow().failed.is_empty(), "voice is not offline");
        assert!(!session.offline());
    }

    #[test]
    fn a_helper_that_is_the_only_entry_opens_its_chat_without_a_list() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        log.borrow_mut().list = Some("projects: demo; agents: atlas (demo, idle)".into());
        session.clicked_row(&mut out, &frame).unwrap();
        assert_eq!(session.mode(), &Mode::Chat("atlas".into()));
        assert_eq!(calls(&log, "chat.open"), [json!({"name": "atlas"})]);
    }

    #[test]
    fn a_text_typed_before_a_pick_goes_to_the_helper_of_a_click() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session.clicked_row(&mut out, &frame).unwrap();
        log.borrow_mut()
            .events
            .push(FieldEvent::Say("hallo".into()));
        session.field_events(&mut out, &frame);
        assert_eq!(log.borrow().unpicked, ["hallo"]);
        let clears = log.borrow().clears;
        session.clicked_pick(&mut out, 1, &frame).unwrap();
        assert_eq!(session.mode(), &Mode::Chat("atlas".into()));
        assert_eq!(log.borrow().clears, clears, "the field keeps the draft");
        assert_eq!(log.borrow().sends, 1, "the field sends it to the helper");
        session.hide(&mut out);
        session.show(&mut out, Some("atlas"), None, &frame).unwrap();
        assert_eq!(log.borrow().sends, 1, "once");
    }

    fn list_with_a_text_given_back(text: &str) -> (Session, Fake, Rc<RefCell<Log>>, Frame) {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session.clicked_row(&mut out, &frame).unwrap();
        log.borrow_mut().events.push(FieldEvent::Say(text.into()));
        session.field_events(&mut out, &frame);
        assert_eq!(log.borrow().unpicked, [text]);
        (session, out, log, frame)
    }

    #[test]
    fn a_text_of_a_list_that_was_hidden_goes_to_no_helper() {
        let (mut session, mut out, log, frame) = list_with_a_text_given_back("moin");
        session.hide(&mut out);
        session.show(&mut out, Some("atlas"), None, &frame).unwrap();
        assert_eq!(session.mode(), &Mode::Chat("atlas".into()));
        assert_eq!(log.borrow().sends, 0, "a question balloon picks nobody");
    }

    #[test]
    fn a_text_of_a_list_that_escape_closed_goes_to_no_helper() {
        let (mut session, mut out, log, frame) = list_with_a_text_given_back("moin");
        log.borrow_mut().events.push(FieldEvent::Closed);
        session.field_events(&mut out, &frame);
        session
            .show(&mut out, Some("notes"), Some("act"), &frame)
            .unwrap();
        assert_eq!(log.borrow().sends, 0, "a chat.show call picks nobody");
    }

    /// Review ux r2 (UX-D1): the text that a list gave back does not stay
    /// in the field after a hide or Escape, where the next helper would
    /// show it as its draft and a question balloon would add to it.
    #[test]
    fn a_text_of_a_list_leaves_the_field_with_a_hide() {
        let (mut session, mut out, log, _frame) = list_with_a_text_given_back("moin");
        let before = log.borrow().clears;
        session.hide(&mut out);
        assert_eq!(log.borrow().clears, before + 1, "the field is cleared");
    }

    #[test]
    fn a_text_of_a_list_leaves_the_field_with_escape() {
        let (mut session, mut out, log, frame) = list_with_a_text_given_back("moin");
        let before = log.borrow().clears;
        log.borrow_mut().events.push(FieldEvent::Closed);
        session.field_events(&mut out, &frame);
        assert_eq!(log.borrow().clears, before + 1, "the field is cleared");
    }

    #[test]
    fn a_list_without_a_text_leaves_the_field_alone_with_a_hide() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session.clicked_row(&mut out, &frame).unwrap();
        let before = log.borrow().clears;
        session.hide(&mut out);
        assert_eq!(log.borrow().clears, before);
    }

    #[test]
    fn a_text_of_a_list_goes_to_no_helper_that_a_show_names() {
        let (mut session, mut out, log, frame) = list_with_a_text_given_back("moin");
        session
            .show(&mut out, Some("atlas"), Some("act"), &frame)
            .unwrap();
        assert_eq!(session.mode(), &Mode::Chat("atlas".into()));
        assert_eq!(log.borrow().sends, 0, "the person picked no entry");
    }

    #[test]
    fn a_text_of_a_list_goes_to_no_helper_that_opens_as_the_only_one() {
        let (mut session, mut out, log, frame) = list_with_a_text_given_back("moin");
        log.borrow_mut().list = Some("projects: demo; agents: atlas (demo, idle)".into());
        session.clicked_row(&mut out, &frame).unwrap();
        assert_eq!(session.mode(), &Mode::Chat("atlas".into()));
        assert_eq!(log.borrow().sends, 0, "the person picked no entry");
    }

    #[test]
    fn a_name_typed_after_the_text_is_text_and_no_pick() {
        let (mut session, mut out, log, frame) = list_with_a_text_given_back("ask");
        for text in ["ask atlas", "atlas"] {
            log.borrow_mut().events.push(FieldEvent::Say(text.into()));
            session.field_events(&mut out, &frame);
            assert!(matches!(session.mode(), Mode::List(..)), "{text}");
            assert_eq!(log.borrow().unpicked.last().map(String::as_str), Some(text));
        }
        assert_eq!(calls(&log, "chat.open"), [] as [Value; 0]);
        assert_eq!(log.borrow().sends, 0);
    }

    #[test]
    fn a_number_that_is_no_entry_comes_back_with_the_word_to_pick() {
        let (mut session, mut out, log, frame) = list_with_a_text_given_back("hallo");
        for text in ["hallo9", "9", "0"] {
            log.borrow_mut().events.push(FieldEvent::Say(text.into()));
            session.field_events(&mut out, &frame);
            assert!(matches!(session.mode(), Mode::List(..)), "{text}");
            assert_eq!(log.borrow().unpicked.last().map(String::as_str), Some(text));
        }
        assert_eq!(log.borrow().sends, 0);
    }

    #[test]
    fn a_number_typed_after_the_text_picks_the_helper_and_sends_the_text() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session.clicked_row(&mut out, &frame).unwrap();
        log.borrow_mut()
            .events
            .push(FieldEvent::Say("hallo".into()));
        session.field_events(&mut out, &frame);
        log.borrow_mut()
            .events
            .push(FieldEvent::Say("hallo1".into()));
        session.field_events(&mut out, &frame);
        assert_eq!(session.mode(), &Mode::Chat("atlas".into()));
        assert_eq!(
            log.borrow().unpicked,
            ["hallo", "hallo"],
            "the field gets the text without the number back"
        );
        assert_eq!(log.borrow().sends, 1);
    }

    /// F28: under load the field reads the keys of the number and its
    /// Enter before the line of the host that gives the text back, so the
    /// number comes alone and the field never held the text. The number
    /// is a pick, as a click is, and the helper still gets the text.
    #[test]
    fn a_number_that_comes_before_the_text_is_given_back_sends_the_text() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session.clicked_row(&mut out, &frame).unwrap();
        log.borrow_mut()
            .events
            .extend([FieldEvent::Say("moin".into()), FieldEvent::Say("1".into())]);
        session.field_events(&mut out, &frame);
        assert_eq!(session.mode(), &Mode::Chat("atlas".into()));
        let said = calls(&log, "agent");
        let moin = said.iter().filter(|p| **p == say_params("atlas", "moin"));
        assert_eq!(
            moin.count(),
            1,
            "the text typed before the pick did not reach the picked helper once: {said:?}"
        );
        assert_eq!(log.borrow().sends, 0, "no draft goes with it: {said:?}");
    }

    #[test]
    fn a_pick_by_keyboard_keeps_the_field_and_clears_its_draft() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session.clicked_row(&mut out, &frame).unwrap();
        log.borrow_mut().events.push(FieldEvent::Say("1".into()));
        session.field_events(&mut out, &frame);
        assert_eq!(session.helper(), Some("atlas"));
        assert_eq!(log.borrow().started, 1, "the field and its keyboard stay");
        assert_eq!(log.borrow().clears, 1);
        session
            .show(&mut out, Some("notes"), Some("act"), &frame)
            .unwrap();
        assert_eq!(log.borrow().started, 1);
        assert_eq!(log.borrow().clears, 2, "another helper gets no old draft");
    }

    #[test]
    fn the_list_opens_with_an_empty_field_so_a_number_picks() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session
            .show(&mut out, Some("atlas"), Some("act"), &frame)
            .unwrap();
        session.hide(&mut out);
        session.last = None;
        let before = log.borrow().clears;
        session.clicked_row(&mut out, &frame).unwrap();
        assert_eq!(
            log.borrow().clears,
            before + 1,
            "the draft stays out of the list"
        );
    }

    #[test]
    fn a_sentence_of_the_agent_shows_in_the_open_balloon() {
        let (mut session, mut out, _) = setup();
        let frame = frame(Look::default());
        session.clicked_row(&mut out, &frame).unwrap();
        session.agent_said("Atlas is writing your notes.");
        let lines = session.lines(Language::En, &measure());
        assert_eq!(
            lines.last().map(|l| l.text.as_str()),
            Some("Atlas is writing your notes.")
        );
        assert_eq!(lines.last().map(|l| l.role), Some(Role::Notice));
        session
            .show(&mut out, Some("atlas"), Some("act"), &frame)
            .unwrap();
        let lines = session.lines(Language::En, &measure());
        assert_eq!(
            lines.last().map(|l| l.text.as_str()),
            Some("Atlas is writing your notes.")
        );
        session.hide(&mut out);
        session.clicked_row(&mut out, &frame).unwrap();
        assert_eq!(
            session.lines(Language::En, &measure()),
            Vec::new(),
            "a new open starts empty"
        );
    }

    #[test]
    fn the_list_shows_no_line_of_the_last_chat() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session
            .show(&mut out, Some("atlas"), Some("act"), &frame)
            .unwrap();
        let answer = json!({"entries": [{"seq": 1, "role": "user", "text": "Hello"}],
            "seq": 1, "epoch": 1});
        log.borrow_mut().read.push(answer);
        assert!(session.pull(&mut out));
        session.hide(&mut out);
        session.last = None;
        session.clicked_row(&mut out, &frame).unwrap();
        assert_eq!(session.lines(Language::En, &measure()), Vec::new());
    }

    #[test]
    fn the_list_names_helpers_by_name_and_offers_a_new_one_for_a_project() {
        let (mut session, mut out, _) = setup();
        let frame = frame(Look::default());
        let state = json!({"name": "Atlas", "state": "working", "task": "Write file"});
        session.voice_event(&mut out, "voice.state", &state);
        session.clicked_row(&mut out, &frame).unwrap();
        assert_eq!(
            session.entries(Language::En),
            ["1  Atlas · working", "2  New helper for notes"],
            "the name as voice writes it, with its state"
        );
        assert_eq!(
            session.entries(Language::De)[1],
            "2  Neuer Helfer für notes"
        );
    }

    #[test]
    fn hide_keeps_the_field_and_its_draft() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session
            .show(&mut out, Some("atlas"), Some("t"), &frame)
            .unwrap();
        session.hide(&mut out);
        assert_eq!(log.borrow().hides, 1);
        session
            .show(&mut out, Some("atlas"), Some("t"), &frame)
            .unwrap();
        assert_eq!(log.borrow().started, 1);
    }

    #[test]
    fn a_bare_show_of_another_helper_leaves_the_chat_alone() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session
            .show(&mut out, Some("atlas"), Some("t"), &frame)
            .unwrap();
        session.show(&mut out, Some("coder"), None, &frame).unwrap();
        assert_eq!(session.mode(), &Mode::Chat("atlas".into()));
        assert_eq!(calls(&log, "chat.close"), Vec::<Value>::new());
        session
            .show(&mut out, Some("coder"), Some("t2"), &frame)
            .unwrap();
        assert_eq!(session.mode(), &Mode::Chat("coder".into()));
    }

    #[test]
    fn a_helper_that_is_unknown_gets_its_own_line() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        log.borrow_mut().open_error = Some("chat.open: no agent atlas".into());
        session.show(&mut out, Some("atlas"), None, &frame).unwrap();
        assert_eq!(session.header(Language::En), "atlas · blocked");
    }

    #[test]
    fn an_offline_chat_retries_and_opens_again() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        log.borrow_mut().down = true;
        session.show(&mut out, Some("atlas"), None, &frame).unwrap();
        assert_eq!(
            session.header(Language::En),
            "Cannot reach voice control. Trying again every 5 s."
        );
        log.borrow_mut().down = false;
        assert!(session.retry(&mut out));
        assert_eq!(calls(&log, "chat.open").len(), 2);
        assert_eq!(session.header(Language::En), "atlas");
    }

    #[test]
    fn a_field_that_crashed_is_started_again() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session.show(&mut out, Some("atlas"), None, &frame).unwrap();
        log.borrow_mut().dead = true;
        session.field_events(&mut out, &frame);
        assert_eq!(log.borrow().started, 2);
    }

    #[test]
    fn the_hint_names_only_the_question_of_its_helper() {
        let (mut session, mut out, _log) = setup();
        let frame = frame(Look::default());
        session.show(&mut out, Some("atlas"), None, &frame).unwrap();
        session.question_asked();
        assert_eq!(session.hint(Language::En), None);
        let state = json!({"name": "atlas", "state": "question"});
        session.voice_event(&mut out, "voice.state", &state);
        assert_eq!(
            session.hint(Language::En).as_deref(),
            Some("Typing does not answer."),
            "the card in the view names the keys"
        );
        session.question_ended();
        session.voice_event(&mut out, "voice.state", &state);
        assert_eq!(
            session.hint(Language::En),
            None,
            "a question that was answered leaves no hint before voice says so"
        );
        session.hide(&mut out);
        session.question_asked();
        session.show(&mut out, Some("atlas"), None, &frame).unwrap();
        assert!(
            session
                .hint(Language::En)
                .is_some_and(|h| h.contains("Alt+Y")),
            "a card elsewhere: the hint names the keys"
        );
    }

    #[test]
    fn a_card_that_names_no_other_helper_has_its_hint_before_voice_says_question() {
        let (mut session, mut out, _log) = setup();
        let frame = frame(Look::default());
        session.show(&mut out, Some("atlas"), None, &frame).unwrap();
        session.question_of(None);
        session.question_asked();
        assert_eq!(
            session.hint(Language::En).as_deref(),
            Some("Typing does not answer."),
            "the card and the hint show in the same frame"
        );
    }

    /// A question of the voice agent names no helper. The open chat said for
    /// good that its helper asks, with a Stop for nothing.
    #[test]
    fn a_question_of_the_voice_agent_is_none_of_the_helper() {
        let (mut session, mut out, _log) = setup();
        let frame = frame(Look::default());
        session.show(&mut out, Some("atlas"), None, &frame).unwrap();
        let idle = json!({"name": "atlas", "state": "idle"});
        session.voice_event(&mut out, "voice.state", &idle);
        let before = session.header_xp(Language::En);
        session.question_of(None);
        session.question_asked();
        assert_eq!(session.header_xp(Language::En), before);
        assert!(!session.running(), "nothing to stop");
        assert!(
            session.hint(Language::En).is_some(),
            "typing does not answer"
        );
        session.question_ended();
        assert_eq!(session.header_xp(Language::En), before);
        assert_eq!(session.hint(Language::En), None);
    }

    /// The voice agent ended while its helper asked: the chat said for up to
    /// two minutes that the question waits.
    #[test]
    fn an_open_chat_says_at_once_that_voice_is_gone() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session.show(&mut out, Some("atlas"), None, &frame).unwrap();
        let asks = json!({"name": "atlas", "state": "question"});
        session.voice_event(&mut out, "voice.state", &asks);
        log.borrow_mut().down = true;
        session.voice_left();
        assert!(session.offline() && session.take_dirty());
        assert_eq!(session.shown_state(), None, "the door says no question");
        let (head, _) = session.header_xp(Language::En);
        assert_eq!(head, "Cannot reach voice control.");
    }

    #[test]
    fn a_second_question_in_an_open_chat_tells_the_field_to_wait() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session.show(&mut out, Some("atlas"), None, &frame).unwrap();
        session.question_asked();
        session.question_ended();
        assert_eq!(log.borrow().questions.last(), Some(&false));
        assert_eq!(session.question_asked(), Where::Chat);
        assert_eq!(log.borrow().questions.last(), Some(&true));
    }

    /// The list is a chat with no helper, so a question that appears
    /// while it shows is not one of its helper: Enter in the field still
    /// picks, as it does when the list opens after the question (F28).
    #[test]
    fn a_question_while_the_list_shows_does_not_hold_the_field() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session.clicked_row(&mut out, &frame).unwrap();
        assert!(matches!(session.mode(), Mode::List(..)));
        assert_eq!(log.borrow().questions.last(), Some(&false));
        assert_eq!(session.question_asked(), Where::Chat);
        assert_eq!(
            log.borrow().questions.last(),
            Some(&false),
            "the field of the list holds Enter for a question of some helper"
        );
    }

    #[test]
    fn an_answered_question_leaves_the_field_without_its_note() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session.show(&mut out, Some("atlas"), None, &frame).unwrap();
        session.question_ended();
        assert_eq!(log.borrow().questions.last(), Some(&false));
    }

    #[test]
    fn the_transcript_leaves_room_for_the_card_in_the_view() {
        let (mut session, mut out, _log) = setup();
        let frame = frame(Look::default());
        session.show(&mut out, Some("atlas"), None, &frame).unwrap();
        assert_eq!(session.question_asked(), Where::Chat);
        session.card_shown(300, 150);
        assert_eq!(session.card_room(), 150 + view::GAP);
        session.question_ended();
        assert_eq!(session.card_room(), 0);
    }

    #[test]
    fn the_xp_header_has_the_name_and_the_state_then_the_task_and_the_step() {
        let (mut session, mut out, _log) = setup();
        let frame = frame(Look::default());
        session.show(&mut out, Some("atlas"), None, &frame).unwrap();
        let state = json!({
            "name": "Atlas", "state": "working", "task": "Tidy notes", "step": 2, "steps": 3,
            "seq": 2, "epoch": 1
        });
        session.voice_event(&mut out, "voice.state", &state);
        let (head, sub) = session.header_xp(Language::En);
        assert_eq!(head, "Atlas \u{2014} Working");
        assert_eq!(sub, "Tidy notes, step 2 of 3");
        assert!(!head.chars().any(|c| c.is_ascii_digit() || c == '\u{b7}'));
        assert_eq!(
            session.header_xp(Language::De).1,
            "Tidy notes, Schritt 2 von 3"
        );
        let list = Session::new();
        assert_eq!(list.header_xp(Language::En), (String::new(), String::new()));
    }

    #[test]
    fn send_asks_the_field_to_send_and_does_nothing_while_a_question_waits() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session.show(&mut out, Some("atlas"), None, &frame).unwrap();
        session.send_draft();
        assert_eq!(log.borrow().sends, 1);
        assert_eq!(session.question_asked(), Where::Chat);
        assert!(session.question_waits());
        session.send_draft();
        assert_eq!(
            log.borrow().sends,
            1,
            "the draft stays while a question waits"
        );
        session.question_ended();
        session.send_draft();
        assert_eq!(log.borrow().sends, 2);
    }

    #[test]
    fn the_header_is_idle_and_stop_off_when_the_turn_ends_after_a_question() {
        let (mut session, mut out, _log) = setup();
        let frame = frame(Look::default());
        session.show(&mut out, Some("atlas"), None, &frame).unwrap();
        let working = json!({"name": "Atlas", "state": "working", "task": "Write file",
            "step": 1, "steps": 1, "seq": 1, "epoch": 1});
        session.voice_event(&mut out, "voice.state", &working);
        session.question_of(Some("atlas"));
        session.question_asked();
        session.question_ended();
        let idle = json!({"name": "Atlas", "state": "idle", "task": "", "seq": 2, "epoch": 1});
        session.voice_event(&mut out, "voice.state", &idle);
        assert_eq!(
            session.header_xp(Language::En),
            ("Atlas \u{2014} Idle".into(), String::new())
        );
        assert!(!session.running(), "Stop is off after the turn");
    }

    #[test]
    fn a_finished_answer_leaves_working_and_its_step_and_stop_goes_off_xp_28() {
        let (mut session, mut out, _log) = setup();
        let frame = frame(Look::default());
        session.show(&mut out, Some("atlas"), None, &frame).unwrap();
        let working = json!({"name": "Atlas", "state": "working", "task": "Write file",
            "step": 1, "steps": 1, "seq": 1, "epoch": 1});
        session.voice_event(&mut out, "voice.state", &working);
        assert!(session.running());
        let done = json!({"name": "Atlas", "state": "done", "task": "Write file",
            "step": 1, "steps": 1, "seq": 2, "epoch": 1});
        session.voice_event(&mut out, "voice.state", &done);
        assert_eq!(
            session.header_xp(Language::En),
            ("Atlas \u{2014} Idle".into(), String::new())
        );
        assert!(!session.running(), "Stop is off after the answer");
        let idle_with_steps = json!({"name": "Atlas", "state": "idle", "task": "Write file",
            "step": 1, "steps": 1, "seq": 3, "epoch": 1});
        session.voice_event(&mut out, "voice.state", &idle_with_steps);
        assert_eq!(
            session.header_xp(Language::En),
            ("Atlas \u{2014} Idle".into(), String::new())
        );
    }

    fn say(session: &mut Session, out: &mut Fake, log: &Rc<RefCell<Log>>, frame: &Frame) {
        log.borrow_mut()
            .events
            .push(FieldEvent::Say("Hello".into()));
        session.field_events(out, frame);
    }

    #[test]
    fn a_send_shows_working_and_stop_at_once_until_the_helper_answers_xp_busy() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session.show(&mut out, Some("atlas"), None, &frame).unwrap();
        let idle = json!({"name": "Atlas", "state": "idle", "task": "", "seq": 0, "epoch": 1});
        session.voice_event(&mut out, "voice.state", &idle);
        assert!(!session.running(), "Stop is grey before the send");
        say(&mut session, &mut out, &log, &frame);
        assert_eq!(
            session.header_xp(Language::En),
            ("Atlas \u{2014} Working".into(), String::new()),
            "the send itself is the busy state, before any state of the helper"
        );
        assert!(session.running(), "Stop is on one frame after the send");
        session.voice_event(&mut out, "voice.state", &idle);
        assert_eq!(
            session.header_xp(Language::En),
            ("Atlas \u{2014} Idle".into(), String::new())
        );
        assert!(!session.running(), "Stop is grey after the answer");
    }

    #[test]
    fn a_refused_send_shows_the_failure_and_not_working_xp_busy() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        session.show(&mut out, Some("atlas"), None, &frame).unwrap();
        log.borrow_mut().down = true;
        say(&mut session, &mut out, &log, &frame);
        assert_eq!(log.borrow().failed, ["Hello"]);
        assert!(!session.running(), "no Stop for a send that failed");
        assert!(
            !session.header_xp(Language::En).0.contains("Working"),
            "{:?}",
            session.header_xp(Language::En)
        );
    }

    #[test]
    fn a_send_without_a_helper_keeps_no_helper_and_is_not_busy_xp_busy() {
        let (mut session, mut out, log) = setup();
        let frame = frame(Look::default());
        log.borrow_mut().list = Some("projects: none; agents: none".into());
        session.clicked_row(&mut out, &frame).unwrap();
        say(&mut session, &mut out, &log, &frame);
        assert!(!session.running());
        assert!(
            session
                .header_xp(Language::En)
                .0
                .starts_with("No helper is set up"),
            "{:?}",
            session.header_xp(Language::En)
        );
    }

    #[test]
    fn a_helper_that_ends_leaves_no_state() {
        let (mut session, mut out, _log) = setup();
        let frame = frame(Look::default());
        session.show(&mut out, Some("atlas"), None, &frame).unwrap();
        let state = json!({"name": "atlas", "state": "working"});
        session.voice_event(&mut out, "voice.state", &state);
        session.voice_event(&mut out, "voice.remove", &json!({"name": "atlas"}));
        assert!(session.states.is_empty());
        assert_eq!(session.header(Language::En), "atlas · done");
    }
}
