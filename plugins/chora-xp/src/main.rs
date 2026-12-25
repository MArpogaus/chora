//! chora-xp: a stacking window manager in the style of Windows XP, the
//! showroom flavor of chora. Window frames, the taskbar and the start menu
//! are image nodes that the plugin rasterizes from the SVG files of the
//! Exposé theme and of the Windows XP pack. Windows wobble, minimize
//! through a magic lamp, and live on four desktops; the one cube is the
//! construct's (DB12).

#![allow(
    clippy::print_stderr,
    reason = "a plugin logs to stderr, which the session keeps"
)]

mod config;
mod context;
mod datetime;
mod defaults;
mod dialog;
mod display;
mod help;
mod launch;
mod level;
mod log;
mod popup;
mod session;
mod sheets;
mod sound;
mod sound_dialog;
mod start_dialog;
mod taskbar_dialog;
mod wm;

use std::{
    path::{Path, PathBuf},
    process::ExitCode,
    time::{Duration, Instant},
};

use crate::{config::Config, theme::Theme, wm::Wm};
use chora_desk::{icons as desktop_icons, wallpaper};
use chora_draw::{assets, icons, text, theme};
use chora_kit::{clock, runtime, settings};
use chora_panel::{apps, control, startmenu, taskbar, tooltip};
use chora_scene::{Event, ipc::ClientError};
use chora_stack::{decoration, screen, switcher, window};

use clap::Parser;

/// How often the plugin checks the clock.
const TICK: Duration = Duration::from_secs(1);
/// The time between two frames of an effect: 60 Hz.
const FRAME: Duration = Duration::from_micros(16_667);

/// The theme of the installed flavor.
const INSTALLED_THEME: &str = "/usr/share/chora/flavors/xp/theme";

/// A stacking window manager in the style of Windows XP.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// The theme directory: `flavors/xp/theme` of the source tree, or of the
    /// installed flavor. Without it, the installed flavor, else the source
    /// tree of the executable in `target/<profile>/`.
    #[arg(long, env = "CHORA_XP_THEME")]
    theme: Option<PathBuf>,
    /// The settings file. Without it, chora-xp reads
    /// $XDG_CONFIG_HOME/chora/chora-xp.yaml, by default in ~/.config, if
    /// it exists, or the default.
    #[arg(long)]
    config: Option<PathBuf>,
    /// Stretches the time of the magic lamp and of the cube by a factor,
    /// to show them slowly.
    #[arg(long, value_name = "FACTOR", default_value_t = 1.0)]
    slow_motion: f64,
    /// Manages only this output, by name, and leaves the others to other
    /// window managers; all outputs without it. Repeat it for more.
    #[arg(long = "output", value_name = "NAME")]
    outputs: Vec<String>,
}

fn main() -> ExitCode {
    chora_kit::log::init();
    let words: Vec<String> = std::env::args().skip(1).collect();
    if words.first().is_some_and(|a| a == launch::RUN_BOX) {
        launch::run_box(&words[1..]);
        return ExitCode::SUCCESS;
    }
    let args = Args::try_parse().unwrap_or_else(|err| {
        if err.kind() == clap::error::ErrorKind::UnknownArgument {
            crate::log::log_warn!(
                "--wallpaper, --clock, --terminal, --launcher, --program, \
                 --no-sounds and --file-manager moved into chora-xp.yaml (D62)"
            );
        }
        err.exit()
    });
    runtime::run(wm::NAME, || play(&args))
}

/// One connection to the core: window management until Turn Off.
///
/// Nodes of a plugin with resume outlive it for the grace time.
fn play(args: &Args) -> Result<(), Box<dyn std::error::Error>> {
    let path = settings::File::<Config>::path(args.config.clone(), "chora-xp")?;
    let settings = settings::File::<Config>::load(path, config::DEFAULT)?;
    if let Some(hint) = settings.broken().and_then(config::migration_hint) {
        crate::log::log_warn!("{hint}");
    }
    let exe = std::env::current_exe().and_then(std::fs::canonicalize).ok();
    let dir = assets::resolve(
        args.theme.clone(),
        Path::new(INSTALLED_THEME),
        exe.as_deref(),
        "flavors/xp/theme",
    );
    let cache = theme::cache_dir("chora-xp")?;
    let theme = Theme::load(&dir, &cache, &sheets::ALL, sheets::FAMILY)
        .map_err(|e| format!("theme: {e}"))?
        .hard_text();
    let mut wm = Wm::start(args.outputs.clone(), theme, settings, args.slow_motion)?;
    event_loop(&mut wm)?;
    if wm.restart {
        drop(wm);
        return Err(restart().into());
    }
    Ok(wm.leave()?)
}

/// Restart of the Turn Off dialog: the plugin runs itself again with the
/// same arguments, in the same process, so that the core and the session
/// keep it. The connection closes with the exec, and the new instance
/// adopts the windows as at any start. Returns only on an error.
fn restart() -> String {
    use std::os::unix::process::CommandExt as _;
    let mut args = std::env::args_os();
    let program = args.next().unwrap_or_else(|| "chora-xp".into());
    let err = std::process::Command::new(program).args(args).exec();
    format!("restart: {err}")
}

/// Handles events until Turn Off. In between, the clock ticks, cascades
/// of the start menu open where the pointer rests, and while an effect
/// runs, frames follow each other at 60 Hz. The frames of a recording come
/// with its steps (`clock.step`).
fn event_loop(wm: &mut Wm) -> Result<(), ClientError> {
    let mut tick = Instant::now() + TICK;
    let mut frame = Instant::now();
    while !wm.done {
        let until = if wm.animating() && !clock::held() {
            frame.min(tick)
        } else {
            tick
        };
        let until = wm
            .menu_due()
            .map_or(until, |due| until.min(clock::real(due)));
        if let Some(event) = wm.conn_event(until.saturating_duration_since(Instant::now()))? {
            let (event, next) = last_move(wm, event)?;
            runtime::dispatch(wm, event)?;
            if let Some(next) = next {
                runtime::dispatch(wm, next)?;
            }
        }
        let now = Instant::now();
        wm.menu_rest(clock::now())?;
        if wm.animating() && !clock::held() && now >= frame {
            wm.frame(clock::now())?;
            frame = now + FRAME;
        }
        if now >= tick {
            wm.tick()?;
            tick = now + TICK;
        }
    }
    Ok(())
}

/// Moves of the pointer that queued up, as during a slow redraw of a
/// drag, count as the last one: the event to handle, and the one after
/// the moves.
///
///
fn last_move(wm: &mut Wm, mut event: Event) -> Result<(Event, Option<Event>), ClientError> {
    while matches!(event, Event::PointerMoved { .. }) {
        // injected: only coalesces moves; hears drops injected ones in the handler
        match wm.conn_event(Duration::from_micros(1))? {
            Some(next @ Event::PointerMoved { .. }) => event = next, // injected: only coalesces moves; hears drops injected ones in the handler
            next => return Ok((event, next)),
        }
    }
    Ok((event, None))
}

#[cfg(test)]
mod tests {
    /// The line that a failed request leaves in the log (a guard of the
    /// move of `report` to the kit).
    #[test]
    fn report_line() {
        if chora_kit::testing::in_child() {
            chora_kit::runtime::report(crate::wm::NAME, &"no such window");
            return;
        }
        assert_eq!(
            chora_kit::testing::stderr_of("tests::report_line"),
            "chora-xp: no such window\n"
        );
    }
}
