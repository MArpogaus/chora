//! The launcher and the power menu in the colors of the theme of mc, so
//! that a dark page has a dark box and a light page a light one (rpx1-10).

use chora_kit::menu::{self, Style};

use crate::Mc;

/// The program that shows the Apps list with `--launch`.
pub const PROGRAM: &str = "chora-mc";

/// The style of the menus for the colors of a theme: the page for the
/// box, the text color for the rows, the faint color for the hairline and
/// behind the chosen row, and the accent for what the input matches.
fn style(colors: &std::collections::BTreeMap<String, [f64; 4]>) -> Option<Style> {
    let color = |name: &str| colors.get(name).copied();
    let text = color("text")?;
    Some(Style {
        background: color("background")?,
        text,
        muted: color("muted")?,
        accent: color("accent")?,
        selection: [color("faint")?, text],
        border: color("faint")?,
        radius: 2,
    })
}

impl Mc {
    /// The command in the look of mc, with the config of the theme that
    /// shows now ([`menu::themed`]).
    pub(crate) fn themed(&self, command: &str) -> String {
        let file = style(self.settings.value.colors()).and_then(|s| s.write(PROGRAM));
        menu::themed(PROGRAM, file.as_deref(), command)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The box of the menus has the background of the theme, the rows its
    /// text color, and a light theme gives a light box (rpx1-10).
    #[test]
    fn the_config_of_the_menus_follows_the_theme() {
        let mc = crate::testing::mc("menus-theme", [1280, 800]).0;
        let config = |colors| style(colors).unwrap().config("mc");
        let dark = config(mc.settings.value.colors());
        assert!(dark.contains("background=1c1c1cff"), "{dark}");
        assert!(dark.contains("text=d9d4c9ff"), "{dark}");
        let light = config(&mc.settings.value.themes.light);
        assert!(light.contains("background=f7f5edff"), "{light}");
    }
}
