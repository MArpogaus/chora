//! The launcher of the programs: the installed applications of the
//! desktop files as the rows of `fuzzel --dmenu`, sorted by name. Text
//! that matches no row finds programs by their keywords, generic name or
//! command, then runs as a command when its program is installed, and
//! else the list shows again under a row that says that nothing was
//! found, so the launcher never closes without a word.

use std::{
    collections::HashSet,
    io::Write as _,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};

use crate::{
    conn::Conn,
    desktop_entry::{self, Entry},
    launch::{self, Launches},
    words::{Language, Word},
};

use chora_scene::ipc::MethodCall;

/// How often the list shows again after text that found nothing.
const ROUNDS: usize = 8;

/// A program of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct App {
    /// The name, the text of its row.
    pub name: String,
    /// The shell command, in the terminal if the program needs one.
    pub command: String,
    /// The icon name or path of the entry, empty if it has none.
    icon: String,
    /// The words that find it besides its name, in lower case.
    words: Vec<String>,
    /// Whether it is the settings page of another program of the list.
    page: bool,
}

/// The programs of the entries that are shown and installed, sorted by
/// name without regard to case; of two with one name, the first.
/// `terminal` runs the programs that need one.
#[must_use]
pub fn apps(
    entries: impl IntoIterator<Item = Entry>,
    terminal: &str,
    on_path: impl Fn(&str) -> bool,
) -> Vec<App> {
    let mut apps: Vec<(App, String, String)> = entries
        .into_iter()
        .filter(|e| !e.hidden && !is_a_part(&e.exec) && e.installed(&on_path))
        .map(|e| {
            let program = e.exec.split_whitespace().next().unwrap_or_default();
            let program = program.rsplit('/').next().unwrap_or(program);
            let mut words: Vec<String> = e.keywords.iter().map(|k| k.to_lowercase()).collect();
            words.extend([e.generic.to_lowercase(), program.to_lowercase()]);
            words.retain(|w| !w.is_empty());
            let family = first_word(if e.plain_name.is_empty() {
                &e.name
            } else {
                &e.plain_name
            });
            let app = App {
                page: e.categories.iter().any(|c| c == "Settings"),
                command: e.command(terminal),
                name: e.name,
                icon: e.icon,
                words,
            };
            (app, e.generic, family)
        })
        .collect();
    apps.sort_by_cached_key(|(app, ..)| app.name.to_lowercase());
    apps.dedup_by(|(b, ..), (a, ..)| a.name == b.name);
    let programs: HashSet<String> = (apps.iter().filter(|(app, ..)| !app.page))
        .map(|(.., family)| family.clone())
        .collect();
    for (app, _, family) in &mut apps {
        app.page &= programs.contains(family);
    }
    (apps.into_iter())
        .map(|(app, generic, _)| App {
            name: with_kind(app.name, &generic),
            ..app
        })
        .collect()
}

/// The first word of a name without a language, which a program shares with
/// its settings page: `Thunar File Manager` and `Thunar Preferences`.
fn first_word(name: &str) -> String {
    let word = name.split_whitespace().next().unwrap_or_default();
    word.to_lowercase()
}

/// The name of a program with what it is, `Foot (Terminal)`, so that a
/// person who does not know the name sees and finds it; the name alone
/// when it says so itself.
fn with_kind(name: String, generic: &str) -> String {
    if generic.is_empty() || name.to_lowercase().contains(&generic.to_lowercase()) {
        name
    } else {
        format!("{name} ({generic})")
    }
}

/// Whether a command starts nothing that a person can use alone: none, the
/// server of foot, its client, which fails without the server, and the
/// viewer of `ImageMagick`, which shows an empty box without a picture.
fn is_a_part(exec: &str) -> bool {
    let mut words = exec.split_whitespace();
    let program = words.next().unwrap_or_default();
    let program = program.rsplit('/').next().unwrap_or(program);
    match program {
        "" | "footclient" => true,
        "foot" => words.any(|word| word == "--server" || word == "-s"),
        _ => program == "display" || program.starts_with("display-im"),
    }
}

impl App {
    /// The row for fuzzel's dmenu: the name, and when the entry has an icon
    /// the rofi syntax `name\0icon\x1fICON` that fuzzel (1.7 and later)
    /// draws as the icon of the row. It prints the name only, so the line it
    /// answers still matches the program; a fuzzel without the syntax or
    /// with no such icon shows the name alone.
    fn row(&self) -> String {
        if self.icon.is_empty() {
            self.name.clone()
        } else {
            format!("{}\0icon\x1f{}", self.name, self.icon)
        }
    }
}

/// The program of the row that opens the chat with a helper, and of the
/// helper word of the bar.
pub const HELPER_PROGRAM: &str = "chora-chat";

/// The client name of the program list.
pub const CLIENT: &str = "launcher";

/// The event of the program list that no window follows: it closed without a
/// choice, or the choice is a command of chora without a window.
pub const NO_WINDOW: &str = "launcher.no_window";

/// The programs of the rows that the flavor of tiling adds to its Apps
/// list: its theme rows, its settings row and its rows that move a window.
const FLAVOR_ROWS: [&str; 3] = ["look", "settings", "give"];

/// The word of the flavor row that the program is: `look`, `settings` or
/// `give` of `chora-tiling --launch look|settings|give`; none for a
/// program. The screenshot rows of the shared folder are programs.
fn flavor_program(app: &App) -> Option<&str> {
    let mut words = app.command.split_whitespace();
    (words.next() == Some("chora-tiling") && words.next() == Some("--launch"))
        .then(|| words.next())
        .flatten()
        .filter(|w| FLAVOR_ROWS.contains(w))
}

/// Whether the program is a row of the flavor of tiling.
fn flavor_row(app: &App) -> bool {
    flavor_program(app).is_some()
}

/// The list without the rows that move the focused window to another
/// look, which fail when no window has the focus: the Apps half of the
/// rule. Whether a window has the focus is the rule of tiling,
/// `window_has_focus` of chora-tiling, which the Looks menu of the bar
/// uses too; that menu builds its own rows, with its own word for no
/// window.
#[must_use]
pub fn without_moves(mut apps: Vec<App>) -> Vec<App> {
    apps.retain(|a| flavor_program(a) != Some("give"));
    apps
}

/// The row that stands in place of the rows that move a window when no
/// window has the focus: it says so with the word of the Looks menu, and
/// choosing it does nothing.
#[must_use]
pub fn no_window_row(language: Language) -> App {
    App {
        name: Word::NoWindowToMove.text(language).to_owned(),
        command: String::new(),
        icon: String::new(),
        words: Vec::new(),
        page: false,
    }
}

/// The Apps list of tiling: the row of the chat with a helper first, so
/// that the nine rows that fuzzel shows always hold it and Enter on the
/// preselected row opens a chat; then the programs; then the rows of the
/// flavor. Each group stays sorted as it was. The program of the helper row
/// is the last of the words.
#[must_use]
pub fn tiling_order(mut apps: Vec<App>) -> Vec<App> {
    let group = |a: &App| {
        if a.words.last().is_some_and(|w| w == HELPER_PROGRAM) {
            0
        } else if flavor_row(a) {
            2
        } else {
            1
        }
    };
    apps.sort_by_cached_key(group);
    apps
}

/// The name of the helper in the words of a door (`atlas · idle`, from
/// `chora-chat --door`); none for a door that names no helper (`No helper`,
/// or `Thinking` of the voice agent alone).
#[must_use]
pub fn helper_of_door(door: &str) -> Option<String> {
    door.split_once(" · ")
        .map(|(name, _)| name.trim())
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
}

/// The name of the helper that its door says, from `chora-chat --door`;
/// none without a helper, without the program, or when it does not answer
/// within two seconds.
#[must_use]
pub fn helper_name() -> Option<String> {
    let (send, receive) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let out = Command::new(HELPER_PROGRAM)
            .arg("--door")
            .stderr(Stdio::null())
            .output()
            .ok()
            .filter(|out| out.status.success());
        let _ = send.send(out.map(|out| String::from_utf8_lossy(&out.stdout).into_owned()));
    });
    let door = receive
        .recv_timeout(std::time::Duration::from_secs(2))
        .ok()??;
    helper_of_door(&door)
}

/// The row of the chat with a helper names the helper: `Chat with a
/// helper (atlas)`, so that its name finds it as the word helper does. The
/// name stands in plain ASCII: fuzzel in the C locale matches no row that has
/// a multibyte character such as the middle dot of a door word.
#[must_use]
pub fn helper_named(mut apps: Vec<App>, name: &str) -> Vec<App> {
    for app in apps
        .iter_mut()
        .filter(|a| a.words.last().is_some_and(|w| w == HELPER_PROGRAM))
    {
        app.name = format!("{} ({name})", app.name);
    }
    apps
}

/// What the answer of the list calls for.
#[derive(Debug, PartialEq, Eq)]
pub enum Answer<'a> {
    /// Nothing: the person closed the list.
    Closed,
    /// A shell command to run.
    Run(String),
    /// These programs match the text: the list shows them.
    Narrow(Vec<&'a App>),
    /// The text found nothing: the list shows again and says so.
    Nothing(String),
}

/// The row that says that `text` found nothing.
#[must_use]
pub fn nothing_found(text: &str) -> String {
    format!("Nothing found for \"{text}\"")
}

/// What the row of a program calls for: its command, or nothing for a
/// row that has none ([`no_window_row`]).
fn run_of<'a>(app: &App) -> Answer<'a> {
    if app.command.is_empty() {
        Answer::Closed
    } else {
        Answer::Run(app.command.clone())
    }
}

/// What the line that the list printed calls for: the row of a program
/// runs it; other text finds the programs with a word that holds it, those
/// with the text in the name first, and one alone runs at once; text whose first word is an installed program
/// runs as a command; any other text found nothing. The row of an earlier
/// `notice` closes the list.
#[must_use]
pub fn answer<'a>(
    apps: &'a [App],
    line: &str,
    notice: Option<&str>,
    on_path: impl Fn(&str) -> bool,
) -> Answer<'a> {
    let text = line.trim();
    if text.is_empty() || notice == Some(text) {
        return Answer::Closed;
    }
    if let Some(app) = apps.iter().find(|a| a.name == text) {
        return run_of(app);
    }
    let low = text.to_lowercase();
    let named = |a: &App| a.name.to_lowercase().contains(&low);
    let mut found: Vec<&App> = apps
        .iter()
        .filter(|a| named(a) || a.words.iter().any(|w| w.contains(&low)))
        .collect();
    found.sort_by_key(|a| (!named(a), a.page));
    match found.as_slice() {
        [] if desktop_entry::installed(text, on_path) => Answer::Run(text.to_owned()),
        [] => Answer::Nothing(text.to_owned()),
        [app] => run_of(app),
        _ => Answer::Narrow(found),
    }
}

/// A file that makes fuzzel show the settings page of a program after the
/// program, whose name can be the longer one. fuzzel sorts what matches by
/// the number of starts in its cache before anything else, so every other row
/// counts one start. It goes with the list, so no choice counts.
struct Order(PathBuf);

impl Order {
    /// The file for these rows; none when no row is a page, or when it
    /// cannot be written: the list then shows in the order of fuzzel.
    fn of(dir: &Path, notice: Option<&String>, rows: &[&App]) -> Option<Self> {
        if !rows.iter().any(|app| app.page) {
            return None;
        }
        let first = rows.iter().filter(|app| !app.page).map(|app| &app.name);
        let mut text = String::new();
        for name in notice.into_iter().chain(first) {
            text.push_str(name);
            text.push_str("|1\n");
        }
        let path = dir.join(format!("chora-launcher-order-{}", std::process::id()));
        (crate::write_file(&path, text.as_bytes()))
            .inspect_err(|err| eprintln!("launcher: {}: {err}", path.display()))
            .ok()?;
        Some(Self(path))
    }
}

impl Drop for Order {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// What the list of fuzzel came to.
enum Asked {
    /// The line that it printed: the row that the person chose, or the
    /// text that matched no row.
    Line(String),
    /// The person closed it.
    Closed,
    /// It did not run: the first line that tells why.
    Failed(String),
}

/// Shows the rows with `fuzzel --dmenu`. The exit code cannot tell a
/// close from a failure (fuzzel exits 1 on Escape and on every error),
/// so the stderr decides: a fuzzel that prints nothing and whose first
/// line starting with "err:" (its log prefix, after trimming) or "error:"
/// (the prefix for an option that it does not know) is absent
/// was closed by the person, whatever its exit code, a signal included;
/// one with such a line failed, and the text after the prefix is why.
/// A warning or info line alone is no failure. One that cannot start
/// failed too.
fn ask(fuzzel: &[String], rows: &[String]) -> Asked {
    let Some((program, args)) = fuzzel.split_first() else {
        return Asked::Failed("no launcher command".into());
    };
    let spawned = Command::new(program)
        .args(args)
        .arg("--dmenu")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(err) => return Asked::Failed(format!("cannot start {program}: {err}")),
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(rows.join("\n").as_bytes());
    }
    let out = match child.wait_with_output() {
        Ok(out) => out,
        Err(err) => return Asked::Failed(format!("cannot wait for {program}: {err}")),
    };
    let line = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if !line.is_empty() {
        return Asked::Line(line);
    }
    let err = String::from_utf8_lossy(&out.stderr);
    let why = |line: &str| {
        let line = line.trim();
        let why = ["err:", "error:"].iter().find_map(|p| line.strip_prefix(p));
        why.map(str::to_owned)
    };
    match err.lines().find_map(why) {
        Some(why) => Asked::Failed(without_position(why.trim()).to_owned()),
        None => Asked::Closed,
    }
}

/// [`ask`], and when a fuzzel with a `--config FILE` fails (a fuzzel that
/// does not know a key of the file, as 1.9.2 does not know `prompt`, exits
/// at once), once more without the config: the launcher in the plain look
/// is a way to start a program, a launcher that shows nothing is none.
fn ask_or_plain(fuzzel: &[String], rows: &[String]) -> Asked {
    let asked = ask(fuzzel, rows);
    match (&asked, without_config(fuzzel)) {
        (Asked::Failed(_), Some(plain)) => ask(&plain, rows),
        _ => asked,
    }
}

/// The option of fuzzel, from 1.11 on, that counts the rows that match and
/// all rows at the prompt.
const COUNTER: &str = "--counter";

/// The command of a list that tells how many rows it has: it shows nine,
/// and a person took them for all the programs. Only with a config, as a
/// fuzzel without the option then shows the plain list ([`ask_or_plain`]).
#[must_use]
pub fn counting(mut fuzzel: Vec<String>) -> Vec<String> {
    if without_config(&fuzzel).is_some() {
        fuzzel.push(COUNTER.to_owned());
    }
    fuzzel
}

/// The command without its `--config FILE` (or `--config=FILE`) and
/// without the count, or none when it has no config.
fn without_config(fuzzel: &[String]) -> Option<Vec<String>> {
    let at = fuzzel
        .iter()
        .position(|arg| arg == "--config" || arg.starts_with("--config="))?;
    let width = if fuzzel[at] == "--config" { 2 } else { 1 };
    let mut plain = fuzzel.to_vec();
    plain.drain(at..(at + width).min(fuzzel.len()));
    plain.retain(|arg| arg != COUNTER);
    Some(plain)
}

/// The reason without the "<file>.c:<line>: " that fuzzel puts in front
/// of it: a person has no use for its source position.
fn without_position(why: &str) -> &str {
    let rest = why.split_once(".c:").filter(|(file, _)| {
        !file.is_empty()
            && file
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "_-".contains(c))
    });
    let Some((_, rest)) = rest else { return why };
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    match rest[digits..].strip_prefix(": ") {
        Some(reason) if digits > 0 => reason,
        _ => why,
    }
}

/// Lets the person choose a program with `fuzzel`, the command line of
/// fuzzel with its config file, and answers the shell command to run.
/// After text that found nothing the list shows again, with the row of
/// [`nothing_found`] first. A list that cannot start is logged.
#[must_use]
pub fn choose(fuzzel: &[String], apps: &[App]) -> Option<String> {
    choose_reporting(fuzzel, apps, &mut |why| eprintln!("{why}"))
}

/// Like [`choose`], and `report` gets, once, the line "Run could not
/// start: ..." when the list did not run. Closing the list is silent.
#[must_use]
pub fn choose_reporting(
    fuzzel: &[String],
    apps: &[App],
    report: &mut dyn FnMut(&str),
) -> Option<String> {
    let all: Vec<&App> = apps.iter().collect();
    let mut rows = all.clone();
    let mut notice: Option<String> = None;
    let runtime = chora_scene::paths::runtime_home();
    for _ in 0..ROUNDS {
        let shown: Vec<String> = notice
            .iter()
            .cloned()
            .chain(rows.iter().map(|a| a.row()))
            .collect();
        let order = runtime
            .as_deref()
            .and_then(|dir| Order::of(dir, notice.as_ref(), &rows));
        let cache = order.iter().map(|o| format!("--cache={}", o.0.display()));
        let command: Vec<String> = fuzzel.iter().cloned().chain(cache).collect();
        let line = match ask_or_plain(&command, &shown) {
            Asked::Line(line) => line,
            Asked::Closed => return None,
            Asked::Failed(why) => {
                report(&format!("Run could not start: {why}"));
                return None;
            }
        };
        match answer(apps, &line, notice.as_deref(), desktop_entry::on_path) {
            Answer::Closed => return None,
            Answer::Run(command) => return Some(command),
            Answer::Narrow(found) => {
                rows = found;
                notice = None;
            }
            Answer::Nothing(text) => {
                rows.clone_from(&all);
                notice = Some(nothing_found(&text));
            }
        }
    }
    None
}

/// Shows `why` as a notice of the look, on the connection of the
/// launcher; the log has it too, so a look without a notice server loses
/// nothing.
fn tell(conn: Option<&mut crate::conn::Conn>, why: &str) {
    eprintln!("{why}");
    let Some(conn) = conn else { return };
    let _ = crate::notice::show_or_log(
        conn,
        None,
        &crate::notice::Notice {
            app: "launcher",
            icon: "dialog-error",
            summary: "Run could not start",
            body: why.strip_prefix("Run could not start: ").unwrap_or(why),
            expire_ms: -1,
            urgency: crate::notice::Urgency::Normal,
        },
    );
}

/// The data directories of the launcher: `first`, the one of a flavor,
/// then the first folder of `shared` that has `applications` (Chat with a
/// helper, Screenshot), then the XDG ones.
fn entry_dirs(first: Option<PathBuf>, shared: &[PathBuf], xdg: Vec<PathBuf>) -> Vec<PathBuf> {
    (first.into_iter())
        .chain(crate::shared::entries_in(shared).cloned())
        .chain(xdg)
        .collect()
}

/// Tells the look that waits for the window of a choice that none comes.
pub(crate) fn tell_no_window(conn: &mut Conn) {
    let told = serde_json::json!({"event": NO_WINDOW, "data": null});
    if let Err(err) = conn.call::<_, serde_json::Value>("events.emit", told) {
        eprintln!("launcher: {NO_WINDOW}: {err}");
    }
}

/// The launcher: the person chooses one of the installed applications,
/// which starts as an app with `choractl run`. While a list or the power
/// menu shows it closes that and shows none, as the key of the Start menu
/// does. `first` is a data
/// directory in front of the folder that every look shares and the XDG
/// ones, for the entries of a flavor. `client` hears of a start with its
/// method [`STARTS_HERE`], so that it knows the window and when its program
/// started.
pub fn run(fuzzel: &[String], terminal: &str, first: Option<PathBuf>, client: Option<&str>) {
    show(fuzzel, terminal, (first, client, None), |list| list());
}

/// [`run`] for a look whose list closes at a click beside it.
pub(crate) fn run_watched(fuzzel: &[String], terminal: &str, client: Option<&str>) {
    show(fuzzel, terminal, (None, client, None), |list| {
        crate::menu::leave::while_shown(list)
    });
}

/// What the Apps list of tiling adds to [`run`].
#[derive(Clone, Copy, Debug)]
pub struct Tiling<'a> {
    /// The name of the helper that the row of the chat names, if any.
    pub helper: Option<&'a str>,
    /// Whether a window has the focus; without one the rows that move a
    /// window are left out ([`without_moves`]) for the one row that says so
    /// ([`no_window_row`]).
    pub window: bool,
    /// The language of that row.
    pub language: Language,
    /// The client that hears of a start with its method
    /// [`STARTS_HERE`], so that the window opens where the person chose
    /// the program, wherever they are when it comes.
    pub client: &'a str,
}

/// The method of a look that takes the activation `token` of a start.
pub const STARTS_HERE: &str = "starts_here";

/// The parameters of [`STARTS_HERE`].
#[derive(Debug, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct StartsHere {
    /// The activation token of the start.
    pub token: String,
}

/// How long the look has to take the token; the program starts anyway.
const TOLD_WITHIN: Duration = Duration::from_millis(500);

/// Tells `client` that the program with this activation token starts.
fn tell_start(conn: &mut Conn, client: &str, token: &str) {
    let call = MethodCall {
        client: client.to_owned(),
        method: STARTS_HERE.to_owned(),
        params: serde_json::json!(StartsHere {
            token: token.to_owned()
        }),
    };
    let told: Result<serde_json::Value, _> = conn.call_within("methods.call", call, TOLD_WITHIN);
    if let Err(err) = told {
        eprintln!("launcher: {client} does not know the start: {err}");
    }
}

/// Like [`run`], and with `tiling` the list is in the order of
/// [`tiling_order`], its chat row names the helper and its rows that move
/// a window are there only with a window. The connection opens before the
/// list, so that the core counts the choice as an act for the launcher and
/// what starts may take the keyboard, as the chat field does. It follows
/// the program until its window shows ([`launch::follow`]).
pub fn run_ordered(
    fuzzel: &[String],
    terminal: &str,
    first: Option<PathBuf>,
    tiling: Option<Tiling<'_>>,
) {
    let client = tiling.map(|tiling| tiling.client);
    show(fuzzel, terminal, (first, client, tiling), |list| list());
}

/// Shows the list inside `shown` and starts what the person chose. The
/// `client` hears of the start.
fn show(
    fuzzel: &[String],
    terminal: &str,
    (first, client, tiling): (Option<PathBuf>, Option<&str>, Option<Tiling<'_>>),
    shown: impl FnOnce(&mut dyn FnMut() -> Option<String>) -> Option<String>,
) {
    if crate::menu::dismiss_for_the_list() {
        return;
    }
    let dirs = entry_dirs(first, &crate::shared::dirs(), crate::xdg::data_dirs());
    let entries = desktop_entry::applications_in(&dirs);
    let mut apps = apps(entries, terminal, desktop_entry::on_path);
    if let Some(tiling) = tiling {
        let before = apps.len();
        if !tiling.window {
            apps = without_moves(apps);
        }
        let dropped = apps.len() != before;
        apps = tiling_order(apps);
        if let Some(name) = tiling.helper {
            apps = helper_named(apps, name);
        }
        if dropped {
            apps.push(no_window_row(tiling.language));
        }
    }
    let mut conn = Conn::visit(CLIENT)
        .inspect_err(|err| eprintln!("launcher: cannot connect: {err}"))
        .ok();
    let chosen =
        shown(&mut || choose_reporting(fuzzel, &apps, &mut |why| tell(conn.as_mut(), why)));
    if chosen.as_deref().is_none_or(own_row)
        && let Some(conn) = conn.as_mut()
    {
        tell_no_window(conn);
    }
    let Some(command) = chosen else { return };
    let token = conn.as_mut().and_then(Conn::activation_token);
    if let (Some(conn), Some(token), Some(client)) = (&mut conn, &token, client) {
        tell_start(conn, client, token);
    }
    match conn.filter(|_| !own_row(&command)) {
        Some(mut conn) => {
            let start = (name_of(&apps, &command), token);
            let mut launches = Launches::new();
            let row = apps.iter().any(|app| app.command == command);
            if let Err(err) = launch::follow(&mut conn, &mut launches, &command, start, row) {
                eprintln!("launcher: cannot follow {command:?}: {err}");
            }
        }
        None => launch::run(&command, token.as_deref()),
    }
}

/// Whether the command is one of chora itself, as the chat, a theme or a
/// screenshot: it opens no window of its own and says itself what it did.
fn own_row(command: &str) -> bool {
    launch::program_name(command).starts_with("chora-")
}

/// The name of the row that `command` came from, else the program that the
/// person typed.
fn name_of(apps: &[App], command: &str) -> String {
    (apps.iter().find(|app| app.command == command))
        .map_or_else(|| launch::program_name(command), |app| app.name.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_start_is_told_to_the_look_with_its_token() {
        let core = crate::testing::FakeCore::start();
        let calls =
            core.record(|method, params| (method == "methods.call").then(|| params.to_string()));
        tell_start(&mut core.connect(CLIENT), "tiling", "t-1");
        let calls = calls.lock().unwrap();
        let call: serde_json::Value = serde_json::from_str(&calls[0]).unwrap();
        assert_eq!(call["client"], "tiling");
        assert_eq!(call["method"], STARTS_HERE);
        assert_eq!(call["params"]["token"], "t-1");
    }

    fn entry(name: &str, exec: &str) -> Entry {
        Entry {
            name: name.into(),
            exec: exec.into(),
            ..Entry::default()
        }
    }

    #[test]
    fn the_list_reads_the_flavor_then_the_shared_folder_then_the_system() {
        let shared = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../flavors/shared");
        let dirs = entry_dirs(
            Some("/flavor".into()),
            &["/none".into(), shared.clone()],
            vec!["/usr/share".into()],
        );
        assert_eq!(
            dirs,
            [PathBuf::from("/flavor"), shared, "/usr/share".into()]
        );
        let names: Vec<String> = (desktop_entry::applications_in(&dirs[1..2]).into_iter())
            .map(|entry| entry.exec)
            .collect();
        assert!(names.contains(&HELPER_PROGRAM.to_owned()), "{names:?}");
    }

    #[test]
    fn the_helper_row_names_the_helper_that_the_door_names() {
        assert_eq!(helper_of_door("atlas · idle").as_deref(), Some("atlas"));
        assert_eq!(helper_of_door("Thinking"), None, "the state of voice alone");
        assert_eq!(helper_of_door("No helper"), None);
        assert_eq!(helper_of_door("Kein Helfer"), None);
        assert_eq!(helper_of_door("  "), None);
        let list = apps(
            [
                entry("Chat with a helper", "chora-chat"),
                entry("Zed", "foot"),
            ],
            "foot",
            |_| true,
        );
        let names: Vec<String> = helper_named(list, "atlas")
            .into_iter()
            .map(|a| a.name)
            .collect();
        assert_eq!(names, ["Chat with a helper (atlas)", "Zed"]);
    }

    #[test]
    fn the_helper_row_stands_first_and_the_flavor_rows_last() {
        let list = apps(
            [
                entry("Dark theme", "chora-tiling --launch look dark"),
                entry("Chat with a helper", "chora-chat"),
                entry("Zed", "foot"),
                entry("Edit settings", "chora-tiling --launch settings"),
                entry("Alpha", "foot --alpha"),
                entry("Shot", "chora-tiling --launch screenshot"),
            ],
            "foot",
            |_| true,
        );
        let names: Vec<String> = tiling_order(list).into_iter().map(|a| a.name).collect();
        assert_eq!(
            names,
            [
                "Chat with a helper",
                "Alpha",
                "Shot",
                "Zed",
                "Dark theme",
                "Edit settings"
            ]
        );
    }

    #[test]
    fn the_row_without_a_window_says_so_and_runs_nothing_rtmr2_5() {
        let rows = [no_window_row(Language::En), no_window_row(Language::De)];
        assert_eq!(rows[0].name, "No window to move");
        assert_eq!(rows[1].name, "Kein Fenster zum Verschieben");
        let list = vec![rows[0].clone()];
        for line in ["No window to move", "window to"] {
            assert_eq!(
                answer(&list, line, None, |_| false),
                Answer::Closed,
                "{line}"
            );
        }
    }

    #[test]
    fn the_rows_that_move_a_window_are_the_give_rows_only() {
        let list = apps(
            [
                entry(
                    "Move window to the xp desktop",
                    "chora-tiling --launch give xp",
                ),
                entry("Dark theme", "chora-tiling --launch look dark"),
                entry("Edit settings", "chora-tiling --launch settings"),
                entry("Give", "give xp"),
            ],
            "foot",
            |_| true,
        );
        let names: Vec<String> = without_moves(list).into_iter().map(|a| a.name).collect();
        assert_eq!(names, ["Dark theme", "Edit settings", "Give"]);
    }

    fn on_path(program: &str) -> bool {
        matches!(program, "foot" | "shot" | "look" | "pad" | "htop")
    }

    fn list() -> Vec<App> {
        apps(
            [
                entry("Screenshot", "shot"),
                entry("terminal", "foot"),
                Entry {
                    keywords: vec!["Theme".into(), "colour".into()],
                    ..entry("Dark theme", "look dark")
                },
                Entry {
                    keywords: vec!["theme".into()],
                    ..entry("Light theme", "look light")
                },
                Entry {
                    generic: "Text Editor".into(),
                    ..entry("Pad", "/chora-no-such-dir/pad")
                },
                Entry {
                    generic: "Text Editor".into(),
                    ..entry("Notes", "pad --notes")
                },
                entry("Writer", "libreoffice --writer"),
                Entry {
                    hidden: true,
                    ..entry("Hidden", "foot")
                },
                Entry {
                    terminal: true,
                    ..entry("Monitor", "htop")
                },
                entry("Screenshot", "foot --second"),
            ],
            "foot",
            on_path,
        )
    }

    /// A person who looks for a terminal does not know the name Foot. Of two
    /// entries with one name the first counts, whatever the other is.
    #[test]
    fn a_row_says_what_the_program_is() {
        let of = |name: &str, generic: &str| Entry {
            generic: generic.into(),
            ..entry(name, "foot")
        };
        let entries = [
            of("Foot", "Terminal"),
            of("Foot", ""),
            of("Web Browser", "Browser"),
            of("Pad", ""),
        ];
        let rows = apps(entries, "foot", on_path);
        let names: Vec<_> = rows.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, ["Foot (Terminal)", "Pad", "Web Browser"]);
        let chosen = answer(&rows, "Foot (Terminal)", None, on_path);
        assert_eq!(chosen, Answer::Run("foot".into()));
    }

    /// The review of 12-24: the list offered the server and the client of
    /// foot and the picture viewer of `ImageMagick`, which open nothing.
    #[test]
    fn the_list_offers_no_program_that_opens_nothing_alone() {
        let entries = [
            entry("Foot", "foot"),
            entry("Foot Server", "foot --server"),
            entry("Foot Client", "footclient"),
            entry(
                "ImageMagick (color depth=q16)",
                "/usr/bin/display-im6.q16 -nostdin",
            ),
            entry("Displays", "displays"),
        ];
        let names: Vec<String> = (apps(entries, "foot", |_| true).into_iter())
            .map(|app| app.name)
            .collect();
        assert_eq!(names, ["Displays", "Foot"]);
    }

    #[test]
    fn the_list_is_sorted_and_holds_only_installed_programs() {
        let list = list();
        let names: Vec<&str> = list.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Dark theme",
                "Light theme",
                "Monitor",
                "Notes (Text Editor)",
                "Screenshot",
                "terminal"
            ]
        );
        assert_ne!(names[0], "Screenshot");
        assert_eq!(list[2].command, "foot -e htop");
        assert_eq!(list[4].command, "shot");
    }

    #[test]
    fn a_row_runs_its_program_and_no_text_closes() {
        let list = list();
        assert_eq!(
            answer(&list, "Screenshot\n", None, on_path),
            Answer::Run("shot".into())
        );
        assert_eq!(answer(&list, "  ", None, on_path), Answer::Closed);
    }

    #[test]
    fn text_finds_programs_by_their_words() {
        let list = list();
        assert_eq!(
            answer(&list, "editor", None, on_path),
            Answer::Run("pad --notes".into())
        );
        let Answer::Narrow(found) = answer(&list, "THEME", None, on_path) else {
            panic!("two programs")
        };
        let names: Vec<&str> = found.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, ["Dark theme", "Light theme"]);
    }

    /// `thunar` and Return started the preferences: fuzzel puts the shorter
    /// name first.
    #[test]
    fn a_program_comes_before_its_settings_page() {
        let page = |name: &str| Entry {
            categories: vec!["Settings".into()],
            keywords: vec!["disk".into()],
            ..entry(name, "foot --page")
        };
        let list = apps(
            [
                page("Thunar Preferences"),
                Entry {
                    plain_name: "Thunar File Manager".into(),
                    ..entry("Dateimanager Thunar", "foot")
                },
                page("Display"),
            ],
            "foot",
            on_path,
        );
        let dir = crate::testing::TempDir::new("launcher-order");
        let rows: Vec<&App> = list.iter().collect();
        let order = Order::of(dir.path(), None, &rows).unwrap();
        let text = std::fs::read_to_string(&order.0).unwrap();
        assert_eq!(text, "Dateimanager Thunar|1\nDisplay|1\n");
        assert!(Order::of(dir.path(), None, &rows[..1]).is_none(), "no page");
        let found = |text| match answer(&list, text, None, on_path) {
            Answer::Narrow(found) => found.iter().map(|a| a.name.clone()).collect(),
            other => vec![format!("{other:?}")],
        };
        assert_eq!(
            found("thunar"),
            ["Dateimanager Thunar", "Thunar Preferences"]
        );
        assert_eq!(found("dis"), ["Display", "Thunar Preferences"]);
    }

    #[test]
    fn text_that_is_a_command_runs_and_other_text_finds_nothing() {
        let list = list();
        assert_eq!(
            answer(&list, "foot -e top", None, on_path),
            Answer::Run("foot -e top".into())
        );
        assert_eq!(
            answer(&list, "zzqq", None, on_path),
            Answer::Nothing("zzqq".into())
        );
        let notice = nothing_found("zzqq");
        assert_eq!(notice, "Nothing found for \"zzqq\"");
        assert_eq!(
            answer(&list, &notice, Some(&notice), on_path),
            Answer::Closed
        );
    }

    /// A stand-in for fuzzel with the shell code `body`.
    fn stand_in(name: &str, body: &str) -> (crate::testing::TempDir, Vec<String>) {
        let dir = crate::testing::TempDir::new(name);
        std::fs::create_dir_all(&dir).unwrap();
        let code = format!("cat >/dev/null\n{body}");
        crate::testing::stand_ins(&dir, &[("fuzzel", &code)]);
        let command = vec![dir.join("fuzzel").to_string_lossy().into_owned()];
        (dir, command)
    }

    /// The rows that fuzzel gets on stdin carry the icon name of the desktop
    /// entry (`label\0icon\x1fNAME`, the rofi syntax of fuzzel's dmenu), a
    /// row of an entry without one stays plain text, and the label that
    /// fuzzel prints back finds the same program.
    #[test]
    fn the_rows_carry_the_icon_of_their_entry() {
        let apps = apps(
            [
                Entry {
                    icon: "accessories-text-editor".into(),
                    ..entry("Pad", "pad")
                },
                entry("Screenshot", "shot"),
            ],
            "foot",
            on_path,
        );
        let (dir, fuzzel) = stand_in("chora-launcher-icons", "");
        let rows = dir.join("rows");
        let code = format!("cat >'{}'\necho Pad", rows.display());
        crate::testing::stand_ins(&dir, &[("fuzzel", &code)]);
        let got = choose_reporting(&fuzzel, &apps, &mut |_| {});
        assert_eq!(got.as_deref(), Some("pad"));
        assert_eq!(
            std::fs::read_to_string(&rows).unwrap(),
            "Pad\0icon\x1faccessories-text-editor\nScreenshot"
        );
    }

    fn reports(fuzzel: &[String]) -> (Option<String>, Vec<String>) {
        let mut said = Vec::new();
        let got = choose_reporting(fuzzel, &list(), &mut |line| said.push(line.to_owned()));
        (got, said)
    }

    #[test]
    fn a_launcher_that_fails_says_why_once() {
        let (_dir, fuzzel) = stand_in(
            "chora-launcher-fail",
            "echo ' err: config.c:17: [colors].prompt: invalid key' >&2; echo ' err: second' >&2; exit 1",
        );
        let (got, said) = reports(&fuzzel);
        assert_eq!(got, None);
        assert_eq!(said, ["Run could not start: [colors].prompt: invalid key"]);
    }

    #[test]
    fn an_err_line_after_a_warning_is_the_reason() {
        let (_dir, fuzzel) = stand_in(
            "chora-launcher-warn-err",
            "echo 'warn: something' >&2; echo ' err: bad ini' >&2; exit 1",
        );
        let (got, said) = reports(&fuzzel);
        assert_eq!(got, None);
        assert_eq!(said, ["Run could not start: bad ini"]);
    }

    #[test]
    fn a_warning_then_escape_stays_silent() {
        let (_dir, fuzzel) = stand_in(
            "chora-launcher-warn-escape",
            "echo 'warning: [colors].prompt ignored' >&2; exit 1",
        );
        assert_eq!(reports(&fuzzel), (None, vec![]));
    }

    #[test]
    fn a_launcher_that_cannot_spawn_says_so() {
        let (got, said) = reports(&["/chora-no-such-dir/fuzzel".to_owned()]);
        assert_eq!(got, None);
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(said[0].starts_with("Run could not start: "), "{said:?}");
    }

    /// A fuzzel that rejects the config file of the look (1.9.2 has no
    /// `prompt`) exits at once with an err line; the launcher then asks
    /// again without the config instead of showing nothing (rtr1-3).
    #[test]
    fn a_config_that_fuzzel_rejects_is_left_out() {
        let (_dir, mut fuzzel) = stand_in(
            "chora-launcher-config",
            "case \" $* \" in *\" --config \"*) echo ' err: config.c:866: x.ini:5: [colors].prompt: not a valid option: prompt' >&2; exit 1;; esac; echo Screenshot",
        );
        fuzzel.extend(["--config".to_owned(), "/run/chora-mc/fuzzel.ini".to_owned()]);
        assert_eq!(reports(&fuzzel), (Some("shot".to_owned()), vec![]));
    }

    /// The list counts its rows, and a fuzzel that knows no count shows the
    /// list all the same.
    #[test]
    fn the_list_counts_its_rows_where_fuzzel_can() {
        let (_dir, mut fuzzel) = stand_in(
            "chora-launcher-count",
            "case \" $* \" in *\" --counter \"*) echo 'error: --counter: invalid option' >&2; exit 1;; esac; echo Screenshot",
        );
        assert_eq!(counting(fuzzel.clone()), fuzzel, "no config, no way back");
        fuzzel.extend(["--config".to_owned(), "/run/chora-mc/fuzzel.ini".to_owned()]);
        let counted = counting(fuzzel);
        assert_eq!(counted.last().map(String::as_str), Some("--counter"));
        assert_eq!(reports(&counted), (Some("shot".to_owned()), vec![]));
    }

    /// Without a config the failure is the failure: it is said once.
    #[test]
    fn a_failure_without_a_config_is_still_said() {
        let (_dir, mut fuzzel) = stand_in(
            "chora-launcher-no-config",
            "echo ' err: no display' >&2; exit 1",
        );
        fuzzel.extend(["--config".to_owned(), "/run/chora-mc/fuzzel.ini".to_owned()]);
        let (got, said) = reports(&fuzzel);
        assert_eq!(got, None);
        assert_eq!(said, ["Run could not start: no display"]);
    }

    #[test]
    fn a_cancel_stays_silent() {
        let (_dir, fuzzel) = stand_in("chora-launcher-cancel", "exit 1");
        assert_eq!(reports(&fuzzel), (None, vec![]));
    }

    #[test]
    fn a_choice_runs_and_says_nothing() {
        let (_dir, fuzzel) = stand_in("chora-launcher-ok", "echo Screenshot");
        assert_eq!(reports(&fuzzel), (Some("shot".to_owned()), vec![]));
    }
}
