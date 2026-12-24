//! The level control of the Volume door (mc-72): a click on the door opens
//! rows over the end of the column with the level in words, a track whose
//! fill shows the level, and the word Mute. A click or a drag on the track
//! sets the level in steps of five, a click on Mute mutes and unmutes, and
//! a click on the door, a click elsewhere or Escape closes them. The
//! wheel over the door or the rows and the keys of the door keep their steps.

use chora_kit::{
    volume::{Change, Reading, STEP},
    words::{Language, Word},
};
use chora_scene::{Command, NodeKind, PropsUpdate, ipc::ClientError};

use crate::{
    Mc, REGIONS, create, move_to,
    region::{DOORS, Region, hit_nodes, hit_place, rect},
};

/// The id of the group of the control, and the start of the ids below it.
pub(crate) const LEVEL: &str = "mc-volume-ctl";
/// The node that takes the pointer over the track.
const TRACK_HIT: &str = "mc-volume-ctl-track-hit";
/// The node that takes the pointer over the word Mute.
const MUTE_HIT: &str = "mc-volume-ctl-mute-hit";
/// The space at the left and the right of the column that the ground
/// covers too: the marks of the pointer stand there.
const PAD: f64 = 12.0;
/// The least room for the pointer on the word Mute or Unmute.
const MUTE_ROOM: f64 = 64.0;
/// The rows that the control covers: the one with the hairline, as over
/// the key list, the words, then the track.
const ROWS: f64 = 3.0;
/// The height of the knob of the track.
const KNOB: f64 = 14.0;
/// The thickness of the track and its fill.
const BAR: f64 = 2.0;

/// Where the control stands.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Level {
    /// The box of the track in the coordinates of the output.
    track: [f64; 4],
    /// The top left of the control in the coordinates of the output.
    origin: [f64; 2],
}

impl Level {
    /// The control over the last rows of a column above its doors.
    fn over([left, _, width, _]: [f64; 4], doors_top: f64, row: f64) -> Self {
        Self {
            track: [left, doors_top - row, width, row],
            origin: [left - PAD, doors_top - ROWS * row],
        }
    }
}

/// The measures of a control that is being drawn, in the coordinates of
/// the output.
struct Frame {
    /// The top left of the control.
    origin: [f64; 2],
    /// The box of the track.
    track: [f64; 4],
    /// The width and the height of the control.
    size: [f64; 2],
    baseline: f64,
}

impl Frame {
    /// A point of the output in the coordinates of the control.
    fn local(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        [x - self.origin[0], y - self.origin[1]]
    }
}

/// What the control shows of a reading.
struct Look {
    /// The level in words, or why there is none.
    words: String,
    /// The level in percent that the fill shows.
    percent: u32,
    muted: bool,
}

impl Mc {
    /// The words and the fill of the control: the level that the pointer
    /// asked for, until the mixer answers, else the reading.
    fn level_look(&self) -> Look {
        let language = Language::of_session();
        let (words, muted, read) = match self.volume_reading {
            Some(reading @ Reading::Level(volume)) => {
                (reading.words(language), volume.muted, Some(volume.percent))
            }
            Some(other) => (other.words(language), false, None),
            None => (String::new(), false, None),
        };
        Look {
            words: self.level_pending.map_or(words, |p| format!("{p}%")),
            percent: self.level_pending.or(read).unwrap_or(0).min(100),
            muted: muted && self.level_pending.is_none(),
        }
    }

    /// The word of the Mute control for the state: `Mute`, or `Unmute`
    /// while the output is muted.
    fn mute_word(muted: bool, language: Language) -> &'static str {
        let word = if muted { Word::Unmute } else { Word::Mute };
        word.text(language)
    }

    /// The width of the fill of a track for a level.
    fn fill_width(track: [f64; 4], percent: u32) -> f64 {
        (track[2] * f64::from(percent) / 100.0).max(1.0)
    }

    /// A click on the Volume door: opens the control, or closes it.
    pub(crate) fn level_toggle(&mut self) {
        if self.level.is_some() {
            self.level_close();
        } else if let Err(err) = self.level_open() {
            crate::log::log_warn!("level control: {err}");
        }
    }

    /// Shows the control over the lines of the doors at the foot of the
    /// column, on whole rows, so that it cuts none of the key list.
    fn level_open(&mut self) -> Result<(), ClientError> {
        let Some(column) = self.column_box() else {
            return Ok(());
        };
        let door = format!("{}-doors-{}-hit", self.region_id(Region::Right), DOORS[0]);
        let Some([_, doors_top, _, _]) = self.rect(&door)? else {
            return Ok(());
        };
        let config = &self.settings.value;
        let baseline = config.scale.baseline;
        let Level { track, origin } = Level::over(column, doors_top, baseline);
        let frame = Frame {
            origin,
            track,
            size: [track[2] + 2.0 * PAD, ROWS * baseline],
            baseline,
        };
        let mut commands = self.level_frame(&frame);
        commands.extend(self.level_bar(&frame));
        commands.extend(self.level_mute(&frame));
        self.apply(commands)?;
        self.level = Some(Level { track, origin });
        self.level_flush()
    }

    /// The group of the control, its hairline and ground, and the words of
    /// the level.
    fn level_frame(&self, frame: &Frame) -> Vec<Command> {
        let config = &self.settings.value;
        let colors = config.colors();
        let faint = colors.get("faint").copied().unwrap_or(config.background());
        let [width, height] = frame.size;
        let words = frame.local([frame.track[0], frame.track[1] - frame.baseline]);
        let margin = self.ty("margin", None);
        let props = PropsUpdate {
            transform: Some(crate::translate(words[0], words[1])),
            ..margin.props(&self.level_look().words)
        };
        vec![
            create(
                LEVEL,
                NodeKind::Group,
                REGIONS,
                PropsUpdate {
                    transform: Some(crate::translate(frame.origin[0], frame.origin[1])),
                    ..PropsUpdate::default()
                },
            ),
            rect(
                &format!("{LEVEL}-bg"),
                LEVEL,
                [0.0, 0.0, width, height],
                config.background(),
            ),
            rect(
                &format!("{LEVEL}-rule"),
                LEVEL,
                [PAD, (frame.baseline / 2.0).round(), frame.track[2], 1.0],
                faint,
            ),
            create(&format!("{LEVEL}-words"), NodeKind::Text, LEVEL, props),
        ]
    }

    /// The track with its fill and knob, and the node over it that takes
    /// the pointer.
    fn level_bar(&self, frame: &Frame) -> Vec<Command> {
        let config = &self.settings.value;
        let colors = config.colors();
        let color = |name: &str| colors.get(name).copied().unwrap_or(config.background());
        let look = self.level_look();
        let fill_color = if look.muted {
            color("muted")
        } else {
            color("text")
        };
        let [left, top, width, height] = frame.track;
        let line = frame.local([left, top + (height - BAR) / 2.0]);
        let fill_width = Self::fill_width(frame.track, look.percent);
        let hit = frame.local([left, top]);
        vec![
            rect(
                &format!("{LEVEL}-track"),
                LEVEL,
                [line[0], line[1], width, BAR],
                color("faint"),
            ),
            rect(
                &format!("{LEVEL}-fill"),
                LEVEL,
                [line[0], line[1], fill_width, BAR],
                fill_color,
            ),
            rect(
                &format!("{LEVEL}-knob"),
                LEVEL,
                [
                    line[0] + fill_width - BAR / 2.0,
                    line[1] + (BAR - KNOB) / 2.0,
                    BAR,
                    KNOB,
                ],
                fill_color,
            ),
            rect(TRACK_HIT, LEVEL, [hit[0], hit[1], width, height], [0.0; 4]),
        ]
    }

    /// The word Mute at the right of the first line, and its hit.
    fn level_mute(&self, frame: &Frame) -> Vec<Command> {
        let config = &self.settings.value;
        let colors = config.colors();
        let text = colors.get("text").copied().unwrap_or(config.background());
        let margin = self.ty("margin", None);
        let [left, top, width, _] = frame.track;
        let at = frame.local([left + width - MUTE_ROOM, top - frame.baseline]);
        let id = format!("{LEVEL}-mute");
        let props = PropsUpdate {
            transform: Some(crate::translate(at[0], at[1])),
            ..margin.props(Self::mute_word(
                self.level_look().muted,
                Language::of_session(),
            ))
        };
        let mut commands = vec![create(&id, NodeKind::Text, LEVEL, props)];
        commands.extend(hit_nodes(&id, LEVEL, text, false));
        commands.extend(hit_place(
            &id,
            [at[0], at[1], MUTE_ROOM, frame.baseline],
            at[0],
            margin.ink(),
        ));
        commands
    }

    /// Sets the word Mute flush with the right edge of the track, once
    /// the core laid it out.
    fn level_flush(&mut self) -> Result<(), ClientError> {
        let Some(Level { track, origin }) = self.level else {
            return Ok(());
        };
        let id = format!("{LEVEL}-mute");
        let Some([_, _, word, _]) = self.rect(&id)? else {
            return Ok(());
        };
        let wide = word.max(MUTE_ROOM);
        let [x, y] = [track[0] - origin[0], track[1] - origin[1] - track[3]];
        let at = x + track[2] - word;
        let ink = self.ty("margin", None).ink();
        let mut commands = vec![move_to(id.clone(), at, y)];
        commands.extend(hit_place(
            &id,
            [x + track[2] - wide, y, wide, track[3]],
            at,
            ink,
        ));
        self.apply(commands)
    }

    /// Takes the control away.
    pub(crate) fn level_close(&mut self) {
        self.level_pending = None;
        if self.level.take().is_none() {
            return;
        }
        let remove = Command::Remove {
            id: LEVEL.into(),
            to: None,
        };
        if let Err(err) = self.apply(vec![remove]) {
            crate::log::log_warn!("level control: {err}");
        }
    }

    /// Keeps the control over the sets of the regions that a render
    /// made, and takes it away when the column does not show.
    pub(crate) fn level_sync(&mut self) -> Result<(), ClientError> {
        if self.level.is_none() {
            return Ok(());
        }
        if self.column_box().is_none() {
            self.level_close();
            return Ok(());
        }
        self.apply(vec![Command::Move {
            id: LEVEL.into(),
            parent: None,
            index: None,
        }])
    }

    /// Draws the words, the fill and the Mute word again for the reading.
    pub(crate) fn level_refresh(&mut self) -> Result<(), ClientError> {
        let Some(Level { track, origin }) = self.level else {
            return Ok(());
        };
        let config = &self.settings.value;
        let colors = config.colors();
        let color = |name: &str| colors.get(name).copied().unwrap_or(config.background());
        let look = self.level_look();
        let margin = self.ty("margin", None);
        let fill_width = Self::fill_width(track, look.percent);
        let fill_color = if look.muted {
            color("muted")
        } else {
            color("text")
        };
        let size = |id: &str, width: f64, height: f64| Command::Update {
            id: id.into(),
            props: PropsUpdate {
                size: Some([width, height]),
                color: Some(fill_color),
                ..PropsUpdate::default()
            },
        };
        let line = [
            track[0] - origin[0],
            track[1] - origin[1] + (track[3] - BAR) / 2.0,
        ];
        let commands = vec![
            Command::Update {
                id: format!("{LEVEL}-words"),
                props: PropsUpdate {
                    text: margin.props(&look.words).text,
                    ..PropsUpdate::default()
                },
            },
            Command::Update {
                id: format!("{LEVEL}-mute"),
                props: PropsUpdate {
                    text: margin
                        .props(Self::mute_word(look.muted, Language::of_session()))
                        .text,
                    ..PropsUpdate::default()
                },
            },
            size(&format!("{LEVEL}-fill"), fill_width, BAR),
            size(&format!("{LEVEL}-knob"), BAR, KNOB),
            move_to(
                format!("{LEVEL}-knob"),
                line[0] + fill_width - BAR / 2.0,
                line[1] + (BAR - KNOB) / 2.0,
            ),
        ];
        self.apply(commands)?;
        self.level_flush()
    }

    /// A press of the pointer on the control: a press on the track sets
    /// the level, one on Mute mutes or unmutes. True when the node is of
    /// the control.
    pub(crate) fn level_press(&mut self, node: &str, local: [f64; 2]) -> bool {
        match node {
            TRACK_HIT => self.level_at(local[0]),
            MUTE_HIT => self.volume.change(Change::Mute, false),
            _ => return node.starts_with(LEVEL),
        }
        true
    }

    /// The pointer moved while its button holds the track.
    pub(crate) fn level_moved(&mut self, node: &str, local: [f64; 2]) {
        if node == TRACK_HIT {
            self.level_at(local[0]);
        }
    }

    /// Sets the level that the point `x` of the track stands for, to a
    /// step of five, once for each level.
    fn level_at(&mut self, x: f64) {
        let Some(Level { track, .. }) = self.level else {
            return;
        };
        let scaled = (x / track[2]).clamp(0.0, 1.0) * 100.0 / f64::from(STEP);
        let steps = (0..=100 / STEP).find(|n| f64::from(*n) + 0.5 > scaled);
        let percent = steps.unwrap_or(100 / STEP) * STEP;
        if self.level_pending == Some(percent) {
            return;
        }
        self.level_pending = Some(percent);
        self.volume.change(Change::Set(percent), false);
        if let Err(err) = self.level_refresh() {
            crate::log::log_warn!("level control: {err}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The fill of a track is its share of the level, never nothing at
    /// all, and the word of Mute turns with the state.
    #[test]
    fn the_fill_follows_the_level_and_mute_turns_its_word() {
        let track = [100.0, 50.0, 200.0, 28.0];
        assert_eq!(Mc::fill_width(track, 50), 100.0);
        assert_eq!(Mc::fill_width(track, 100), 200.0);
        assert_eq!(Mc::fill_width(track, 0), 1.0);
        assert_eq!(Mc::mute_word(false, Language::En), "Mute");
        assert_eq!(Mc::mute_word(true, Language::En), "Unmute");
    }

    /// The word of Mute speaks the language of the level line above it,
    /// which says "Stumm" in a German session.
    #[test]
    fn the_mute_word_speaks_the_language_of_the_session() {
        assert_eq!(Mc::mute_word(false, Language::De), "Ton aus");
        assert_eq!(Mc::mute_word(true, Language::De), "Ton an");
    }

    /// The control was a box over half of a row of the key list and wider
    /// than the column (12-24): it stands on whole rows, without a box.
    #[test]
    fn the_control_stands_on_whole_rows_of_the_column() {
        let level = Level::over([888.0, 28.0, 336.0, 672.0], 644.0, 28.0);
        assert_eq!(level.origin, [876.0, 560.0]);
        assert_eq!(level.track, [888.0, 616.0, 336.0, 28.0]);
    }
}
