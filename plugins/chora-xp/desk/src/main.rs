//! chora-desk: the desktop of a stacking window manager, its wallpaper and
//! its icons, as a program that the window manager starts and ends.

mod desk;

use std::process::ExitCode;

fn main() -> ExitCode {
    chora_draw::block::run(
        "chora-desk",
        chora_desk::talk::TOPIC,
        &[],
        desk::Desk::start,
    )
}
