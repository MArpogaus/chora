//! The one program the core starts: the startup command (D30). It gets
//! the environment of the core, with `WAYLAND_DISPLAY` and `CHORA_SOCKET`
//! of this compositor and without the variables of a host session. Every
//! other program comes from `choractl run` or a systemd unit outside the
//! core (D42); the core forks nothing else (gate check 7 of 0.7).

use std::{
    ffi::OsStr,
    path::Path,
    process::{Child, Command, ExitStatus},
};

use crate::state::State;

use smithay::reexports::rustix::process::{Resource, Rlimit, getrlimit, setrlimit};

/// Starts the startup command with the environment of this compositor.
pub fn start(argv: &[String], wayland: &OsStr, socket: &Path) -> std::io::Result<Child> {
    let (program, rest) = argv
        .split_first()
        .ok_or_else(|| std::io::Error::other("no program"))?;
    let mut command = Command::new(program);
    command
        .args(rest)
        .env("WAYLAND_DISPLAY", wayland)
        .env(chora_scene::ipc::SOCKET_ENV, socket);
    for variable in chora_scene::ipc::HOST_VARIABLES {
        command.env_remove(variable);
    }
    command.spawn()
}

/// Lets the core hold as many descriptors as the system allows it: each
/// client, each memory pool and each plane of a buffer takes one, and at
/// the common limit of 1024 no program connects any more. Only after the
/// startup command, which keeps the limit that chora got: a program with
/// `select` breaks on more.
pub fn raise_descriptor_limit() {
    let limits = getrlimit(Resource::Nofile);
    let most = Rlimit {
        current: limits.maximum,
        ..limits
    };
    if let Err(err) = setrlimit(Resource::Nofile, most) {
        tracing::warn!(%err, "the limit of descriptors stays");
    }
}

/// Waits for the started child in a thread, so that it never stays a
/// zombie, logs how it ended, and hands the status to the event loop.
pub fn reap(child: Child, argv: &[String], ended: calloop::channel::Sender<ExitStatus>) {
    let argv = argv.to_vec();
    std::thread::spawn(move || {
        if let Ok(status) = wait(child, &argv) {
            let _ = ended.send(status);
        }
    });
}

/// Waits for the child and logs its exit status or signal with its
/// command line: a warning only when it failed, since a startup command
/// that starts units, as `chora-flavor` does, ends with success.
fn wait(mut child: Child, argv: &[String]) -> std::io::Result<ExitStatus> {
    let status = child.wait();
    let how = status
        .as_ref()
        .map_or_else(ToString::to_string, ToString::to_string);
    if status.as_ref().is_ok_and(ExitStatus::success) {
        ended(&how, argv);
    } else {
        failed(&how, argv);
    }
    status
}

fn ended(status: &str, argv: &[String]) {
    tracing::info!(status, ?argv, "the startup command ended");
}

fn failed(status: &str, argv: &[String]) {
    tracing::warn!(status, ?argv, "the startup command ended");
}

/// The process that started `pid`, from `/proc/PID/stat`: the fourth field,
/// counted behind the name of the program, which can hold any character.
pub fn parent_of(pid: i32) -> Option<i32> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let (_, rest) = stat.rsplit_once(')')?;
    rest.split_whitespace().nth(1)?.parse().ok()
}

/// The name of a process that still runs; a zombie runs no more.
pub fn running(pid: i32) -> Option<String> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let (name, rest) = stat.split_once('(')?.1.rsplit_once(") ")?;
    (!rest.starts_with(['Z', 'X'])).then(|| name.to_owned())
}

/// Whether the core quits after its startup command ended: it failed, no
/// client said hello since the core started and no window is open. A
/// window manager that does not start, for example on an unknown flag,
/// otherwise leaves a black screen with no hint (#57). A window manager
/// that said hello and then crashes leaves the core running.
pub fn quits_after(state: &State, status: ExitStatus) -> bool {
    !status.success() && !state.ipc.greeted && state.windows.is_empty()
}

#[cfg(test)]
mod tests {
    use std::{fs, os::unix::process::ExitStatusExt as _, path::Path, process::ExitStatus};

    use crate::testing::Core;

    /// A failed startup command ends the core while no client said hello,
    /// and only then (#57).
    #[test]
    fn a_failed_start_without_clients_quits() {
        let mut core = Core::new();
        let failed = ExitStatus::from_raw(2 << 8);
        assert!(super::quits_after(&core.state, failed));
        assert!(!super::quits_after(&core.state, ExitStatus::from_raw(0)));
        let _anonymous = core.connect();
        assert!(super::quits_after(&core.state, failed));
        let _wm = core.named("wm");
        assert!(!super::quits_after(&core.state, failed));
    }

    /// A window manager that said hello and then crashes keeps the core,
    /// also with no window open (only a bar runs).
    #[test]
    fn a_crash_after_hello_keeps_the_core() {
        let mut core = Core::new();
        let wm = core.named("wm");
        drop(wm);
        core.dispatch();
        core.dispatch();
        assert_eq!(core.state.ipc.conn_ids(), [] as [u64; 0]);
        assert!(!super::quits_after(
            &core.state,
            ExitStatus::from_raw(2 << 8)
        ));
    }

    /// A window manager that crashes in a session with windows leaves the
    /// core running, also when no other client said hello.
    #[test]
    fn a_failed_start_with_windows_keeps_the_core() {
        let mut core = Core::new();
        core.add_output("HDMI-1", (800, 600));
        let mut wayland = crate::testing::wayland::Wayland::connect(&mut core);
        let _window = wayland.toplevel(&mut core, "foot");
        assert!(!super::quits_after(
            &core.state,
            ExitStatus::from_raw(2 << 8)
        ));
    }

    /// The status of a startup command that ends reaches the log, as a
    /// warning only when it failed: `chora-flavor` ends at each login.
    #[test]
    fn wait_logs_and_returns_the_exit_status_and_signal() {
        let path = chora_scene::testing::run_dir().join("startup.log");
        let file = std::sync::Arc::new(fs::File::create(&path).unwrap());
        let _log =
            tracing::subscriber::set_default(tracing_subscriber::fmt().with_writer(file).finish());
        let run = |script: &str| {
            let argv = ["sh", "-c", script].map(String::from);
            let child = super::start(&argv, "wayland-test".as_ref(), Path::new("/tmp/x")).unwrap();
            super::wait(child, &argv).unwrap()
        };
        assert!(run("exit 0").success());
        assert_eq!(run("exit 3").code(), Some(3));
        assert_eq!(run("kill -TERM $$").signal(), Some(15));
        let log = fs::read_to_string(&path).unwrap();
        let count = |word| log.matches(word).count();
        assert_eq!((count(" INFO"), count(" WARN")), (1, 2), "{log}");
    }

    /// Fork and exec sites of production code.
    const FORK_NEEDLES: [&str; 5] = ["Command::new", "posix_spawn", "execv(", "execve(", "fork("];

    /// Every `.rs` file under `dir`, recursively.
    fn sources(dir: &Path) -> Vec<std::path::PathBuf> {
        let mut found = Vec::new();
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                found.extend(sources(&path));
            } else if path.extension().is_some_and(|e| e == "rs") {
                found.push(path);
            }
        }
        found
    }

    /// Gate check 7 of 0.7: no fork, `Command::new` or spawn of a process
    /// in `crates/chora/src` except the startup command in this file. The
    /// production code of a file ends at its first test module.
    #[test]
    fn the_core_forks_nothing_but_its_startup_command() {
        let src = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut sites = Vec::new();
        for path in sources(&src) {
            if path.file_name().is_some_and(|n| n == "process.rs") {
                continue;
            }
            let text = fs::read_to_string(&path).unwrap();
            let production = production_code(&text);
            sites.extend(
                FORK_NEEDLES
                    .iter()
                    .filter(|needle| production.contains(**needle))
                    .map(|needle| format!("{}: {needle}", path.display())),
            );
        }
        assert!(sites.is_empty(), "sites: {sites:#?}");
    }

    /// The lines of production code: a file ends where a test module
    /// opens, not at a lone `#[cfg(test)]` that decorates one item.
    fn production_code(text: &str) -> String {
        let opens = |l: &str| {
            let t = l.trim_start();
            (t.starts_with("mod ") || t.starts_with("pub mod "))
                && (t.contains("tests") || t.contains("testing"))
        };
        let lines: Vec<&str> = text.lines().collect();
        for i in 0..lines.len() {
            if !lines[i].contains("#[cfg(test)]") {
                continue;
            }
            if opens(lines[i]) {
                return lines[..i].join("\n");
            }
            let mut j = i + 1;
            while j < lines.len() && lines[j].trim().is_empty() {
                j += 1;
            }
            if j < lines.len() && opens(lines[j]) {
                return lines[..i].join("\n");
            }
        }
        text.to_string()
    }

    #[test]
    fn production_code_cuts_at_test_modules_only() {
        let text =
            "fn a() {}\n#[cfg(test)]\nfn gated() {}\n#[cfg(test)]\nmod tests {}\nCommand::new\n";
        assert_eq!(
            production_code(text),
            "fn a() {}\n#[cfg(test)]\nfn gated() {}",
            "the scan keeps decorated items and stops at the module"
        );
    }
}
