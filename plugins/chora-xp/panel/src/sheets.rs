//! The SVG files of the XP theme that the pictures of the panel name.

use chora_draw::theme::Sheet;

/// The XP artwork: start button, start menu, notification area.
pub const WINXP: Sheet = Sheet("winxp/winxp.svg");
/// The task buttons.
pub const TASKS: Sheet = Sheet("winxp/tasks.svg");
/// Every sheet of the panel.
pub const ALL: [Sheet; 2] = [WINXP, TASKS];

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
        chora_draw::testing::theme(test, &super::ALL)
    }

    /// The icons of the look, with those that the theme draws.
    pub fn icons() -> Icons {
        chora_draw::icons::with_drawn(&theme_dir().join("icons"))
    }

    #[test]
    fn the_start_button_is_green() {
        let (mut theme, cache) = theme("start");
        let picture = chora_draw::theme::Picture::new(100, 30).element(
            super::WINXP,
            "startbutton-normal",
            [0, 0, 100, 30],
        );
        let image = draw(&mut theme, &picture);
        let pixel = image.pixel(50, 15).expect("inside");
        assert!(pixel.green() > pixel.red() && pixel.green() > pixel.blue());
        let _ = std::fs::remove_dir_all(cache);
    }
}
