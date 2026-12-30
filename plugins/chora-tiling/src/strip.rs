//! The grip of a window in the hand (ti-60): a drag from it swaps the
//! window with the tile where the button goes up, or a floating window
//! follows the pointer.
//!
//! While the window is held, a strip shows at the bottom of its output, so
//! that the mouse reaches what `move_to_tag` and `toggle_floating` do: a
//! cell for each tag, and one that takes the window out of the tiles, or a
//! floating one back into them. The cell under the pointer is lit, and the
//! button that goes up there does it. A floating window that goes to a cell
//! keeps the place it had before.

use chora_kit::words::Language;
use chora_scene::{Border, Command, Event, InputMode, NodeKind, PropsUpdate, ipc::ClientError};

use crate::{
    Tiling, closer, dress,
    keys::{Face, color, create, glass, layout_word, text},
    layout::Layout,
    theme::{Colors, channels},
};

/// The group of the strip.
const STRIP: &str = "tiling-strip";

/// How far the pointer goes from the press before the strip shows: a press
/// that is no drag shows nothing.
const START: f64 = 8.0;

/// The size of the cell of a tag, the width of the one with a word, the gap
/// between two, the padding around them and the distance to the bottom.
const CELL: [f64; 2] = [44.0, 40.0];
const WIDE: f64 = 104.0;
const GAP: f64 = 4.0;
const PAD: f64 = 8.0;
const BOTTOM: f64 = 32.0;

/// The size of the words, and the height of their line.
const WORDS: f64 = 16.0;
const LINE: f64 = 20.0;

/// What the button that goes up on a cell does with the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Tag(usize),
    /// The window floats from now on, or tiles again.
    Float(bool),
}

/// A cell of the strip, at a place on the output.
#[derive(Clone, Debug, PartialEq)]
struct Cell {
    target: Target,
    word: String,
    /// The tag shows now.
    here: bool,
    place: [f64; 4],
}

impl Cell {
    fn node(&self) -> String {
        match self.target {
            Target::Tag(tag) => format!("{STRIP}-{tag}"),
            Target::Float(_) => format!("{STRIP}-float"),
        }
    }

    fn word_node(&self) -> String {
        format!("{}-t", self.node())
    }

    /// The colours of the cell, and those of its word.
    fn paint(&self, lit: bool, colors: &Colors) -> [Command; 2] {
        let (fill, ink) = match (lit, self.here) {
            (true, _) => (color(channels(&colors.accent), 1.0), &colors.on_accent),
            (false, true) => (color(channels(&colors.surface_2), 1.0), &colors.text),
            (false, false) => ([0.0; 4], &colors.text),
        };
        let border = self.here.then(|| Border {
            width: 1.0,
            color: color(channels(&colors.line), 1.0),
        });
        let update = |id, props| Command::Update { id, props };
        [
            update(
                self.node(),
                PropsUpdate {
                    color: Some(fill),
                    border: Some(border),
                    ..PropsUpdate::default()
                },
            ),
            update(
                self.word_node(),
                PropsUpdate {
                    color: Some(color(channels(ink), 1.0)),
                    ..PropsUpdate::default()
                },
            ),
        ]
    }

    /// Puts the word in the middle of the cell, by the width that the
    /// renderer gave it.
    fn centre(&self, width: f64) -> Command {
        let [x, y, w, h] = self.place;
        Command::Update {
            id: self.word_node(),
            props: PropsUpdate::at([x + (w - width) / 2.0, y + (h - LINE) / 2.0]),
        }
    }
}

/// The strip of an output of a size: its box, and its cells from left to
/// right. `floats` is whether the window floats; none where that changes
/// nothing, and there is no cell for it.
fn cells(
    output: [f64; 2],
    tags: &[(usize, bool)],
    floats: Option<bool>,
    language: Language,
) -> ([f64; 4], Vec<Cell>) {
    let tag = |&(tag, here): &(usize, bool)| (Target::Tag(tag), tag.to_string(), here, CELL[0]);
    let float = floats.map(|on| {
        let layout = if on { Layout::Tile } else { Layout::Floating };
        let word = layout_word(layout, language).to_owned();
        (Target::Float(!on), word, false, WIDE)
    });
    let parts: Vec<_> = tags.iter().map(tag).chain(float).collect();
    let inner: f64 = parts.iter().map(|part| part.3 + GAP).sum::<f64>() - GAP;
    let size = [inner + 2.0 * PAD, CELL[1] + 2.0 * PAD];
    let at = [
        ((output[0] - size[0]) / 2.0).round(),
        output[1] - size[1] - BOTTOM,
    ];
    let mut x = at[0] + PAD;
    let cells = parts.into_iter().map(|(target, word, here, width)| {
        let place = [x, at[1] + PAD, width, CELL[1]];
        x += width + GAP;
        Cell {
            target,
            word,
            here,
            place,
        }
    });
    ([at[0], at[1], size[0], size[1]], cells.collect())
}

/// The commands that draw the strip, not shown yet.
fn draw(parent: &str, [x, y, w, h]: [f64; 4], cells: &[Cell], colors: &Colors) -> Vec<Command> {
    let hidden = PropsUpdate {
        opacity: Some(0.0),
        ..PropsUpdate::default()
    };
    let mut commands = vec![
        create(STRIP, NodeKind::Group, parent, hidden),
        glass(&format!("{STRIP}-glass"), STRIP, [x, y], [w, h], colors),
    ];
    for cell in cells {
        let [x, y, w, h] = cell.place;
        let props = PropsUpdate {
            size: Some([w, h]),
            radius: Some(8.0),
            input: Some(InputMode::Pass),
            ..PropsUpdate::at([x, y])
        };
        let face = Face::new([x, y], WORDS, 600, channels(&colors.text));
        commands.extend([
            create(&cell.node(), NodeKind::Rect, STRIP, props),
            text(&cell.word_node(), STRIP, &cell.word, &face),
        ]);
        commands.extend(cell.paint(false, colors));
    }
    commands
}

fn removed() -> Command {
    Command::Remove {
        id: STRIP.into(),
        to: None,
    }
}

/// The strip on the screen.
#[derive(Debug)]
struct Strip {
    /// The left top corner of its output in scene coordinates.
    origin: [f64; 2],
    cells: Vec<Cell>,
    /// The cell under the pointer.
    lit: Option<usize>,
}

impl Strip {
    /// The cell under a point in scene coordinates.
    fn at(&self, point: [f64; 2]) -> Option<usize> {
        let local = [point[0] - self.origin[0], point[1] - self.origin[1]];
        self.cells
            .iter()
            .position(|c| crate::inside(c.place, local))
    }
}

/// A window whose grip is held down.
#[derive(Debug)]
pub(crate) struct Held {
    surface: String,
    /// Where the button went down.
    from: [f64; 2],
    /// The place of a floating window before the drag.
    spot: Option<[i32; 2]>,
    strip: Option<Strip>,
}

impl Tiling {
    /// The events of the grip beside the close button. `None` for any
    /// other event.
    ///
    /// injected: hears drops an injected press unless tiling accepts them
    pub(crate) fn grip_event(&mut self, event: &Event) -> Option<Result<(), ClientError>> {
        match event {
            Event::PointerPressed {
                node,
                button: 272,
                position,
                .. // injected: hears drops an injected press unless tiling accepts them
            } => {
                let surface = closer::grip_window_of(node).filter(|id| self.wm.has(id))?;
                Some(self.grip(surface.into(), *position))
            }
            Event::PointerMoved {
                node, position, .. // injected: hears drops an injected move unless tiling accepts them
            } if closer::grip_window_of(node).is_some() => Some(self.carry(*position)),
            Event::PointerReleased {
                node,
                button: 272,
                position,
                .. // injected: hears drops an injected release unless tiling accepts them
            } if closer::grip_window_of(node).is_some() => Some(self.put_down(*position)),
            _ => None,
        }
    }

    /// The button goes down on the grip of a window.
    fn grip(&mut self, surface: String, from: [f64; 2]) -> Result<(), ClientError> {
        self.drop_strip()?;
        self.gripped = Some(Held {
            surface: surface.clone(),
            from,
            spot: self.wm.spot(&surface),
            strip: None,
        });
        if self.wm.free_area(&surface).is_none() {
            return Ok(());
        }
        self.hold(surface, from);
        self.relayout()
    }

    /// The pointer moves with the window in the hand.
    fn carry(&mut self, point: [f64; 2]) -> Result<(), ClientError> {
        self.show_strip(point)?;
        self.light_cell(point)?;
        if self.pull(point) {
            self.relayout()?;
        }
        Ok(())
    }

    /// The button goes up.
    fn put_down(&mut self, point: [f64; 2]) -> Result<(), ClientError> {
        let target = self.gripped.as_ref().and_then(|held| {
            let strip = held.strip.as_ref()?;
            Some(strip.cells[strip.at(point)?].target)
        });
        self.drop_strip()?;
        let Some(held) = self.gripped.take() else {
            return Ok(());
        };
        match target {
            Some(target) => self.send_to(&held, target),
            None if self.dragged.is_some() => self.let_go(point),
            None => {
                let under = self.window_at(point);
                if let (false, Some(under)) = (self.wm.drop_at(&held.surface, point), under) {
                    self.wm.swap_windows(&held.surface, &under);
                }
            }
        }
        self.relayout()
    }

    /// Does with the window what a cell says.
    fn send_to(&mut self, held: &Held, target: Target) {
        if self.dragged.take().is_some() {
            self.effects.release(&held.surface);
        }
        self.wm.put_at(&held.surface, held.spot);
        match target {
            Target::Tag(tag) => {
                self.wm.move_to_tag(&held.surface, tag);
            }
            Target::Float(on) => self.wm.set_floating(&held.surface, on),
        }
    }

    /// Shows the strip once the pointer went far enough from the press.
    fn show_strip(&mut self, [px, py]: [f64; 2]) -> Result<(), ClientError> {
        let Some(held) = self.gripped.as_ref().filter(|held| held.strip.is_none()) else {
            return Ok(());
        };
        if (px - held.from[0]).hypot(py - held.from[1]) < START {
            return Ok(());
        }
        let Some((output, area)) = self.wm.output_of(&held.surface) else {
            return Ok(());
        };
        let tags = self.wm.tags_of(&output);
        let floats = self.wm.floats(&held.surface);
        let size = [area[2], area[3]];
        let (place, cells) = cells(size, &tags, floats, Language::of_session());
        let nodes = draw(&format!("screen:{output}"), place, &cells, &self.colors);
        if self.apply_report(nodes)? {
            let widths = self.text_widths();
            let mut shown: Vec<Command> = (cells.iter())
                .filter_map(|c| Some(c.centre(*widths.get(&c.word_node())?)))
                .collect();
            let fade = self.wm.config.animates().then_some(dress::FADE);
            let props = PropsUpdate {
                opacity: Some(1.0),
                ..PropsUpdate::default()
            };
            shown.push(dress::change(STRIP.into(), props, fade));
            self.apply(shown)?;
        }
        if let Some(held) = &mut self.gripped {
            held.strip = Some(Strip {
                origin: [area[0], area[1]],
                cells,
                lit: None,
            });
        }
        Ok(())
    }

    /// Lights the cell under the pointer, and it alone.
    fn light_cell(&mut self, point: [f64; 2]) -> Result<(), ClientError> {
        let Some(strip) = self.gripped.as_mut().and_then(|held| held.strip.as_mut()) else {
            return Ok(());
        };
        let now = strip.at(point);
        let was = std::mem::replace(&mut strip.lit, now);
        if was == now {
            return Ok(());
        }
        let changes = [(was, false), (now, true)]
            .into_iter()
            .filter_map(|(cell, lit)| Some(strip.cells[cell?].paint(lit, &self.colors)))
            .flatten()
            .collect();
        self.apply(changes)
    }

    /// Takes the strip off the screen.
    fn drop_strip(&mut self) -> Result<(), ClientError> {
        let strip = self.gripped.as_mut().and_then(|held| held.strip.take());
        strip.map_or(Ok(()), |_| self.apply(vec![removed()]))
    }

    /// The commands after which nothing is left of a window that went while
    /// its grip was held.
    pub(crate) fn lost_grip(&mut self) -> Vec<Command> {
        let lost = self.gripped.take_if(|held| !self.wm.has(&held.surface));
        let strip = lost.and_then(|held| held.strip);
        strip.map(|_| removed()).into_iter().collect()
    }
}

#[cfg(test)]
mod tests;
