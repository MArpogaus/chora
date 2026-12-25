//! The SVG files of the XP theme that the pictures of the plugin name.

use chora_draw::theme::{Sheet, Theme};
use chora_kit::icons::Icons;

pub use chora_panel::sheets::{TASKS, WINXP};
pub use chora_stack::sheets::{CLOSE, DECORATION, MAXIMIZE, MINIMIZE, RESTORE};

/// All of them, for [`chora_draw::theme::Theme::load`].
pub const ALL: [Sheet; 7] = [DECORATION, CLOSE, MAXIMIZE, MINIMIZE, RESTORE, WINXP, TASKS];

/// The family of the text of the theme.
pub const FAMILY: &str = "Tahoma";

/// The icons of the look: those of an installed icon theme of XP first,
/// then the ones that the `theme` draws, then any other installed.
pub fn icons(theme: &Theme) -> Icons {
    crate::icons::with_drawn(&theme.path("icons"))
}

#[cfg(test)]
pub mod tests {
    use std::path::PathBuf;

    pub use chora_draw::testing::{clipped_text_findings, xp_theme as theme_dir};

    use super::*;

    /// The theme of the source tree with every sheet.
    pub fn theme(test: &str) -> (Theme, PathBuf) {
        chora_draw::testing::theme(test, &ALL)
    }
}
