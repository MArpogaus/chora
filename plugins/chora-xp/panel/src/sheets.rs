//! The SVG files of the XP theme that the pictures of the panel name.

use chora_draw::theme::Sheet;

/// The XP artwork: start button, start menu, notification area.
pub const WINXP: Sheet = Sheet("winxp/winxp.svg");
/// The task buttons.
pub const TASKS: Sheet = Sheet("winxp/tasks.svg");

#[cfg(test)]
pub(crate) mod tests {
    use std::path::PathBuf;

    pub use chora_draw::testing::{
        ICON_SIZES, Ink, clipped_text_findings, draw, icon_size_findings, rgb, runs,
        xp_theme as theme_dir,
    };
    use chora_draw::theme::Theme;
    use chora_kit::icons::Icons;

    /// The theme of the source tree with the sheets of the panel.
    pub fn theme(test: &str) -> (Theme, PathBuf) {
        chora_draw::testing::theme(test, &[super::WINXP, super::TASKS])
    }

    /// The icons of the look, with those that the theme draws.
    pub fn icons() -> Icons {
        chora_draw::icons::with_drawn(&theme_dir().join("icons"))
    }
}
