//! The terminal programs that chora knows: which of them are installed,
//! and how each takes the command that it shall run. The person picks one
//! in the shared settings (`programs.terminal`), and
//! [`Programs::terminal`](crate::system::Programs::terminal) puts it in the
//! place of the terminal of a look. The letters of foot follow the text
//! size of the person ([`sized`]); another terminal has its own.

use std::path::PathBuf;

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

/// The font of foot without one in its configuration.
const FOOT_FONT: &str = "monospace";
/// The size of a font of foot that names none, in points.
const FOOT_SIZE: f64 = 8.0;

/// The command line of a terminal with its letters at `percent` of their
/// size, if it is foot: the fonts and the height of a line that it names,
/// or else the font of the configuration of foot. At 100 percent, and for
/// another terminal, the line stays as it is.
#[must_use]
pub fn sized(command: &str, percent: u16) -> String {
    if percent == 100 || program(command) != "foot" {
        return command.to_owned();
    }
    let run = format!(" {} ", run_word(command));
    let (options, rest) = command.split_at(command.find(&run).unwrap_or(command.len()));
    let line = scaled_after(options, "line-height=", percent);
    if options.contains("font=") || options.contains(" -f") {
        return scaled_fonts(&line, percent) + rest;
    }
    let config = named_config(options).map_or_else(foot_configs, |file| vec![file]);
    let config = config.iter().find_map(|f| std::fs::read_to_string(f).ok());
    let config = config.as_deref().unwrap_or_default();
    let mut own = vec![font_option(config, percent)];
    if let Some(height) =
        in_main(config, "line-height").filter(|_| !options.contains("line-height="))
    {
        let height = format!("line-height={height}");
        own.push(scaled_after(&height, "line-height=", percent));
    }
    let own = own
        .iter()
        .map(|o| format!(" -o {}", crate::shared::quote(o)));
    let (foot, others) = line.split_at(line.find(char::is_whitespace).unwrap_or(line.len()));
    format!("{foot}{}{others}{rest}", own.collect::<String>())
}

/// The configuration file that the options of foot name.
fn named_config(options: &str) -> Option<PathBuf> {
    let mut words = options.split_whitespace();
    while let Some(word) = words.next() {
        let file = match word {
            "-c" | "--config" => words.next(),
            word => word.strip_prefix("--config="),
        };
        if let Some(file) = file {
            return Some(file.trim_matches(['\'', '"']).into());
        }
    }
    None
}

/// The last value of a key in the main section of a configuration of foot.
fn in_main<'a>(config: &'a str, key: &str) -> Option<&'a str> {
    let mut main = true;
    let mut found = None;
    for line in config.lines().map(str::trim) {
        if line.starts_with('[') {
            main = line == "[main]";
        } else if let Some((name, value)) = line.split_once('=')
            && main
            && name.trim() == key
        {
            found = Some(value.trim());
        }
    }
    found.filter(|value| !value.is_empty())
}

/// The option of foot that gives the letters `percent` of the size that the
/// text of its configuration file `config` gives them.
#[must_use]
pub fn font_option(config: &str, percent: u16) -> String {
    let fonts = in_main(config, "font").unwrap_or(FOOT_FONT);
    let fonts = fonts.split(',').map(|font| {
        if font.contains("size=") {
            font.to_owned()
        } else {
            format!("{font}:size={FOOT_SIZE}")
        }
    });
    let fonts = fonts.collect::<Vec<_>>().join(",");
    scaled_fonts(&format!("font={fonts}"), percent)
}

/// Where foot looks for its configuration, first the one that wins.
fn foot_configs() -> Vec<PathBuf> {
    let system = std::env::var("XDG_CONFIG_DIRS").unwrap_or_default();
    let system = if system.is_empty() {
        "/etc/xdg"
    } else {
        &system
    };
    (chora_scene::paths::config_home().into_iter())
        .chain(system.split(':').map(PathBuf::from))
        .map(|dir| dir.join("foot/foot.ini"))
        .collect()
}

/// A text with each size of a font in it at `percent`, `size=` in points
/// and `pixelsize=` in pixels.
fn scaled_fonts(text: &str, percent: u16) -> String {
    scaled_after(text, "size=", percent)
}

/// A text with each number that follows `key` at `percent`.
fn scaled_after(text: &str, key: &str, percent: u16) -> String {
    let mut parts = text.split(key);
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let digits = |c: char| !c.is_ascii_digit() && c != '.';
        let (number, rest) = part.split_at(part.find(digits).unwrap_or(part.len()));
        out.push_str(key);
        match number.parse::<f64>() {
            Ok(size) => out.push_str(&(size * f64::from(percent) / 100.0).to_string()),
            Err(_) => out.push_str(number),
        }
        out.push_str(rest);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_letters_of_foot_grow_where_its_line_names_them() {
        for (line, large) in [
            (
                "foot -o 'font=DejaVu Sans Mono:pixelsize=15' -o line-height=28px",
                "foot -o 'font=DejaVu Sans Mono:pixelsize=22.5' -o line-height=42px",
            ),
            (
                "/usr/bin/foot -o font=A:size=10,B:size=8 -e top font=C:size=2",
                "/usr/bin/foot -o font=A:size=15,B:size=12 -e top font=C:size=2",
            ),
            ("kitty -o font_size=9", "kitty -o font_size=9"),
        ] {
            assert_eq!(sized(line, 100), line);
            assert_eq!(sized(line, 150), large);
        }
    }

    #[test]
    fn a_bare_foot_gets_the_option_before_its_own() {
        assert_eq!(sized("foot -o pad=1x1", 100), "foot -o pad=1x1");
        let line = sized("foot -o pad=1x1 -e top", 125);
        assert!(line.starts_with("foot -o 'font="), "{line}");
        assert!(line.ends_with("' -o pad=1x1 -e top"), "{line}");
    }

    /// The font of another configuration won over that of the file which
    /// the line names, and the rows kept their height.
    #[test]
    fn the_file_and_the_font_that_the_line_names_count() {
        let dir = chora_scene::testing::TempDir::new("chora-foot");
        let file = dir.join("foot.ini");
        std::fs::write(&file, "font=Hack:size=12\nline-height=20\n").unwrap();
        for name in ["-c ", "--config="] {
            let line = format!("foot {name}{} -e top", file.display());
            let (_, options) = line.split_once(' ').unwrap();
            assert_eq!(
                sized(&line, 125),
                format!("foot -o 'font=Hack:size=15' -o 'line-height=25' {options}")
            );
        }
        assert_eq!(sized("foot -f Hack:size=12", 150), "foot -f Hack:size=18");
    }

    #[test]
    fn the_font_is_that_of_the_configuration_of_foot() {
        for (config, option) in [
            ("", "font=monospace:size=12"),
            (
                "# font=X:size=2\n[main]\nfont=Hack:size=10\n",
                "font=Hack:size=15",
            ),
            (
                "font = Hack:pixelsize=20, Emoji\n",
                "font=Hack:pixelsize=30, Emoji:size=12",
            ),
            ("[tweak]\nfont=X:size=2\n", "font=monospace:size=12"),
        ] {
            assert_eq!(font_option(config, 150), option, "{config}");
        }
    }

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
