//! The SVG files of the XP theme that the pictures of the plugin name.

use chora_draw::theme::{Sheet, Theme};
use chora_kit::icons::Icons;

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
/// The XP artwork: start button, start menu, notification area.
pub const WINXP: Sheet = Sheet("winxp/winxp.svg");
/// The task buttons.
pub const TASKS: Sheet = Sheet("winxp/tasks.svg");

/// All of them, for [`chora_draw::theme::Theme::load`].
pub const ALL: [Sheet; 7] = [DECORATION, CLOSE, MAXIMIZE, MINIMIZE, RESTORE, WINXP, TASKS];

/// The family of the text of the theme.
pub const FAMILY: &str = "Tahoma";

/// The icons of the look: those of an installed icon theme of XP first,
/// then the ones that the `theme` draws, then any other installed.
pub fn icons(theme: &Theme) -> Icons {
    icons_in(&theme.path("icons"))
}

fn icons_in(drawn: &std::path::Path) -> Icons {
    let drawn = std::path::absolute(drawn).unwrap_or_else(|_| drawn.into());
    let mut order = crate::icons::THEMES.map(String::from).to_vec();
    order.insert(2, drawn.display().to_string());
    Icons::new(order)
}

#[cfg(test)]
pub mod tests {
    use std::path::{Path, PathBuf};

    pub use chora_draw::testing::{
        ICON_SIZES, Ink, clipped_text_findings, draw, icon_size_findings, rgb, runs,
        xp_theme as theme_dir,
    };
    use chora_draw::theme::Picture;
    use resvg::tiny_skia::Pixmap;

    use super::*;

    /// The theme of the source tree, with a cache of its own for each
    /// call, so that tests in parallel never share one, whatever `test`
    /// they pass.
    pub fn theme(test: &str) -> (Theme, PathBuf) {
        let cache = chora_kit::testing::TempDir::unmade(&format!("chora-xp-{test}")).keep();
        let theme = Theme::load(&theme_dir(), &cache, &ALL, FAMILY);
        (theme.expect("the theme loads"), cache)
    }

    /// The icons of the look, with those that the theme of the source tree
    /// draws.
    pub fn icons() -> Icons {
        icons_in(&theme_dir().join("icons"))
    }

    #[test]
    fn frames_have_the_sizes_of_their_parts() {
        let (mut theme, cache) = theme("frames");
        let frame = theme.frame(DECORATION, "decoration");
        assert_eq!(frame.slice, [34.0, 40.0, 34.0, 34.0]);
        let button = theme.frame(CLOSE, "active");
        assert_eq!(button.slice, [3.0, 3.0, 3.0, 3.0]);
        let image = Pixmap::load_png(&frame.image).expect("a PNG file");
        assert_eq!([image.width(), image.height()], [156, 162]);
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn the_start_button_is_green() {
        let (mut theme, cache) = theme("start");
        let picture = Picture::new(100, 30).element(WINXP, "startbutton-normal", [0, 0, 100, 30]);
        let image = Pixmap::load_png(theme.render(&picture)).expect("a PNG file");
        let pixel = image.pixel(50, 15).expect("inside");
        assert!(pixel.green() > pixel.red() && pixel.green() > pixel.blue());
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn a_second_theme_of_one_test_name_keeps_the_files_of_the_first() {
        let (mut first, first_cache) = theme("one-name");
        let picture = Picture::new(100, 30).element(WINXP, "startbutton-normal", [0, 0, 100, 30]);
        let file = first.render(&picture);
        let (_second, second_cache) = theme("one-name");
        let _ = std::fs::remove_dir_all(second_cache);
        let kept = Path::new(&file).exists();
        let _ = std::fs::remove_dir_all(first_cache);
        assert!(kept, "{file} went with the cache of the second theme");
    }
}
