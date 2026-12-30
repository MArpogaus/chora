//! The directory of a desktop entry, as the menus of the looks start it.

use std::fs;

use chora_kit::{
    desktop_entry::{Entry, applications_in, without_folder},
    launch::program_name,
};
use chora_scene::testing::TempDir;

/// Wine, games and unpacked archives name the directory that their program
/// finds its files in.
#[test]
fn a_program_starts_in_the_directory_of_its_entry() {
    let dir = TempDir::new("entry-path");
    let game = dir.path().join("my game");
    let menu = dir.path().join("applications");
    fs::create_dir(&game).unwrap();
    fs::create_dir(&menu).unwrap();
    fs::write(game.join("start.sh"), "").unwrap();
    let entry = |lines: &str| -> Entry {
        let text = format!("[Desktop Entry]\nName=a\n{lines}\n");
        fs::write(menu.join("a.desktop"), text).unwrap();
        applications_in(&[dir.path().to_path_buf()]).remove(0)
    };
    let path = game.display();
    let cd = format!("cd '{path}' && ");

    let plain = entry(&format!("Path={path}\nExec=./start.sh"));
    assert_eq!(plain.command("foot"), format!("{cd}./start.sh"));
    assert_eq!(program_name(&plain.command("foot")), "start.sh");
    assert!(plain.installed(|_| false), "found from its directory");
    assert!(!entry(&format!("Path={path}\nExec=./gone.sh")).installed(|_| false));

    let inside = entry(&format!("Path={path}\nExec=./start.sh\nTerminal=true"));
    assert_eq!(inside.command("foot"), format!("{cd}foot -e ./start.sh"));
    assert_eq!(
        without_folder(&inside.command("foot")),
        "foot -e ./start.sh"
    );
    assert_eq!(entry("Exec=gedit").command("foot"), "gedit");
}
