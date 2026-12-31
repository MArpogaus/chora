//! The launcher and the power menu in the glass of the space: the strong
//! tint of the theme, opaque, for they are no surfaces of the construct
//! and nothing blurs behind them.

use chora_kit::{
    glass::Material,
    menu::{self, Style},
};

use crate::{Construct, config::Theme};

/// The program that shows the Apps list with `--launch`.
pub const PROGRAM: &str = "chora-construct";

/// The radius of the box, as of a notice.
const RADIUS: u32 = 16;

/// A see-through colour over an opaque one.
fn over([r, g, b, a]: [f64; 4], ground: [f64; 4]) -> [f64; 4] {
    let mix = |c: f64, below: f64| c * a + below * (1.0 - a);
    [mix(r, ground[0]), mix(g, ground[1]), mix(b, ground[2]), 1.0]
}

fn style(theme: Theme, percent: u16) -> Style {
    let glass = Material::of(theme == Theme::Dark).opaque();
    Style {
        background: glass.strong,
        text: glass.text,
        muted: glass.muted,
        accent: glass.text,
        selection: [over(glass.select, glass.strong), glass.text],
        border: over(glass.edge_out, glass.strong),
        radius: RADIUS,
        words_at: None,
        percent,
    }
}

impl Construct {
    /// A command of the launcher or of the power menu in the theme that
    /// shows now ([`menu::themed`]).
    pub(crate) fn themed_menu(&self, command: &str) -> String {
        let config = &self.settings.value;
        let percent = config.common.system.appearance.percent();
        let file = style(config.theme(), percent).write(PROGRAM);
        let terminal = self.settings.value.terminal();
        let command = menu::themed(PROGRAM, file.as_deref(), &terminal, command);
        menu::from_door(command, self.rt.door())
    }
}

#[cfg(test)]
mod tests {
    use chora_kit::wcag::contrast;

    use super::*;

    /// The menus are the glass of the theme and every text on them reads.
    #[test]
    fn the_menus_are_glass_and_read_in_both_themes() {
        for theme in [Theme::Light, Theme::Dark] {
            let style = style(theme, 100);
            assert_eq!(style.background[3], 1.0, "{theme:?}: see-through");
            let rgb = |c: [f64; 4]| [c[0], c[1], c[2]];
            let [row, chosen] = style.selection.map(rgb);
            let ground = rgb(style.background);
            for (what, text, on) in [
                ("a row", rgb(style.text), ground),
                ("the prompt", rgb(style.muted), ground),
                ("the chosen row", chosen, row),
            ] {
                let ratio = contrast(text, on);
                assert!(ratio >= 4.5, "{theme:?}: {what} is {ratio:.2}:1");
            }
        }
        assert_ne!(style(Theme::Light, 100), style(Theme::Dark, 100));
    }
}
