//! The palette of the look: Ink (dark) and Paper (light), the choice
//! between them, and the files of the flavor that carry the same colours
//! (the panel, the launcher, the terminal and the lock screen).

use std::{fmt::Write as _, path::Path};

use crate::{config::Palette, terminal};

/// A colour scheme: the two palettes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scheme {
    Ink,
    Paper,
}

impl Scheme {
    /// The name that the files of the flavor use.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Scheme::Ink => "ink",
            Scheme::Paper => "paper",
        }
    }
}

/// The colours of a look, each `#rrggbb`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Colors {
    pub base: String,
    pub surface: String,
    pub surface_2: String,
    pub line: String,
    pub text: String,
    pub muted: String,
    pub accent: String,
    pub on_accent: String,
    pub accent_2: String,
    pub urgent: String,
    pub terminal: String,
    pub green: String,
    pub yellow: String,
    pub blue: String,
}

/// The names of the colours, in the order of [`Colors::values`].
pub const NAMES: [&str; 14] = [
    "base",
    "surface",
    "surface-2",
    "line",
    "text",
    "muted",
    "accent",
    "on-accent",
    "accent-2",
    "urgent",
    "terminal",
    "green",
    "yellow",
    "blue",
];

impl Colors {
    /// The palette of a scheme.
    #[must_use]
    pub fn of(scheme: Scheme) -> Self {
        let make = |v: [&str; 14]| {
            let [
                base,
                surface,
                surface_2,
                line,
                text,
                muted,
                accent,
                on_accent,
                accent_2,
                urgent,
                terminal,
                green,
                yellow,
                blue,
            ] = v.map(str::to_owned);
            Self {
                base,
                surface,
                surface_2,
                line,
                text,
                muted,
                accent,
                on_accent,
                accent_2,
                urgent,
                terminal,
                green,
                yellow,
                blue,
            }
        };
        match scheme {
            Scheme::Ink => make([
                "#11131a", "#1a1d27", "#242836", "#2e3344", "#e6e8ef", "#9aa1b4", "#a78bfa",
                "#11131a", "#5eead4", "#f87171", "#161922", "#86e0a0", "#f0cd6e", "#7aa2f7",
            ]),
            Scheme::Paper => make([
                "#e9ebf1", "#ffffff", "#f2f3f7", "#d5d8e1", "#1b1e27", "#5b6274", "#6d4aff",
                "#ffffff", "#0e9f8e", "#d33f3f", "#ffffff", "#1f7a43", "#8a5a00", "#2f5bd8",
            ]),
        }
    }

    /// The colours in the order of [`NAMES`].
    #[must_use]
    pub fn values(&self) -> [&str; 14] {
        [
            &self.base,
            &self.surface,
            &self.surface_2,
            &self.line,
            &self.text,
            &self.muted,
            &self.accent,
            &self.on_accent,
            &self.accent_2,
            &self.urgent,
            &self.terminal,
            &self.green,
            &self.yellow,
            &self.blue,
        ]
    }

    /// The colour with a name of [`NAMES`] for a setting.
    pub fn set(&mut self, name: &str, value: &str) {
        let slot = match name {
            "base" => &mut self.base,
            "surface" => &mut self.surface,
            "surface_2" => &mut self.surface_2,
            "line" => &mut self.line,
            "text" => &mut self.text,
            "muted" => &mut self.muted,
            "accent" => &mut self.accent,
            "on_accent" => &mut self.on_accent,
            "accent_2" => &mut self.accent_2,
            "urgent" => &mut self.urgent,
            "terminal" => &mut self.terminal,
            "green" => &mut self.green,
            "yellow" => &mut self.yellow,
            "blue" => &mut self.blue,
            _ => return,
        };
        value.clone_into(slot);
    }
}

/// A `#rrggbb` as channels from 0 to 1, or `None` for any other text.
#[must_use]
pub fn rgb(text: &str) -> Option<[f64; 3]> {
    let digits = text.strip_prefix('#').filter(|d| d.len() == 6)?;
    let value = u32::from_str_radix(digits, 16).ok()?;
    Some([16, 8, 0].map(|shift| f64::from((value >> shift) & 255) / 255.0))
}

/// The channels of a colour that was checked; black for a bad one.
#[must_use]
pub fn channels(text: &str) -> [f64; 3] {
    rgb(text).unwrap_or_default()
}

/// The colour scheme that the system asks for, from the answer of the
/// settings portal (`v u 1`: 1 dark, 2 light, 0 no preference).
#[must_use]
pub fn scheme_of_portal(answer: &str) -> Option<Scheme> {
    match answer.trim().rsplit(' ').next()? {
        "1" => Some(Scheme::Ink),
        "2" => Some(Scheme::Paper),
        _ => None,
    }
}

/// The colour scheme from the answer of `gsettings get
/// org.gnome.desktop.interface color-scheme`.
#[must_use]
pub fn scheme_of_gsettings(answer: &str) -> Option<Scheme> {
    match answer.trim().trim_matches('\'') {
        "prefer-dark" => Some(Scheme::Ink),
        "prefer-light" => Some(Scheme::Paper),
        _ => None,
    }
}

/// How long a question to the system may take.
const ASK_LIMIT: std::time::Duration = std::time::Duration::from_secs(2);

/// What a program prints, when it succeeds within `limit`; a program that
/// takes longer is killed.
#[must_use]
pub fn run_within(program: &str, args: &[&str], limit: std::time::Duration) -> Option<String> {
    use std::io::Read;
    let mut child = std::process::Command::new(program)
        .args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok()?;
    let end = std::time::Instant::now() + limit;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if std::time::Instant::now() < end => {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    };
    let mut text = String::new();
    child.stdout.take()?.read_to_string(&mut text).ok()?;
    status.success().then_some(text)
}

/// Whether a line of `gdbus monitor` tells of another colour scheme.
fn tells_of_scheme(line: &str) -> bool {
    line.contains("Settings.SettingChanged") && line.contains("'color-scheme'")
}

/// Sets `changed` whenever the settings portal tells of another colour
/// scheme, from `gdbus monitor` in a thread. The program ends with tiling.
/// Without it or without a session bus nothing sets the flag. When the bus
/// ends under it, it starts again, and the flag asks for what it missed.
pub fn watch(changed: &std::sync::Arc<std::sync::atomic::AtomicBool>) {
    let changed = std::sync::Arc::clone(changed);
    std::thread::spawn(move || {
        while listen(
            std::process::Command::new("setpriv")
                .args(["--pdeathsig", "TERM", "gdbus", "monitor", "--session"])
                .args(["--dest", "org.freedesktop.portal.Desktop"])
                .args(["--object-path", "/org/freedesktop/portal/desktop"]),
            &changed,
        ) {
            std::thread::sleep(std::time::Duration::from_secs(1));
            changed.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    });
}

/// Runs a monitor of the bus to its end, and sets `changed` at each line
/// that [`tells_of_scheme`]. Whether it ever watched: it says so first.
fn listen(monitor: &mut std::process::Command, changed: &std::sync::atomic::AtomicBool) -> bool {
    use std::io::BufRead;
    let child = monitor
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn();
    let Ok(mut child) = child else {
        return false;
    };
    let lines = child.stdout.take().map(std::io::BufReader::new);
    let mut heard = false;
    for line in lines
        .into_iter()
        .flat_map(BufRead::lines)
        .map_while(Result::ok)
    {
        heard = true;
        if tells_of_scheme(&line) {
            changed.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }
    let _ = child.wait();
    heard
}

/// The scheme of the look: dark mode of the settings of chora
/// (`appearance.dark`, [`chora_kit::settings::Common::system`]) when it is
/// set, else what the desktop asks for, else Ink.
#[must_use]
pub fn scheme(dark: Option<bool>, desktop: Option<Scheme>) -> Scheme {
    match dark {
        Some(true) => Scheme::Ink,
        Some(false) => Scheme::Paper,
        None => desktop.unwrap_or(Scheme::Ink),
    }
}

/// What the desktop asks for: the settings portal, else gsettings, each
/// within two seconds; `None` when none answers or the person has no
/// preference. It blocks, so the loop of the window manager runs it in a
/// thread of its own.
#[must_use]
pub fn desktop_scheme() -> Option<Scheme> {
    let portal = run_within(
        "busctl",
        &[
            "--user",
            "--timeout=2",
            "call",
            "org.freedesktop.portal.Desktop",
            "/org/freedesktop/portal/desktop",
            "org.freedesktop.portal.Settings",
            "ReadOne",
            "ss",
            "org.freedesktop.appearance",
            "color-scheme",
        ],
        ASK_LIMIT,
    )
    .and_then(|a| scheme_of_portal(&a));
    portal.or_else(|| {
        run_within(
            "gsettings",
            &["get", "org.gnome.desktop.interface", "color-scheme"],
            ASK_LIMIT,
        )
        .and_then(|a| scheme_of_gsettings(&a))
    })
}

pub(crate) fn bare(hex: &str) -> &str {
    hex.trim_start_matches('#')
}

/// The files of the flavor that carry the palette, by name: the colours
/// of the panel, the launcher, the terminal and the lock screen. The file
/// of the terminal has both schemes. The launcher has its text at `percent`.
#[must_use]
pub fn files(palette: &Palette, scheme: Scheme, percent: u16) -> Vec<(&'static str, String)> {
    let colors = &palette.over(scheme);
    let mut css = String::from(
        "/* The palette of the tiling flavor. One accent; accent-2 is only the far end\n \
         * of the focus gradient. Written by chora-tiling --apply-theme from the\n \
         * theme and the palette of chora-tiling.yaml; change them there. */\n",
    );
    for (name, value) in NAMES.iter().zip(colors.values()) {
        let _ = writeln!(css, "@define-color {name} {value};");
    }
    vec![
        ("colors.css", css),
        ("fuzzel.ini", fuzzel(colors, percent)),
        ("foot.ini", terminal::ini(palette, scheme)),
        ("swaylock.conf", swaylock(colors)),
        ("icons/apps.svg", icon(&colors.text, APPS, 16)),
        ("icons/apps@2.svg", icon(&colors.text, APPS, 32)),
        ("icons/keys.svg", icon(&colors.text, KEYS_ICON, 16)),
        ("icons/keys@2.svg", icon(&colors.text, KEYS_ICON, 32)),
        ("icons/settings.svg", icon(&colors.text, GEAR, 16)),
        ("icons/settings@2.svg", icon(&colors.text, GEAR, 32)),
        ("icons/power.svg", icon(&colors.text, POWER, 16)),
        ("icons/power@2.svg", icon(&colors.text, POWER, 32)),
    ]
}

/// The shapes of the icons of the panel on a 16 px grid: a 2 x 2 grid of
/// tiles, a keyboard, a gear and a power sign. The panel draws them as
/// backgrounds, so they carry their colour, which changes with the theme.
const APPS: &str = r#"<g fill="C"><rect x="1.5" y="1.5" width="5.5" height="5.5" rx="1.5"/><rect x="9" y="1.5" width="5.5" height="5.5" rx="1.5"/><rect x="1.5" y="9" width="5.5" height="5.5" rx="1.5"/><rect x="9" y="9" width="5.5" height="5.5" rx="1.5"/></g>"#;
const KEYS_ICON: &str = r#"<rect x="1" y="3.5" width="14" height="9" rx="2.5" fill="none" stroke="C" stroke-width="1.5"/><g fill="C"><rect x="3.5" y="6" width="1.5" height="1.5" rx=".4"/><rect x="7.25" y="6" width="1.5" height="1.5" rx=".4"/><rect x="11" y="6" width="1.5" height="1.5" rx=".4"/><rect x="4.5" y="9" width="7" height="1.5" rx=".5"/></g>"#;
const GEAR: &str = r#"<g fill="none" stroke="C"><circle cx="8" cy="8" r="3.7" stroke-width="2.6"/><path d="M8 1v2.6M8 12.4V15M1 8h2.6M12.4 8H15M3.05 3.05l1.84 1.84M11.11 11.11l1.84 1.84M3.05 12.95l1.84-1.84M11.11 4.89l1.84-1.84" stroke-width="2.4"/></g>"#;
const POWER: &str = r#"<path d="M4.6 4.2a5.5 5.5 0 1 0 6.8 0M8 1.5v6" fill="none" stroke="C" stroke-width="1.5" stroke-linecap="round"/>"#;

/// An icon drawn at `size` pixels of its 16 px grid: the panel takes the
/// 16 px file at scale 1 and the 32 px file at a higher scale
/// (`-gtk-scaled`), so that it is drawn at the scale of the output.
fn icon(color: &str, shapes: &str, size: u32) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{size}\" height=\"{size}\" viewBox=\"0 0 16 16\">{}</svg>\n",
        shapes.replace("\"C\"", &format!("\"{color}\""))
    )
}

fn fuzzel(c: &Colors, percent: u16) -> String {
    let opaque = |color: &str| {
        let [r, g, b] = channels(color);
        [r, g, b, 1.0]
    };
    let style = chora_kit::menu::Style {
        background: opaque(&c.surface),
        text: opaque(&c.text),
        muted: opaque(&c.muted),
        accent: opaque(&c.accent),
        selection: [opaque(&c.accent), opaque(&c.on_accent)],
        border: opaque(&c.line),
        radius: 12,
        words_at: None,
        percent,
    };
    style.config(
        "The launcher of the tiling flavor, themed and opaque. Written by\n\
         # chora-tiling --apply-theme from the palette of chora-tiling.yaml.",
    )
}

fn swaylock(c: &Colors) -> String {
    let b = bare;
    format!(
        "# The lock screen of the tiling flavor. Written by chora-tiling\n\
         # --apply-theme from the palette of chora-tiling.yaml.\n\
         color={base}\n\
         font=Inter\n\
         indicator-radius=72\n\
         indicator-thickness=6\n\
         inside-color={surface}\n\
         inside-clear-color={surface}\n\
         inside-ver-color={surface}\n\
         inside-wrong-color={surface}\n\
         ring-color={line}\n\
         ring-clear-color={accent_2}\n\
         ring-ver-color={accent}\n\
         ring-wrong-color={urgent}\n\
         key-hl-color={accent}\n\
         bs-hl-color={urgent}\n\
         line-color=00000000\n\
         separator-color=00000000\n\
         text-color={text}\n\
         text-clear-color={text}\n\
         text-ver-color={text}\n\
         text-wrong-color={urgent}\n",
        base = b(&c.base),
        surface = b(&c.surface),
        line = b(&c.line),
        accent = b(&c.accent),
        accent_2 = b(&c.accent_2),
        urgent = b(&c.urgent),
        text = b(&c.text),
    )
}

/// Writes a file with `text`, unless it has that already: the text goes to
/// a temporary file beside it, which replaces it in one step, so a reader
/// never sees half a file.
fn write_changed(path: &Path, text: &str) -> std::io::Result<()> {
    if std::fs::read_to_string(path).is_ok_and(|old| old == text) {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".tmp{}", std::process::id()));
    let temp = path.with_file_name(name);
    let written = std::fs::write(&temp, text).and_then(|()| std::fs::rename(&temp, path));
    if written.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    written
}

/// Writes the files of [`files`] and the name of the scheme into a
/// directory, which it creates; a file that has the text already stays
/// as it is.
///
/// # Errors
///
/// A file cannot be written.
pub fn apply(dir: &Path, palette: &Palette, scheme: Scheme, percent: u16) -> std::io::Result<()> {
    for (name, text) in files(palette, scheme, percent) {
        write_changed(&dir.join(name), &text)?;
    }
    write_changed(&dir.join("scheme"), &format!("{}\n", scheme.name()))
}

/// `chora-tiling` in the runtime directory of the user: the theme that
/// [`apply`] writes and the pids of the panel; a private directory, so
/// that `runtime_file` of the same name finds it as it needs it.
#[must_use]
pub fn runtime_dir() -> Option<std::path::PathBuf> {
    chora_scene::paths::runtime_subdir("chora-tiling").ok()
}

/// The directory that [`apply`] writes by default: `chora-tiling/theme`
/// in the runtime directory of the user, written again at each start.
#[must_use]
pub fn default_dir() -> Option<std::path::PathBuf> {
    runtime_dir().map(|d| d.join("theme"))
}

/// Whether a command line (`/proc/PID/cmdline`) is the program `word`, by
/// the exact name of its first word, or the script `word` that a shell
/// runs, by the exact name of its second.
fn runs(cmdline: &[u8], word: &str) -> bool {
    let mut words = cmdline
        .split(|&b| b == 0)
        .map(|w| String::from_utf8_lossy(w).into_owned());
    let name = |w: &str| w.rsplit('/').next().unwrap_or_default().to_owned();
    let Some(first) = words.next().map(|w| name(&w)) else {
        return false;
    };
    if first == word {
        return true;
    }
    matches!(first.as_str(), "sh" | "bash" | "dash")
        && words.next().is_some_and(|w| name(&w) == word)
}

/// The pid that a companion of the flavor left in `NAME.pid` of the
/// runtime directory, when that process still runs and is the program
/// or script `word`, so that the pid of another program is never taken.
#[must_use]
pub fn companion(name: &str, word: &str) -> Option<u32> {
    let file = runtime_dir()?.join(format!("{name}.pid"));
    let pid: u32 = std::fs::read_to_string(file).ok()?.trim().parse().ok()?;
    let line = std::fs::read(format!("/proc/{pid}/cmdline")).ok()?;
    runs(&line, word).then_some(pid)
}

/// How long ago a companion of [`companion`] wrote its pid, which it does
/// when it starts.
#[must_use]
pub fn companion_age(name: &str, word: &str) -> Option<std::time::Duration> {
    companion(name, word)?;
    let file = runtime_dir()?.join(format!("{name}.pid"));
    file.metadata().ok()?.modified().ok()?.elapsed().ok()
}

/// The panel and the wallpaper of the flavor as scripts: the file of the
/// pid, the script in the flavor directory, and whether it takes the folder
/// of the script as its argument (waybar.sh takes its folder).
const COMPANIONS: [(&str, &str, bool); 2] = [
    ("panel", "waybar/waybar.sh", true),
    ("wallpaper", "wallpaper.sh", false),
];

/// Starts the panel and the wallpaper of the flavor, each when its pid
/// file names no running one, so that a session whose units, gate or
/// earlier tiling started them gets no second panel. A panel in a session
/// with no D-Bus session bus, which waybar needs, runs in
/// `dbus-run-session`; a login session has a bus and needs no wrapper.
/// Without a runtime directory, which the scripts need for their pid
/// files, or without the script in a flavor directory, it writes a line to
/// stderr and starts nothing, as without `wanted`. A copy of the flavor
/// starts only its own ([`companion_dirs`]).
pub fn start_companions(wanted: bool) {
    use std::os::unix::process::CommandExt;
    if !wanted {
        return;
    }
    if runtime_dir().is_none() {
        crate::log::log_warn!(
            "chora-tiling: the companions need the runtime directory; no panel, no wallpaper"
        );
        return;
    }
    let dirs = companion_dirs(flavor_dirs());
    for (name, script, folder) in COMPANIONS {
        let word = script.rsplit('/').next().unwrap_or(script);
        if companion(name, word).is_some() {
            continue;
        }
        let Some(file) = dirs.iter().map(|d| d.join(script)).find(|f| f.is_file()) else {
            crate::log::log_warn!("chora-tiling: companions: no {script} in {dirs:?}");
            continue;
        };
        let bus =
            folder && std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_none_or(|v| v.is_empty());
        let mut command = std::process::Command::new(if bus { "dbus-run-session" } else { "sh" });
        if bus {
            command.args(["--", "sh"]);
        }
        command.arg(&file);
        if folder {
            command.args(file.parent());
        }
        command.stdin(std::process::Stdio::null()).process_group(0);
        match command.spawn() {
            Ok(mut child) => {
                std::thread::spawn(move || child.wait());
            }
            Err(err) => crate::log::log_warn!("chora-tiling: companions: {script}: {err}"),
        }
    }
}

/// The directories of the companions: the first alone when it is a copy of
/// the flavor, with the unit of chora-tiling, and not the package. The units of a copy of the flavor from an older version
/// start its bar and its wallpaper with no script, so the scripts of the
/// package would start a second one of each.
fn companion_dirs(mut dirs: Vec<std::path::PathBuf>) -> Vec<std::path::PathBuf> {
    let package = std::path::Path::new(INSTALLED);
    if dirs[0] != package && dirs[0].join("chora-tiling.service").is_file() {
        dirs.truncate(1);
    }
    dirs
}

/// Sends a signal, by the name that `kill -s` takes, to a process.
pub fn signal(pid: u32, name: &str) {
    let _ = std::process::Command::new("kill")
        .args(["-s", name, &pid.to_string()])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

/// The directories that hold the config of a program, first the one
/// that wins: the copy of the user in `chora/tiling` of the config
/// directory, the files that [`apply`] wrote, the flavor, and the folder
/// that all looks share (`power.sh`, `screenshot.sh`).
#[must_use]
pub fn config_dirs() -> Vec<std::path::PathBuf> {
    let mut dirs = Vec::new();
    dirs.extend(chora_scene::paths::config_home().map(|c| c.join("chora").join("tiling")));
    dirs.extend(default_dir());
    dirs.extend(flavor_dirs());
    dirs.extend(chora_kit::shared::dirs());
    dirs
}

/// Where the files of the flavor are, first the one that wins:
/// `CHORA_FLAVOR_DIR`, the installed path, and the checkout that the
/// running binary comes from (`target/debug/chora-tiling` of a build in
/// a repository), so a session without the variable finds them too.
#[must_use]
pub fn flavor_dirs() -> Vec<std::path::PathBuf> {
    let mut dirs = Vec::new();
    dirs.extend(
        std::env::var_os("CHORA_FLAVOR_DIR")
            .filter(|v| !v.is_empty())
            .map(std::path::PathBuf::from),
    );
    dirs.push(INSTALLED.into());
    let exe = std::env::current_exe().ok();
    dirs.extend(
        exe.iter()
            .flat_map(|e| e.ancestors().skip(1))
            .map(|a| a.join("flavors").join("tiling"))
            .find(|d| d.is_dir()),
    );
    dirs
}

/// The directory of the flavor in an installed system.
pub const INSTALLED: &str = "/usr/share/chora/flavors/tiling";

/// The script that a program of the flavor runs, `sh power.sh` for
/// `power`, `sh screenshot.sh` for `screenshot` and `sh look.sh` for `look`, or the name of the
/// script that no directory has.
fn script_line(program: &str, dirs: &[std::path::PathBuf]) -> Result<Vec<String>, LaunchError> {
    let name = format!("{program}.sh");
    dirs.iter()
        .map(|d| d.join(&name))
        .find(|f| f.is_file())
        .map(|f| vec!["sh".to_owned(), f.to_string_lossy().into_owned()])
        .ok_or_else(|| LaunchError::Missing {
            program: program.to_owned(),
            name,
            searched: dirs.to_vec(),
        })
}

/// Why a program of the flavor does not start.
#[derive(Debug, PartialEq, Eq)]
pub enum LaunchError {
    /// The script of the program is in none of the directories.
    Missing {
        program: String,
        name: String,
        searched: Vec<std::path::PathBuf>,
    },
}

impl std::fmt::Display for LaunchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self::Missing { name, searched, .. } = self;
        let list: Vec<_> = searched.iter().map(|d| d.display().to_string()).collect();
        write!(f, "{name} is in none of {}", list.join(", "))
    }
}

impl LaunchError {
    /// The title and the text of the notice for a person.
    #[must_use]
    pub fn notice(&self) -> (&'static str, &'static str) {
        self.notice_in(chora_kit::words::Language::of_session())
    }

    fn notice_in(&self, language: chora_kit::words::Language) -> (&'static str, &'static str) {
        let german = language == chora_kit::words::Language::De;
        let Self::Missing { program, .. } = self;
        match (program.as_str(), german) {
            ("power", false) => (
                "Power menu not installed",
                "The file power.sh of the shared folder was not found.",
            ),
            ("power", true) => (
                "Ausschaltmenü nicht installiert",
                "Die Datei power.sh des gemeinsamen Ordners fehlt.",
            ),
            ("look", false) => (
                "Theme switch not installed",
                "The file look.sh of the tiling flavor was not found.",
            ),
            ("look", true) => (
                "Design-Umschalter nicht installiert",
                "Die Datei look.sh des Tiling-Flavors fehlt.",
            ),
            ("settings", false) => (
                "Settings door not installed",
                "The file settings.sh of the tiling flavor was not found.",
            ),
            ("settings", true) => (
                "Einstellungen nicht installiert",
                "Die Datei settings.sh des Tiling-Flavors fehlt.",
            ),
            (_, false) => (
                "Screenshot not installed",
                "The file screenshot.sh of the shared folder was not found.",
            ),
            (_, true) => (
                "Bildschirmfoto nicht installiert",
                "Die Datei screenshot.sh des gemeinsamen Ordners fehlt.",
            ),
        }
    }
}

/// The command line of a program of the flavor with its config file:
/// `foot -c FILE`, `fuzzel --config FILE`, `swaylock -C FILE` and `swaybg
/// -i WALLPAPER -m fill`, `screenshot` and `power` as `sh screenshot.sh`
/// and `sh power.sh` of the shared folder, then the arguments of the caller; the program
/// alone when no file exists. The wallpaper of a scheme is
/// `wallpaper.png` for Ink and `wallpaper-paper.png` for Paper; a
/// `wallpaper.png` of the user, found first, serves both.
///
/// # Errors
///
/// `screenshot` or `power` has no script in any directory.
pub fn launch_line(
    program: &str,
    rest: &[String],
    dirs: &[std::path::PathBuf],
    scheme: Scheme,
) -> Result<Vec<String>, LaunchError> {
    let find = |names: &[&str]| {
        dirs.iter()
            .flat_map(|d| names.iter().map(move |n| d.join(n)))
            .find(|f| f.is_file())
            .map(|f| f.to_string_lossy().into_owned())
    };
    let mut line = vec![program.to_owned()];
    match program {
        "foot" => line.extend(
            find(&["foot.ini"])
                .into_iter()
                .flat_map(|f| ["-c".into(), f]),
        ),
        "fuzzel" => line.extend(
            find(&["fuzzel.ini"])
                .into_iter()
                .flat_map(|f| ["--config".into(), f]),
        ),
        "swaylock" => line.extend(
            find(&["swaylock.conf"])
                .into_iter()
                .flat_map(|f| ["-C".into(), f]),
        ),
        "screenshot" | "power" | "look" | "settings" | "give" => line = script_line(program, dirs)?,
        "swaybg" => {
            let names = [scheme_wallpaper(scheme), "wallpaper.png"];
            match find(&names) {
                Some(file) => line.extend(["-i".into(), file, "-m".into(), "fill".into()]),
                None => line.extend(["-c".into(), Colors::of(scheme).base]),
            }
        }
        _ => {}
    }
    line.extend(rest.iter().cloned());
    Ok(line)
}

/// The command line of the terminal that the person chose instead of foot,
/// with the arguments `rest` of the caller, where `-e` stands before a
/// command to run.
#[must_use]
pub fn chosen_terminal(system: &chora_kit::system::System, rest: &[String]) -> Option<Vec<String>> {
    if system.programs.terminal("foot") == "foot" {
        return None;
    }
    let command = system.terminal("foot");
    let mut rest = rest.to_vec();
    if let Some(run) = rest.iter_mut().find(|word| *word == "-e") {
        chora_kit::terminal::run_word(&command).clone_into(run);
    }
    let start = format!("exec {command} \"$@\"");
    let shell = ["sh".to_owned(), "-c".to_owned(), start, "sh".to_owned()];
    Some(shell.into_iter().chain(rest).collect())
}

/// The `line` of [`launch_line`] with the letters of foot in the text size
/// of the person.
#[must_use]
pub fn in_text_size(line: Vec<String>) -> Vec<String> {
    with_text_size(line, chora_kit::system::load().appearance.percent())
}

/// The `line` with the letters of foot at `percent` of the size that its
/// config file gives them; an option of the caller wins.
fn with_text_size(mut line: Vec<String>, percent: u16) -> Vec<String> {
    if percent == 100 || line.first().is_none_or(|program| program != "foot") {
        return line;
    }
    let file = match line.get(1..3) {
        Some([option, file]) if option == "-c" => std::fs::read_to_string(file).ok(),
        _ => None,
    };
    let at = if file.is_some() { 3 } else { 1 };
    let font = chora_kit::terminal::font_option(&file.unwrap_or_default(), percent);
    line.splice(at..at, ["-o".to_owned(), font]);
    line
}

/// The file name of the wallpaper of a scheme.
fn scheme_wallpaper(scheme: Scheme) -> &'static str {
    match scheme {
        Scheme::Ink => "wallpaper.png",
        Scheme::Paper => "wallpaper-paper.png",
    }
}

/// The scheme that the files of [`apply`] name, or Ink.
#[must_use]
pub fn written_scheme(dirs: &[std::path::PathBuf]) -> Scheme {
    let name = dirs
        .iter()
        .find_map(|d| std::fs::read_to_string(d.join("scheme")).ok());
    match name.as_deref().map(str::trim) {
        Some("paper") => Scheme::Paper,
        _ => Scheme::Ink,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The contrast ratio of two `#rrggbb` colours, from 1 to 21 (WCAG 2).
    fn contrast(a: &str, b: &str) -> f64 {
        chora_kit::wcag::contrast(channels(a), channels(b))
    }

    /// A monitor that watched starts again when the bus ended under it;
    /// one that never did, without a bus or without `gdbus`, does not.
    #[test]
    fn a_monitor_starts_again_only_when_it_watched() {
        use std::{process::Command, sync::atomic::AtomicBool};
        let changed = AtomicBool::new(false);
        let mut quiet = Command::new("true");
        assert!(!listen(&mut quiet, &changed));
        assert!(!listen(&mut Command::new("no-such-monitor"), &changed));
        let mut monitor = Command::new("echo");
        assert!(listen(monitor.arg("Monitoring signals"), &changed));
        assert!(!changed.load(std::sync::atomic::Ordering::Relaxed));
        let line = "Settings.SettingChanged ('org.freedesktop.appearance', 'color-scheme', <1>)";
        assert!(listen(Command::new("echo").arg(line), &changed));
        assert!(changed.load(std::sync::atomic::Ordering::Relaxed));
    }

    /// Only the line of the portal about the scheme asks the system.
    #[test]
    fn only_a_change_of_the_colour_scheme_asks_the_system() {
        let line = |key: &str| {
            format!(
                "/org/freedesktop/portal/desktop: org.freedesktop.portal.Settings.SettingChanged \
                 ('org.freedesktop.appearance', '{key}', <uint32 1>)"
            )
        };
        assert!(tells_of_scheme(&line("color-scheme")));
        assert!(!tells_of_scheme(&line("contrast")));
        assert!(!tells_of_scheme(
            "The name org.freedesktop.portal.Desktop is owned by :1.5"
        ));
    }

    #[test]
    fn the_notice_of_a_missing_script_follows_the_language() {
        use chora_kit::words::Language;
        let missing = LaunchError::Missing {
            program: "power".into(),
            name: "power.sh".into(),
            searched: Vec::new(),
        };
        let english = missing.notice_in(Language::En);
        let german = missing.notice_in(Language::De);
        assert_eq!(english.0, "Power menu not installed");
        assert_eq!(german.0, "Ausschaltmenü nicht installiert");
    }

    #[test]
    fn the_titles_of_every_missing_script_are_pinned_in_both_languages() {
        use chora_kit::words::Language;
        let titles = |program: &str, language| {
            LaunchError::Missing {
                program: program.into(),
                name: String::new(),
                searched: Vec::new(),
            }
            .notice_in(language)
            .0
        };
        let want = [
            (
                "power",
                "Power menu not installed",
                "Ausschaltmenü nicht installiert",
            ),
            (
                "look",
                "Theme switch not installed",
                "Design-Umschalter nicht installiert",
            ),
            (
                "settings",
                "Settings door not installed",
                "Einstellungen nicht installiert",
            ),
            (
                "screenshot",
                "Screenshot not installed",
                "Bildschirmfoto nicht installiert",
            ),
        ];
        for (program, english, german) in want {
            assert_eq!(titles(program, Language::En), english, "{program}");
            assert_eq!(titles(program, Language::De), german, "{program}");
        }
    }

    const LABELS: [(&str, &str); 5] = [
        ("text", "surface"),
        ("muted", "surface"),
        ("accent", "surface"),
        ("urgent", "surface"),
        ("on_accent", "urgent"),
    ];

    fn pick<'a>(c: &'a Colors, name: &str) -> &'a str {
        let at = NAMES.iter().position(|n| n.replace('-', "_") == name);
        c.values()[at.unwrap()]
    }

    #[test]
    fn every_label_of_both_palettes_reads_at_4_5_to_1() {
        for scheme in [Scheme::Ink, Scheme::Paper] {
            let c = Colors::of(scheme);
            for (fg, bg) in LABELS {
                let ratio = contrast(pick(&c, fg), pick(&c, bg));
                assert!(ratio >= 4.5, "{scheme:?} {fg} on {bg}: {ratio:.2}");
            }
            let on = contrast(&c.on_accent, &c.accent);
            assert!(on >= 4.5, "{scheme:?} on-accent on accent: {on:.2}");
            for ansi in [&c.green, &c.yellow, &c.blue, &c.urgent, &c.text, &c.muted] {
                let ratio = contrast(ansi, &c.terminal);
                assert!(
                    ratio >= 4.5,
                    "{scheme:?} {ansi} on the terminal: {ratio:.2}"
                );
            }
        }
    }

    #[test]
    fn the_desktop_decides_only_while_dark_mode_is_unset() {
        assert_eq!(scheme(None, None), Scheme::Ink);
        assert_eq!(scheme(None, Some(Scheme::Paper)), Scheme::Paper);
        assert_eq!(scheme(Some(true), Some(Scheme::Paper)), Scheme::Ink);
        assert_eq!(scheme(Some(false), None), Scheme::Paper);
    }

    #[test]
    fn the_answers_of_the_system_are_read() {
        assert_eq!(scheme_of_portal("v u 2\n"), Some(Scheme::Paper));
        assert_eq!(scheme_of_portal("v u 1"), Some(Scheme::Ink));
        assert_eq!(scheme_of_portal("v u 0"), None);
        assert_eq!(scheme_of_portal(""), None);
        assert_eq!(scheme_of_gsettings("'prefer-light'\n"), Some(Scheme::Paper));
        assert_eq!(scheme_of_gsettings("'prefer-dark'"), Some(Scheme::Ink));
        assert_eq!(scheme_of_gsettings("'default'"), None);
    }

    #[test]
    fn the_files_of_the_flavor_are_the_ink_palette() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../flavors/tiling");
        for (name, text) in files(&Palette::default(), Scheme::Ink, 100) {
            let path = match name {
                "colors.css" => dir.join("waybar/colors.css"),
                icons if icons.starts_with("icons/") => dir.join("waybar").join(icons),
                other => dir.join(other),
            };
            let have = std::fs::read_to_string(&path).unwrap_or_default();
            assert_eq!(
                have, text,
                "{name} is not what --apply-theme writes for Ink"
            );
        }
    }

    #[test]
    fn a_program_starts_with_the_file_of_the_user_before_the_others() {
        let temp = chora_kit::testing::TempDir::unmade("tiling-launch");
        let (user, generated, flavor) = (temp.join("u"), temp.join("g"), temp.join("f"));
        for dir in [&user, &generated, &flavor] {
            std::fs::create_dir_all(dir).unwrap();
        }
        let dirs = [user.clone(), generated.clone(), flavor.clone()];
        let rest = vec!["-f".to_owned()];
        let line = |p: &str, s| launch_line(p, &rest, &dirs, s).unwrap();
        assert_eq!(line("foot", Scheme::Ink), ["foot", "-f"]);
        assert_eq!(line("swaybg", Scheme::Ink)[..2], ["swaybg", "-c"]);
        std::fs::write(flavor.join("foot.ini"), "").unwrap();
        std::fs::write(generated.join("foot.ini"), "").unwrap();
        let flavored = generated.join("foot.ini").to_string_lossy().into_owned();
        assert_eq!(line("foot", Scheme::Ink), ["foot", "-c", &flavored, "-f"]);
        std::fs::write(user.join("foot.ini"), "").unwrap();
        let own = user.join("foot.ini").to_string_lossy().into_owned();
        assert_eq!(line("foot", Scheme::Ink)[2], own);
        std::fs::write(flavor.join("wallpaper.png"), "").unwrap();
        std::fs::write(flavor.join("wallpaper-paper.png"), "").unwrap();
        let name = |s| line("swaybg", s)[2].rsplit('/').next().unwrap().to_owned();
        assert_eq!(name(Scheme::Ink), "wallpaper.png");
        assert_eq!(name(Scheme::Paper), "wallpaper-paper.png");
        std::fs::write(user.join("wallpaper.png"), "").unwrap();
        assert_eq!(
            line("swaybg", Scheme::Paper)[2],
            user.join("wallpaper.png").to_string_lossy()
        );
        std::fs::remove_dir_all(temp).unwrap();
    }

    fn fuzzel_value(file: &str, key: &str) -> String {
        let line = file
            .lines()
            .find_map(|l| l.strip_prefix(&format!("{key}=")))
            .unwrap_or_default();
        line.to_owned()
    }

    /// Foot starts with the font of its line in the text size of the person;
    /// another program keeps its line.
    #[test]
    fn foot_starts_with_the_text_size_of_the_person() {
        let dir = chora_kit::testing::TempDir::new("tiling-text-size");
        let file = dir.path().join("foot.ini");
        std::fs::write(&file, terminal::ini(&Palette::default(), Scheme::Ink)).unwrap();
        let file = file.to_string_lossy().into_owned();
        let line = ["foot", "-c", &file, "-e", "top"].map(str::to_owned);
        assert_eq!(with_text_size(line.to_vec(), 100), line);
        assert_eq!(
            with_text_size(line.to_vec(), 150)[3..],
            ["-o", "font=JetBrains Mono:size=15.75", "-e", "top"]
        );
        let other = vec!["fuzzel".to_owned()];
        assert_eq!(with_text_size(other.clone(), 150), other);
    }

    /// The terminal that the person chose takes the arguments of foot, with
    /// its own word before the command that it runs.
    #[test]
    fn the_chosen_terminal_starts_in_the_place_of_foot() {
        let mut system = chora_kit::system::System::default();
        let rest = ["-e", "sh", "-c", "echo -e"].map(str::to_owned);
        assert_eq!(chosen_terminal(&system, &rest), None);
        system.programs.terminal = Some("ptyxis --new-window".into());
        let line = chosen_terminal(&system, &rest).expect("another terminal");
        let start = "exec ptyxis --new-window \"$@\"";
        assert_eq!(line[..3], ["sh", "-c", start]);
        assert_eq!(line[4..], ["--", "sh", "-c", "echo -e"]);
    }

    #[test]
    fn the_selected_row_of_the_launcher_stands_out_from_the_panel() {
        for scheme in [Scheme::Ink, Scheme::Paper] {
            let all = files(&Palette::default(), scheme, 100);
            let file = &all.iter().find(|(n, _)| *n == "fuzzel.ini").unwrap().1;
            let hex = |key: &str| format!("#{}", &fuzzel_value(file, key)[..6]);
            let ratio = contrast(&hex("selection"), &hex("background"));
            assert!(ratio >= 3.0, "{scheme:?}: the selection is {ratio:.2}:1");
            for text in ["selection-text", "selection-match"] {
                let ratio = contrast(&hex(text), &hex("selection"));
                assert!(ratio >= 4.5, "{scheme:?}: {text} is {ratio:.2}:1");
            }
        }
    }

    #[test]
    fn a_question_to_the_system_ends_within_its_limit() {
        let limit = std::time::Duration::from_millis(200);
        let start = std::time::Instant::now();
        assert_eq!(run_within("sleep", &["5"], limit), None);
        assert!(start.elapsed() < std::time::Duration::from_secs(2));
        assert_eq!(run_within("echo", &["a"], limit).as_deref(), Some("a\n"));
        assert_eq!(run_within("false", &[], limit), None);
    }

    #[test]
    fn the_files_of_the_theme_are_written_only_when_they_change() {
        use std::os::unix::fs::MetadataExt;
        let dir = chora_kit::testing::TempDir::unmade("tiling-apply");
        let palette = Palette::default();
        apply(&dir, &palette, Scheme::Ink, 100).unwrap();
        let inode = |name: &str| std::fs::metadata(dir.join(name)).unwrap().ino();
        let names = ["colors.css", "scheme"];
        let before = names.map(inode);
        apply(&dir, &palette, Scheme::Ink, 100).unwrap();
        assert_eq!(names.map(inode), before, "the same theme rewrote a file");
        apply(&dir, &palette, Scheme::Paper, 100).unwrap();
        assert_ne!(inode("colors.css"), before[0]);
        assert_eq!(
            std::fs::read_to_string(dir.join("scheme")).unwrap(),
            "paper\n"
        );
        let stray = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(Result::ok)
            .any(|e| e.file_name().to_string_lossy().contains(".tmp"));
        assert!(!stray, "a temporary file stayed");
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// The copy of the flavor of 0.9.0-rc.3 in the config directory has units
    /// and no scripts: its unit starts waybar, and no second bar comes from
    /// the package. The directory of another look still finds the package.
    #[test]
    fn an_old_copy_of_the_flavor_gets_no_second_bar() {
        let dir = chora_scene::testing::TempDir::new("tiling-old-copy");
        let dirs = || vec![dir.to_path_buf(), INSTALLED.into()];
        assert_eq!(companion_dirs(dirs()), dirs());
        std::fs::write(dir.join("chora-tiling.service"), "").unwrap();
        assert_eq!(companion_dirs(dirs()), [dir.to_path_buf()]);
    }

    #[test]
    fn a_companion_is_the_program_or_the_script_by_its_exact_name() {
        let line = |s: &str| s.replace('|', "\0").into_bytes();
        assert!(runs(&line("/usr/bin/waybar|-c|x"), "waybar"));
        assert!(runs(&line("sh|/home/u/waybar.sh|/home/u"), "waybar.sh"));
        assert!(!runs(&line("sh|/home/u/waybar.sh|/home/u"), "waybar"));
        assert!(!runs(&line("/usr/bin/waybar-extra"), "waybar"));
        assert!(!runs(&line("vim|waybar.sh"), "waybar.sh"));
        assert!(!runs(&line("/home/waybar/bin/tool"), "waybar"));
    }

    #[test]
    fn the_launcher_has_a_prompt_and_14_pixel_text() {
        let all = files(&Palette::default(), Scheme::Ink, 100);
        let file = &all.iter().find(|(n, _)| *n == "fuzzel.ini").unwrap().1;
        assert!(fuzzel_value(file, "prompt").trim_matches('"').trim().len() > 1);
        assert_eq!(fuzzel_value(file, "font"), "Inter:pixelsize=14");
        let colours = file.split("[colors]").nth(1).unwrap();
        let hex = |key: &str| format!("#{}", &fuzzel_value(colours, key)[..6]);
        let ratio = contrast(&hex("prompt"), &hex("background"));
        assert!(ratio >= 4.5, "the prompt has {ratio} to 1");
    }

    #[test]
    fn the_launcher_lists_the_applications_of_the_flavor() {
        let flavors = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../flavors");
        let apps = flavors.join("shared/applications");
        let shot = std::fs::read_to_string(apps.join("chora-screenshot.desktop")).unwrap();
        assert!(shot.contains("\nName=Screenshot\n"));
        assert!(shot.contains("\nExec=chora-tiling --launch screenshot\n"));
        for (file, name, word) in [
            ("chora-look-light.desktop", "Light theme", "light"),
            ("chora-look-dark.desktop", "Dark theme", "dark"),
            ("chora-look-system.desktop", "System theme", "system"),
        ] {
            let apps = flavors.join("shared/applications");
            let entry = std::fs::read_to_string(apps.join(file)).unwrap();
            assert!(entry.contains(&format!("\nName={name}\n")), "{file}");
            assert!(
                entry.contains(&format!("\nExec=chora-tiling --launch look {word}\n")),
                "{file}"
            );
        }
    }

    #[test]
    fn the_foot_row_starts_the_terminal_as_the_terminal_key_does() {
        let flavors = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../flavors");
        let entry = std::fs::read_to_string(flavors.join("tiling/applications/foot.desktop"))
            .expect("a Foot entry of the flavor");
        assert!(entry.contains("\nName=Foot\n"));
        assert!(entry.contains("\nExec=chora-tiling --launch foot\n"));
    }

    #[test]
    fn a_launcher_row_per_other_desktop_moves_the_window_in_the_words_of_the_key_list() {
        let flavors = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../flavors");
        let apps = flavors.join("tiling/applications");
        for (to, en, de) in [
            (
                "xp",
                "Move window to the xp desktop",
                "Fenster auf den xp-Desktop verschieben",
            ),
            (
                "mc",
                "Move window to the media center desktop",
                "Fenster auf den Mediencenter-Desktop verschieben",
            ),
            (
                "construct",
                "Move window to the construct desktop",
                "Fenster auf den Construct-Desktop verschieben",
            ),
        ] {
            let entry = std::fs::read_to_string(apps.join(format!("chora-give-{to}.desktop")))
                .unwrap_or_else(|e| panic!("no launcher row for {to}: {e}"));
            assert!(entry.contains(&format!("\nName={en}\n")), "{to}: {entry}");
            assert!(
                entry.contains(&format!("\nName[de]={de}\n")),
                "{to}: {entry}"
            );
            assert!(
                entry.contains(&format!("\nExec=chora-tiling --launch give {to}\n")),
                "{to}: {entry}"
            );
        }
        assert!(!apps.join("chora-give-tiling.desktop").exists());
        let dirs = [flavors.join("tiling")];
        let line = launch_line("give", &["xp".into()], &dirs, Scheme::Ink).unwrap();
        assert!(line[1].ends_with("flavors/tiling/give.sh"), "{line:?}");
        assert_eq!(line[2], "xp");
    }

    #[test]
    fn the_settings_door_is_a_script_and_an_entry_of_the_flavor() {
        let flavors = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../flavors");
        let dirs = [flavors.join("tiling")];
        let line = launch_line("settings", &[], &dirs, Scheme::Ink).unwrap();
        assert_eq!(line[0], "sh");
        assert!(line[1].ends_with("flavors/tiling/settings.sh"), "{line:?}");
        let entry =
            std::fs::read_to_string(flavors.join("tiling/applications/chora-settings.desktop"))
                .unwrap();
        assert!(entry.contains("\nName=Settings\n"), "{entry}");
        assert!(
            entry.contains("\nExec=chora-tiling --launch settings card\n"),
            "{entry}"
        );
    }

    #[test]
    fn a_missing_script_is_an_error_and_never_true() {
        let none = [std::path::PathBuf::from("/nonexistent/flavor")];
        for program in ["power", "screenshot", "look", "settings"] {
            let err = launch_line(program, &[], &none, Scheme::Ink).unwrap_err();
            assert!(err.to_string().contains(&format!("{program}.sh")));
            let (title, text) = err.notice();
            assert!(text.contains(&format!("{program}.sh")), "{title}: {text}");
        }
    }

    #[test]
    fn the_checkout_of_the_binary_is_a_flavor_directory() {
        let dirs = config_dirs();
        assert!(dirs.iter().any(|d| d.join("look.sh").is_file()), "{dirs:?}");
    }

    #[test]
    fn the_launcher_is_opaque_and_the_terminal_is_padded() {
        let all = files(&Palette::default(), Scheme::Ink, 100);
        let text = |n: &str| all.iter().find(|(k, _)| *k == n).unwrap().1.clone();
        assert!(text("fuzzel.ini").contains("background=1a1d27ff"));
        assert!(!text("fuzzel.ini").contains("selection-radius"));
        assert!(text("foot.ini").contains("pad=16x16"));
        assert!(text("foot.ini").contains("font=JetBrains Mono:size=10.5"));
    }

    #[test]
    fn the_three_icons_of_the_panel_have_the_colour_of_its_text() {
        for scheme in [Scheme::Ink, Scheme::Paper] {
            let colors = Colors::of(scheme);
            for (name, svg) in files(&Palette::default(), scheme, 100)
                .iter()
                .filter(|(k, _)| k.starts_with("icons/"))
            {
                assert!(
                    svg.to_lowercase().contains(&colors.text.to_lowercase()),
                    "{name} in {scheme:?}"
                );
            }
        }
    }

    #[test]
    fn the_palette_files_are_those_of_the_programs_the_flavor_starts() {
        let names: Vec<&str> = files(&Palette::default(), Scheme::Ink, 100)
            .iter()
            .map(|(k, _)| *k)
            .collect();
        assert_eq!(
            names,
            [
                "colors.css",
                "fuzzel.ini",
                "foot.ini",
                "swaylock.conf",
                "icons/apps.svg",
                "icons/apps@2.svg",
                "icons/keys.svg",
                "icons/keys@2.svg",
                "icons/settings.svg",
                "icons/settings@2.svg",
                "icons/power.svg",
                "icons/power@2.svg",
            ]
        );
    }
}
