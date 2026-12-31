use super::*;

const STYLE: Style = Style {
    background: [1.0, 1.0, 1.0, 1.0],
    text: [0.0, 0.0, 0.0, 1.0],
    muted: [0.5, 0.5, 0.5, 1.0],
    accent: [1.0, 0.0, 0.0, 1.0],
    selection: [[0.0, 0.0, 1.0, 1.0], [1.0, 1.0, 1.0, 1.0]],
    border: [0.0, 0.0, 0.0, 0.5],
    radius: 16,
    words_at: None,
    percent: 100,
};

/// The menus of every look have the type of the interface, a row of 28
/// pixels and a hairline.
#[test]
fn the_menus_have_one_type_and_a_hairline() {
    let text = STYLE.config("a test");
    for line in [
        "font=Inter:pixelsize=14",
        "line-height=21",
        "background=ffffffff",
        "selection=0000ffff",
        "border=00000080",
        "width=1",
        "radius=16",
    ] {
        assert!(text.lines().any(|l| l == line), "{line} is not in {text}");
    }
}

/// The rows and the pads grow with the letters.
#[test]
fn the_menus_take_the_text_size_of_the_person() {
    let percent = 150;
    let text = Style { percent, ..STYLE }.config("a test");
    for line in [
        "font=Inter:pixelsize=21",
        "line-height=31.5",
        "inner-pad=12",
    ] {
        assert!(text.lines().any(|l| l == line), "{line} is not in {text}");
    }
}

/// The launcher stayed over the settings and the chat that opened after
/// it (round 2 of the simulated users, 12-25). The menus of another
/// session and other programs stay.
#[test]
fn the_menus_of_this_session_close_and_no_other_program() {
    let dir = chora_scene::testing::TempDir::new("chora-menu");
    let sleeper = ["/usr/bin/sleep", "/bin/sleep"];
    let sleeper = sleeper.iter().find(|p| Path::new(p).exists()).unwrap();
    let start = |program: &str, session: &str| {
        let at = dir.join(program);
        if !at.exists() {
            std::os::unix::fs::symlink(sleeper, &at).unwrap();
        }
        let child = (std::process::Command::new(at).arg("60"))
            .env("CHORA_SOCKET", session)
            .spawn()
            .unwrap();
        let comm = format!("/proc/{}/comm", child.id());
        while std::fs::read_to_string(&comm).unwrap().trim() != program {
            std::thread::yield_now();
        }
        child
    };
    let here = dir.join("here").to_string_lossy().into_owned();
    let session = [("CHORA_SOCKET", here.clone())];
    let mut menu = start(MENU, &here);
    let mut others = [start(MENU, "elsewhere"), start("editor", &here)];
    assert!(dismiss_in(&session, |_| true), "one showed");
    assert!(!menu.wait().unwrap().success(), "and it was closed");
    assert!(!dismiss_in(&session, |_| true), "none shows");
    for other in &mut others {
        assert_eq!(other.try_wait().unwrap(), None, "this one stays");
        other.kill().unwrap();
        other.wait().unwrap();
    }
}

/// A second press on Apps closes the list. Over the power menu the
/// first press opens it.
#[test]
fn a_menu_that_counts_not_closes_and_is_not_told() {
    assert!(is_the_list(b"fuzzel\0--config\0/x.ini\0--dmenu\0"));
    assert!(!is_the_list(b"fuzzel\0--dmenu\0--prompt\0Power  \0"));
}

/// A box with a place for its words stands so far left of it as its
/// hairline and its pad are wide.
#[test]
fn the_words_of_the_box_stand_where_the_look_says() {
    assert!(!STYLE.config("a test").contains("anchor"), "in the middle");
    let placed = Style {
        words_at: Some(160.0),
        ..STYLE
    };
    let text = placed.config("a test");
    assert!(text.contains("\nanchor=left\nx-margin=139\n"), "{text}");
}

/// The launcher and the power script get the fuzzel of the look,
/// another command stays as it is, and without a config the launcher
/// is the plain Apps list.
#[test]
fn the_commands_get_the_config_of_the_menus() {
    let file = Path::new("/run/look/fuzzel.ini");
    let line = |file, command| themed("chora-look", file, "foot -o a=b", command);
    let list = "chora-look --launch fuzzel --terminal 'foot -o a=b'";
    assert_eq!(
        line(Some(file), "fuzzel"),
        format!("{list} --config /run/look/fuzzel.ini")
    );
    assert_eq!(
        line(Some(file), "sh '/s/power.sh'"),
        "CHORA_MENU='chora-look --launch fuzzel --config /run/look/fuzzel.ini' sh '/s/power.sh'"
    );
    assert_eq!(line(Some(file), "foot"), "foot");
    assert_eq!(line(None, "fuzzel"), list);
    assert_eq!(
        line(None, "sh '/s/power.sh'"),
        "CHORA_MENU='chora-look --launch fuzzel' sh '/s/power.sh'"
    );
}

/// A door that was pressed goes with both menus and no other command.
#[test]
fn a_menu_hears_of_its_door() {
    let told = |command: &str, door| from_door(command.to_owned(), door);
    let list = "chora-look --launch fuzzel";
    let power = "CHORA_MENU='chora-look --launch fuzzel' sh '/s/power.sh'";
    for command in [list, power] {
        let with = format!("CHORA_MENU_DOOR=1812,1132 {command}");
        assert_eq!(told(command, Some([1812.4, 1131.6])), with);
        assert_eq!(told(command, None), command, "opened by a key");
    }
    assert_eq!(told("foot", Some([1.0, 2.0])), "foot");
    assert_eq!(door_of("1812,1132"), Some([1812.0, 1132.0]));
    assert_eq!(door_of("here"), None);
}

/// The power script asks through the look with `--dmenu`, a prompt and
/// the lines: fuzzel gets every word, and the Apps list is no such menu.
#[test]
fn a_menu_of_a_script_gets_its_words() {
    let words = |line: &str| line.split(' ').map(str::to_owned).collect::<Vec<_>>();
    let menu = of_a_script(&words(
        "fuzzel --config /x.ini --dmenu --prompt Power --lines 4",
    ));
    let menu = menu.expect("a menu");
    let args: Vec<_> = menu.get_args().map(|arg| arg.to_string_lossy()).collect();
    assert_eq!(menu.get_program(), "fuzzel");
    assert_eq!(
        args.join(" "),
        "--config /x.ini --dmenu --prompt Power --lines 4"
    );
    assert!(of_a_script(&words("fuzzel --config /x.ini")).is_none());
    assert!(of_a_script(&words("rm --dmenu")).is_none());
}

/// `--launch` shows the Apps list and nothing else, with the terminal
/// that the look names.
#[test]
fn only_fuzzel_with_one_config_is_the_list() {
    let list = |words: &[&str]| {
        let words: Vec<String> = words.iter().map(|word| (*word).to_owned()).collect();
        the_list(&words).map(|(line, terminal)| (line.join(" "), terminal))
    };
    let plain = |line: &str| Some((line.to_owned(), None));
    assert_eq!(list(&["fuzzel"]), plain("fuzzel"));
    let config = "fuzzel --config /x.ini";
    assert_eq!(list(&["fuzzel", "--config", "/x.ini"]), plain(config));
    assert_eq!(
        list(&["fuzzel", "--terminal", "foot -o a=b", "--config", "/x.ini"]),
        Some((config.to_owned(), Some("foot -o a=b".to_owned())))
    );
    for other in [
        &[][..],
        &["foot"],
        &["fuzzel", "--dmenu"],
        &["foot", "--config", "/x"],
    ] {
        assert_eq!(list(other), None, "{other:?}");
    }
}
