//! chora-desk: the desktop of a stacking window manager, its wallpaper and
//! its icons, as a program that the window manager starts and ends.

mod desk;
mod log;

use std::{
    path::{Path, PathBuf},
    process::ExitCode,
    time::{Duration, Instant},
};

use chora_draw::theme::{Theme, cache_dir};
use chora_kit::{clock, runtime};
use clap::Parser;

use desk::Desk;

/// How often the program looks at the Desktop folder and the trash.
const TICK: Duration = Duration::from_secs(1);
/// The time between two frames of the fade: 60 Hz.
const FRAME: Duration = Duration::from_micros(16_667);

/// The desktop of a stacking window manager, which starts this program.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// The client name of the window manager.
    #[arg(long, value_name = "NAME")]
    manager: String,
    /// The theme directory.
    #[arg(long, value_name = "DIR")]
    theme: PathBuf,
    /// The base font family.
    #[arg(long, value_name = "NAME", default_value = "sans-serif")]
    family: String,
}

fn main() -> ExitCode {
    let args = Args::parse();
    runtime::run(chora_desk::talk::TOPIC, || {
        play(&args.manager, &args.theme, &args.family)
    })
}

/// One connection to the core, until the window manager ends.
fn play(manager: &str, dir: &Path, family: &str) -> Result<(), Box<dyn std::error::Error>> {
    let cache = cache_dir("chora-desk")?;
    let theme = Theme::load(dir, &cache, &[], family)
        .map_err(|e| format!("theme: {e}"))?
        .hard_text();
    let mut desk = Desk::start(manager, theme)?;
    let mut tick = Instant::now() + TICK;
    let mut frame = Instant::now();
    while !desk.done {
        let fades = desk.fades() && !clock::held();
        let until = if fades { frame.min(tick) } else { tick };
        desk.hear(until.saturating_duration_since(Instant::now()))?;
        let now = Instant::now();
        if desk.fades() && !clock::held() && now >= frame {
            desk.frame()?;
            frame = now + FRAME;
        }
        if now >= tick {
            desk.tick()?;
            tick = now + TICK;
        }
    }
    Ok(())
}
