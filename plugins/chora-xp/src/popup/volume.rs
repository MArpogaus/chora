//! The volume control that a click on the speaker opens, of the size and
//! the parts of XP's: a sheet of 81 by 136 pixels with a slider that goes
//! up and a check box for Mute. The sound follows the thumb while the
//! button holds it. The keys of a slider of XP move it: the arrows by one
//! step, Page Up and Page Down by four, Home and End to the ends; Tab goes
//! to the check box, the space bar checks it.

use std::time::{Duration, Instant};

use chora_kit::volume::{Change, Reading, STEP, Volume as Level, WAIT};
use chora_scene::{Command, InputMode, NodeKind, PropsUpdate, Transform};

use super::Done;
use crate::{
    context::{self, Act, FOCUS},
    dialog::{Control, dotted},
    text::{Font, Text},
    theme::{Picture, Rect, Theme},
};

/// The size of the sheet.
const SIZE: [i32; 2] = [81, 136];
/// The groove of the slider, in the sheet.
const GROOVE: Rect = [38, 35, 4, 65];
/// The size of the thumb.
const THUMB: [i32; 2] = [22, 11];
/// The place of the thumb from the left.
const THUMB_X: i32 = 29;
/// How far the thumb goes: from the top of the groove to its end.
const WAY: i32 = GROOVE[3] - THUMB[1];
/// How far beside the groove a press still takes the slider.
const REACH: i32 = 14;
/// The check box with its word.
const MUTE: Rect = [9, 116, 62, 15];
/// The steps of Page Up and Page Down.
const PAGE: u32 = 4 * STEP;
/// How long an answer of the mixer may be late: until then an older level
/// does not move the thumb back.
const LATE: Duration = WAIT;

/// A part of the control that the pointer and the keyboard work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Slider,
    Mute,
}

impl Part {
    const ALL: [Self; 2] = [Self::Slider, Self::Mute];

    fn node(self) -> String {
        match self {
            Self::Slider => format!("{FOCUS}-thumb"),
            Self::Mute => format!("{FOCUS}-mute"),
        }
    }
}

/// What the button holds.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Held {
    /// The thumb, taken at this height of the sheet and at this level.
    Thumb {
        from: f64,
        percent: f64,
    },
    Mute,
}

impl Held {
    const fn part(self) -> Part {
        match self {
            Self::Thumb { .. } => Part::Slider,
            Self::Mute => Part::Mute,
        }
    }
}

/// The open control.
pub struct Volume {
    /// The top left of the sheet.
    at: [i32; 2],
    level: Level,
    /// The level that the person set, until the mixer tells it, and when.
    asked: Option<Instant>,
    held: Option<Held>,
    hovered: Option<Part>,
    focus: Part,
    /// The keyboard works the control: the part of the focus has a frame.
    cues: bool,
}

impl Volume {
    /// The control for a level, with its right edge at `right` and its foot
    /// at `bottom`, inside an area.
    pub fn new(level: Level, [right, bottom]: [i32; 2], area: Rect) -> Self {
        let corner = [right - SIZE[0], bottom - SIZE[1]];
        Self {
            at: context::place(SIZE, corner, area),
            level,
            asked: None,
            held: None,
            hovered: None,
            focus: Part::Slider,
            cues: false,
        }
    }

    /// The nodes of the control under a parent.
    pub fn create(&self, theme: &mut Theme, parent: &str) -> Vec<Command> {
        let image = |id: String, picture: String, [x, y]: [i32; 2]| Command::Create {
            id,
            kind: NodeKind::Image,
            parent: FOCUS.into(),
            props: PropsUpdate {
                image: Some(picture),
                input: Some(InputMode::Accept),
                ..at([x, y])
            },
        };
        let [slider, mute] = Part::ALL.map(|part| theme.render(&self.picture(part)));
        vec![
            Command::Create {
                id: FOCUS.into(),
                kind: NodeKind::Group,
                parent: parent.into(),
                props: at(self.at),
            },
            image(format!("{FOCUS}-frame"), theme.render(&sheet()), [0, 0]),
            image(Part::Slider.node(), slider, [THUMB_X, self.thumb_top()]),
            image(Part::Mute.node(), mute, [MUTE[0], MUTE[1]]),
        ]
    }

    /// Removes the control.
    pub fn remove() -> Vec<Command> {
        vec![Command::Remove {
            id: FOCUS.into(),
            to: None,
        }]
    }

    /// The top of the thumb in the sheet.
    fn thumb_top(&self) -> i32 {
        let quiet = i32::try_from(100 - self.level.percent.min(100)).unwrap_or(0);
        GROOVE[1] + (WAY * quiet + 50) / 100
    }

    fn picture(&self, part: Part) -> Picture {
        let hot = self.hovered == Some(part);
        let down = self.held.map(Held::part) == Some(part);
        let framed = self.cues && self.focus == part;
        let (picture, frame) = match part {
            Part::Slider => (thumb(hot, down), [3, 2, THUMB[0] - 6, THUMB[1] - 4]),
            Part::Mute => {
                let check = Control::check("mute", "Mute", MUTE, self.level.muted);
                (check.picture(hot, down), [16, 1, 30, MUTE[3] - 2])
            }
        };
        if framed {
            picture.svg(dotted(frame))
        } else {
            picture
        }
    }

    /// The parts as they look and stand now.
    fn redraw(&self, theme: &mut Theme) -> Vec<Command> {
        let places = [[THUMB_X, self.thumb_top()], [MUTE[0], MUTE[1]]];
        (Part::ALL.into_iter().zip(places))
            .map(|(part, place)| Command::Update {
                id: part.node(),
                props: PropsUpdate {
                    image: Some(theme.render(&self.picture(part))),
                    ..at(place)
                },
            })
            .collect()
    }

    /// The mixer has a reading. One from before the level that the person
    /// set last moves nothing, nor does one while the button holds the
    /// thumb.
    pub fn show(&mut self, theme: &mut Theme, reading: Reading) -> Vec<Command> {
        let Reading::Level(level) = reading else {
            return Vec::new();
        };
        let late = (self.asked).is_some_and(|since| since.elapsed() < LATE && level != self.level);
        if self.dragging() || late {
            return Vec::new();
        }
        self.asked = None;
        if level == self.level {
            return Vec::new();
        }
        self.level = level;
        self.redraw(theme)
    }

    /// Whether the button holds the thumb.
    pub fn dragging(&self) -> bool {
        matches!(self.held, Some(Held::Thumb { .. }))
    }

    /// The pointer came onto a part or left it.
    pub fn hover(&mut self, theme: &mut Theme, node: &str, on: bool) -> Vec<Command> {
        let Some(part) = Part::ALL.into_iter().find(|part| part.node() == node) else {
            return Vec::new();
        };
        if on {
            self.hovered = Some(part);
        } else if self.hovered == Some(part) {
            self.hovered = None;
        }
        self.redraw(theme)
    }

    /// The button went down: it takes the thumb, or brings it there from
    /// another place of the groove; on the check box it waits for the
    /// release.
    pub fn press(&mut self, theme: &mut Theme, position: [f64; 2]) -> Done {
        let [x, y] = self.local(position);
        self.cues = false;
        if inside(MUTE, [x, y]) {
            (self.held, self.focus) = (Some(Held::Mute), Part::Mute);
            return Done::look(self.redraw(theme));
        }
        let [left, top, width, height] = GROOVE;
        if !inside([left - REACH, top, width + 2 * REACH, height], [x, y]) {
            return Done::default();
        }
        let from_top = y - f64::from(self.thumb_top());
        let percent = if (0.0..f64::from(THUMB[1])).contains(&from_top) {
            f64::from(self.level.percent)
        } else {
            let way = y - f64::from(THUMB[1]) / 2.0 - f64::from(top);
            100.0 - way * 100.0 / f64::from(WAY)
        };
        (self.held, self.focus) = (Some(Held::Thumb { from: y, percent }), Part::Slider);
        self.drag(theme, position)
    }

    /// The pointer moves with the thumb.
    pub fn drag(&mut self, theme: &mut Theme, position: [f64; 2]) -> Done {
        let Some(Held::Thumb { from, percent }) = self.held else {
            return Done::default();
        };
        let up = (from - self.local(position)[1]) * 100.0 / f64::from(WAY);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "0 to 100"
        )]
        let percent = (percent + up).round().clamp(0.0, 100.0) as u32;
        self.set(theme, percent)
    }

    /// The button went up: the thumb stays, and the check box turns when
    /// the pointer is still on it.
    pub fn release(&mut self, theme: &mut Theme, position: [f64; 2]) -> Done {
        let held = self.held.take();
        if held == Some(Held::Mute) && inside(MUTE, self.local(position)) {
            return self.mute(theme);
        }
        Done::look(self.redraw(theme))
    }

    /// A key of a slider or of a check box; Escape and Enter close.
    pub fn key(&mut self, theme: &mut Theme, key: &str) -> Done {
        if matches!(key, "Escape" | "Return" | "KP_Enter") {
            return Done {
                closes: true,
                ..Done::default()
            };
        }
        self.cues = true;
        let percent = self.level.percent;
        let slides = self.focus == Part::Slider;
        match key {
            "Tab" | "ISO_Left_Tab" => {
                self.focus = if slides { Part::Mute } else { Part::Slider };
            }
            "space" if !slides => return self.mute(theme),
            "Up" | "Right" if slides => return self.set(theme, percent + STEP),
            "Down" | "Left" if slides => return self.set(theme, percent.saturating_sub(STEP)),
            "Prior" | "Page_Up" if slides => return self.set(theme, percent + PAGE),
            "Next" | "Page_Down" if slides => {
                return self.set(theme, percent.saturating_sub(PAGE));
            }
            "Home" if slides => return self.set(theme, 100),
            "End" if slides => return self.set(theme, 0),
            _ => {}
        }
        Done::look(self.redraw(theme))
    }

    /// Sets the level, which turns Mute off.
    fn set(&mut self, theme: &mut Theme, percent: u32) -> Done {
        let level = Level {
            percent: percent.min(100),
            muted: false,
        };
        let change = (level != self.level).then_some(Change::Set(level.percent));
        self.ask(theme, level, change)
    }

    fn mute(&mut self, theme: &mut Theme) -> Done {
        let level = Level {
            muted: !self.level.muted,
            ..self.level
        };
        self.ask(theme, level, Some(Change::Mute))
    }

    fn ask(&mut self, theme: &mut Theme, level: Level, change: Option<Change>) -> Done {
        if change.is_some() {
            self.level = level;
            self.asked = Some(Instant::now());
        }
        Done {
            commands: self.redraw(theme),
            act: change.map(Act::Volume),
            closes: false,
        }
    }

    /// A point of the scene in the sheet.
    fn local(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        [x - f64::from(self.at[0]), y - f64::from(self.at[1])]
    }
}

fn inside([left, top, width, height]: Rect, [x, y]: [f64; 2]) -> bool {
    (f64::from(left)..f64::from(left + width)).contains(&x)
        && (f64::from(top)..f64::from(top + height)).contains(&y)
}

fn at([x, y]: [i32; 2]) -> PropsUpdate {
    PropsUpdate {
        transform: Some(Transform::translate(f64::from(x), f64::from(y), 0.0)),
        ..PropsUpdate::default()
    }
}

/// The raised sheet with its title and the groove.
fn sheet() -> Picture {
    let [w, h] = SIZE;
    let [x, y, _, long] = GROOVE;
    let [right, bottom] = [w - 1, h - 1];
    let raised = format!(
        r##"<rect width="{w}" height="{h}" fill="#716F64"/><rect width="{right}" height="{bottom}" fill="#F1EFE2"/><rect x="1" y="1" width="{a}" height="{b}" fill="#ACA899"/><rect x="1" y="1" width="{c}" height="{d}" fill="#FFF"/><rect x="2" y="2" width="{e}" height="{f}" fill="#ECE9D8"/>"##,
        a = w - 2,
        b = h - 2,
        c = w - 3,
        d = h - 3,
        e = w - 4,
        f = h - 4,
    );
    let groove = format!(
        r##"<g transform="translate({x} {y})"><path d="M.5 1v{m}" stroke="#989794"/><path d="M1.5 1v{m}" stroke="#ECEBE4"/><path d="M2.5 1v{m}" stroke="#F3F2EA"/><path d="M3.5 1v{m}" stroke="#FEFEFE"/><path d="M1 .5h2M1 {last}h2" stroke="#C2C1BC"/></g>"##,
        m = long - 2,
        last = f64::from(long) - 0.5,
    );
    let title = Text::new("Volume", Font::Ui, [0, 0, 0, 255], [0, 9, w, 16]).centered();
    Picture::new(w, h).svg(raised).svg(groove).text(title)
}

/// The thumb of the slider: a light plate with a coloured cap at each end,
/// orange under the pointer.
fn thumb(hot: bool, down: bool) -> Picture {
    let [w, h] = THUMB;
    let caps = if hot || down {
        ["#FBC761", "#E68B2C"]
    } else {
        ["#6CD66B", "#1DA11B"]
    };
    let plate = if down {
        ["#E3E3DF", "#C6C6C3"]
    } else {
        ["#F7F7F4", "#C6C6C3"]
    };
    let gradient = |id: &str, [top, foot]: [&str; 2]| {
        format!(
            r#"<linearGradient id="{id}" x1="0" y1="0" x2="0" y2="1"><stop offset="0.55" stop-color="{top}"/><stop offset="1" stop-color="{foot}"/></linearGradient>"#
        )
    };
    let [inner, end] = [w - 2, w - 3];
    let svg = format!(
        r##"<defs>{}{}<linearGradient id="edge" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#B5C4CD"/><stop offset="1" stop-color="#778892"/></linearGradient></defs><rect x="0.5" y="0.5" width="{}" height="{}" rx="1.5" fill="url(#plate)" stroke="url(#edge)"/><path d="M1 1h2v{t}h-2zM{end} 1h2v{t}h-2z" fill="url(#cap)"/>"##,
        gradient("plate", plate),
        gradient("cap", caps),
        inner + 1,
        h - 1,
        t = h - 2,
    );
    Picture::new(w, h).svg(svg)
}

#[cfg(test)]
mod tests;
