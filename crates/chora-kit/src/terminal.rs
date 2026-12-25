//! The terminal programs that chora knows: which of them are installed,
//! and how each takes the command that it shall run. The person picks one
//! in the shared settings (`programs.terminal`), and
//! [`Programs::terminal`](crate::system::Programs::terminal) puts it in the
//! place of the terminal of a look.

/// A terminal program.
#[derive(Debug, PartialEq, Eq)]
pub struct Terminal {
    /// The program, as it is on `$PATH` and in the settings.
    pub program: &'static str,
    /// The name that a person knows.
    pub name: &'static str,
    /// The word before the command that it runs.
    run: &'static str,
}

const fn known(program: &'static str, name: &'static str, run: &'static str) -> Terminal {
    Terminal { program, name, run }
}

/// The terminals, in the order in which the settings list them.
pub static KNOWN: [Terminal; 11] = [
    known("foot", "Foot", "-e"),
    known("kitty", "Kitty", "-e"),
    known("alacritty", "Alacritty", "-e"),
    known("ghostty", "Ghostty", "-e"),
    known("wezterm", "WezTerm", "-e"),
    known("konsole", "Konsole", "-e"),
    known("ptyxis", "Ptyxis", "--"),
    known("gnome-terminal", "GNOME Terminal", "--"),
    known("kgx", "GNOME Console", "--"),
    known("xfce4-terminal", "Xfce Terminal", "-x"),
    known("xterm", "XTerm", "-e"),
];

/// The program of a command line: its first word without its folder.
#[must_use]
pub fn program(command: &str) -> &str {
    let word = command.split_whitespace().next().unwrap_or_default();
    word.rsplit('/').next().unwrap_or(word)
}

/// The known terminal that a command line starts.
#[must_use]
pub fn of(command: &str) -> Option<&'static Terminal> {
    let program = program(command);
    KNOWN.iter().find(|known| known.program == program)
}

/// The terminals that are installed.
#[must_use]
pub fn installed(on_path: impl Fn(&str) -> bool) -> Vec<&'static Terminal> {
    (KNOWN.iter())
        .filter(|known| on_path(known.program))
        .collect()
}

/// The command line that runs `exec` in the terminal of the command line
/// `terminal`.
#[must_use]
pub fn running(terminal: &str, exec: &str) -> String {
    format!("{terminal} {} {exec}", run_word(terminal))
}

/// The word that the terminal of a command line has before the command
/// that it runs: `-e` for one that chora does not know.
#[must_use]
pub fn run_word(terminal: &str) -> &'static str {
    of(terminal).map_or("-e", |known| known.run)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_terminal_gets_its_command_in_its_own_way() {
        for (terminal, line) in [
            ("foot -o pad=12x12", "foot -o pad=12x12 -e htop -d 5"),
            ("/usr/bin/ptyxis", "/usr/bin/ptyxis -- htop -d 5"),
            ("xfce4-terminal", "xfce4-terminal -x htop -d 5"),
            (
                "chora-tiling --launch foot",
                "chora-tiling --launch foot -e htop -d 5",
            ),
        ] {
            assert_eq!(running(terminal, "htop -d 5"), line);
        }
    }

    #[test]
    fn the_installed_terminals_keep_the_order_of_the_list() {
        let names = |found: Vec<&Terminal>| found.iter().map(|t| t.name).collect::<Vec<_>>();
        let found = installed(|program| ["xterm", "foot", "st"].contains(&program));
        assert_eq!(names(found), ["Foot", "XTerm"]);
        assert_eq!(names(installed(|_| false)), [""; 0]);
    }

    #[test]
    fn a_command_line_names_its_terminal() {
        assert_eq!(of("/opt/bin/kitty --hold").unwrap().name, "Kitty");
        assert_eq!(of("st -f mono"), None);
        assert_eq!(of(""), None);
    }
}
