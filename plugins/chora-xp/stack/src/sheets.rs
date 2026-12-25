//! The SVG files of the XP theme that the pictures of the windows name.

use chora_draw::theme::Sheet;

/// The window frame of Exposé.
pub const DECORATION: Sheet = Sheet("expose/decoration.svg");
/// The close button.
pub const CLOSE: Sheet = Sheet("expose/close.svg");
/// The maximize button.
pub const MAXIMIZE: Sheet = Sheet("expose/maximize.svg");
/// The minimize button.
pub const MINIMIZE: Sheet = Sheet("expose/minimize.svg");
/// The restore button of a maximized window.
pub const RESTORE: Sheet = Sheet("expose/restore.svg");
/// The XP artwork: the box of Alt+Tab.
pub const WINXP: Sheet = Sheet("winxp/winxp.svg");

#[cfg(test)]
pub(crate) mod tests {
    use std::path::PathBuf;

    pub use chora_draw::testing::{draw, rgb, xp_theme as theme_dir};
    use chora_draw::theme::Theme;
    use chora_kit::icons::Icons;

    /// The theme of the source tree with the sheets of the windows.
    pub fn theme(test: &str) -> (Theme, PathBuf) {
        chora_draw::testing::theme(
            test,
            &[
                super::DECORATION,
                super::CLOSE,
                super::MAXIMIZE,
                super::MINIMIZE,
                super::RESTORE,
                super::WINXP,
            ],
        )
    }

    /// The icons of the look, with those that the theme draws.
    pub fn icons() -> Icons {
        chora_draw::icons::with_drawn(&theme_dir().join("icons"))
    }

    #[test]
    fn frames_have_the_sizes_of_their_parts() {
        let (mut theme, cache) = theme("frames");
        let frame = theme.frame(super::DECORATION, "decoration");
        assert_eq!(frame.slice, [34.0, 40.0, 34.0, 34.0]);
        let button = theme.frame(super::CLOSE, "active");
        assert_eq!(button.slice, [3.0, 3.0, 3.0, 3.0]);
        let image = chora_draw::testing::Pixmap::load_png(&frame.image).expect("a PNG file");
        assert_eq!([image.width(), image.height()], [156, 162]);
        let _ = std::fs::remove_dir_all(cache);
    }
}
