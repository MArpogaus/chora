//! The colours of the terminal: a config file of foot that holds both
//! schemes, and the signal that makes the open terminals take the other.

use std::path::Path;

use crate::{
    config::Palette,
    theme::{Colors, Scheme, bare, signal},
};

/// What a scheme is for foot: the section of its colours, its name in
/// `initial-color-theme`, and the signal that switches to it, by its name
/// and its number.
struct Side {
    section: &'static str,
    initial: &'static str,
    signal: &'static str,
    number: u32,
}

fn side(scheme: Scheme) -> Side {
    match scheme {
        Scheme::Ink => Side {
            section: "colors-dark",
            initial: "dark",
            signal: "USR1",
            number: 10,
        },
        Scheme::Paper => Side {
            section: "colors-light",
            initial: "light",
            signal: "USR2",
            number: 12,
        },
    }
}

/// The config of foot: both schemes, of which a new terminal takes `now`.
pub fn ini(palette: &Palette, now: Scheme) -> String {
    let mut text = format!(
        "# The terminal of the tiling flavor: JetBrains Mono, padding inside\n\
         # the rounded corners and the palette. Written by chora-tiling\n\
         # --apply-theme from the palette of chora-tiling.yaml. It has both\n\
         # schemes, so that an open terminal can take the other one.\n\
         [main]\n\
         font=JetBrains Mono:size=10.5\n\
         initial-color-theme={}\n\
         pad=16x16\n",
        side(now).initial
    );
    for scheme in [Scheme::Ink, Scheme::Paper] {
        text.push_str(&section(side(scheme).section, &palette.over(scheme)));
    }
    text
}

fn section(name: &str, c: &Colors) -> String {
    let b = bare;
    format!(
        "\n\
         [{name}]\n\
         cursor={bg} {accent}\n\
         background={bg}\n\
         foreground={text}\n\
         selection-foreground={text}\n\
         selection-background={selection}\n\
         regular0={surface_2}\n\
         regular1={urgent}\n\
         regular2={green}\n\
         regular3={yellow}\n\
         regular4={blue}\n\
         regular5={accent}\n\
         regular6={accent_2}\n\
         regular7={text}\n\
         bright0={muted}\n\
         bright1={urgent}\n\
         bright2={green}\n\
         bright3={yellow}\n\
         bright4={blue}\n\
         bright5={accent}\n\
         bright6={accent_2}\n\
         bright7={text}\n",
        bg = b(&c.terminal),
        text = b(&c.text),
        accent = b(&c.accent),
        accent_2 = b(&c.accent_2),
        selection = b(&c.line),
        surface_2 = b(&c.surface_2),
        urgent = b(&c.urgent),
        green = b(&c.green),
        yellow = b(&c.yellow),
        blue = b(&c.blue),
        muted = b(&c.muted),
    )
}

/// Makes the open terminals that started with the config `file` take a
/// scheme. The signal ends a program that does not handle it, an older foot
/// or a shell that foot is about to start, so only a process that handles
/// it gets one.
pub fn switch(file: &Path, scheme: Scheme) {
    let Side {
        signal: name,
        number,
        ..
    } = side(scheme);
    let Ok(processes) = std::fs::read_dir("/proc") else {
        return;
    };
    for process in processes.filter_map(Result::ok) {
        let Some(pid) = (process.file_name().to_str()).and_then(|n| n.parse().ok()) else {
            continue;
        };
        let line = std::fs::read(process.path().join("cmdline")).unwrap_or_default();
        if !is_terminal(&line, file) {
            continue;
        }
        let status = std::fs::read_to_string(process.path().join("status")).unwrap_or_default();
        if handles(&status, number) {
            signal(pid, name);
        }
    }
}

/// Whether a command line (`/proc/PID/cmdline`) is foot with the config
/// `file`.
fn is_terminal(cmdline: &[u8], file: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let mut words = cmdline.split(|&b| b == 0);
    let foot = (words.next()).is_some_and(|w| w.rsplit(|&b| b == b'/').next() == Some(b"foot"));
    foot && words.any(|w| w == file.as_os_str().as_bytes())
}

/// Whether a process has a handler for a signal, from its
/// `/proc/PID/status`: `SigCgt` has a bit for each, the lowest for signal 1.
fn handles(status: &str, signal: u32) -> bool {
    (status.lines())
        .find_map(|l| l.strip_prefix("SigCgt:"))
        .and_then(|mask| u64::from_str_radix(mask.trim(), 16).ok())
        .is_some_and(|mask| mask >> (signal - 1) & 1 == 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_has_both_schemes_and_names_the_one_of_now() {
        for (now, word) in [(Scheme::Ink, "dark"), (Scheme::Paper, "light")] {
            let text = ini(&Palette::default(), now);
            assert!(text.contains(&format!("\ninitial-color-theme={word}\n")));
            let (dark, light) = (text.split_once("[colors-dark]").unwrap().1)
                .split_once("[colors-light]")
                .unwrap();
            assert!(dark.contains("\nbackground=161922\n"), "{dark}");
            assert!(light.contains("\nbackground=ffffff\n"), "{light}");
        }
    }

    #[test]
    fn a_terminal_is_foot_with_the_file_of_the_theme() {
        let file = Path::new("/run/theme/foot.ini");
        let line = |s: &str| s.replace('|', "\0").into_bytes();
        assert!(is_terminal(&line("foot|-c|/run/theme/foot.ini|-f"), file));
        assert!(is_terminal(
            &line("/usr/bin/foot|-c|/run/theme/foot.ini"),
            file
        ));
        assert!(!is_terminal(&line("foot|-c|/home/u/foot.ini"), file));
        assert!(!is_terminal(&line("foot"), file));
        assert!(!is_terminal(&line("vim|/run/theme/foot.ini"), file));
    }

    /// The masks are those of foot 1.27 and of the process that it forks for
    /// the shell, which has the same command line.
    #[test]
    fn only_a_process_with_a_handler_takes_the_signal() {
        let status = |mask: &str| format!("Name:\tfoot\nSigCgt:\t{mask}\nCapInh:\t0\n");
        for number in [side(Scheme::Ink).number, side(Scheme::Paper).number] {
            assert!(handles(&status("0000000100014a02"), number));
            assert!(!handles(&status("0000000000010000"), number));
            assert!(!handles("", number));
        }
    }
}
