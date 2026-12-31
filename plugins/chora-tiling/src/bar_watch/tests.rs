//! When tiling has the panel start again.

use chora_kit::testing::{FakeCore, TempDir};
use chora_scene::{Event, OutputInfo};

use super::{Duration, Instant, SHOWS, STARTS};
use crate::{NAME, Tiling, tests::tiling_on};

fn screen(name: &str) -> Event {
    let output: OutputInfo = serde_json::from_value(serde_json::json!({"name": name,
        "size": [800, 600], "position": [0, 0], "scale": 1.0,
        "camera": chora_scene::Transform::default(),
        "work_area": [0, 0, 800, 600], "default_work_area": [0, 0, 800, 600]}))
    .unwrap();
    Event::OutputChanged { output }
}

fn comes(tiling: &mut Tiling, name: &str) {
    tiling.handle(screen(name)).unwrap();
}

/// A core whose screens `with` have a panel and whose screens `without`
/// have none.
fn shows(core: &FakeCore, with: &[&str], without: &[&str]) {
    let bar = serde_json::json!([{"namespace": "waybar", "layer": "top",
        "rect": [0, 0, 800, 40], "opaque": false}]);
    let screen = |boxes| serde_json::json!({"size": [800, 600], "boxes": boxes});
    let none = serde_json::json!([]);
    let boxes: serde_json::Map<_, _> = (with.iter().map(|n| (*n, &bar)))
        .chain(without.iter().map(|n| (*n, &none)))
        .map(|(name, boxes)| (name.to_owned(), screen(boxes.clone())))
        .collect();
    core.respond(move |method, _| (method == "scene.boxes").then(|| boxes.clone().into()));
}

fn tiling(core: &FakeCore) -> Tiling {
    let dir = TempDir::new("chora-tiling-bar-watch").keep();
    std::fs::create_dir_all(&dir).unwrap();
    tiling_on(core.runtime(NAME), &dir, &[])
}

const LONG: Option<Duration> = Some(Duration::from_secs(60));

/// Walk of 12-30: waybar hung when a screen went, and the next screen
/// had no panel for good.
#[test]
fn a_screen_that_comes_without_a_panel_asks_for_one_once() {
    let core = FakeCore::start();
    shows(&core, &["A"], &["B"]);
    let mut tiling = tiling(&core);
    comes(&mut tiling, "B");
    let due = tiling.bar_room.watch.wake().expect("a look at the screen");
    assert!(due > Instant::now(), "the panel gets a moment");
    assert!(!tiling.misses_bar(Instant::now(), LONG).unwrap());
    assert!(tiling.misses_bar(due, LONG).unwrap());
    assert_eq!(
        tiling.bar_room.watch.wake(),
        None,
        "one look for each screen"
    );
    comes(&mut tiling, "B");
    assert_eq!(tiling.bar_room.watch.wake(), None, "a screen that stays");
}

#[test]
fn a_screen_with_its_panel_or_that_went_asks_for_none() {
    let core = FakeCore::start();
    shows(&core, &["A", "B"], &["C"]);
    let mut tiling = tiling(&core);
    comes(&mut tiling, "B");
    comes(&mut tiling, "C");
    tiling
        .handle(Event::OutputRemoved { name: "C".into() })
        .unwrap();
    let later = Instant::now() + 2 * SHOWS;
    assert!(!tiling.misses_bar(later, LONG).unwrap());
}

/// Set for the tiling whose screen goes, in a process of its own.
const GOES: &str = "CHORA_TEST_SCREEN_GOES";

/// Jon, 12-31: the cable went, waybar hung as it cleared that screen
/// away, and the bar of the laptop kept its tag and its time for the
/// whole ride. The stand-in of `waybar.sh` ends with 3 when it is told
/// to start waybar again.
#[test]
fn a_screen_that_goes_has_the_panel_start_again() {
    use std::{io::Read as _, os::unix::fs::PermissionsExt as _, process::Command};
    if std::env::var_os(GOES).is_some() {
        let core = FakeCore::start();
        let mut tiling = tiling(&core);
        comes(&mut tiling, "A");
        comes(&mut tiling, "B");
        let gone = Event::OutputRemoved { name: "B".into() };
        return tiling.handle(gone).unwrap();
    }
    let dir = TempDir::new("chora-tiling-bar-goes").keep();
    let own = dir.join("chora-tiling");
    std::fs::create_dir_all(&own).unwrap();
    for private in [&dir, &own] {
        std::fs::set_permissions(private, std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    let script = dir.join("waybar.sh");
    let words = "trap 'exit 3' RTMIN+6\nmkfifo wait\necho $$ >chora-tiling/panel.pid\n\
                 echo up\nexec >&-\nread -r -t 20 _ <>wait\nexit 0\n";
    std::fs::write(&script, words).unwrap();
    let mut panel = Command::new("bash")
        .arg(&script)
        .current_dir(&dir)
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut said = String::new();
    let mut up = panel.stdout.take().unwrap();
    up.read_to_string(&mut said).unwrap();
    let name = "bar_watch::tests::a_screen_that_goes_has_the_panel_start_again";
    let child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name])
        .env(GOES, "1")
        .env(chora_scene::paths::RUNTIME_ENV, &dir)
        .status();
    assert!(child.unwrap().success());
    assert_eq!(panel.wait().unwrap().code(), Some(3), "it was not told");
}

/// `waybar.sh` leaves out the screens that `get_tags` does not name: one
/// of another look has no panel on purpose.
#[test]
fn a_screen_of_another_look_is_not_looked_at() {
    let core = FakeCore::start();
    let mut tiling = tiling(&core);
    tiling.rt.set_outputs(vec!["A".into()]);
    tiling.hear(screen("B")).unwrap();
    assert_eq!(tiling.bar_room.watch.wake(), None);
    assert!(tiling.wm.tags().is_empty(), "no screen for `get_tags`");
    tiling.hear(screen("A")).unwrap();
    assert!(tiling.bar_room.watch.wake().is_some());
    assert_eq!(tiling.wm.tags()[0].name, "A");
}

#[test]
fn a_panel_that_just_started_gets_its_time() {
    let core = FakeCore::start();
    shows(&core, &[], &["B"]);
    let mut tiling = tiling(&core);
    comes(&mut tiling, "B");
    let now = Instant::now() + SHOWS;
    for age in [None, Some(Duration::from_secs(3))] {
        assert!(!tiling.misses_bar(now, age).unwrap(), "{age:?}");
    }
    let next = tiling.bar_room.watch.wake().expect("another look");
    assert!(next > now && next <= now + STARTS);
}
