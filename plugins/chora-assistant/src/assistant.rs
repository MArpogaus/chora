//! The assistant of the voice agent: a figure above the corner of the
//! first output that follows the state of the agent (D65) and speaks its
//! sentences in a bubble. The figure is a picture of the folder with one
//! element for each state, or the dot of the host. The core moves and
//! scales it. A picture with elements named `STATE-shut` blinks.

use std::time::{Duration, Instant};

use crate::{
    chat::Face,
    config::{Figure, Values},
    island::{self, Content},
};
use chora_draw::{
    bubble::Style,
    text::{Font, Text, wrap},
    theme::{Picture, Theme},
};
use chora_kit::hud::{Anchor, render};
use chora_scene::{
    Command, Easing, InputMode, NodeKind, OutputInfo, PropsUpdate, Transform, Uniform,
};

/// The group of the HUD folder under `screen:OUTPUT`.
const GROUP: &str = "hud";
/// The group that moves: leans, wobbles and bounces.
const BODY: &str = "hud-body";
/// The image of the figure, which takes the clicks.
pub const CLIP: &str = "hud-figure";
/// The balloon of the spoken sentence.
const SPEECH: &str = "hud-line";
/// The tail of the balloon of the sentence where it leans out of its box.
const SPEECH_TAIL: &str = "hud-line-tail";
/// The node that names the state in words, for readers of the scene.
const STATE: &str = "hud-state";
/// The state word beside the figure, if the folder shows one.
const WORD: &str = "hud-word";
/// The shadow and the hairline of the island.
const SHADOW: &str = "hud-island-shadow";
/// The turning or pulsing ring of the island in a busy state.
const RING: &str = "hud-island-ring";
/// The shader of that ring.
const RING_SHADER: &str = include_str!("../ring.frag");
/// The rect of the tint of the island over the blur.
const ISLAND_GLASS: &str = "hud-island-glass";
const PAD: i32 = 10;
const LINE: i32 = 13;
const MIN_WIDTH: i32 = 120;
/// The widest line of the assistant's speech.
const MAX_SPEECH: f64 = 220.0;

/// The size of the dot of the host.
const DOT_SIZE: [i32; 2] = [24, 24];
/// The dot of the host: one group for each state, one per line.
const DOT: &str = include_str!("../huds/neutral/dot.svg");

/// How long the eyes stay shut.
const BLINK: Duration = Duration::from_millis(140);
/// How long the balloon stays after its sentence ends.
const LINGER: Duration = Duration::from_secs(3);
/// How long the island keeps a sentence after it ends.
const ISLAND_LINGER: Duration = Duration::from_secs(2);
/// How long the balloon takes to fade out, in milliseconds: a capture 200 ms
/// after it went finds it gone, never half transparent.
const FADE: f64 = 160.0;

/// How long the island takes to cross-fade to the other theme, in milliseconds: as long as the space.
const THEME_FADE_MS: f64 = 1000.0;

/// The time between two frames of that fade.
const FADE_FRAME: Duration = Duration::from_millis(33);

/// The widest line of a sentence without a box.
const MAX_PLAIN: f64 = 420.0;
/// The widest line of a sentence that names a size.
const MAX_PLAIN_SIZED: f64 = 640.0;
/// The gap between the figure and a sentence without a box.
const BESIDE: i32 = 8;
/// The gap between the figure and an open chat panel.
const PANEL_GAP: i32 = 12;
/// The padding of the backing of a sentence without a box.
const BACKING: i32 = 4;
/// The height of the line of text of the state word, which has the size of
/// text that a person reads.
const WORD_LINE: i32 = 18;
/// The padding and the corner radius of the chip of the state word.
const WORD_PAD: i32 = 10;
const WORD_RADIUS: i32 = 12;
/// How far above and below the figure a balloon may reach.
const BALLOON_REACH: i32 = 144;

/// What the figure does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    /// Blinks now and then.
    Idle,
    /// Eyes wide, leaning in.
    Listening,
    /// Eyes up, a slight wobble.
    Thinking,
    /// A gentle bounce while the balloon shows the text.
    Speaking,
    /// Raised eyebrows.
    Asking,
    /// Eyes shut, dimmed: the agent sleeps, and its mic still listens
    /// for the wake words.
    Sleeping,
}

/// The opacity of the figure while the agent sleeps.
const DIM: f64 = 0.55;

/// The pose for a state of the voice agent: the state of `voice.state`
/// or of the method `state`.
pub fn pose(state: &str) -> Pose {
    match state {
        "sleeping" | "asleep" => Pose::Sleeping,
        "listening" | "recording" => Pose::Listening,
        "transcribing" | "thinking" | "tool" | "working" => Pose::Thinking,
        "speaking" => Pose::Speaking,
        "question" | "confirming" => Pose::Asking,
        _ => Pose::Idle,
    }
}

/// The name of a state of the voice agent in the context of a HUD folder:
/// `asleep`, `listening`, `thinking`, `working`, `question`, `speaking`,
/// else `idle`.
pub fn context_state(state: &str) -> &'static str {
    match state {
        "sleeping" | "asleep" => "asleep",
        "listening" | "recording" => "listening",
        "transcribing" | "thinking" => "thinking",
        "tool" | "working" => "working",
        "speaking" => "speaking",
        "question" | "confirming" => "question",
        _ => "idle",
    }
}

impl Pose {
    /// The opacity of the picture: dimmed while the agent sleeps.
    fn opacity(self) -> f64 {
        if self == Self::Sleeping { DIM } else { 1.0 }
    }

    /// The move of the body at a step of the pose: the scale, the offset
    /// and the time in milliseconds. None: it holds still.
    fn motion(self, step: u32) -> Option<([f64; 2], [f64; 2], f64)> {
        let even = step.is_multiple_of(2);
        match (self, step) {
            (Self::Idle, 0) => Some(([1.0, 1.0], [0.0, 0.0], 300.0)),
            (Self::Listening, 0) => Some(([1.0, 1.0], [-2.0, 0.0], 250.0)),
            (Self::Asking, 0) => Some(([1.0, 1.0], [0.0, -2.0], 250.0)),
            (Self::Thinking, _) => Some(([1.0, 1.0], [if even { 2.0 } else { -2.0 }, 0.0], 700.0)),
            (Self::Speaking, _) if even => Some(([1.0, 1.0], [0.0, -4.0], 180.0)),
            (Self::Speaking, _) => Some(([1.0, 1.0], [0.0, 0.0], 180.0)),
            _ => None,
        }
    }
}

/// The group of the dot of the host for a state, as one line of its SVG;
/// the group `idle` for a state that has none.
fn dot_group(state: &str) -> &'static str {
    let line = |id: &str| DOT.lines().find(|l| l.contains(&format!("id=\"{id}\"")));
    line(state).or_else(|| line("idle")).unwrap_or_default()
}

/// The figure in a state, with its eyes open or shut.
fn draw(theme: &Theme, look: &Figure, state: &str, shut: bool) -> Picture {
    match look {
        Figure::Dot => {
            let [w, h] = DOT_SIZE;
            Picture::new(w, h).svg(dot_group(state))
        }
        Figure::Sheet {
            sheet,
            template,
            size: [w, h],
        } => {
            let has = |id: &str| theme.size(*sheet, id).is_some();
            let id = element_of(has, template, state, shut);
            Picture::new(*w, *h).in_place(*sheet, &id, [0, 0, *w, *h])
        }
    }
}

/// The id of the element of a sheet for a state: the template with the
/// state, `idle` where the sheet has no such element, and with shut eyes
/// the element `ID-shut` where the sheet has one.
fn element_of(has: impl Fn(&str) -> bool, template: &str, state: &str, shut: bool) -> String {
    let named = render(template, &serde_json::json!({ "state": state }));
    let id = if has(&named) {
        named
    } else {
        "idle".to_owned()
    };
    let closed = format!("{id}-shut");
    if shut && has(&closed) { closed } else { id }
}

/// The top-left corner of a sentence without a box: beside the figure
/// (x, y, width, height), on the side of the middle of the area, with its
/// top at the top of the figure, inside the area.
fn beside([w, h]: [i32; 2], [fx, fy, fw, _]: [i32; 4], [ax, ay, aw, ah]: [i32; 4]) -> [i32; 2] {
    let at_right = fx + fw / 2 >= ax + aw / 2;
    let x = if at_right {
        fx - BESIDE - w
    } else {
        fx + fw + BESIDE
    };
    [
        x.clamp(ax, (ax + aw - w).max(ax)),
        fy.clamp(ay, (ay + ah - h).max(ay)),
    ]
}

impl Figure {
    /// The size of the picture.
    pub fn size(&self) -> [i32; 2] {
        match self {
            Self::Dot => DOT_SIZE,
            Self::Sheet { size, .. } => *size,
        }
    }

    /// The point that the body turns around: the middle of a figure, the
    /// foot of one that is taller than wide.
    fn pivot(&self) -> [f64; 2] {
        let [w, h] = self.size().map(f64::from);
        if h > w {
            [w / 2.0, h]
        } else {
            [w / 2.0, h / 2.0]
        }
    }

    /// Where the tail of the balloon points: above the head.
    fn head(&self) -> [i32; 2] {
        [self.size()[0] / 2, 0]
    }
}

/// The top-left corner of a picture of a size at an anchor of an area of
/// the output (x, y, width, height), with the margin to the edges.
pub fn origin(anchor: Anchor, area: [i32; 4], size: [i32; 2], margin: [i32; 2]) -> [i32; 2] {
    let [x, y, w, h] = area;
    let left = x + margin[0];
    let right = x + w - margin[0] - size[0];
    let centre_x = x + (w - size[0]) / 2;
    let top = y + margin[1];
    let bottom = y + h - margin[1] - size[1];
    let centre_y = y + (h - size[1]) / 2;
    match anchor {
        Anchor::TopLeft => [left, top],
        Anchor::Top => [centre_x, top],
        Anchor::TopRight => [right, top],
        Anchor::Left => [left, centre_y],
        Anchor::Center => [centre_x, centre_y],
        Anchor::Right => [right, centre_y],
        Anchor::BottomLeft => [left, bottom],
        Anchor::Bottom => [centre_x, bottom],
        Anchor::BottomRight => [right, bottom],
    }
}

/// The area of an output where the HUD anchors, in the coordinates of the
/// output: its work area, which leaves out the panels and bars of the
/// window managers.
#[must_use]
pub fn work_area(output: &OutputInfo) -> [i32; 4] {
    let [x, y, w, h] = output.layout_area();
    if w <= 0 || h <= 0 {
        return [0, 0, output.size[0], output.size[1]];
    }
    [x - output.position[0], y - output.position[1], w, h]
}

/// The transform of the body: scaled from its foot and moved.
fn body([px, py]: [f64; 2], [sx, sy]: [f64; 2], [dx, dy]: [f64; 2]) -> Transform {
    Transform::translate(px + dx, py + dy, 0.0)
        .then(&Transform::scale(sx, sy, 1.0))
        .then(&Transform::translate(-px, -py, 0.0))
}

/// The time between two blinks, a little different each time.
fn blink_gap(blinks: u32) -> Duration {
    Duration::from_millis(2500 + u64::from(blinks.wrapping_mul(1777) % 3500))
}

/// The figure on the overlay root of an output.
pub struct Assistant {
    values: Values,
    /// The top-left corner of the picture, in output coordinates.
    origin: [i32; 2],
    /// Where the corner is without a chat panel beside it.
    home: [i32; 2],
    /// The width of the output.
    area: [i32; 4],
    /// The state of the voice agent, as [`context_state`] names it.
    state: &'static str,
    /// The state in words, as the figure shows it.
    label: String,
    pose: Pose,
    shut: bool,
    /// The next move of the pose.
    step: u32,
    blinks: u32,
    /// When the body moves next; none while it holds still.
    moves_at: Option<Instant>,
    /// When the eyes open or shut next.
    blinks_at: Instant,
    /// The box of a plain sentence with a place, from the client of the
    /// slot: the words stand at its foot, as wide as the box.
    line_box: Option<[i32; 4]>,
    /// The nodes of the balloon that exist: the balloon, its leaning tail.
    balloon: Vec<&'static str>,
    /// When the balloon fades out.
    fades_at: Option<Instant>,
    /// The size of the state word, none without one.
    word: [i32; 2],
    /// What the island shows, for a folder with `style: island`.
    island: Option<Content>,
    /// Whether the figure shows, as the host told the core.
    shown: bool,
    /// The size of the island.
    island_size: [i32; 2],
    /// The file of `ring.frag`, none where it cannot be written: the ring
    /// then stays a still picture.
    ring_shader: Option<String>,
    /// The theme the island came from and when it began to cross-fade to the
    /// one of the look (dj1-11).
    fade: Option<(bool, Instant)>,
}

/// The leaning tail of a balloon and its top-left corner, if it has one.
type Leaning = Option<(Picture, [i32; 2])>;

/// The least space between a balloon and the right edge of its area.
const SCREEN_EDGE: i32 = 2;

/// Where a balloon goes: its top-left corner, the x of its tail tip in it
/// and whether it hangs below the figure without a tail. A balloon sits
/// above the tip, with its tail pointing down at it, inside an area of
/// the output; where it would leave the top of the area, it sits below
/// the bottom of the figure instead.
fn place(
    (style, tail_left): (&Style, bool),
    [w, h]: [i32; 2],
    [tip_x, tip_y]: [i32; 2],
    (area, figure_bottom): ([i32; 4], i32),
) -> ([i32; 2], i32, bool) {
    let [ax, ay, aw, _] = area;
    let left = if tail_left {
        (tip_x - style.tail_inset).max(ax).min(ax + aw - w)
    } else {
        let right = (tip_x + style.tail_inset).min(ax + aw - SCREEN_EDGE);
        (right - w).max(ax)
    };
    let tail = (tip_x - left).max(style.radius + style.tail_base);
    let above = tip_y - style.drop(w, tail) - h;
    if above >= ay {
        ([left, above], tail, false)
    } else {
        ([left, figure_bottom], tail, true)
    }
}

/// A balloon with text only, as the assistant speaks: its picture and its
/// top-left corner, for a tail tip at a point of an area of the output. The
/// text is the small one of the host without a face.
fn speech(
    theme: &mut Theme,
    (style, tail_left, face): (&Style, bool, Option<&Face>),
    text: &str,
    (tip, anchor): ([i32; 2], ([i32; 4], i32)),
) -> (Picture, [i32; 2], i32, Leaning) {
    let width = |s: &str| match face {
        Some(face) => theme.svg_width(&face.element(s, [0, 0], [0, 0, 0])),
        None => theme.text_width(s, Font::Ui),
    };
    let row = face.map_or(LINE, Face::line);
    let lines = wrap(text, MAX_SPEECH, width);
    let text_width = lines.iter().map(|l| width(l)).fold(0.0, f64::max);
    #[expect(clippy::cast_possible_truncation, reason = "a text width in pixels")]
    let w = (PAD + (text_width.ceil() as i32) + PAD).max(MIN_WIDTH);
    let h = PAD + i32::try_from(lines.len()).unwrap_or(0) * row + PAD;
    let (origin, tail, below) = place((style, tail_left), [w, h], tip, anchor);
    let style = Style {
        tail: if below { 0 } else { style.tail },
        ..style.clone()
    };
    let mut picture = Picture::new(w, h + style.tail).svg(style.shape([w, h], tail));
    let colour = style.text_rgba();
    let ink = [colour[0], colour[1], colour[2]];
    for (n, line) in (0..).zip(&lines) {
        let y = PAD + n * row;
        picture = match face {
            Some(face) => picture.svg(face.element(line, [PAD, y], ink)),
            None => picture.text(Text::new(
                line,
                Font::Ui,
                colour,
                [PAD, y, w - 2 * PAD, row],
            )),
        };
    }
    let lean = style.lean([w, h], tail).map(|lean| {
        let tail = Picture::new(lean.size[0], lean.size[1]).svg(lean.svg);
        (tail, [origin[0] + lean.at[0], origin[1] + lean.at[1]])
    });
    (picture, origin, style.tail, lean)
}

impl Assistant {
    /// Creates the figure in an output at an anchor, `label` being the
    /// state in words. Where the folder's place would put the figure partly
    /// outside the output, the neutral dot stands in the neutral place.
    pub fn new(
        theme: &mut Theme,
        values: &Values,
        (output, anchor): (&OutputInfo, Anchor),
        (state, label, now): (&'static str, &str, Instant),
    ) -> (Self, Vec<Command>) {
        let mut values = values.clone();
        let area = work_area(output);
        let island = values.island.then(|| Content {
            word: label.to_owned(),
            ..Content::default()
        });
        let island_size = island.as_ref().map_or([0, 0], |content| {
            island::picture(theme, content, &chora_kit::glass::Material::of(values.dark)).size
        });
        let size = if values.island {
            island_size
        } else {
            values.figure.size()
        };
        let mut origin = origin(anchor, area, size, values.margin);
        if !inside(origin, size, output.size) {
            values = Values::neutral(&values.font);
            origin = origin_of(&values, area);
        }
        let island = island.filter(|_| values.island);
        let ring_shader = (values.island)
            .then(|| theme.cache_file("ring.frag", RING_SHADER).ok())
            .flatten()
            .map(|path| path.to_string_lossy().into_owned());
        let assistant = Self {
            shown: !values.quiet,
            values,
            origin,
            home: origin,
            area,
            state,
            label: label.to_owned(),
            pose: pose(state),
            shut: false,
            step: 0,
            blinks: 0,
            line_box: None,
            balloon: Vec::new(),
            fades_at: None,
            word: [0, 0],
            island_size,
            ring_shader,
            fade: None,
            moves_at: None,
            blinks_at: now + Duration::from_secs(86_400),
            island,
        };
        let assistant = if assistant.island.is_some() {
            assistant
        } else {
            Self {
                moves_at: Some(now),
                blinks_at: now + blink_gap(0),
                ..assistant
            }
        };
        let mut assistant = assistant;
        let commands = assistant.created(theme, &output.name, label);
        (assistant, commands)
    }

    /// The commands that create the nodes of the figure on an output.
    fn created(&mut self, theme: &mut Theme, output: &str, label: &str) -> Vec<Command> {
        let [x, y] = self.origin.map(f64::from);
        let figure = self.values.figure.clone();
        let figure = &figure;
        let word = self.word(theme, label).map(|props| Command::Create {
            id: WORD.into(),
            kind: NodeKind::Image,
            parent: GROUP.into(),
            props,
        });
        let under: Vec<Command> = self
            .shadow(theme, true)
            .into_iter()
            .chain(self.island_backdrop(true))
            .collect();
        vec![
            Command::Create {
                id: GROUP.into(),
                kind: NodeKind::Group,
                parent: format!("screen:{output}"),
                props: PropsUpdate {
                    transform: Some(Transform::translate(x, y, 0.0)),
                    visible: Some(self.shown),
                    ..PropsUpdate::default()
                },
            },
            Command::Create {
                id: STATE.into(),
                kind: NodeKind::Group,
                parent: GROUP.into(),
                props: PropsUpdate {
                    meta: Some([("text".to_owned(), label.to_owned())].into()),
                    ..PropsUpdate::default()
                },
            },
        ]
        .into_iter()
        .chain(under)
        .chain([
            group(
                BODY,
                GROUP.into(),
                body(figure.pivot(), [1.0, 1.0], [0.0, 0.0]),
            ),
            Command::Create {
                id: CLIP.into(),
                kind: NodeKind::Image,
                parent: BODY.into(),
                props: PropsUpdate {
                    image: Some(theme.render(&self.picture(theme, figure))),
                    opacity: Some(self.opacity()),
                    meta: self.island_words(),
                    input: Some(InputMode::Accept),
                    ..PropsUpdate::default()
                },
            },
        ])
        .chain(self.ring(true))
        .chain(word)
        .collect()
    }

    /// The rect that holds the tint of the island over the blur of the
    /// core; none for a figure or without the blur.
    fn island_backdrop(&self, fresh: bool) -> Option<Command> {
        let strong = self.island.as_ref()?.over_window;
        let [w, h] = self.island_size.map(f64::from);
        let m = self.glass();
        let radius = h.min(chora_kit::glass::CAPSULE) / 2.0;
        crate::glass::backdrop(
            (ISLAND_GLASS, GROUP),
            [0.0, 0.0, w, h],
            (radius, strong),
            (&m, fresh),
        )
    }

    /// The picture of the figure: the island with its ring, or the figure
    /// in its state.
    fn picture(&self, theme: &Theme, figure: &Figure) -> Picture {
        let Some(content) = self.shown_island() else {
            return draw(theme, figure, self.state, self.shut);
        };
        let picture = island::picture(theme, &content, &self.glass());
        if self.ring_moves() {
            return picture;
        }
        let ring = island::ring_rect(picture.size[1]);
        match figure {
            Figure::Sheet {
                sheet, template, ..
            } => {
                let has = |id: &str| theme.size(*sheet, id).is_some();
                let id = element_of(has, template, self.state, false);
                picture.element(*sheet, &id, ring)
            }
            Figure::Dot => picture.svg(format!(
                r#"<g transform="translate({} {})">{}</g>"#,
                ring[0],
                ring[1],
                dot_group(self.state)
            )),
        }
    }

    /// Whether the ring of the island moves: a busy state, with its shader.
    fn ring_moves(&self) -> bool {
        self.island.is_some()
            && self.ring_shader.is_some()
            && island::ring_mode(self.state).is_some()
    }

    /// The shader node of the ring of the island, made or changed; none for
    /// a figure or without the shader.
    fn ring(&self, fresh: bool) -> Option<Command> {
        self.island.as_ref()?;
        let shader = self.ring_shader.clone()?;
        let [x, y, w, h] = island::ring_rect(self.island_size[1]).map(f64::from);
        let accent = self.glass().accent;
        let mode = island::ring_mode(self.state);
        let uniforms = [
            ("accent".to_owned(), Uniform::Vector(accent[..3].to_vec())),
            ("mode".to_owned(), Uniform::Float(mode.unwrap_or(0.0))),
        ];
        let props = PropsUpdate {
            shader: fresh.then_some(shader),
            transform: Some(Transform::translate(x, y, 0.0)),
            size: Some([w, h]),
            uniforms: Some(uniforms.into_iter().collect()),
            visible: Some(mode.is_some()),
            input: Some(InputMode::Pass),
            ..PropsUpdate::default()
        };
        Some(if fresh {
            Command::Create {
                id: RING.into(),
                kind: NodeKind::Shader,
                parent: GROUP.into(),
                props,
            }
        } else {
            Command::Update {
                id: RING.into(),
                props,
            }
        })
    }

    /// What the island shows now: the task only while the agent thinks or
    /// works.
    fn shown_island(&self) -> Option<Content> {
        let mut content = self.island.clone()?;
        if !matches!(self.state, "thinking" | "working") {
            content.task.clear();
        }
        Some(content)
    }

    /// The words that the island shows, for readers of the scene.
    fn island_words(&self) -> Option<std::collections::BTreeMap<String, String>> {
        let content = self.shown_island()?;
        let words = [Some(content.word), Some(content.task), content.sentence]
            .into_iter()
            .flatten()
            .filter(|words| !words.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        Some([("text".to_owned(), words)].into())
    }

    /// The opacity of the figure: the island stays clear while it sleeps.
    fn opacity(&self) -> f64 {
        if self.island.is_some() {
            1.0
        } else {
            self.pose.opacity()
        }
    }

    /// The shadow and the hairline of the island, made or moved; none for
    /// a figure.
    fn shadow(&self, theme: &mut Theme, fresh: bool) -> Option<Command> {
        self.island.as_ref()?;
        let [w, h] = self.island_size.map(f64::from);
        let m = self.glass();
        let path = crate::glass::shadow(
            theme,
            [w, h],
            h.min(chora_kit::glass::CAPSULE) / 2.0,
            &m,
            false,
        );
        let reach = f64::from(crate::glass::REACH);
        let props = PropsUpdate {
            image: Some(path),
            transform: Some(Transform::translate(-reach, -reach, 0.0)),
            input: Some(InputMode::Pass),
            ..PropsUpdate::default()
        };
        Some(if fresh {
            Command::Create {
                id: SHADOW.into(),
                kind: NodeKind::Image,
                parent: GROUP.into(),
                props,
            }
        } else {
            Command::Update {
                id: SHADOW.into(),
                props,
            }
        })
    }

    /// The island anew after its content changed: its size, its place at
    /// the anchor of the folder, its picture and its shadow.
    fn relayout(&mut self, theme: &mut Theme) -> Vec<Command> {
        let Some(content) = self.shown_island() else {
            return Vec::new();
        };
        let size = island::picture(theme, &content, &self.glass()).size;
        self.island_size = size;
        self.home = origin(self.values.anchor, self.area, size, self.values.margin);
        self.origin = self.home;
        let [x, y] = self.origin.map(f64::from);
        let mut commands = vec![
            Command::Update {
                id: GROUP.into(),
                props: PropsUpdate::at([x, y]),
            },
            self.face(theme),
        ];
        commands.extend(self.shadow(theme, false));
        commands.extend(self.island_backdrop(false));
        commands.extend(self.ring(false));
        commands
    }

    /// Moves the figure and its word clear of an open chat panel (x, y,
    /// width, height), `PANEL_GAP` away from its side, and back to its
    /// place when there is none; the move, if the place changed. Where
    /// that puts it over one of the `texts` of the other servers (the
    /// header of a page), it stands below the lowest of them instead
    /// (rmmr2-1), with the badge of that size that goes beside it.
    pub fn clear_of(
        &mut self,
        panel: Option<[i32; 4]>,
        texts: &[[i32; 4]],
        badge: Option<[i32; 2]>,
    ) -> Option<Command> {
        let before = self.origin;
        self.origin = self.home;
        let mut origin = self.home;
        if let Some([px, py, pw, ph]) = panel {
            let [x, y, w, h] = self.with_word();
            let meets =
                x < px + pw + PANEL_GAP && px - PANEL_GAP < x + w && y < py + ph && py < y + h;
            if meets {
                origin[0] += if x + w / 2 >= px + pw / 2 {
                    px - PANEL_GAP - (x + w)
                } else {
                    px + pw + PANEL_GAP - x
                };
                self.origin = origin;
                let mut whole = self.with_word();
                if let Some(size) = badge {
                    let [x, _] = beside(size, self.rect(), self.area);
                    let right = (whole[0] + whole[2]).max(x + size[0]);
                    whole[0] = whole[0].min(x);
                    whole[2] = right - whole[0];
                }
                origin[1] += below(whole, texts);
            }
        }
        self.origin = origin;
        (origin != before).then(|| Command::Update {
            id: GROUP.into(),
            props: PropsUpdate::at(origin),
        })
    }

    /// Shows or hides the figure. An open glass chat is the expanded form of
    /// the island and takes its place (one surface, U3); a `quiet` figure
    /// shows with a sentence of its own or with what the host puts `beside`
    /// it. None when nothing changes.
    pub fn show(&mut self, beside: bool, glass_chat: bool) -> Option<Command> {
        let says = self.fades_at.is_some();
        let covered = glass_chat && self.island.is_some();
        let shown = !covered && (!self.values.quiet || beside || says);
        if std::mem::replace(&mut self.shown, shown) == shown {
            return None;
        }
        Some(Command::Update {
            id: GROUP.into(),
            props: PropsUpdate {
                visible: Some(shown),
                ..PropsUpdate::default()
            },
        })
    }

    /// The island over a window while the camera is in a pane of the
    /// construct, or over the space.
    pub fn set_over_window(&mut self, theme: &mut Theme, over: bool) -> Vec<Command> {
        match &mut self.island {
            Some(content) if content.over_window != over => content.over_window = over,
            _ => return Vec::new(),
        }
        self.relayout(theme)
    }

    /// The task of the helper that the island shows after the state word.
    pub fn set_task(&mut self, theme: &mut Theme, task: &str) -> Vec<Command> {
        match &mut self.island {
            Some(content) if content.task != task => task.clone_into(&mut content.task),
            _ => return Vec::new(),
        }
        self.relayout(theme)
    }

    /// The picture of the state word on the backing of the sentence,
    /// beside the figure, toward the middle of the area: a plain sentence has
    /// no hairline, so its word has none (rpx1-16); none for a folder
    /// without a word. A state without words shows no empty backing.
    fn word(&mut self, theme: &mut Theme, label: &str) -> Option<PropsUpdate> {
        if self.island.is_some() {
            return None;
        }
        let template = self.values.word.as_deref()?;
        let text = chora_kit::hud::render(template, &serde_json::json!({ "state": label }));
        let font = Font::Body;
        let size = [
            theme.text_pixels(&text, font) + 2 * WORD_PAD,
            WORD_LINE + 2 * BACKING,
        ];
        let says = !text.trim().is_empty();
        self.word = if says { size } else { [0, 0] };
        let [x, y, ..] = self.word_at(size);
        let [red, green, blue] = self.values.speech.fill;
        let [w, h] = size;
        let backing = if self.values.line.plain {
            format!(
                r#"<rect width="{w}" height="{h}" rx="{WORD_RADIUS}" fill="rgb({red},{green},{blue})"/>"#
            )
        } else {
            let [edge_red, edge_green, edge_blue] = self.values.speech.border;
            format!(
                r#"<rect x="0.5" y="0.5" width="{}" height="{}" rx="{WORD_RADIUS}" fill="rgb({red},{green},{blue})" stroke="rgb({edge_red},{edge_green},{edge_blue})"/>"#,
                w - 1,
                h - 1
            )
        };
        let place = [WORD_PAD, BACKING, w - 2 * WORD_PAD, WORD_LINE];
        let colour = self.values.word_ink.map_or_else(
            || self.values.speech.text_rgba(),
            |[red, green, blue]| [red, green, blue, 255],
        );
        let picture = Picture::new(w, h)
            .svg(backing)
            .text(Text::new(&text, font, colour, place));
        Some(PropsUpdate {
            image: Some(theme.render(&picture)),
            transform: Some(Transform::translate(
                f64::from(x - self.origin[0]),
                f64::from(y - self.origin[1]),
                0.0,
            )),
            input: Some(InputMode::Pass),
            visible: Some(says),
            meta: Some([("text".to_owned(), text)].into()),
            ..PropsUpdate::default()
        })
    }

    /// The rectangle of a word of `size` beside the figure, in the middle
    /// of its height.
    fn word_at(&self, [w, h]: [i32; 2]) -> [i32; 4] {
        let [fx, fy, fw, fh] = self.rect();
        let [x, _] = beside([w, h], [fx, fy, fw, fh], self.area);
        [x, fy + (fh - h) / 2, w, h]
    }

    /// The rectangle of the figure and its state word.
    fn with_word(&self) -> [i32; 4] {
        let [fx, fy, fw, fh] = self.rect();
        let [x, y, w, h] = self.word_rect();
        if w == 0 {
            return [fx, fy, fw, fh];
        }
        let (left, top) = (fx.min(x), fy.min(y));
        let (right, bottom) = ((fx + fw).max(x + w), (fy + fh).max(y + h));
        [left, top, right - left, bottom - top]
    }

    /// The rectangle of the state word on the output, empty without one.
    pub fn word_rect(&self) -> [i32; 4] {
        if self.word == [0, 0] {
            return [0; 4];
        }
        self.word_at(self.word)
    }

    /// Whether a node is the figure.
    pub fn owns(node: &str) -> bool {
        node == CLIP
    }

    /// A click on the figure mutes the mic.
    pub fn mutes(&self) -> bool {
        self.values.mutes
    }

    /// The head of the figure on the output, where a tail points.
    pub fn tip(&self) -> [i32; 2] {
        let [x, y, w, _] = self.rect();
        [x + w / 2, y]
    }

    /// The area of the output that the figure stands in.
    pub fn area(&self) -> [i32; 4] {
        self.area
    }

    /// The rectangle of the figure on the output: x, y, width, height.
    pub fn rect(&self) -> [i32; 4] {
        let [w, h] = if self.island.is_some() {
            self.island_size
        } else {
            self.values.figure.size()
        };
        [self.origin[0], self.origin[1], w, h]
    }

    /// The state that the figure shows.
    #[cfg(test)]
    pub fn state(&self) -> &str {
        self.state
    }

    /// The state in words, beside the figure.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// The template and the length of the text of a sentence.
    pub fn line(&self) -> &crate::config::Line {
        &self.values.line
    }

    /// Removes the figure and its balloon.
    pub fn remove() -> Command {
        Command::Remove {
            id: GROUP.into(),
            to: None,
        }
    }

    /// Takes another state; its moves start at once. `label` is the state
    /// in words.
    pub fn set_state(
        &mut self,
        theme: &mut Theme,
        (state, label): (&'static str, &str),
        now: Instant,
    ) -> Vec<Command> {
        if state == self.state && label == self.label {
            return Vec::new();
        }
        label.clone_into(&mut self.label);
        self.state = state;
        self.pose = pose(state);
        self.step = 0;
        if let Some(content) = &mut self.island {
            label.clone_into(&mut content.word);
            let mut commands = self.relayout(theme);
            commands.push(Command::Update {
                id: STATE.into(),
                props: PropsUpdate {
                    meta: Some([("text".to_owned(), label.to_owned())].into()),
                    ..PropsUpdate::default()
                },
            });
            return commands;
        }
        self.moves_at = Some(now);
        let word = self.word(theme, label).map(|props| Command::Update {
            id: WORD.into(),
            props,
        });
        vec![
            self.face(theme),
            Command::Update {
                id: STATE.into(),
                props: PropsUpdate {
                    meta: Some([("text".to_owned(), label.to_owned())].into()),
                    ..PropsUpdate::default()
                },
            },
        ]
        .into_iter()
        .chain(word)
        .collect()
    }

    /// The island cross-fades from the theme `dark` to the one of the look,
    /// from `now` on (dj1-11).
    pub fn fade_from(&mut self, dark: bool, now: Instant) {
        self.fade = (dark != self.values.dark).then_some((dark, now));
    }

    /// The glass of the island at `now`: the mix of both themes while it
    /// cross-fades.
    fn material(&self, now: Instant) -> chora_kit::glass::Material {
        use chora_kit::glass::Material;
        let now_glass = Material::of(self.values.dark);
        let Some((from, start)) = self.fade else {
            return now_glass;
        };
        let k = (now.saturating_duration_since(start).as_secs_f64() * 1000.0 / THEME_FADE_MS)
            .clamp(0.0, 1.0);
        Material::of(from).mix(&now_glass, k * k * (3.0 - 2.0 * k))
    }

    /// The glass of the island now.
    fn glass(&self) -> chora_kit::glass::Material {
        self.material(chora_kit::clock::now())
    }

    /// The frames of the cross-fade: the island drawn again in the glass of
    /// the time, and once more when the fade is over.
    pub fn fade_frame(&mut self, theme: &mut Theme, now: Instant) -> Vec<Command> {
        let Some((_, start)) = self.fade else {
            return Vec::new();
        };
        if now.saturating_duration_since(start).as_secs_f64() * 1000.0 >= THEME_FADE_MS {
            self.fade = None;
        }
        let mut commands = vec![self.face(theme)];
        commands.extend(self.shadow(theme, false));
        commands.extend(self.island_backdrop(false));
        commands.extend(self.ring(false));
        commands
    }

    fn face(&self, theme: &mut Theme) -> Command {
        let picture = self.picture(theme, &self.values.figure);
        Command::Update {
            id: CLIP.into(),
            props: PropsUpdate {
                image: Some(theme.render(&picture)),
                opacity: Some(self.opacity()),
                meta: self.island_words(),
                ..PropsUpdate::default()
            },
        }
    }

    /// Shows a sentence in the balloon for a time, and a while after it.
    pub fn say(
        &mut self,
        theme: &mut Theme,
        text: &str,
        time: Duration,
        now: Instant,
    ) -> Vec<Command> {
        self.fades_at = Some(now + time + LINGER);
        if let Some(content) = &mut self.island {
            content.sentence = Some(text.to_owned());
            self.fades_at = Some(now + time + ISLAND_LINGER);
            return self.relayout(theme);
        }
        self.balloon(theme, text)
    }

    /// Hides the balloon of the sentence at once, while the chat is the
    /// open balloon of the figure.
    pub fn hush(&mut self) -> Vec<Command> {
        self.fades_at = None;
        (self.balloon.iter())
            .map(|id| Command::Update {
                id: (*id).into(),
                props: PropsUpdate {
                    visible: Some(false),
                    ..PropsUpdate::default()
                },
            })
            .collect()
    }

    /// Whether a node is the balloon of the sentence.
    pub fn speaks(node: &str) -> bool {
        node == SPEECH
    }

    /// The part of the output that the figure and its balloon may take:
    /// x, y, width, height. A balloon is at most `MAX_SPEECH` wide and
    /// stands above or below the figure.
    pub fn reach(&self) -> [i32; 4] {
        if self.island.is_some() {
            let [x, y, _, _] = self.rect();
            #[allow(clippy::cast_possible_truncation, reason = "a few hundred pixels")]
            let widest = island::SENTENCE_WIDTH as i32 + 2 * 48;
            let right = x + self.island_size[0];
            return [right - widest, y, widest, 64];
        }
        let [x, y, w, h] = self.with_word();
        if self.values.line.plain {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "small constant sizes, far below i32::MAX"
            )]
            let most = [MAX_PLAIN as i32 + 2 * BACKING, BALLOON_REACH];
            let [left, top] = beside(most, [x, y, w, h], self.area);
            let from = left.min(x);
            let to = (left + most[0]).max(x + w);
            return [from, top, to - from, most[1].max(h)];
        }
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a small constant size, far below i32::MAX"
        )]
        let widest = PAD + MAX_SPEECH as i32 + PAD;
        let style = (&self.values.speech, self.values.line.tail_left);
        let tip = [x + self.values.figure.head()[0], y];
        let ([left, _], ..) = place(style, [widest, 0], tip, (self.area, y + h));
        let from = left.min(x);
        let to = (left + widest).max(x + w);
        [from, y - BALLOON_REACH, to - from, h + 2 * BALLOON_REACH]
    }

    /// The face of a sentence that names a size: the font of the chat, and
    /// a serif where the host has not that family.
    fn sentence_face(&self, size: u32) -> Face {
        let look = chora_kit::hud::Chat {
            size,
            ..self.values.chat()
        };
        Face::of(&look).unwrap_or_else(|| Face::serif(size))
    }

    /// The box of the next plain sentence with a place of its own.
    pub fn set_line_box(&mut self, line_box: Option<[i32; 4]>) {
        self.line_box = line_box;
    }

    /// A sentence without a box, beside the figure, on a backing in the
    /// fill of the chat, so that it reads on any window behind it. A folder
    /// that names a size gets the font of its chat at that size, else the
    /// small text of the host. With a place and a width of its own the
    /// backing covers the whole row; in the box of the client of the slot
    /// its words start where the text of the box does.
    fn plain(&mut self, theme: &mut Theme, text: &str) -> Vec<Command> {
        let face = self.values.line.size.map(|size| self.sentence_face(size));
        let width = |s: &str| match &face {
            Some(face) => theme.svg_width(&face.element(s, [0, 0], [0, 0, 0])),
            None => theme.text_width(s, Font::Ui),
        };
        let (most, row) = face
            .as_ref()
            .map_or((MAX_PLAIN, LINE), |face| (MAX_PLAIN_SIZED, face.line()));
        let most = self.values.line.width.map_or(most, f64::from);
        let keeps = (self.values.line.place).and(self.line_box);
        let most = keeps.map_or(most, |[_, _, wide, _]| most.min(f64::from(wide)));
        let lines = wrap(text, most, width);
        let row_wide = (self.values.line.place)
            .and(self.values.line.width)
            .map_or(0.0, f64::from);
        let row_wide = keeps.map_or(row_wide, |[_, _, wide, _]| f64::from(wide));
        let widest = lines.iter().map(|l| width(l)).fold(row_wide, f64::max);
        #[expect(clippy::cast_possible_truncation, reason = "a text width in pixels")]
        let w = (widest.ceil() as i32).max(1) + 2 * BACKING;
        let h = i32::try_from(lines.len()).unwrap_or(0).max(1) * row + 2 * BACKING;
        let [red, green, blue] = self.values.speech.fill;
        let backing = format!(
            r#"<rect width="{w}" height="{h}" rx="{BACKING}" fill="rgb({red},{green},{blue})"/>"#
        );
        let mut picture = Picture::new(w, h).svg(backing);
        let colour = self.values.speech.text_rgba();
        let ink = [colour[0], colour[1], colour[2]];
        for (n, line) in (0..).zip(&lines) {
            let y = BACKING + n * row;
            picture = if let Some(face) = &face {
                picture.svg(face.element(line, [BACKING, y], ink))
            } else {
                let place = [BACKING, y, w - 2 * BACKING, row];
                picture.text(Text::new(line, Font::Ui, colour, place))
            };
        }
        let [bx, by] = match (keeps, self.values.line.place) {
            (Some([x, y, _, high]), _) => [x - BACKING, y + high - h + BACKING],
            (None, Some((anchor, margin))) => origin(anchor, self.area, [w, h], margin),
            (None, None) => beside([w, h], self.with_word(), self.area),
        };
        self.speech_node(
            theme,
            (&picture, &None),
            text,
            [bx - self.origin[0], by - self.origin[1]],
        )
    }

    /// The balloon of a sentence.
    fn balloon(&mut self, theme: &mut Theme, text: &str) -> Vec<Command> {
        if self.values.line.plain {
            return self.plain(theme, text);
        }
        let [x, y] = self.origin;
        let [head_x, head_y] = self.values.figure.head();
        let tip = [x + head_x, y + head_y];
        let chat = self.values.chat();
        let area = if chat.style == chora_kit::hud::ChatStyle::Bubble {
            crate::chat::narrowed(self.area, chat.margin)
        } else if self.values.line.size.is_some() {
            let inset = u32::try_from(self.values.margin[0] - SCREEN_EDGE).unwrap_or(0);
            crate::chat::narrowed(self.area, inset)
        } else {
            self.area
        };
        let anchor = (area, y + self.values.figure.size()[1]);
        let face = self.values.line.size.map(|size| self.sentence_face(size));
        let style = (
            &self.values.speech,
            self.values.line.tail_left,
            face.as_ref(),
        );
        let (picture, [bx, by], _, lean) = speech(theme, style, text, (tip, anchor));
        let lean = lean.map(|(picture, [lx, ly])| (picture, [lx - x, ly - y]));
        self.speech_node(theme, (&picture, &lean), text, [bx - x, by - y])
    }

    /// The node of the balloon picture at `at` in the group.
    fn speech_node(
        &mut self,
        theme: &mut Theme,
        (picture, lean): (&Picture, &Leaning),
        text: &str,
        [bx, by]: [i32; 2],
    ) -> Vec<Command> {
        let mut leaning = Vec::new();
        if let Some((tail, [lx, ly])) = lean {
            let props = PropsUpdate {
                image: Some(theme.render(tail)),
                transform: Some(Transform::translate(f64::from(*lx), f64::from(*ly), 0.0)),
                opacity: Some(1.0),
                visible: Some(true),
                input: Some(InputMode::Pass),
                ..PropsUpdate::default()
            };
            leaning.push(self.balloon_node(SPEECH_TAIL, props));
        } else if self.balloon.contains(&SPEECH_TAIL) {
            leaning.push(Command::Update {
                id: SPEECH_TAIL.into(),
                props: PropsUpdate {
                    visible: Some(false),
                    ..PropsUpdate::default()
                },
            });
        }
        let props = PropsUpdate {
            image: Some(theme.render(picture)),
            meta: Some([("text".to_owned(), text.to_owned())].into()),
            transform: Some(Transform::translate(f64::from(bx), f64::from(by), 0.0)),
            opacity: Some(1.0),
            visible: Some(true),
            input: Some(if self.values.chats {
                InputMode::Accept
            } else {
                InputMode::Pass
            }),
            ..PropsUpdate::default()
        };
        let balloon = self.balloon_node(SPEECH, props);
        [vec![balloon], leaning].concat()
    }

    /// A node of the balloon, made or changed.
    fn balloon_node(&mut self, id: &'static str, props: PropsUpdate) -> Command {
        if self.balloon.contains(&id) {
            let id = id.into();
            return Command::Update { id, props };
        }
        self.balloon.push(id);
        Command::Create {
            id: id.into(),
            kind: NodeKind::Image,
            parent: GROUP.into(),
            props,
        }
    }

    /// When the next move, blink or fade is due.
    pub fn due(&self) -> Instant {
        let frame = self.fade.map(|_| chora_kit::clock::now() + FADE_FRAME);
        [self.moves_at, self.fades_at, frame]
            .into_iter()
            .flatten()
            .fold(self.blinks_at, Instant::min)
    }

    /// Moves the body, blinks and fades the balloon, as far as they are
    /// due.
    pub fn step(&mut self, theme: &mut Theme, now: Instant) -> Vec<Command> {
        let mut commands = Vec::new();
        if self.moves_at.is_some_and(|at| at <= now) {
            self.moves_at = self.pose.motion(self.step).map(|(scale, offset, ms)| {
                commands.push(Command::Update {
                    id: BODY.into(),
                    props: PropsUpdate {
                        transform: Some(body(self.values.figure.pivot(), scale, offset)),
                        ..PropsUpdate::default()
                    },
                });
                self.step += 1;
                now + Duration::from_secs_f64(ms / 1000.0)
            });
        }
        if self.blinks_at <= now {
            self.shut = !self.shut;
            self.blinks_at = if self.shut {
                now + BLINK
            } else {
                self.blinks += 1;
                now + blink_gap(self.blinks)
            };
            commands.push(self.face(theme));
        }
        if self.island.is_some() {
            commands.extend(self.fade_frame(theme, now));
        }
        if self.fades_at.is_some_and(|at| at <= now) && self.island.is_some() {
            self.fades_at = None;
            if let Some(content) = &mut self.island {
                content.sentence = None;
            }
            commands.extend(self.relayout(theme));
        }
        if self.fades_at.is_some_and(|at| at <= now) {
            self.fades_at = None;
            commands.extend(self.balloon.iter().map(|id| Command::Animate {
                id: (*id).into(),
                props: PropsUpdate {
                    opacity: Some(0.0),
                    visible: Some(false),
                    ..PropsUpdate::default()
                },
                duration: FADE,
                easing: Easing::EaseIn,
            }));
        }
        commands
    }
}

/// The command that creates a group with a transform.
fn group(id: &str, parent: String, transform: Transform) -> Command {
    Command::Create {
        id: id.into(),
        kind: NodeKind::Group,
        parent,
        props: PropsUpdate {
            transform: Some(transform),
            ..PropsUpdate::default()
        },
    }
}

/// Whether a picture of a size at a corner lies inside an output of a size.
fn inside([x, y]: [i32; 2], [w, h]: [i32; 2], [sw, sh]: [i32; 2]) -> bool {
    x >= 0 && y >= 0 && x + w <= sw && y + h <= sh
}

/// How far down a picture (x, y, width, height) goes to stand `PANEL_GAP`
/// under every one of the `texts` that it covers; 0 when it covers none.
fn below([x, y, w, h]: [i32; 4], texts: &[[i32; 4]]) -> i32 {
    let covered = |top: i32| {
        texts
            .iter()
            .filter(|[tx, ty, tw, th]| x < tx + tw && *tx < x + w && top < ty + th && *ty < top + h)
            .map(|[_, ty, _, th]| ty + th)
            .max()
    };
    let mut top = y;
    while let Some(bottom) = covered(top) {
        top = bottom + PANEL_GAP;
    }
    top - y
}

/// The top-left corner of the figure of `values` on an output of a size.
fn origin_of(values: &Values, area: [i32; 4]) -> [i32; 2] {
    origin(values.anchor, area, values.figure.size(), values.margin)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_balloon_hangs_below_a_figure_at_the_top() {
        let style = Style {
            tail: 18,
            ..Style::default()
        };
        let (origin, _, below) = place(
            (&style, false),
            [120, 40],
            [100, 300],
            ([0, 0, 1000, 800], 330),
        );
        assert_eq!((origin[1], below), (300 - 18 - 40, false));
        let (origin, _, below) = place(
            (&style, false),
            [120, 40],
            [100, 10],
            ([0, 0, 1000, 800], 40),
        );
        assert_eq!((origin[1], below), (40, true));
    }

    #[test]
    fn each_state_has_its_pose() {
        let cases = [
            ("idle", Pose::Idle),
            ("listening", Pose::Listening),
            ("recording", Pose::Listening),
            ("thinking", Pose::Thinking),
            ("working", Pose::Thinking),
            ("speaking", Pose::Speaking),
            ("question", Pose::Asking),
            ("confirming", Pose::Asking),
            ("sleeping", Pose::Sleeping),
            ("asleep", Pose::Sleeping),
            ("", Pose::Idle),
        ];
        for (state, want) in cases {
            assert_eq!(pose(state), want, "{state}");
        }
    }

    fn assistant(values: &Values, state: &'static str, now: Instant) -> Assistant {
        Assistant {
            values: values.clone(),
            origin: [800, 500],
            home: [800, 500],
            area: [0, 0, 1024, 768],
            state,
            shown: true,
            label: chora_kit::words::state(state)
                .map(|word| word.text(chora_kit::words::Language::En).to_owned())
                .unwrap_or_default(),
            pose: pose(state),
            shut: false,
            step: 0,
            blinks: 0,
            moves_at: None,
            blinks_at: now,
            line_box: None,
            balloon: Vec::new(),
            fades_at: None,
            word: [0, 0],
            island: None,
            island_size: [0, 0],
            ring_shader: None,
            fade: None,
        }
    }

    #[test]
    fn an_open_chat_panel_never_covers_the_figure_and_its_word() {
        let now = Instant::now();
        let (_, values, _) = crate::tests::loaded("dodge");
        let mut figure = assistant(&values, "listening", now);
        figure.word = [80, 26];
        figure.origin = [976, 740];
        figure.home = [976, 740];
        figure.area = [0, 0, 1000, 800];
        let panel = [588, 12, 400, 776];
        let before = figure.with_word();
        assert!(
            before[0] + before[2] > panel[0],
            "the panel covers it: {before:?}"
        );
        let moved = figure.clear_of(Some(panel), &[], None);
        assert!(moved.is_some());
        let [x, _, w, _] = figure.with_word();
        assert_eq!(x + w, panel[0] - PANEL_GAP, "beside the panel, 12 away");
        assert_eq!(figure.origin[1], 740, "at its height");
        assert!(
            figure.clear_of(Some(panel), &[], None).is_none(),
            "nothing moved again"
        );
        assert!(figure.clear_of(None, &[], None).is_some());
        assert_eq!(figure.origin, [976, 740], "home again");
        let clock = [300, 735, 60, 40];
        let _ = figure.clear_of(Some(panel), &[clock], None);
        assert_eq!(figure.origin[1], 740, "the clock is far from the word");
        let _ = figure.clear_of(None, &[], None);
        let _ = figure.clear_of(Some(panel), &[clock], Some([250, 32]));
        assert_eq!(
            figure.with_word()[1],
            735 + 40 + PANEL_GAP,
            "the badge beside it would cover the clock"
        );
    }

    /// Whether two rectangles, x, y, width and height, share no pixel.
    fn apart([ax, ay, aw, ah]: [i32; 4], [bx, by, bw, bh]: [i32; 4]) -> bool {
        ax + aw <= bx || bx + bw <= ax || ay + ah <= by || by + bh <= ay
    }

    /// The pill that steps aside of the open chat panel at the top right
    /// stands below the header line, never over its date or its clock
    /// (rmmr2-1), at both sizes of the review.
    #[test]
    fn the_pill_beside_the_chat_panel_stands_below_the_header() {
        let now = Instant::now();
        let (_, values, _) = crate::tests::loaded("dodge");
        for [w, h] in [[1280, 720], [1024, 768]] {
            let mut figure = assistant(&values, "listening", now);
            figure.word = [85, 26];
            figure.home = [w - 56 - figure.rect()[2] - 85, 29];
            figure.origin = figure.home;
            figure.area = [0, 0, w, h];
            let panel = [w - 400, 0, 400, h];
            let header = [[160, 28, 103, 28], [panel[0] - 100 - 310, 28, 310, 28]];
            assert!(figure.clear_of(Some(panel), &header, None).is_some());
            let pill = figure.with_word();
            assert_eq!(pill[0] + pill[2], panel[0] - PANEL_GAP, "beside: {w}x{h}");
            for t in header {
                assert!(apart(pill, t), "{pill:?} covers {t:?} at {w}x{h}");
            }
            assert!(figure.clear_of(Some(panel), &[], None).is_some());
            assert_eq!(figure.origin[1], figure.home[1], "no text, no drop");
        }
    }

    /// dj1-11: the pill of the island takes the new theme over the time of the cross-fade of the
    /// space, not in one frame: the glass is the old one at first, a mix half-way, the new one after.
    #[test]
    fn the_island_cross_fades_to_the_theme_of_the_look() {
        let mut values = Values::neutral("sans-serif");
        values.dark = true;
        let now = Instant::now();
        let mut island = assistant(&values, "listening", now);
        island.island = Some(Content::default());
        island.fade_from(false, now);
        let (light, dark) = (
            chora_kit::glass::Material::of(false).tint[0],
            chora_kit::glass::Material::of(true).tint[0],
        );
        let tint = |at: Instant| island.material(at).tint[0];
        assert!(
            (tint(now) - light).abs() < 0.05 * (light - dark),
            "at once {}",
            tint(now)
        );
        let half = tint(now + Duration::from_millis(500));
        assert!(
            half < light - 0.2 * (light - dark) && half > dark + 0.2 * (light - dark),
            "half {half}"
        );
        assert!(
            (tint(now + Duration::from_millis(1100)) - dark).abs() < 1e-9,
            "after"
        );
    }

    /// A tail points at the middle of the top edge of the box that the
    /// figure or the island fills, never at a point inside or beside it.
    #[test]
    fn the_tip_of_a_tail_is_the_middle_of_the_top_edge_of_the_box() {
        let values = Values::neutral("sans-serif");
        let now = Instant::now();
        let mut shown = assistant(&values, "listening", now);
        let [x, y, w, _] = shown.rect();
        assert_eq!(shown.tip(), [x + w / 2, y]);
        shown.island = Some(Content::default());
        shown.island_size = [200, 48];
        let [x, y, w, _] = shown.rect();
        assert_eq!(shown.tip(), [x + w / 2, y]);
    }

    /// In a pane of the construct the island was dimmed to 0.6 over any
    /// window, so its word had a contrast of 2.4 (12-24). It has the
    /// strong tint there, and no opacity.
    #[test]
    fn the_island_over_a_window_has_the_strong_tint_and_no_opacity() {
        let (mut theme, values, _) = crate::tests::loaded("over-window");
        let mut shown = assistant(&values, "idle", Instant::now());
        shown.island = Some(Content::default());
        let strong = shown.glass().fill(true);
        let commands = shown.set_over_window(&mut theme, true);
        let tints: Vec<_> = (commands.iter())
            .filter_map(|c| match c {
                Command::Update { id, props } => Some((id, props)),
                _ => None,
            })
            .inspect(|(_, props)| assert!(props.opacity.is_none_or(|o| o >= 1.0)))
            .filter(|(id, _)| *id == ISLAND_GLASS)
            .map(|(_, props)| props.color)
            .collect();
        assert_eq!(tints, [Some(strong)]);
        assert_eq!(shown.set_over_window(&mut theme, true), []);
    }

    /// While the agent sleeps, the figure stays, dimmed, so that the mic
    /// that waits for the wake words shows.
    #[test]
    fn a_sleeping_agent_shows_a_dim_figure() {
        let (mut theme, values, _) = crate::tests::loaded("sleeping");
        let now = Instant::now();
        let mut a = assistant(&values, "idle", now);
        let commands = a.set_state(&mut theme, ("asleep", "Asleep"), now);
        let dim = commands
            .iter()
            .any(|c| matches!(c, Command::Update { props, .. } if props.opacity == Some(DIM)));
        assert!(dim, "{commands:?}");
    }

    #[test]
    fn the_body_hops_in_whole_pixels_never_between_them() {
        let (mut theme, values, _) = crate::tests::loaded("hop");
        let now = Instant::now();
        let mut a = assistant(&values, "idle", now);
        a.pose = Pose::Speaking;
        a.moves_at = Some(now);
        let commands = a.step(&mut theme, now);
        let eased = commands
            .iter()
            .any(|c| matches!(c, Command::Animate { id, .. } if id == BODY));
        let jumped = commands
            .iter()
            .any(|c| matches!(c, Command::Update { id, props } if id == BODY && props.transform.is_some()));
        assert!(!eased && jumped, "{commands:?}");
    }

    #[test]
    fn the_balloon_fades_in_160_ms_so_that_it_never_rests_translucent() {
        let (mut theme, values, _) = crate::tests::loaded("fade");
        let now = Instant::now();
        let mut a = assistant(&values, "idle", now);
        a.balloon = vec![SPEECH];
        a.fades_at = Some(now);
        let commands = a.step(&mut theme, now);
        let fade = commands.iter().find_map(|c| match c {
            Command::Animate {
                id,
                props,
                duration,
                ..
            } if id == SPEECH && props.opacity == Some(0.0) => Some(*duration),
            _ => None,
        });
        assert!(fade.is_some_and(|ms| ms <= 160.0), "{commands:?}");
    }

    #[test]
    fn the_state_in_words_is_a_node_that_follows_the_state() {
        let (mut theme, values, _) = crate::tests::loaded("words");
        let now = Instant::now();
        let mut a = assistant(&values, "idle", now);
        assert_eq!(a.set_state(&mut theme, ("idle", "Idle"), now).len(), 0);
        let commands = a.set_state(&mut theme, ("listening", "Listening"), now);
        let said = commands.iter().any(|c| {
            matches!(c, Command::Update { id, props }
                if id == STATE && props.meta.as_ref().is_some_and(|m| m["text"] == "Listening"))
        });
        assert!(said, "{commands:?}");
        let commands = a.set_state(&mut theme, ("listening", "No helper"), now);
        let said = commands.iter().any(|c| {
            matches!(c, Command::Update { id, props }
                if id == STATE && props.meta.as_ref().is_some_and(|m| m["text"] == "No helper"))
        });
        assert!(said, "the word changes while the state stays: {commands:?}");
    }

    #[test]
    fn a_folder_with_a_voice_text_shows_the_state_word_beside_the_figure() {
        let (mut theme, values, _) = crate::tests::loaded("word");
        let output = OutputInfo {
            name: "HEADLESS-1".into(),
            position: [0, 0],
            size: [1280, 720],
            scale: 1.0,
            camera: Transform::default(),
            work_area: [0, 0, 1280, 720],
            default_work_area: [0, 0, 1280, 720],
            is_virtual: None,
            owner: None,
        };
        let now = Instant::now();
        let (mut figure, created) = Assistant::new(
            &mut theme,
            &values,
            (&output, Anchor::BottomRight),
            ("listening", "Listening", now),
        );
        let word = |commands: &[Command], text: &str| {
            commands.iter().any(|c| match c {
                Command::Create { id, props, .. } | Command::Update { id, props } => {
                    id == WORD && props.meta.as_ref().is_some_and(|m| m["text"] == text)
                }
                _ => false,
            })
        };
        assert!(word(&created, "Listening"), "{created:?}");
        let [left, top, width, height] = figure.word_rect();
        let [fx, fy, _, fh] = figure.rect();
        assert!(left + width < fx, "left of a figure at the right");
        assert!(top >= fy - 8 && top + height <= fy + fh + 8, "beside it");
        let thinking = figure.set_state(&mut theme, ("thinking", "Thinking"), now);
        assert!(word(&thinking, "Thinking"), "{thinking:?}");
        let shows = |commands: &[Command]| {
            let props = commands.iter().find_map(|c| match c {
                Command::Update { id, props } if id == WORD => Some(props),
                _ => None,
            });
            props.and_then(|p| p.visible)
        };
        assert_eq!(shows(&thinking), Some(true));
        let still = figure.set_state(&mut theme, ("asleep", ""), now);
        assert_eq!(shows(&still), Some(false), "no empty pill");
        assert_eq!(figure.word_rect(), [0; 4]);
    }

    /// The state word stands on the backing of its sentence: a plain
    /// sentence has no hairline, so its word has none either, and a hairline
    /// of another colour never changes the picture; a sentence in a bubble
    /// keeps its hairline (rpx1-16).
    #[test]
    fn the_state_word_of_a_plain_sentence_has_no_border() {
        let (mut theme, values, _) = crate::tests::loaded("word-border");
        let now = Instant::now();
        let mut picture = |plain: bool, border: [u8; 3]| {
            let mut values = values.clone();
            values.line.plain = plain;
            values.speech.border = border;
            let mut a = assistant(&values, "listening", now);
            a.word(&mut theme, "Listening").unwrap().image.unwrap()
        };
        assert_eq!(
            picture(true, [10, 10, 10]),
            picture(true, [200, 20, 20]),
            "a plain sentence strokes no word"
        );
        assert_ne!(
            picture(false, [10, 10, 10]),
            picture(false, [200, 20, 20]),
            "a bubble keeps the hairline of its word"
        );
    }

    #[test]
    fn each_state_of_the_agent_has_a_name_in_the_context() {
        let cases = [
            ("sleeping", "asleep"),
            ("recording", "listening"),
            ("transcribing", "thinking"),
            ("tool", "working"),
            ("confirming", "question"),
            ("speaking", "speaking"),
            ("", "idle"),
            ("something", "idle"),
        ];
        for (state, want) in cases {
            assert_eq!(context_state(state), want, "{state}");
        }
    }

    #[test]
    fn the_anchors_put_a_picture_in_the_nine_places() {
        let at = |anchor| origin(anchor, [0, 0, 100, 80], [20, 10], [4, 6]);
        assert_eq!(at(Anchor::TopLeft), [4, 6]);
        assert_eq!(at(Anchor::Top), [40, 6]);
        assert_eq!(at(Anchor::TopRight), [76, 6]);
        assert_eq!(at(Anchor::Left), [4, 35]);
        assert_eq!(at(Anchor::Center), [40, 35]);
        assert_eq!(at(Anchor::Right), [76, 35]);
        assert_eq!(at(Anchor::BottomLeft), [4, 64]);
        assert_eq!(at(Anchor::Bottom), [40, 64]);
        assert_eq!(at(Anchor::BottomRight), [76, 64]);
    }

    #[test]
    fn a_balloon_keeps_below_a_bar_at_the_top() {
        let style = Style::default();
        let area = [0, 40, 1000, 760];
        let (origin, _, below) = place((&style, false), [120, 40], [100, 70], (area, 90));
        assert_eq!((origin[1], below), (90, true), "no room above the bar");
        let (origin, _, _) = place((&style, false), [120, 40], [995, 300], (area, 330));
        assert!(origin[0] + 120 <= 998, "{origin:?}");
    }

    #[test]
    fn anchors_use_the_work_area_not_the_output_size() {
        let area = [0, 32, 1280, 736];
        let at = |anchor| origin(anchor, area, [24, 24], [16, 16]);
        assert_eq!(at(Anchor::TopLeft), [16, 48]);
        assert_eq!(at(Anchor::BottomRight), [1240, 728]);
        let beside = origin(Anchor::TopLeft, [200, 0, 1000, 800], [24, 24], [16, 16]);
        assert_eq!(
            beside,
            [216, 16],
            "a panel at the left edge pushes the figure in"
        );
    }

    #[test]
    fn the_figure_stands_in_the_work_area_of_its_output() {
        let (mut theme, values, _) = crate::tests::loaded("area");
        let mut output = OutputInfo {
            name: "HEADLESS-1".into(),
            position: [1920, 0],
            size: [1280, 800],
            scale: 1.0,
            camera: Transform::default(),
            work_area: [1920, 0, 1280, 760],
            default_work_area: [1920, 0, 1280, 760],
            is_virtual: None,
            owner: None,
        };
        let now = Instant::now();
        let place = |output: &OutputInfo, theme: &mut Theme| {
            Assistant::new(
                theme,
                &values,
                (output, Anchor::BottomRight),
                ("idle", "Idle", now),
            )
            .0
            .rect()
        };
        assert_eq!(
            place(&output, &mut theme),
            [1232, 712, 24, 24],
            "a bar of 40 px below"
        );
        output.default_work_area = [0; 4];
        output.work_area = [1920, 40, 1280, 760];
        assert_eq!(
            place(&output, &mut theme),
            [1232, 752, 24, 24],
            "a core without the default area"
        );
    }

    #[test]
    fn a_figure_that_would_leave_the_output_is_the_neutral_dot_in_the_neutral_place() {
        let (mut theme, mut values, _) = crate::tests::loaded("outside");
        values.margin = [-40, 16];
        values.anchor = Anchor::TopLeft;
        let output = OutputInfo {
            name: "HEADLESS-1".into(),
            position: [0, 0],
            size: [1280, 800],
            scale: 1.0,
            camera: Transform::default(),
            work_area: [0, 0, 1280, 800],
            default_work_area: [0, 0, 1280, 800],
            is_virtual: None,
            owner: None,
        };
        let now = Instant::now();
        let (a, _) = Assistant::new(
            &mut theme,
            &values,
            (&output, values.anchor),
            ("idle", "Idle", now),
        );
        assert_eq!(a.rect(), [1240, 760, 24, 24]);
        assert_eq!(a.values.figure, Figure::Dot);
    }

    #[test]
    fn thinking_and_speaking_move_on_the_others_settle() {
        for pose in [Pose::Thinking, Pose::Speaking] {
            assert!(pose.motion(7).is_some(), "{pose:?}");
        }
        for pose in [Pose::Idle, Pose::Listening, Pose::Asking] {
            assert!(
                pose.motion(0).is_some() && pose.motion(1).is_none(),
                "{pose:?}"
            );
        }
    }

    #[test]
    fn the_body_grows_from_its_foot() {
        let tall = Figure::Sheet {
            sheet: chora_draw::theme::Sheet("paperclip.svg"),
            template: "{state}".into(),
            size: [80, 116],
        };
        let pivot = tall.pivot();
        assert!((pivot[1] - 116.0).abs() < 1e-9, "the foot of a tall figure");
        let (x, y) = body(pivot, [1.1, 1.2], [0.0, 0.0]).apply(pivot[0], pivot[1]);
        assert!((x - pivot[0]).abs() < 1e-9 && (y - pivot[1]).abs() < 1e-9);
    }

    #[test]
    fn a_sheet_blinks_with_its_shut_elements() {
        let has = |id: &str| ["idle", "idle-shut", "speaking"].contains(&id);
        assert_eq!(element_of(has, "{state}", "idle", false), "idle");
        assert_eq!(element_of(has, "{state}", "idle", true), "idle-shut");
        assert_eq!(element_of(has, "{state}", "speaking", true), "speaking");
        assert_eq!(element_of(has, "{state}", "working", true), "idle-shut");
        assert_eq!(element_of(|_| false, "{state}", "working", true), "idle");
    }

    #[test]
    fn a_plain_sentence_stands_beside_the_figure() {
        let area = [0, 0, 1280, 720];
        let at_right = beside([300, 26], [1232, 16, 16, 16], area);
        assert_eq!(at_right, [1232 - BESIDE - 300, 16]);
        let at_left = beside([300, 26], [32, 16, 16, 16], area);
        assert_eq!(at_left, [32 + 16 + BESIDE, 16]);
        let low = beside([300, 26], [1232, 710, 16, 16], area);
        assert_eq!(low[1], 720 - 26, "inside the area");
    }

    fn sentence_values(extra: &str) -> Values {
        let text = format!(
            "hud: 1\npanels:\n- {{id: line, source: say, anchor: top_right, style: plain, \
             text: '{{text}}'{extra}}}\n"
        );
        let hud = chora_kit::hud::parse(&text).unwrap();
        Values::from_hud(&hud, &chora_kit::hud::Context::default(), |_| None)
    }

    fn sentence_left(values: &Values, text: &str) -> f64 {
        let (mut theme, ..) = crate::tests::loaded("sentence-size");
        let mut a = assistant(values, "speaking", Instant::now());
        let commands = a.say(&mut theme, text, Duration::ZERO, Instant::now());
        commands
            .iter()
            .find_map(|c| match c {
                Command::Create { id, props, .. } if id == SPEECH => props.transform,
                _ => None,
            })
            .map(|t| t.translation_2d().0)
            .expect("the sentence is drawn")
    }

    /// The film of 12-24, 17 s: the answer lay on the last lines of the page
    /// of mc, half a word beside its end. In the footer row its backing is
    /// as wide as the folder says, so that it covers the row and no half word.
    #[test]
    fn a_sentence_with_a_place_and_a_width_covers_its_row() {
        let wide = sentence_values(", width: 600");
        let short = sentence_left(&wide, "Done.");
        assert_eq!(short, sentence_left(&wide, "The screen is recorded."));
        let free = sentence_values("");
        assert!(sentence_left(&free, "Done.") > short + 400.0);
    }

    /// The words of mc stood 65 pixels left of its page and hid the links of
    /// the footer (12-24): in the box that mc names they start where the
    /// text of the page does and end at its foot, on every output.
    #[test]
    fn a_sentence_stands_at_the_foot_of_the_box_of_the_client() {
        let values = sentence_values(", width: 600, size: 19");
        let (mut theme, ..) = crate::tests::loaded("sentence-box");
        for wide in [672, 1200] {
            let mut a = assistant(&values, "speaking", Instant::now());
            a.set_line_box(Some([160, 100, wide, 572]));
            let commands = a.say(&mut theme, "Done.", Duration::ZERO, Instant::now());
            let at = (commands.iter())
                .find_map(|c| match c {
                    Command::Create { id, props, .. } if id == SPEECH => props.transform,
                    _ => None,
                })
                .expect("the sentence is drawn")
                .translation_2d();
            let [x, y] = a.origin.map(f64::from);
            let high = a.sentence_face(19).line() + 2 * BACKING;
            assert_eq!(at.0 + x + f64::from(BACKING), 160.0, "{wide}");
            let foot = at.1 + y + f64::from(high - BACKING);
            assert_eq!(foot, 672.0, "the footer stays");
        }
    }

    /// The place of the sentence balloon of a folder, and the place it
    /// has at the whole work area.
    fn balloon_places(folder: &std::path::Path, test: &str) -> (f64, f64) {
        let cache = crate::tests::cache(test);
        let (mut theme, values) =
            crate::load_folder(folder, &chora_kit::hud::Context::default(), &cache)
                .expect("the folder loads");
        let mut a = assistant(&values, "speaking", Instant::now());
        a.area = [0, 0, 1280, 770];
        a.origin = origin_of(&values, a.area);
        a.home = a.origin;
        let drawn = a.say(
            &mut theme,
            "Hello there, I am here.",
            Duration::ZERO,
            Instant::now(),
        );
        let x = drawn
            .iter()
            .find_map(|c| match c {
                Command::Create { id, props, .. } if id == SPEECH => props.transform,
                _ => None,
            })
            .map(|t| t.translation_2d().0)
            .expect("the sentence is drawn");
        let [hx, hy] = values.figure.head();
        let tip = [a.origin[0] + hx, a.origin[1] + hy];
        let style = (&values.speech, values.line.tail_left, None);
        let anchor = (a.area, a.origin[1] + values.figure.size()[1]);
        let (_, [wide, _], ..) =
            speech(&mut theme, style, "Hello there, I am here.", (tip, anchor));
        let _ = std::fs::remove_dir_all(cache);
        (x + f64::from(a.origin[0]), f64::from(wide))
    }

    /// Only a folder that keeps a column free at the edge (a bubble chat,
    /// xp) narrows the sentence balloon: neutral and tiling stand where
    /// they did (rxr-6).
    #[test]
    fn only_a_bubble_folder_narrows_the_sentence_balloon() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let (x, wide) = balloon_places(&root.join("huds/neutral"), "balloon-neutral");
        assert_eq!(x, wide, "neutral: the balloon stands as in the whole area");
        let xp = root.join("../../flavors/xp/assets/assistant");
        let (x, wide) = balloon_places(&xp, "balloon-xp");
        assert!(
            x < wide,
            "xp: the balloon leaves the column free: {x} {wide}"
        );
    }

    /// The words of tiling had 11 pixels and ended 2 pixels before the edge
    /// of the output (12-24): a balloon with a size ends where the figure
    /// does.
    #[test]
    fn a_balloon_with_a_size_ends_at_the_margin_of_the_figure() {
        let hud = "hud: 1\npanels:\n\
            - {id: figure, source: voice, anchor: bottom_right, margin: [24, 24], picture: x.svg}\n\
            - {id: line, source: say, near: figure, style: bubble, text: '{text}', size: 14}\n";
        let hud = chora_kit::hud::parse(hud).unwrap();
        let context = chora_kit::hud::Context::default();
        let values = Values::from_hud(&hud, &context, |_| None);
        let (mut theme, ..) = crate::tests::loaded("balloon-margin");
        let mut a = assistant(&values, "speaking", Instant::now());
        a.area = [0, 0, 1280, 720];
        a.origin = origin_of(&values, a.area);
        a.home = a.origin;
        let text = "Your next appointment is at ten, and the build has finished.";
        let _ = a.say(&mut theme, text, Duration::ZERO, Instant::now());
        let face = a.sentence_face(14);
        let style = (&values.speech, values.line.tail_left, Some(&face));
        let [hx, hy] = values.figure.head();
        let tip = [a.origin[0] + hx, a.origin[1] + hy];
        let area = crate::chat::narrowed(a.area, 22);
        let (picture, at, ..) = speech(&mut theme, style, text, (tip, (area, 720)));
        assert_eq!(at[0] + picture.size[0], 1280 - 24);
    }

    #[test]
    fn a_sentence_with_a_size_is_drawn_larger_than_the_small_text_of_the_host() {
        let text = "Tomorrow it will be dry in Zurich.";
        let small = sentence_left(&sentence_values(""), text);
        let large = sentence_left(&sentence_values(", size: 19"), text);
        assert!(
            small - large >= 50.0,
            "the sentence starts at {small} small and {large} at 19 px"
        );
    }

    /// rv9kb-2: the tail of the greeting ends over the paperclip head
    /// (x 1213..1256) although the balloon stops 96 px short of the edge.
    #[test]
    fn the_tail_of_the_greeting_ends_over_the_paperclip_head() {
        let style = Style {
            tail: 18,
            ..Style::default()
        };
        for height in [770, 690] {
            let area = ([0, 0, 1184, height], height - 40);
            let (origin, tail, _) = place((&style, false), [300, 40], [1234, height - 112], area);
            let tip = origin[0] + tail;
            assert!(
                (1213..=1256).contains(&tip),
                "{height}: the tail tip {tip} is not over the paperclip head"
            );
        }
    }

    /// The xp folder at the work area of a laptop, with its figure at the
    /// right edge: the greeting balloon leans its tail out of the corner.
    fn xp_leaning(test: &str) -> (Theme, Assistant, chora_kit::testing::TempDir) {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let folder = root.join("../../flavors/xp/assets/assistant");
        let cache = crate::tests::cache(test);
        let (theme, values) =
            crate::load_folder(&folder, &chora_kit::hud::Context::default(), &cache)
                .expect("the folder loads");
        let mut a = assistant(&values, "speaking", Instant::now());
        a.area = [0, 0, 1280, 770];
        a.origin = origin_of(&values, a.area);
        a.home = a.origin;
        (theme, a, cache)
    }

    fn index_of(commands: &[Command], id: &str) -> Option<usize> {
        commands.iter().position(|c| match c {
            Command::Create { id: i, .. } | Command::Update { id: i, .. } => i == id,
            _ => false,
        })
    }

    /// rxt-1: the tail is drawn after the balloon, so that no black seam of
    /// the box edge shows where they meet, whatever came before.
    #[test]
    fn the_leaning_tail_is_drawn_after_the_balloon() {
        let (mut theme, mut a, _cache) = xp_leaning("tail-order");
        let now = Instant::now();
        for text in ["Hello there, I am here.", "A second sentence follows."] {
            let commands = a.say(&mut theme, text, Duration::ZERO, now);
            let balloon = index_of(&commands, SPEECH).expect("the balloon");
            let tail = index_of(&commands, SPEECH_TAIL).expect("a leaning tail");
            assert!(tail > balloon, "tail {tail} under balloon {balloon}");
        }
    }

    /// rxt-2: the life of the tail node.
    #[test]
    fn the_leaning_tail_follows_the_balloon_through_its_life() {
        let (mut theme, mut a, _cache) = xp_leaning("tail-life");
        let now = Instant::now();
        let props_of = |commands: &[Command]| {
            commands.iter().find_map(|c| match c {
                Command::Create { id, props, .. } | Command::Update { id, props }
                    if id == SPEECH_TAIL =>
                {
                    Some(props.clone())
                }
                _ => None,
            })
        };
        let commands = a.say(&mut theme, "Hello there, I am here.", Duration::ZERO, now);
        let tail = props_of(&commands).expect("a tail");
        assert_eq!(tail.input, Some(InputMode::Pass), "input passes through");
        let (lx, ly) = tail.transform.expect("placed").translation_2d();
        let [head_x, head_y] = a.values.figure.head().map(f64::from);
        let aside = head_x - lx - f64::from(a.values.speech.tail_base);
        let down = aside.max(f64::from(a.values.speech.tail));
        assert_eq!(down + 1.0 + ly, head_y, "the tip stands at the head");
        let hushed = a.hush();
        assert_eq!(
            props_of(&hushed).and_then(|p| p.visible),
            Some(false),
            "hush"
        );
        a.say(&mut theme, "Hello again.", Duration::ZERO, now);
        a.fades_at = Some(now);
        let faded = a.step(&mut theme, now);
        let fade = faded.iter().any(|c| {
            matches!(c, Command::Animate { id, props, .. }
                if id == SPEECH_TAIL && props.opacity == Some(0.0))
        });
        assert!(fade, "the tail fades with the balloon: {faded:?}");
        a.values.line.plain = true;
        let plain = a.say(&mut theme, "Plain.", Duration::ZERO, now);
        assert_eq!(
            props_of(&plain).and_then(|p| p.visible),
            Some(false),
            "a plain balloon hides the tail"
        );
    }

    #[test]
    fn a_tail_at_the_left_lets_the_bubble_grow_to_the_right() {
        let style = Style {
            tail: 18,
            ..Style::default()
        };
        let area = ([0, 0, 1000, 800], 330);
        let (right, ..) = place((&style, false), [120, 40], [500, 300], area);
        let (left, ..) = place((&style, true), [120, 40], [500, 300], area);
        assert_eq!(right[0], 500 + style.tail_inset - 120);
        assert_eq!(left[0], 500 - style.tail_inset);
    }

    #[test]
    fn the_body_never_scales_so_its_picture_is_drawn_at_the_size_of_its_file() {
        for pose in [
            Pose::Idle,
            Pose::Listening,
            Pose::Asking,
            Pose::Thinking,
            Pose::Speaking,
            Pose::Sleeping,
        ] {
            for step in 0..4 {
                if let Some((scale, offset, _)) = pose.motion(step) {
                    assert_eq!(scale, [1.0, 1.0], "{pose:?} step {step}");
                    assert!(offset.iter().all(|o| o.fract() == 0.0), "{pose:?}");
                }
            }
        }
    }
}
