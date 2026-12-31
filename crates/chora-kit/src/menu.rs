//! The launcher and the power menu in the style of a look: fuzzel with a
//! config file that the look writes from its colors. The launcher is
//! `PROGRAM --launch fuzzel --config FILE --terminal COMMAND`, the Apps
//! list of [`crate::launcher`]; the power menu is `power.sh` with `CHORA_MENU` set
//! to the same fuzzel. The type, the row and the hairline are one for
//! every look; the colors, the radius and the pads are of the look.

use std::{
    path::{Path, PathBuf},
    process::ExitCode,
};

use crate::words::{Language, Word};

/// The name of the config file in the runtime directory of a look.
const FILE: &str = "fuzzel.ini";

/// The pixels between the hairline of the box and the words of a row.
const PAD: u32 = 20;

/// The style of the menus of a look; a color is RGBA, each from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    /// The box.
    pub background: [f64; 4],
    /// The rows and the typed text.
    pub text: [f64; 4],
    /// The prompt, the placeholder and the counter.
    pub muted: [f64; 4],
    /// What the typed text matches.
    pub accent: [f64; 4],
    /// Behind the chosen row, and the text on it.
    pub selection: [[f64; 4]; 2],
    /// The hairline around the box.
    pub border: [f64; 4],
    /// The radius of the box.
    pub radius: u32,
    /// Where the words of the rows begin, in pixels from the left edge of
    /// the screen; the box stands in the middle of the screen without it.
    pub words_at: Option<f64>,
    /// The text size in percent, which the rows and the pads take too.
    pub percent: u16,
}

/// The byte of a channel from 0 to 1, rounded.
fn byte(channel: f64) -> u8 {
    (0..=255u8)
        .find(|v| f64::from(*v) + 0.5 > channel * 255.0)
        .unwrap_or(255)
}

/// A color as the `RRGGBBAA` that fuzzel reads.
#[must_use]
pub fn hex(color: [f64; 4]) -> String {
    let [r, g, b, a] = color.map(byte);
    format!("{r:02x}{g:02x}{b:02x}{a:02x}")
}

impl Style {
    /// The config of fuzzel, under a comment that says who writes it. Its
    /// line height is in points: 21 are a row of 28 pixels. The width is in
    /// characters, so it grows with them.
    #[must_use]
    pub fn config(&self, writer: &str) -> String {
        let [background, text, muted, accent, border] = [
            self.background,
            self.text,
            self.muted,
            self.accent,
            self.border,
        ]
        .map(hex);
        let [selection, chosen] = self.selection.map(hex);
        let sized = |size: u32| f64::from(size) * f64::from(self.percent) / 100.0;
        let pad = |size: u32| sized(size).round();
        let place = self.words_at.map_or_else(String::new, |x| {
            let margin = (x - pad(PAD) - 1.0).max(0.0);
            format!("anchor=left\nx-margin={margin:.0}\n")
        });
        format!(
            "# {writer}\n\
             [main]\n\
             font=Inter:pixelsize={font}\n\
             prompt=\"{START}  \"\n\
             width=36\n\
             lines=9\n\
             horizontal-pad={}\n\
             vertical-pad={}\n\
             inner-pad={}\n\
             line-height={line}\n\
             icons-enabled=no\n\
             {place}\
             \n\
             [colors]\n\
             background={background}\n\
             text={text}\n\
             prompt={muted}\n\
             placeholder={muted}\n\
             input={text}\n\
             match={accent}\n\
             selection={selection}\n\
             selection-text={chosen}\n\
             selection-match={chosen}\n\
             counter={muted}\n\
             border={border}\n\
             \n\
             [border]\n\
             width=1\n\
             radius={}\n",
            pad(PAD),
            pad(16),
            pad(8),
            self.radius,
            font = sized(14),
            line = sized(21),
            START = Word::StartAProgram.text(Language::of_session()),
        )
    }

    /// Writes the config into the runtime directory of `program` and
    /// answers its path. None without a runtime directory, or with one
    /// whose path has a space, which no command line of a menu takes: the
    /// menus then stay plain fuzzel.
    #[must_use]
    pub fn write(&self, program: &str) -> Option<PathBuf> {
        let writer =
            format!("The launcher and the power menu, written by {program} from its theme.");
        crate::runtime_file(program, FILE, &self.config(&writer))
            .ok()
            .filter(|path| !path.to_string_lossy().contains(char::is_whitespace))
    }
}

/// A command in the style of the look `program` with its config `file`:
/// `fuzzel` alone is the Apps list with it, which starts the `terminal` of
/// the look, and the power script gets the same fuzzel as its menu. Another
/// command stays as it is.
#[must_use]
pub fn themed(program: &str, file: Option<&Path>, terminal: &str, command: &str) -> String {
    let file = file.map(Path::to_string_lossy);
    let list = || {
        let terminal = crate::shared::quote(terminal);
        format!("{program} --launch fuzzel --terminal {terminal}")
    };
    match (command.trim(), file) {
        ("fuzzel", Some(file)) => format!("{} --config {file}", list()),
        ("fuzzel", None) => list(),
        (other, Some(file)) if other.contains("power.sh") => {
            format!("CHORA_MENU='fuzzel --config {file}' {other}")
        }
        (other, _) => other.to_owned(),
    }
}

/// The start of a look with these menus: `--launch fuzzel [--terminal
/// COMMAND] [--config FILE]` shows the Apps list, the installed programs and those of the
/// shared entries, so that text that finds nothing shows the list again
/// under the row "Nothing found" and the launcher never closes without a
/// word (mc-44). `client` hears of a start from it
/// ([`crate::launcher::run`]). Any other command line starts the look.
#[allow(
    clippy::print_stderr,
    reason = "the usage line of a command is no log: the log starts in the runtime"
)]
pub fn or_launch(program: &str, client: Option<&str>, look: impl FnOnce() -> ExitCode) -> ExitCode {
    let mut words = std::env::args().skip(1);
    if words.next().as_deref() != Some("--launch") {
        return look();
    }
    let words: Vec<String> = words.collect();
    let Some((fuzzel, terminal)) = the_list(&words) else {
        eprintln!("usage: {program} --launch fuzzel [--terminal COMMAND] [--config FILE]");
        return ExitCode::from(2);
    };
    let terminal = terminal.unwrap_or_else(|| crate::system::load().terminal("foot"));
    crate::launcher::run(&crate::launcher::counting(fuzzel), &terminal, None, client);
    ExitCode::SUCCESS
}

/// The command line of fuzzel, alone or with one config file, and the
/// terminal of the look, if the words name one; none for other words.
fn the_list(words: &[String]) -> Option<(Vec<String>, Option<String>)> {
    let (fuzzel, rest) = words.split_first()?;
    let (terminal, rest) = match rest {
        [flag, terminal, rest @ ..] if flag == "--terminal" => (Some(terminal.clone()), rest),
        _ => (None, rest),
    };
    let config = match rest {
        [] => true,
        [flag, _] => flag == "--config",
        _ => false,
    };
    let line = std::iter::once(fuzzel).chain(rest).cloned().collect();
    (fuzzel == MENU && config).then_some((line, terminal))
}

/// The program that shows the menus.
const MENU: &str = "fuzzel";

/// How long a menu that was asked to close may take to go, in milliseconds.
const GOING: i64 = 500;

/// Closes the launcher and the power menu that show in this session, so
/// that what opens next is not behind them, and waits until they are gone:
/// a fuzzel holds the keyboard as long as it shows, and a second one does
/// not start. True when one showed.
#[must_use = "true says that a menu closed, for a key that toggles it"]
pub fn dismiss() -> bool {
    dismiss_in(&session(), |_| true)
}

/// [`dismiss`] for the key and the word that toggle the Apps list: true when
/// the list itself showed. The power menu goes, and the list takes its place.
#[must_use = "true says that the list closed and is not to open again"]
pub fn dismiss_for_the_list() -> bool {
    let is_list = |pid| {
        let line = std::fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
        is_the_list(&line)
    };
    dismiss_in(&session(), is_list)
}

/// Whether a command line of fuzzel, with a zero byte after each word, is
/// the Apps list: the others say in a prompt of their own what they ask.
fn is_the_list(line: &[u8]) -> bool {
    !line
        .split(|byte| *byte == 0)
        .any(|word| word == b"--prompt")
}

/// The variables that name this session, and their values.
fn session() -> [(&'static str, String); 2] {
    ["CHORA_SOCKET", "XDG_RUNTIME_DIR"].map(|name| (name, std::env::var(name).unwrap_or_default()))
}

/// Closes the menus whose environment has the values of `session`. True
/// when one that `counts` was among them.
fn dismiss_in(session: &[(&str, String)], counts: impl Fn(i32) -> bool) -> bool {
    let menus: Vec<i32> = (std::fs::read_dir("/proc").into_iter().flatten().flatten())
        .filter_map(|entry| entry.file_name().to_str()?.parse().ok())
        .filter(|pid| is_menu(*pid, session))
        .collect();
    let ended = menus.into_iter().map(|pid| (counts(pid), ends(pid)));
    ended.fold(false, |any, (counted, gone)| any || (counted && gone))
}

/// Whether a process is a menu of the session.
fn is_menu(pid: i32, session: &[(&str, String)]) -> bool {
    let read = |file: &str| std::fs::read(format!("/proc/{pid}/{file}")).unwrap_or_default();
    if read("comm").trim_ascii_end() != MENU.as_bytes() {
        return false;
    }
    let environ = read("environ");
    session.iter().all(|(name, value)| {
        let has = (environ.split(|byte| *byte == 0))
            .find_map(|var| var.strip_prefix(name.as_bytes())?.strip_prefix(b"="));
        has.unwrap_or_default() == value.as_bytes()
    })
}

/// Asks a process to end and waits for its end, held with a pidfd so that
/// the signal meets no other process.
fn ends(pid: i32) -> bool {
    use rustix::{
        event::{PollFd, PollFlags, Timespec, poll},
        process::{Pid, PidfdFlags, Signal, pidfd_open, pidfd_send_signal},
    };
    let Some(Ok(held)) = Pid::from_raw(pid).map(|pid| pidfd_open(pid, PidfdFlags::empty())) else {
        return false;
    };
    if pidfd_send_signal(&held, Signal::TERM).is_err() {
        return false;
    }
    let most = Timespec {
        tv_sec: 0,
        tv_nsec: GOING * 1_000_000,
    };
    let _ = poll(&mut [PollFd::new(&held, PollFlags::IN)], Some(&most));
    true
}

#[cfg(test)]
mod tests {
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
            "CHORA_MENU='fuzzel --config /run/look/fuzzel.ini' sh '/s/power.sh'"
        );
        assert_eq!(line(Some(file), "foot"), "foot");
        assert_eq!(line(None, "fuzzel"), list);
        assert_eq!(line(None, "sh '/s/power.sh'"), "sh '/s/power.sh'");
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
}
