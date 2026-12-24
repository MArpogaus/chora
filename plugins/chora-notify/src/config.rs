//! The settings of the plugin (D62), a YAML file that lists every option.
//! The file `notify.yaml` next to the crate is the default and the
//! reference.

use std::time::Duration;

use crate::bus::Life;
use chora_draw::bubble::Corner;
use chora_kit::settings::Settings;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The default settings.
pub const DEFAULT: &str = include_str!("../notify.yaml");

/// The settings of the plugin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// The corner of the first output where the notifications show; none
    /// is the corner of the look.
    pub position: Option<Corner>,
    /// The shortest time that a notification shows, in seconds.
    pub shortest: u64,
    /// The longest time that a notification shows, in seconds.
    pub longest: u64,
}

impl Settings for Config {
    fn check(&self) -> Result<(), String> {
        if self.shortest == 0 {
            return Err("shortest: at least 1 second".into());
        }
        if self.longest < self.shortest {
            return Err("longest: not less than shortest".into());
        }
        Ok(())
    }
}

impl Config {
    /// How long a notification shows: the shortest time by default, a time
    /// of a client of the bus between the shortest and the longest, the
    /// time of a plugin as it is, or no end.
    #[must_use]
    pub fn timeout(&self, life: Life) -> Option<Duration> {
        let [shortest, longest] = [self.shortest, self.longest].map(Duration::from_secs);
        let time = |ms: u32| Duration::from_millis(ms.into());
        match life {
            Life::Standard => Some(shortest),
            Life::Asked(ms) => Some(time(ms).clamp(shortest, longest)),
            Life::Own(ms) => Some(time(ms)),
            Life::UntilClosed => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use chora_kit::settings::parse;

    use super::*;

    #[test]
    fn the_default_shows_ten_to_thirty_seconds() {
        let config: Config = parse(DEFAULT).unwrap();
        assert_eq!(config.position, None, "the corner of the look");
        assert_eq!([config.shortest, config.longest], [10, 30]);
    }

    #[test]
    fn the_time_follows_the_settings() {
        let config: Config = parse(DEFAULT).unwrap();
        let of_bus = |ms| config.timeout(Life::of(ms, Life::Asked));
        assert_eq!(of_bus(-1), Some(Duration::from_secs(10)));
        assert_eq!(of_bus(0), None);
        assert_eq!(of_bus(3000), Some(Duration::from_secs(10)));
        assert_eq!(of_bus(20_000), Some(Duration::from_secs(20)));
        assert_eq!(of_bus(60_000), Some(Duration::from_secs(30)));
    }

    /// The volume notice names 1.5 seconds and stayed 10.
    #[test]
    fn a_plugin_keeps_the_time_that_it_names() {
        let config: Config = parse(DEFAULT).unwrap();
        let of_plugin = |ms| config.timeout(Life::of(ms, Life::Own));
        assert_eq!(of_plugin(1500), Some(Duration::from_millis(1500)));
        assert_eq!(of_plugin(-1), Some(Duration::from_secs(10)));
        assert_eq!(of_plugin(0), None);
    }

    #[test]
    fn a_wrong_value_fails() {
        for text in [
            "position: middle\nshortest: 10\nlongest: 30",
            "position: top_left\nshortest: 0\nlongest: 30",
            "position: top_left\nshortest: 20\nlongest: 10",
        ] {
            assert!(parse::<Config>(text).is_err(), "{text}");
        }
    }
}
