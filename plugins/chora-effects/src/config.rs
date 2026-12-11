//! The settings of the plugin (D62), a YAML file that lists every option.
//! The file `effects.yaml` next to the crate is the default and the
//! reference.

use chora_kit::settings::Settings;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The default settings.
pub const DEFAULT: &str = include_str!("../effects.yaml");

/// The settings of the plugin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Whether the effects run; `burn` refuses while it is false.
    pub enabled: bool,
    /// How long a burn lasts when its call names no time, in milliseconds.
    pub duration_ms: u64,
}

impl Settings for Config {
    fn check(&self) -> Result<(), String> {
        if !(100..=60_000).contains(&self.duration_ms) {
            return Err("duration_ms: from 100 to 60000".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use chora_kit::settings::parse;

    use super::*;

    #[test]
    fn the_effects_are_off_by_default() {
        let config: Config = parse(DEFAULT).unwrap();
        assert!(!config.enabled);
        assert_eq!(config.duration_ms, 1800);
    }

    #[test]
    fn a_wrong_duration_fails() {
        for text in [
            "enabled: true\nduration_ms: 5",
            "enabled: true\nduration_ms: 90000",
        ] {
            assert!(parse::<Config>(text).is_err(), "{text}");
        }
    }
}
