//! Dark mode is one setting (ar-4): a change of `appearance.dark` in the
//! settings of the system reaches every settings type that has
//! `Common`, with no key of its own in the file of the look.

use std::{error::Error, path::Path};

use chora_kit::settings::{Common, File, Settings, Store};
use chora_scene::testing::TempDir;

use serde::{Deserialize, Serialize};
use serde_json::json;

type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum Own {
    Cube,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct Look {
    gap: u32,
    #[serde(flatten)]
    common: Common<Own>,
}

impl Settings for Look {
    fn check(&self) -> std::result::Result<(), String> {
        Ok(())
    }

    fn system_mut(&mut self) -> Option<&mut chora_kit::system::System> {
        Some(&mut self.common.system)
    }
}

const DEFAULT: &str = "gap: 4\nbindings: {}\n";

fn dark(dir: &Path, value: &str) -> Result {
    let text = format!("appearance:\n  dark: {value}\n");
    Ok(std::fs::write(dir.join("settings.yaml"), text)?)
}

fn looks(dir: &Path) -> Result<Vec<File<Look>>> {
    ["construct", "mc", "tiling", "xp"]
        .iter()
        .map(|name| {
            let path = dir.join(format!("chora-{name}.yaml"));
            Ok(File::<Look>::load(path, DEFAULT)?)
        })
        .collect()
}

#[test]
fn one_change_of_the_setting_reaches_every_look() -> Result {
    let dir = TempDir::new("chora-kit-common-dark");
    let mut files = looks(dir.path())?;
    assert!(
        files
            .iter()
            .all(|f| f.value.common.system.appearance.dark.is_none())
    );
    assert!(!files.iter_mut().any(Store::follow_system), "nothing set");

    dark(dir.path(), "true")?;
    assert!(
        files.iter_mut().all(Store::follow_system),
        "each look sees it"
    );
    assert!(
        files
            .iter()
            .all(|f| f.value.common.system.appearance.dark == Some(true))
    );
    assert!(!files.iter_mut().any(Store::follow_system), "once");

    dark(dir.path(), "false")?;
    assert!(files.iter_mut().all(Store::follow_system));
    assert!(
        files
            .iter()
            .all(|f| f.value.common.system.appearance.dark == Some(false))
    );
    Ok(())
}

#[test]
fn the_value_stays_out_of_the_file_of_the_look() -> Result {
    let dir = TempDir::new("chora-kit-common-dark-out");
    let mut files = looks(dir.path())?;
    dark(dir.path(), "true")?;
    let file = &mut files[0];
    file.follow_system();
    assert_eq!(file.get().get("dark"), None);
    file.set(json!({"gap": 9}))?;
    file.save()?;
    let text = std::fs::read_to_string(file.file())?;
    assert!(!text.contains("dark"), "{text}");
    assert!(
        serde_saphyr::from_str::<Look>("gap: 1\nbindings: {}\ndark: true\n").is_err(),
        "a look has no key dark"
    );
    Ok(())
}

/// `settings.reload` after an edit by hand: the file of the system is read
/// again too, as nobody told the look of the change.
#[test]
fn a_reload_reads_the_settings_of_the_system_too() -> Result {
    let dir = TempDir::new("chora-kit-common-dark-reload");
    let mut files = looks(dir.path())?;
    dark(dir.path(), "true")?;
    files[0].reload()?;
    match files[0].value.common.system.appearance.dark {
        Some(true) => Ok(()),
        kept => Err(format!("the look keeps {kept:?}").into()),
    }
}
