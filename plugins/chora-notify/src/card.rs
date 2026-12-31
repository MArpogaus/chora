//! The card of a notification in a corner of an output: a rounded
//! rectangle with a border, an icon, a bold title, the wrapped text and a
//! close button. The values of the asset folder give its colors, its
//! corners and an optional tail. One card shows at a time; the others
//! wait in a queue.

use std::{
    collections::VecDeque,
    path::Path,
    time::{Duration, Instant},
};

use crate::{
    bus::{DEFAULT, Life, Note, Reason, Signal},
    config::Config,
};
use chora_draw::{
    bubble::{Corner, Style},
    glass,
    text::{Font, Text, wrap},
    theme::{Picture, Rect, Theme},
};
use chora_kit::glass::Material;
use chora_scene::{Command, Easing, InputMode, NodeKind, OutputInfo, PropsUpdate, Transform};

/// The widest line of the text of the small text of the host.
const MAX_TEXT: f64 = 300.0;
/// The size in pixels of the small text of the host, which `MAX_TEXT` and
/// `LINE` belong to.
const SMALL: u32 = 11;
/// The distance of two lines of a sized text, in hundredths of its size.
const LEADING: u32 = 147;
/// The smallest and the largest text size of a card in pixels, the range
/// of the text of the HUD.
pub const SIZES: std::ops::RangeInclusive<u32> = 14..=48;

/// The text size of a card: `size` itself in `SIZES`, else the nearest
/// end of the range, with a message that names the value and the range.
pub fn bounded(size: Option<u32>) -> (Option<u32>, Option<String>) {
    let Some(size) = size else {
        return (None, None);
    };
    let kept = size.clamp(*SIZES.start(), *SIZES.end());
    let message = (kept != size).then(|| {
        format!(
            "card.size {size} is outside {} to {}: using {kept}",
            SIZES.start(),
            SIZES.end()
        )
    });
    (Some(kept), message)
}

/// [`bounded`], and a warning when the size of the settings is outside.
fn kept_size(size: Option<u32>) -> Option<u32> {
    let (size, message) = bounded(size);
    if let Some(message) = message {
        crate::log::log_warn!("{message}");
    }
    size
}

/// The most lines of the body that a card shows.
const MAX_LINES: usize = 8;
/// The most bytes of the body that are laid out.
const MAX_BYTES: usize = 1024;
const PADDING: [i32; 2] = [10, 8];
const ICON: i32 = 16;
const TITLE_HEIGHT: i32 = 16;
/// The space between the title and the text.
const GAP: i32 = 5;
const LINE: i32 = 13;
/// The close button, and the square around it that takes its click.
const CLOSE: i32 = 14;
const TARGET: i32 = 24;
const MIN_WIDTH: i32 = 120;
pub const GROUP: &str = "notify-card";
/// The picture of the card: the node whose box is the card on screen.
pub const BODY: &str = "notify-card-body";
const CLOSE_ID: &str = "notify-card-close";
/// The shadow of a glass card, and the rect that blurs what is behind it.
const SHADOW: &str = "notify-card-shadow";
const GLASS: &str = "notify-card-glass";

/// The pictures that the card reads from the asset folder.
pub const PICTURES: [&str; 2] = ["close.svg", "close-hover.svg"];

/// The values of `values.yaml` of the asset folder.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Values {
    /// The base font family of the text; `sans-serif` is the system's.
    pub font: String,
    /// The corner of the output where the card shows.
    pub corner: Corner,
    /// The distance of the card from the corner of the output.
    pub margin: [i32; 2],
    /// The space between the edge of the card and its text, at the sides
    /// and above.
    pub pad: [i32; 2],
    /// The card is glass, like the surfaces of the construct: the colors
    /// of `card` but the text do not count.
    pub glass: Option<Glass>,
    /// The least width of the card, in hundredths of the output: a look
    /// with a column at the edge covers whole lines of it, not half ones.
    pub least: i32,
    /// The look of the card.
    pub card: Style,
}

/// The theme of a glass card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Glass {
    Light,
    Dark,
}

impl Glass {
    const fn material(self) -> Material {
        Material::of(matches!(self, Self::Dark))
    }
}

impl Default for Values {
    fn default() -> Self {
        Self {
            font: chora_draw::text::SANS_SERIF.into(),
            corner: Corner::BottomRight,
            margin: [16, 16],
            pad: PADDING,
            glass: None,
            least: 0,
            card: Style {
                size: Some(14),
                ..Style::default()
            },
        }
    }
}

/// The heights and the widest line of a card for a text size: the small
/// text of the host if the values name none, else a line of 147 hundredths
/// of the size, and the width of a line in step with the size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    /// The height of a line of the text, and of the title.
    line: i32,
    /// The widest line of the text.
    most: f64,
    /// The narrowest card.
    least: i32,
    /// The space at the sides and above the text.
    pad: [i32; 2],
}

impl Metrics {
    /// The metrics of a text size, `None` for the small text of the host.
    pub fn of(size: Option<u32>) -> Self {
        size.map_or(
            Self {
                line: LINE,
                most: MAX_TEXT,
                least: MIN_WIDTH,
                pad: PADDING,
            },
            |size| Self {
                line: i32::try_from(size.saturating_mul(LEADING).div_ceil(100)).unwrap_or(LINE),
                most: MAX_TEXT * f64::from(size) / f64::from(SMALL),
                least: MIN_WIDTH,
                pad: PADDING,
            },
        )
    }

    /// The metrics of the cards of `values` on an output `width` wide.
    fn on(values: &Values, size: Option<u32>, width: i32) -> Self {
        Self {
            least: MIN_WIDTH.max(width * values.least / 100),
            pad: values.pad,
            ..Self::of(size)
        }
    }

    fn title(self, sized: bool) -> i32 {
        if sized { self.line } else { TITLE_HEIGHT }
    }
}

/// The families of a sized text, the first that the host has: the font of
/// the values, or the sans of the host for a name with a character that a
/// family does not have.
fn family_of(font: &str) -> &str {
    let plain = |c: char| c.is_alphanumeric() || " _-,".contains(c);
    let font = font.trim();
    if !font.is_empty() && font.chars().all(plain) {
        font
    } else {
        chora_draw::text::SANS_SERIF
    }
}

/// The SVG element of a line of a sized text in a row of `line` pixels
/// that starts at `y`, `x` from the left.
fn element(
    (family, size, line): (&str, u32, i32),
    text: &str,
    [x, y]: [i32; 2],
    [red, green, blue]: [u8; 3],
    bold: bool,
) -> String {
    let baseline = f64::from(y) + f64::from(line) / 2.0 + f64::from(size) * 0.34;
    let weight = if bold { r#" font-weight="bold""# } else { "" };
    format!(
        r#"<text x="{x}" y="{baseline:.2}" font-family="{family}, sans-serif"{weight} font-size="{size}" fill="rgb({red},{green},{blue})" xml:space="preserve">{}</text>"#,
        chora_draw::text::escape(text)
    )
}

/// The notification that shows and the ones that wait.
pub struct Queue {
    times: Config,
    shown: Option<(Note, Option<Instant>)>,
    waiting: VecDeque<Note>,
    accepted: VecDeque<u32>,
    closed: VecDeque<u32>,
    /// The ids of the critical notifications whose turn is not over.
    owed: Vec<u32>,
    /// The view that prints them only counts them.
    folded: bool,
    /// The session is locked.
    locked: bool,
}

/// How many ids of accepted and closed notifications the queue keeps for
/// `state.get`.
const HISTORY: usize = 64;

fn remember(list: &mut VecDeque<u32>, id: u32) {
    list.retain(|i| *i != id);
    list.push_back(id);
    if list.len() > HISTORY {
        list.pop_front();
    }
}

/// Whether a notification takes the place of the one on screen for good:
/// both answer what the person did, with the same title, as two screenshots
/// one after the other do.
fn succeeds(note: &Note, shown: &Note) -> bool {
    is_own(note) && is_own(shown) && note.summary == shown.summary
}

/// Whether a notification answers what the person just did.
const fn is_own(note: &Note) -> bool {
    matches!(note.life, Life::Own(_))
}

impl Queue {
    /// An empty queue; the settings give the times of the notifications.
    pub fn new(times: Config) -> Self {
        Self {
            times,
            shown: None,
            waiting: VecDeque::new(),
            accepted: VecDeque::new(),
            closed: VecDeque::new(),
            owed: Vec::new(),
            folded: false,
            locked: false,
        }
    }

    /// The ids of the notifications that waited their turn, oldest first.
    pub fn waiting_ids(&self) -> Vec<u32> {
        self.waiting.iter().map(|n| n.id).collect()
    }

    /// The notification with these words that shows or waits.
    pub fn saying(&self, summary: &str, body: &str) -> Option<u32> {
        let shown = self.shown.iter().map(|(note, _)| note);
        (shown.chain(&self.waiting))
            .find(|n| n.summary == summary && n.body == body)
            .map(|n| n.id)
    }

    /// The ids of the last notifications that the server accepted.
    pub fn accepted_ids(&self) -> Vec<u32> {
        self.accepted.iter().copied().collect()
    }

    /// The ids of the last notifications that closed.
    pub fn closed_ids(&self) -> Vec<u32> {
        self.closed.iter().copied().collect()
    }

    /// Takes the times of changed settings for the notifications that show
    /// from now on.
    pub fn set_times(&mut self, times: Config) {
        self.times = times;
    }

    /// The notification that shows.
    pub fn current(&self) -> Option<&Note> {
        self.shown.as_ref().map(|(note, _)| note)
    }

    /// When the notification that shows expires; not while nobody sees it.
    pub fn due(&self) -> Option<Instant> {
        self.until().filter(|_| !self.stands())
    }

    fn until(&self) -> Option<Instant> {
        self.shown.as_ref().and_then(|(_, until)| *until)
    }

    /// Whether the time of the notification whose turn it is stands. The
    /// answer of a plugin to what the person did runs out behind the lock.
    fn stands(&self) -> bool {
        self.folded || (self.locked && !self.current().is_some_and(is_own))
    }

    /// Whether the view that prints the notifications folds them away, and
    /// whether the session is locked. The time starts when the person sees
    /// the notification, a critical one that had no turn yet first.
    pub fn set_unseen(&mut self, folded: bool, locked: bool, now: Instant) {
        let stood = self.stands();
        (self.folded, self.locked) = (folded, locked);
        if !stood || self.stands() {
            return;
        }
        if let Some((note, _)) = self.shown.take() {
            self.waiting.push_front(note);
            let owed = |note: &Note| self.owed.contains(&note.id);
            let first = self.waiting.iter().position(owed).unwrap_or(0);
            if let Some(note) = self.waiting.remove(first) {
                self.show(note, now);
            }
        }
    }

    /// Whether a new notification shows before the one on screen: the
    /// answer of a plugin to what the person just did always, any other
    /// with an end and a critical one only before one that stays, which
    /// comes back after it.
    fn goes_first(&self, note: &Note) -> bool {
        let ends = self.ends(note);
        matches!(note.life, Life::Own(_)) || (self.until().is_none() && (ends || note.urgent))
    }

    fn ends(&self, note: &Note) -> bool {
        self.times.timeout(note.life).is_some()
    }

    /// A new notification shows at once or waits. One with the id of a
    /// known one takes its place, and its time starts again.
    pub fn push(&mut self, note: Note, now: Instant) {
        remember(&mut self.accepted, note.id);
        self.closed.retain(|i| *i != note.id);
        self.owed.retain(|i| *i != note.id);
        if note.urgent {
            self.owed.push(note.id);
        }
        if self.current().is_some_and(|n| n.id == note.id) || self.shown.is_none() {
            self.show(note, now);
        } else if self.goes_first(&note) {
            self.waiting.retain(|n| n.id != note.id);
            if let Some((shown, _)) = self.shown.take() {
                if succeeds(&note, &shown) {
                    remember(&mut self.closed, shown.id);
                } else {
                    self.waiting.push_front(shown);
                }
            }
            self.show(note, now);
        } else if let Some(old) = self.waiting.iter_mut().find(|n| n.id == note.id) {
            *old = note;
        } else {
            self.waiting.push_back(note);
        }
    }

    /// Shows a notification. One that stays until something closes it has a
    /// turn of the shortest time when it is critical and had none, or while
    /// others that end by themselves wait.
    fn show(&mut self, note: Note, now: Instant) {
        let held = self.waiting.iter().any(|waits| self.ends(waits));
        let turn = (held || self.owed.contains(&note.id)).then_some(Life::Standard);
        let time = (self.times.timeout(note.life)).or_else(|| self.times.timeout(turn?));
        self.shown = Some((note, time.map(|t| now + t)));
    }

    /// The notification that shows next: a critical one that had no
    /// turn yet, then the first that ends by itself, before those that stay until
    /// something closes them. Behind the lock the answers of the plugins run
    /// out before any other.
    fn next(&mut self) -> Option<Note> {
        let first = |wanted: &dyn Fn(&Note) -> bool| self.waiting.iter().position(wanted);
        let owed = first(&|note| self.owed.contains(&note.id));
        let timed = || first(&|note| self.ends(note));
        let own = first(&|note| self.locked && is_own(note));
        self.waiting
            .remove(own.or(owed).or_else(timed).unwrap_or(0))
    }

    /// Closes a notification; the next one shows.
    pub fn close(&mut self, id: u32, reason: Reason, now: Instant) -> Vec<Signal> {
        self.owed.retain(|i| *i != id);
        if self.current().is_some_and(|n| n.id == id) {
            self.shown = None;
            if let Some(next) = self.next() {
                self.show(next, now);
            }
        } else if let Some(i) = self.waiting.iter().position(|n| n.id == id) {
            self.waiting.remove(i);
        } else {
            return Vec::new();
        }
        remember(&mut self.closed, id);
        vec![Signal::Closed(id, reason)]
    }

    /// Closes the notification whose time ran out; one that stays only
    /// ends its turn.
    pub fn expire(&mut self, now: Instant) -> Vec<Signal> {
        let over = self.due().is_some_and(|due| due <= now);
        let Some((id, ends)) = (self.current().filter(|_| over)).map(|n| (n.id, self.ends(n)))
        else {
            return Vec::new();
        };
        if ends {
            return self.close(id, Reason::Expired, now);
        }
        self.owed.retain(|i| *i != id);
        self.waiting.extend(self.shown.take().map(|(note, _)| note));
        if let Some(next) = self.next() {
            self.show(next, now);
        }
        Vec::new()
    }

    /// A click on the card invokes its default action and closes it.
    pub fn click(&mut self, now: Instant) -> Vec<Signal> {
        let shown = self.current().map(|note| note.id);
        shown.map_or_else(Vec::new, |id| self.press(id, now))
    }

    /// A click on the notification with an id, which may wait.
    pub fn press(&mut self, id: u32, now: Instant) -> Vec<Signal> {
        let Some(note) = self.all().find(|note| note.id == id) else {
            return Vec::new();
        };
        let mut signals = Vec::new();
        if note.actions.iter().any(|a| a == DEFAULT) {
            signals.push(Signal::Action(id, DEFAULT.into()));
        }
        signals.extend(self.close(id, Reason::Dismissed, now));
        signals
    }

    /// The notification that shows and those that wait, in this order.
    pub fn all(&self) -> impl Iterator<Item = &Note> {
        self.current().into_iter().chain(&self.waiting)
    }
}

/// Where the parts of a card sit, without the tail below it.
#[derive(Debug, PartialEq, Eq)]
pub struct Layout {
    /// The rounded rectangle with its border.
    pub size: [i32; 2],
    /// The icon, if any.
    pub icon: Option<Rect>,
    /// The title.
    pub title: Rect,
    /// The close button.
    pub close: Rect,
    /// The top of the first line of the text.
    pub text_top: i32,
}

/// The layout for a title and lines of text of some widths.
pub fn layout(icon: bool, title: f64, lines: &[f64], (metrics, sized): (Metrics, bool)) -> Layout {
    let ceil = |w: f64| {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a text width in pixels, capped at the widest line"
        )]
        let w = w.min(metrics.most).ceil() as i32;
        w
    };
    let [pad, top] = metrics.pad;
    let edge = top - 2;
    let title_x = if icon { pad + ICON + 6 } else { pad };
    let text = lines.iter().copied().fold(0.0, f64::max);
    let width = (title_x + ceil(title) + 6 + CLOSE + edge)
        .max(pad + ceil(text) + pad)
        .max(metrics.least);
    let lines = i32::try_from(lines.len()).unwrap_or(0);
    let title_height = metrics.title(sized);
    let text_top = top + title_height + GAP;
    let height = if lines == 0 {
        top + title_height + top
    } else {
        text_top + lines * metrics.line + pad
    };
    Layout {
        size: [width, height],
        icon: icon.then_some([pad, top, ICON, ICON]),
        title: [
            title_x,
            top,
            width - title_x - CLOSE - 6 - edge,
            title_height,
        ],
        close: [width - CLOSE - edge, edge, CLOSE, CLOSE],
        text_top,
    }
}

/// The wrapped lines of a body that fit the card.
fn body_lines(body: &str, most: f64, width: impl Fn(&str) -> f64) -> Vec<String> {
    let mut end = body.len().min(MAX_BYTES);
    while !body.is_char_boundary(end) {
        end -= 1;
    }
    let mut lines = wrap(&body[..end], most, width);
    if end < body.len() || lines.len() > MAX_LINES {
        lines.truncate(MAX_LINES);
        if let Some(last) = lines.last_mut() {
            last.push('…');
        }
    }
    lines
}

/// The origin of a card of `size` at `origin` clear of the boxes `taken` on
/// its output: the chat and the question of the HUD host. The boxes are
/// passed twice, since a step aside of one can lead over another.
fn clear_of(
    origin: [i32; 2],
    size: [i32; 2],
    taken: &[[i32; 4]],
    edge: (i32, bool),
    out: [i32; 2],
) -> [i32; 2] {
    (taken.iter().chain(taken)).fold(origin, |at, held| aside(at, size, *held, edge, out))
}

/// The origin of a card of `size` at `origin` beside `held`, a box on
/// its output that it must not cover. A card that would cover the box moves along the edge of its
/// corner to the side of the box toward the middle of the output, `margin`
/// away from it, and stays on the output. Where the box is wider than the
/// room beside it, the card steps above or below it instead.
pub fn aside(
    origin: [i32; 2],
    size: [i32; 2],
    [cx, cy, cw, ch]: [i32; 4],
    (margin, right): (i32, bool),
    out: [i32; 2],
) -> [i32; 2] {
    let ([x, y], [w, h]) = (origin, size);
    if !(x < cx + cw && cx < x + w && y < cy + ch && cy < y + h) {
        return origin;
    }
    let x = if right {
        cx - margin - w
    } else {
        cx + cw + margin
    };
    if x >= 0 && x + w <= out[0] {
        return [x, y];
    }
    let above = cy - margin - h;
    let below = cy + ch + margin;
    let steps = if y * 2 > out[1] - h {
        [above, below]
    } else {
        [below, above]
    };
    match steps.into_iter().find(|&v| v >= 0 && v + h <= out[1]) {
        Some(y) => [origin[0], y],
        None => [x.max(0), origin[1]],
    }
}

/// A card on the overlay root of an output.
pub struct Card {
    output: String,
    layout: Layout,
    origin: [i32; 2],
    /// Its size with the tail.
    size: [i32; 2],
    picture: Picture,
    /// The glass of the card and the radius of its corners.
    glass: Option<(Material, f64)>,
    hovered: bool,
}

/// The title and the lines of the text of a card on its picture: the small
/// text of the host, or SVG text of a face when the values name a size.
fn write(
    mut picture: Picture,
    (summary, lines): (&str, &[String]),
    layout: &Layout,
    (style, metrics, sized): (&Style, Metrics, Option<(&str, u32, i32)>),
) -> Picture {
    let [title_x, title_y, ..] = layout.title;
    picture = match sized {
        Some(face) => picture.svg(element(face, summary, [title_x, title_y], style.text, true)),
        None => picture.text(Text::new(
            summary,
            Font::UiBold,
            style.text_rgba(),
            layout.title,
        )),
    };
    let rows = usize::try_from(metrics.line).unwrap_or(1).max(1);
    let width = layout.size[0] - 2 * metrics.pad[0];
    for (line, y) in lines.iter().zip((layout.text_top..).step_by(rows)) {
        picture = match sized {
            Some(face) => picture.svg(element(face, line, [metrics.pad[0], y], style.text, false)),
            None => picture.text(Text::new(
                line,
                Font::Ui,
                style.text_rgba(),
                [metrics.pad[0], y, width, metrics.line],
            )),
        };
    }
    picture
}

impl Card {
    /// Lays out a notification in a corner of an output, beside the box
    /// of the chat and of a question on it.
    pub fn new(
        theme: &mut Theme,
        note: &Note,
        icon: Option<&Path>,
        values: &Values,
        (output, corner, taken): (&OutputInfo, Corner, &[[i32; 4]]),
    ) -> Self {
        let style = &values.card;
        let size = kept_size(style.size);
        let metrics = Metrics::on(values, size, output.size[0]);
        let sized = size.map(|size| (family_of(&values.font), size, metrics.line));
        let width = |s: &str| match sized {
            Some(face) => theme.svg_width(&element(face, s, [0, 0], style.text, false)),
            None => theme.text_width(s, Font::Ui),
        };
        let title_width = match sized {
            Some(face) => theme.svg_width(&element(face, &note.summary, [0, 0], style.text, true)),
            None => theme.text_width(&note.summary, Font::UiBold),
        };
        let lines = body_lines(&note.body, metrics.most, width);
        let widths: Vec<f64> = lines.iter().map(|l| width(l)).collect();
        let layout = layout(
            icon.is_some(),
            title_width,
            &widths,
            (metrics, sized.is_some()),
        );
        let [w, h] = layout.size;
        let height = h + style.tail;
        let origin = clear_of(
            corner.origin(output.size, [w, height], values.margin),
            [w, height],
            taken,
            (values.margin[0], corner.right()),
            output.size,
        );
        let radius = f64::from(style.radius);
        let glass = values.glass.map(|glass| (glass.material(), radius));
        let ground = match &glass {
            Some((material, _)) => {
                glass::surface(layout.size.map(f64::from), radius, material, true)
            }
            None => style.shape(layout.size, style.tail_x(w, corner)),
        };
        let mut picture = Picture::new(w, height).svg(ground);
        if let (Some(path), Some(rect)) = (icon, layout.icon) {
            picture = picture.foreign(path, rect);
        }
        picture = write(
            picture,
            (&note.summary, &lines),
            &layout,
            (style, metrics, sized),
        );
        Self {
            output: output.name.clone(),
            layout,
            origin,
            size: [w, height],
            picture,
            glass,
            hovered: false,
        }
    }

    /// The name of the output that shows the card.
    pub fn output(&self) -> &str {
        &self.output
    }

    /// The box of the card on its output: x, y, width and height.
    pub fn rect(&self) -> [i32; 4] {
        let ([x, y], [w, h]) = (self.origin, self.size);
        [x, y, w, h]
    }

    /// Whether a node belongs to a card.
    pub fn owns(node: &str) -> bool {
        node.starts_with(GROUP)
    }

    /// Whether a node is the close button.
    pub fn is_close(node: &str) -> bool {
        node == CLOSE_ID
    }

    /// Creates the card and its close button.
    pub fn create(&self, theme: &mut Theme) -> Vec<Command> {
        let [x, y] = self.origin.map(f64::from);
        let mut commands = vec![Command::Create {
            id: GROUP.into(),
            kind: NodeKind::Group,
            parent: format!("screen:{}", self.output),
            props: PropsUpdate::at([x, y]),
        }];
        commands.extend(self.ground(theme));
        commands.extend([
            Command::Create {
                id: BODY.into(),
                kind: NodeKind::Image,
                parent: GROUP.into(),
                props: PropsUpdate {
                    image: Some(theme.render(&self.picture)),
                    input: Some(InputMode::Accept),
                    ..PropsUpdate::default()
                },
            },
            Command::Create {
                id: CLOSE_ID.into(),
                kind: NodeKind::Image,
                parent: GROUP.into(),
                props: PropsUpdate {
                    input: Some(InputMode::Accept),
                    ..self.close_look(theme)
                },
            },
        ]);
        commands
    }

    /// The shadow and the blur under a glass card.
    fn ground(&self, theme: &mut Theme) -> Vec<Command> {
        let Some((material, radius)) = &self.glass else {
            return Vec::new();
        };
        let [w, h] = self.size.map(f64::from);
        let reach = -f64::from(glass::REACH);
        let shadow = Command::Create {
            id: SHADOW.into(),
            kind: NodeKind::Image,
            parent: GROUP.into(),
            props: PropsUpdate {
                image: Some(glass::shadow(theme, [w, h], *radius, material, false)),
                transform: Some(Transform::translate(reach, reach, 0.0)),
                input: Some(InputMode::Pass),
                ..PropsUpdate::default()
            },
        };
        let blur = glass::backdrop(
            (GLASS, GROUP),
            [0.0, 0.0, w, h],
            (*radius, true),
            (material, true),
        );
        std::iter::once(shadow).chain(blur).collect()
    }

    /// The close button lights up under the pointer.
    pub fn hover(&mut self, theme: &mut Theme, node: &str, on: bool) -> Vec<Command> {
        if !Self::is_close(node) {
            return Vec::new();
        }
        self.hovered = on;
        vec![Command::Update {
            id: CLOSE_ID.into(),
            props: self.close_look(theme),
        }]
    }

    fn close_look(&self, theme: &mut Theme) -> PropsUpdate {
        let file = if self.hovered {
            "close-hover.svg"
        } else {
            "close.svg"
        };
        let inset = (TARGET - CLOSE) / 2;
        let picture =
            Picture::new(TARGET, TARGET).file(&theme.path(file), [inset, inset, CLOSE, CLOSE]);
        let [x, y] = [self.layout.close[0] - inset, self.layout.close[1] - inset];
        PropsUpdate {
            image: Some(theme.render(&picture)),
            transform: Some(Transform::translate(f64::from(x), f64::from(y), 0.0)),
            ..PropsUpdate::default()
        }
    }

    /// Removes the card.
    pub fn remove() -> Command {
        Command::Remove {
            id: GROUP.into(),
            to: None,
        }
    }
}

/// How long a card takes to fade in and out, in milliseconds: it never pops
/// in or out in one frame (dj1-14).
pub const FADE_MS: f64 = 160.0;

/// The commands of a card that first shows, made so that it fades in: its
/// group is created clear and then animated to full.
#[must_use]
pub fn fade_in(mut commands: Vec<Command>) -> Vec<Command> {
    let mut fades = false;
    for command in &mut commands {
        if let Command::Create { id, props, .. } = command
            && id == GROUP
        {
            props.opacity = Some(0.0);
            fades = true;
        }
    }
    if fades {
        commands.push(animate(1.0, Easing::EaseOut));
    }
    commands
}

/// The commands that fade the card out; it takes no click while it does.
/// [`Card::remove`] follows when the fade is over.
#[must_use]
pub fn leave() -> Vec<Command> {
    let pass = |id: &str| Command::Update {
        id: id.into(),
        props: PropsUpdate {
            input: Some(InputMode::Pass),
            ..PropsUpdate::default()
        },
    };
    vec![pass(BODY), pass(CLOSE_ID), animate(0.0, Easing::EaseIn)]
}

fn animate(opacity: f64, easing: Easing) -> Command {
    Command::Animate {
        id: GROUP.into(),
        props: PropsUpdate {
            opacity: Some(opacity),
            ..PropsUpdate::default()
        },
        duration: FADE_MS,
        easing,
    }
}

/// How long the main loop may sleep before it looks for new
/// notifications: the bus thread cannot wake the read of the core socket,
/// so the loop polls at 10 Hz until the client of chora-scene can wait on
/// a wake file descriptor.
pub const POLL: Duration = Duration::from_millis(100);

#[cfg(test)]
mod tests {
    use super::*;

    fn note(id: u32, expire_ms: i32) -> Note {
        Note {
            id,
            icon: String::new(),
            summary: format!("n{id}"),
            body: String::new(),
            actions: Vec::new(),
            life: Life::of(expire_ms, Life::Asked),
            urgent: false,
        }
    }

    /// dj1-14: the toast fades in and out over at least 150 ms, never in one frame.
    #[test]
    fn the_toast_fades_in_and_out_and_never_pops() {
        let made = fade_in(vec![Command::Create {
            id: GROUP.into(),
            kind: NodeKind::Group,
            parent: "screen:X".into(),
            props: PropsUpdate::default(),
        }]);
        assert!(
            matches!(&made[0], Command::Create { props, .. } if props.opacity == Some(0.0)),
            "the card is created clear"
        );
        let grows = |c: &Command| {
            matches!(c, Command::Animate { id, props, duration, .. }
                if id == GROUP && props.opacity == Some(1.0) && *duration >= 150.0)
        };
        assert!(made.iter().any(grows), "it fades in over 150 ms: {made:?}");
        let out = leave();
        let fades = |c: &Command| {
            matches!(c, Command::Animate { id, props, duration, .. }
                if id == GROUP && props.opacity == Some(0.0) && *duration >= 150.0)
        };
        assert!(out.iter().any(fades), "it fades out over 150 ms: {out:?}");
        let ignores = |id: &str| {
            out.iter().any(|c| {
                matches!(c, Command::Update { id: i, props }
                if i == id && props.input == Some(InputMode::Pass))
            })
        };
        assert!(
            ignores(BODY) && ignores(CLOSE_ID),
            "it takes no click while it leaves"
        );
    }

    fn queue() -> Queue {
        Queue::new(chora_kit::settings::parse(crate::config::DEFAULT).unwrap())
    }

    /// The chat panel of tiling stands at the right edge, 400 pixels
    /// wide: a card in a right corner steps to its left, one that does
    /// not touch it stays, and one in a left corner beside a panel at the
    /// left steps to its right. A chat wider than the room beside it: the
    /// card steps above it from a bottom corner, below it from a top
    /// corner, never over it.
    #[test]
    fn the_card_steps_aside_of_the_chat_panel() {
        let size = [300, 80];
        let out = [1280, 800];
        let corner = |right| (16, right);
        let panel = [856, 24, 400, 752];
        assert_eq!(
            aside([964, 704], size, panel, corner(true), out),
            [540, 704]
        );
        let high = [856, 24, 400, 300];
        assert_eq!(aside([964, 704], size, high, corner(true), out), [964, 704]);
        let left = [24, 24, 400, 752];
        assert_eq!(aside([16, 704], size, left, corner(false), out), [440, 704]);
        let wide = [100, 0, 1180, 800];
        assert_eq!(aside([964, 704], size, wide, corner(true), out), [0, 704]);
        let broad = [100, 300, 1180, 450];
        assert_eq!(
            aside([964, 704], size, broad, corner(true), out),
            [964, 204]
        );
        let low = [100, 60, 1180, 450];
        assert_eq!(aside([964, 16], size, low, corner(true), out), [964, 526]);
    }

    /// In tiling a notice covered the question card (12-24): it steps aside
    /// of it, and of the chat beside it too.
    #[test]
    fn the_card_covers_neither_the_question_nor_the_chat() {
        let (size, out, edge) = ([300, 80], [1280, 800], (16, true));
        let question = [704, 560, 560, 200];
        let chat = [300, 24, 400, 752];
        let at = clear_of([964, 704], size, &[question], edge, out);
        assert_eq!(at, [388, 704]);
        let at = clear_of([964, 704], size, &[chat, question], edge, out);
        assert_eq!(at, [0, 704], "left of both");
    }

    /// The log of a test: what a subscriber writes, kept in memory.
    #[derive(Clone, Default)]
    struct Log(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

    impl std::io::Write for Log {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().expect("the log").extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// sr-9: a size outside the bounds is a warning of the log of the
    /// plugin, which `RUST_LOG` filters, not a line on stderr.
    #[test]
    fn a_size_outside_the_bounds_is_a_warning_of_the_log() {
        let log = Log::default();
        let writer = log.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_writer(move || writer.clone())
            .with_ansi(false)
            .finish();
        let kept = tracing::subscriber::with_default(subscriber, || kept_size(Some(1000)));
        assert_eq!(kept, Some(*SIZES.end()));
        let text = String::from_utf8(log.0.lock().expect("the log").clone()).expect("text");
        assert!(text.contains("WARN"), "{text}");
        assert!(text.contains("card.size 1000"), "{text}");
    }

    #[test]
    fn the_card_fits_its_text() {
        let short = layout(true, 40.0, &[], (Metrics::of(None), false));
        assert_eq!(short.size, [MIN_WIDTH, 32]);
        assert_eq!(short.icon, Some([10, 8, 16, 16]));
        assert_eq!(short.title[0], 32);
        let long = layout(false, 40.0, &[300.0, 120.0], (Metrics::of(None), false));
        assert_eq!(long.size, [320, 29 + 26 + 10]);
        assert_eq!(long.close, [320 - 20, 6, 14, 14]);
        assert!(long.icon.is_none());
    }

    /// The notices of the construct were opaque boxes at the bottom right,
    /// over the labels of the panes, and their close button was 14 pixels
    /// small (12-24). They are glass under the voice island, whose capsule
    /// ends 72 pixels under the upper edge.
    #[test]
    fn the_card_of_the_space_is_glass_under_the_island() {
        use chora_kit::glass::{CAPSULE, MARGIN, UNIT};
        let looks = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("looks");
        for (name, glass) in [("construct", Glass::Light), ("construct-dark", Glass::Dark)] {
            let values: Values = chora_draw::assets::values(&looks.join(name)).unwrap();
            assert_eq!(values.glass, Some(glass));
            assert_eq!(values.corner, Corner::TopRight);
            assert_eq!(f64::from(values.margin[0]), MARGIN);
            assert!(f64::from(values.margin[1]) >= MARGIN + CAPSULE + UNIT);
            let metrics = Metrics::on(&values, values.card.size, 1280);
            let card = layout(false, 80.0, &[200.0], (metrics, true));
            let [x, y, w, h] = card.close;
            assert!(x + i32::midpoint(w, TARGET) <= card.size[0] && y >= (TARGET - h) / 2);
        }
    }

    /// The card of mc shows only while the margin column hides: the column
    /// prints the notices itself. The words of the bottom line begin 44
    /// pixels over the lower edge, and the card ends above them on a line
    /// of the grid, whose last line ends 27 pixels over the edge. It is
    /// wider than the column, which has 12 to 16 lines of 28 pixels.
    #[test]
    fn the_card_of_mc_stands_on_the_grid_above_the_bottom_line() {
        let looks = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("looks");
        for name in ["mc", "mc-dark"] {
            let values: Values = chora_draw::assets::values(&looks.join(name)).unwrap();
            let [side, foot] = values.margin;
            assert!(side <= 56 && foot >= 44, "{name}: {foot}");
            assert_eq!((foot - 27) % 28, 0, "{name}: {foot}");
            for (output, column) in [(1280, 336), (1440, 364), (1920, 448)] {
                let metrics = Metrics::on(&values, values.card.size, output);
                let card = layout(false, 40.0, &[100.0], (metrics, true));
                assert!(
                    card.size[0] > column,
                    "{name}: {} at {output}",
                    card.size[0]
                );
                assert!(card.size[1] >= 2 * 28, "two lines of the grid");
            }
        }
    }

    #[test]
    fn a_sized_text_has_a_line_of_147_hundredths_and_a_wider_card() {
        let small = Metrics::of(None);
        assert_eq!((small.line, small.most), (LINE, MAX_TEXT));
        let sized = Metrics::of(Some(19));
        assert_eq!(sized.line, 28);
        assert!(sized.most > 500.0 && sized.most < 530.0, "{}", sized.most);
        let card = layout(false, 40.0, &[400.0], (sized, true));
        assert_eq!(card.size, [420, 8 + 28 + 5 + 28 + 10]);
        assert_eq!(card.title[3], 28);
        assert_eq!(Metrics::of(Some(11)).line, 17);
    }

    /// The default card, with the assets of the plugin or without any,
    /// draws the title and the body at 14 pixels or more (guide I6), and
    /// its height follows the line of that size.
    #[test]
    fn the_default_card_draws_its_text_at_14_pixels_or_more() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let from_assets: Values = chora_draw::assets::values(&dir).unwrap();
        for values in [from_assets, Values::default()] {
            let size = bounded(values.card.size).0;
            assert!(
                size.is_some_and(|s| s >= 14),
                "the default card text is {size:?}, guide wants 14 px"
            );
            let metrics = Metrics::of(size);
            let card = layout(false, 40.0, &[100.0], (metrics, true));
            assert_eq!(
                card.size[1],
                PADDING[1] + metrics.line + GAP + metrics.line + 10
            );
        }
    }

    #[test]
    fn a_text_size_outside_the_range_is_clamped_with_a_message() {
        for (bad, kept) in [(0, 14), (13, 14), (49, 48), (100_000, 48), (u32::MAX, 48)] {
            let (size, message) = bounded(Some(bad));
            assert_eq!(size, Some(kept), "size {bad}");
            let message = message.unwrap_or_default();
            assert!(message.contains(&bad.to_string()), "{message}");
            assert!(
                message.contains("14") && message.contains("48"),
                "{message}"
            );
            let metrics = Metrics::of(size);
            assert!(metrics.line > 0 && metrics.line < 100, "{}", metrics.line);
        }
        for good in [14, 19, 48] {
            assert_eq!(bounded(Some(good)), (Some(good), None));
        }
        assert_eq!(bounded(None), (None, None));
    }

    #[test]
    fn the_metrics_of_any_size_do_not_overflow() {
        for size in [0, 1, 100_000, u32::MAX] {
            let metrics = Metrics::of(bounded(Some(size)).0);
            assert!(metrics.line > 0 && metrics.line < 100, "size {size}");
        }
    }

    #[test]
    fn a_font_with_a_character_that_a_family_lacks_is_the_sans_of_the_host() {
        assert_eq!(family_of(" Inter "), "Inter");
        assert_eq!(family_of("TeX Gyre Pagella"), "TeX Gyre Pagella");
        let list = "TeX Gyre Pagella, DejaVu Serif";
        assert_eq!(family_of(list), list, "a second choice of the look");
        assert_eq!(family_of("a\"b"), chora_draw::text::SANS_SERIF);
        assert_eq!(family_of(""), chora_draw::text::SANS_SERIF);
    }

    fn chars_wide(s: &str) -> f64 {
        f64::from(u32::try_from(s.chars().count()).unwrap_or(u32::MAX)) * 6.0
    }

    #[test]
    fn an_unbounded_body_is_cut_to_a_few_lines_with_an_ellipsis() {
        let body = "word ".repeat(200_000);
        let lines = body_lines(&body, MAX_TEXT, chars_wide);
        assert!(lines.len() <= MAX_LINES, "{} lines", lines.len());
        assert!(lines.last().is_some_and(|l| l.ends_with('…')));
        let one_line = "x".repeat(1_000_000);
        let lines = body_lines(&one_line, MAX_TEXT, chars_wide);
        assert!(lines.iter().map(String::len).sum::<usize>() <= MAX_BYTES + MAX_LINES * 4);
    }

    #[test]
    fn notifications_wait_their_turn() {
        let now = Instant::now();
        let mut queue = queue();
        queue.push(note(1, 10_000), now);
        queue.push(note(2, 0), now);
        queue.push(note(3, 10_000), now);
        assert_eq!(queue.current().map(|n| n.id), Some(1));
        let mut two = note(2, 0);
        two.summary = "new".into();
        queue.push(two, now);
        assert_eq!(queue.waiting.len(), 2);
        assert_eq!(queue.expire(now + Duration::from_secs(9)).len(), 0);
        let later = now + Duration::from_secs(10);
        assert_eq!(queue.expire(later), [Signal::Closed(1, Reason::Expired)]);
        assert_eq!(queue.current().map(|n| n.id), Some(3));
        assert_eq!(
            queue.close(3, Reason::Closed, later),
            [Signal::Closed(3, Reason::Closed)]
        );
        assert_eq!(queue.current().map(|n| n.summary.as_str()), Some("new"));
        assert_eq!(queue.due(), None);
        assert_eq!(queue.close(3, Reason::Closed, later).len(), 0);
    }

    /// An urgent notice without an end held back every later one until a
    /// click.
    #[test]
    fn a_notice_without_an_end_holds_back_none_with_one() {
        let now = Instant::now();
        let mut queue = queue();
        queue.push(note(1, 0), now);
        queue.push(note(2, 0), now);
        queue.push(note(3, 10_000), now);
        assert_eq!(queue.current().map(|n| n.id), Some(3));
        queue.expire(now + Duration::from_secs(10));
        assert_eq!(queue.current().map(|n| n.id), Some(1), "it comes back");
        assert_eq!(queue.waiting_ids(), [2]);
    }

    /// The warning of an empty battery waited behind ten messages. It has
    /// the next turn, and those that wait and end by themselves wait for no
    /// click on it: it comes back after them and stays.
    #[test]
    fn a_critical_notice_has_the_next_turn_and_stays() {
        let now = Instant::now();
        let critical = |id| Note {
            urgent: true,
            ..note(id, 0)
        };
        let mut queue = queue();
        for id in [1, 2, 3] {
            queue.push(note(id, 10_000), now);
        }
        queue.push(critical(4), now);
        let mut shown = Vec::new();
        for turn in 1..=6 {
            shown.extend(queue.current().map(|n| n.id));
            queue.expire(now + Duration::from_secs(10 * turn));
        }
        assert_eq!(shown, [1, 4, 2, 3, 4, 4]);
        assert_eq!(queue.closed_ids(), [1, 2, 3]);
        queue.push(critical(5), now);
        assert_eq!(queue.current().map(|n| n.id), Some(5), "a new warning");
    }

    /// The turn of a critical notice is whole: neither a message right
    /// after it nor the level of the volume sends it behind those that
    /// wait. A notice that becomes critical while it waits has the turn, and
    /// one that no longer is has none.
    #[test]
    fn nothing_cuts_the_turn_of_a_critical_notice() {
        let now = Instant::now();
        let critical = |id| Note {
            urgent: true,
            ..note(id, 0)
        };
        let ids = |queue: &mut Queue, seconds: &[u64]| {
            let mut shown = vec![queue.current().unwrap().id];
            for second in seconds {
                queue.expire(now + Duration::from_secs(*second));
                shown.push(queue.current().unwrap().id);
            }
            shown
        };
        let mut first = queue();
        first.push(critical(9), now);
        first.push(note(1, 10_000), now);
        first.push(note(2, 10_000), now);
        assert_eq!(ids(&mut first, &[10, 20, 30, 60]), [9, 1, 2, 9, 9]);
        let mut level = queue();
        level.push(critical(9), now);
        level.push(note(1, 10_000), now);
        let own = Note {
            life: Life::Own(1000),
            ..note(8, 0)
        };
        level.push(own, now);
        assert_eq!(ids(&mut level, &[1, 11, 21]), [8, 9, 1, 9]);
        let mut changed = queue();
        for id in [1, 2, 3] {
            changed.push(note(id, 10_000), now);
        }
        changed.push(critical(3), now);
        assert_eq!(ids(&mut changed, &[10, 20, 30]), [1, 3, 2, 3]);
        let mut calm = queue();
        calm.push(note(1, 10_000), now);
        calm.push(note(2, 10_000), now);
        calm.push(critical(3), now);
        calm.push(note(3, 10_000), now);
        assert_eq!(ids(&mut calm, &[10, 20]), [1, 2, 3]);
    }

    /// The level of the volume shows at the key, not ten seconds later,
    /// and again at the next key while another notice shows.
    #[test]
    fn the_answer_of_a_plugin_shows_at_once() {
        let now = Instant::now();
        let mut queue = queue();
        let level = || Note {
            life: Life::Own(1500),
            ..note(2, 0)
        };
        queue.push(note(1, 10_000), now);
        queue.push(level(), now);
        assert_eq!(queue.current().map(|n| n.id), Some(2));
        queue.push(level(), now + Duration::from_secs(1));
        queue.expire(now + Duration::from_secs(2));
        assert_eq!(queue.current().map(|n| n.id), Some(2));
        queue.expire(now + Duration::from_millis(2500));
        assert_eq!(queue.current().map(|n| n.id), Some(1));
        assert_eq!(queue.waiting_ids().len(), 0);
    }

    /// The notice of a screenshot came back after that of the next one.
    #[test]
    fn a_second_answer_of_the_same_kind_ends_the_first() {
        let now = Instant::now();
        let mut queue = queue();
        let saved = |id, file: &str| Note {
            life: Life::Own(6000),
            summary: "Screenshot saved".into(),
            body: file.into(),
            ..note(id, 0)
        };
        queue.push(saved(1, "one.png"), now);
        queue.push(saved(2, "two.png"), now);
        assert_eq!(queue.waiting_ids().len(), 0);
        assert_eq!(queue.closed_ids(), [1]);
        queue.expire(now + Duration::from_secs(6));
        assert_eq!(queue.current().map(|n| n.id), None);
    }

    #[test]
    fn a_replacement_starts_the_time_again() {
        let now = Instant::now();
        let mut queue = queue();
        queue.push(note(1, 10_000), now);
        let later = now + Duration::from_secs(5);
        queue.push(note(1, 10_000), later);
        assert_eq!(queue.due(), Some(later + Duration::from_secs(10)));
    }

    #[test]
    fn a_click_invokes_the_default_action() {
        let now = Instant::now();
        let mut queue = queue();
        let mut one = note(1, 0);
        one.actions = vec!["default".into()];
        queue.push(one, now);
        queue.push(note(2, 0), now);
        assert_eq!(
            queue.click(now),
            [
                Signal::Action(1, "default".into()),
                Signal::Closed(1, Reason::Dismissed)
            ]
        );
        assert_eq!(queue.click(now), [Signal::Closed(2, Reason::Dismissed)]);
        assert_eq!(queue.click(now).len(), 0);
    }
}
