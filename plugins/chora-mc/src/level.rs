//! The level control of the Volume door (mc-72): a click on the door opens
//! a box over the end of the column with the level in words, a track whose
//! fill shows the level, and the word Mute. A click or a drag on the track
//! sets the level in steps of five, a click on Mute mutes and unmutes, and
//! a click on the door, a click elsewhere or Escape closes the box. The
//! wheel over the door or the box and the keys of the door keep their steps.

use chora_kit::{
    volume::{Change, Reading, STEP},
    words::Language,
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
/// The space between the box and the column, and inside the box.
const PAD: f64 = 12.0;
/// The room for the word Mute or Unmute at the right of the box.
const MUTE_ROOM: f64 = 64.0;
/// The lines of the box: the words, then the track.
const LINES: f64 = 2.0;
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
    fn mute_word(muted: bool) -> &'static str {
        if muted { "Unmute" } else { "Mute" }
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
            tracing::warn!("level control: {err}");
        }
    }

    /// Shows the control over the lines of the doors at the foot of the
    /// column, as wide as the column and a little more.
    #[allow(clippy::too_many_lines, reason = "the nodes of one box")]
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
        let colors = config.colors();
        let color = |name: &str| colors.get(name).copied().unwrap_or(config.background());
        let (text, muted, faint) = (color("text"), color("muted"), color("faint"));
        let background = config.background();
        let [left, _, width, _] = column;
        let box_height = LINES * baseline + 2.0 * PAD;
        let origin = [left - PAD, doors_top - PAD - box_height];
        let box_width = width + 2.0 * PAD;
        let track = [left, origin[1] + PAD + baseline, width, baseline];
        let margin = self.ty("margin", None);
        let ink = margin.ink();
        let look = self.level_look();
        let parent = LEVEL;
        let mut commands = vec![create(
            LEVEL,
            NodeKind::Group,
            REGIONS,
            PropsUpdate {
                transform: Some(crate::translate(origin[0], origin[1])),
                ..PropsUpdate::default()
            },
        )];
        commands.push(rect(
            &format!("{LEVEL}-border"),
            parent,
            [-1.0, -1.0, box_width + 2.0, box_height + 2.0],
            faint,
        ));
        commands.push(rect(
            &format!("{LEVEL}-bg"),
            parent,
            [0.0, 0.0, box_width, box_height],
            background,
        ));
        let local = |x: f64, y: f64| [x - origin[0], y - origin[1]];
        let words_at = local(left, track[1] - baseline);
        let words = PropsUpdate {
            transform: Some(crate::translate(words_at[0], words_at[1])),
            ..margin.props(&look.words)
        };
        commands.push(create(
            &format!("{LEVEL}-words"),
            NodeKind::Text,
            parent,
            words,
        ));
        let line_y = track[1] + (baseline - BAR) / 2.0;
        let line = local(left, line_y);
        commands.push(rect(
            &format!("{LEVEL}-track"),
            parent,
            [line[0], line[1], width, BAR],
            faint,
        ));
        let fill_width = Self::fill_width(track, look.percent);
        let fill_color = if look.muted { muted } else { text };
        commands.push(rect(
            &format!("{LEVEL}-fill"),
            parent,
            [line[0], line[1], fill_width, BAR],
            fill_color,
        ));
        commands.push(rect(
            &format!("{LEVEL}-knob"),
            parent,
            [
                line[0] + fill_width - BAR / 2.0,
                line[1] + (BAR - KNOB) / 2.0,
                BAR,
                KNOB,
            ],
            fill_color,
        ));
        let mute_x = left + width - MUTE_ROOM;
        let mute_at = local(mute_x, track[1] - baseline);
        let mute = PropsUpdate {
            transform: Some(crate::translate(mute_at[0], mute_at[1])),
            ..margin.props(Self::mute_word(look.muted))
        };
        commands.push(create(
            &format!("{LEVEL}-mute"),
            NodeKind::Text,
            parent,
            mute,
        ));
        let mute_hit = local(mute_x, track[1] - baseline);
        commands.extend(hit_nodes(&format!("{LEVEL}-mute"), parent, text, false));
        commands.extend(hit_place(
            &format!("{LEVEL}-mute"),
            [mute_hit[0], mute_hit[1], MUTE_ROOM, baseline],
            mute_hit[0],
            ink,
        ));
        let track_local = local(track[0], track[1]);
        commands.push(rect(
            TRACK_HIT,
            parent,
            [track_local[0], track_local[1], width, baseline],
            [0.0; 4],
        ));
        self.apply(commands)?;
        self.level = Some(Level { track, origin });
        Ok(())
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
            tracing::warn!("level control: {err}");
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
                    text: margin.props(Self::mute_word(look.muted)).text,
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
        self.apply(commands)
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
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a percent from 0 to 100"
        )]
        let percent =
            ((x / track[2]).clamp(0.0, 1.0) * 100.0 / f64::from(STEP)).round() as u32 * STEP;
        if self.level_pending == Some(percent) {
            return;
        }
        self.level_pending = Some(percent);
        self.volume.change(Change::Set(percent), false);
        if let Err(err) = self.level_refresh() {
            tracing::warn!("level control: {err}");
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
        assert_eq!(Mc::mute_word(false), "Mute");
        assert_eq!(Mc::mute_word(true), "Unmute");
    }
}
