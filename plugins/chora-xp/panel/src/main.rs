//! chora-panel: the taskbar and the start menu of a stacking window
//! manager, as a program that the window manager starts and ends.

mod panel;

use std::process::ExitCode;

fn main() -> ExitCode {
    chora_draw::block::run(
        "chora-panel",
        chora_panel::talk::TOPIC,
        &chora_panel::sheets::ALL,
        panel::Panel::start,
    )
}
