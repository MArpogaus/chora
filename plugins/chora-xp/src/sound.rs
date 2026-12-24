//! XP's sounds, from the sound theme `WindowsXP` in the XDG data
//! directories. A player of the session plays them in the background;
//! without the theme or a player, chora-xp stays silent.

use std::{path::PathBuf, process::Command};

use chora_kit::desktop_entry::on_path;

/// The players to try, with their arguments before the file.
const PLAYERS: [&str; 3] = ["pw-play", "paplay", "canberra-gtk-play -f"];

/// The events with a sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    /// chora-xp starts.
    Logon,
    /// Log Off of the Log Off dialog.
    LogOff,
    /// Turn Off of the Turn Off dialog.
    ShutDown,
}

impl Sound {
    /// Every event, in the order of the list of XP.
    pub const ALL: [Self; 3] = [Self::ShutDown, Self::LogOff, Self::Logon];

    /// The event in the list of Sounds and Audio Devices.
    pub const fn event(self) -> &'static str {
        match self {
            Self::Logon => "Log on",
            Self::LogOff => "Log off",
            Self::ShutDown => "Exit",
        }
    }

    /// The file of the sound in the theme.
    pub const fn file(self) -> &'static str {
        match self {
            Self::Logon => "login.wav",
            Self::LogOff => "logout.wav",
            Self::ShutDown => "shutdown.wav",
        }
    }
}

/// The player and the file of a sound, if the theme has it and a player is
/// installed.
pub fn found(sound: Sound) -> Option<(&'static str, PathBuf)> {
    let file = chora_kit::xdg::data_file(&format!("sounds/WindowsXP/stereo/{}", sound.file()));
    player(on_path).zip(file)
}

/// Plays a sound, if there is one. Returns at once: the shell starts the
/// player in the background.
pub fn play(sound: Sound) {
    let Some((player, file)) = found(sound) else {
        return;
    };
    let spawned = Command::new("sh")
        .args(["-c", &format!("{player} \"$1\" >/dev/null 2>&1 &"), "sh"])
        .arg(&file)
        .status();
    if let Err(err) = spawned {
        crate::log::log_warn!("cannot play {}: {err}", file.display());
    }
}

/// The first player whose program is installed.
fn player(installed: impl Fn(&str) -> bool) -> Option<&'static str> {
    PLAYERS
        .into_iter()
        .find(|p| installed(p.split(' ').next().unwrap_or(p)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_have_xp_sounds_and_a_player() {
        assert_eq!(Sound::Logon.file(), "login.wav");
        assert_eq!(Sound::LogOff.file(), "logout.wav");
        assert_eq!(player(|p| p != "pw-play"), Some("paplay"));
        assert_eq!(
            player(|p| p == "canberra-gtk-play"),
            Some("canberra-gtk-play -f")
        );
        assert_eq!(player(|_| false), None);
    }
}
