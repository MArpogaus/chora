//! Set Program Access and Defaults, as XP has it since Service Pack 1: for
//! each kind of program a list of the installed ones, of which the chosen
//! one is the default. chora has one kind, the terminal, and the choice
//! holds in every look (`programs.terminal`).

use chora_kit::rows::Terminals;

use crate::{
    dialog::{self, Click, Control, Dialog, Hit, Page},
    theme::{Rect, Theme},
};

/// The title of the window.
pub const TITLE: &str = "Set Program Access and Defaults";
/// The width of the client area, the top of the first choice and the
/// height of each.
const WIDTH: i32 = 345;
const TOP: i32 = 64;
const ROW: i32 = 22;
/// The space below the last choice in its frame, and below the frame.
const END: i32 = 10;
const FOOTER: i32 = 45;

/// The open dialog.
pub struct DefaultsDialog {
    /// The window.
    pub dialog: Dialog,
    terminals: Terminals,
}

/// The y below the choices.
fn end(terminals: &Terminals) -> i32 {
    let rows = i32::try_from(terminals.installed.len().max(1)).unwrap_or(1);
    TOP + rows * ROW + END
}

impl DefaultsDialog {
    /// The dialog for the installed terminals and the one that starts, in
    /// the middle of a work area.
    pub fn new(terminals: Terminals, area: Rect) -> Self {
        let size = [WIDTH, end(&terminals) + FOOTER];
        Self {
            dialog: Dialog::new("defaults", TITLE, size, area),
            terminals,
        }
    }

    /// The choices and OK and Cancel.
    pub fn page(&self, theme: &Theme) -> Page {
        let size = [WIDTH, end(&self.terminals) + FOOTER];
        let frame = [11, 12, WIDTH - 22, end(&self.terminals) - 12];
        let body = dialog::group_box(theme, dialog::face(size), frame, "Terminal");
        let known = !self.terminals.installed.is_empty();
        let words = if known {
            "Choose the terminal program of every view:"
        } else {
            "No terminal program that chora knows is installed."
        };
        let body = dialog::label(body, words, [23, 36, WIDTH - 46, 13], known);
        let rows = self.terminals.installed.iter().zip(0..);
        let mut controls: Vec<Control> = rows
            .map(|(terminal, i)| {
                let rect = [23, TOP + i * ROW, WIDTH - 46, 17];
                let on = terminal.program == self.terminals.program;
                Control::radio(terminal.program, terminal.name, rect, on)
            })
            .collect();
        controls.extend(dialog::footer([size[0] - 11, size[1] - 34], None));
        Page {
            body: Some(body),
            controls,
        }
    }

    /// A click: a radio button takes its program, OK asks for the chosen
    /// one, Cancel and the close button close without it.
    pub fn click(&mut self, hit: &Hit) -> Click<String> {
        let name = match hit {
            Hit::Control(name, _) => name.as_str(),
            Hit::Close => return Click::Close,
            Hit::Key(..) => return Click::Redraw,
        };
        match name {
            "ok" => return Click::Own(self.terminals.program.clone()),
            "cancel" => return Click::Close,
            _ => {}
        }
        let installed = |known: &&&chora_kit::terminal::Terminal| known.program == name;
        if let Some(chosen) = self.terminals.installed.iter().find(installed) {
            chosen.program.clone_into(&mut self.terminals.program);
        }
        Click::Redraw
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialog::tests::{preview, theme};

    fn open(installed: &[&str], program: &str) -> DefaultsDialog {
        let terminals = Terminals {
            installed: chora_kit::terminal::installed(|p| installed.contains(&p)),
            program: program.into(),
        };
        DefaultsDialog::new(terminals, [0, 0, 1280, 770])
    }

    fn click(panel: &mut DefaultsDialog, name: &str) -> Click<String> {
        panel.click(&Hit::Control(name.into(), [1, 1]))
    }

    #[test]
    fn ok_takes_the_chosen_terminal() {
        let mut panel = open(&["foot", "kitty"], "foot");
        assert_eq!(click(&mut panel, "kitty"), Click::Redraw);
        assert_eq!(click(&mut panel, "ok"), Click::Own("kitty".into()));
        assert_eq!(click(&mut panel, "cancel"), Click::Close);
        assert_eq!(panel.click(&Hit::Close), Click::Close);
    }

    #[test]
    fn the_dialog_lists_what_is_installed() {
        let (mut theme, cache) = theme("defaults");
        for (name, installed) in [
            ("defaults", &["foot", "kitty", "konsole", "xterm"][..]),
            ("defaults-none", &[]),
        ] {
            let mut panel = open(installed, "foot");
            let page = panel.page(&theme);
            let radios = page
                .controls
                .iter()
                .filter(|c| installed.contains(&c.name.as_str()));
            assert_eq!(radios.count(), installed.len());
            let body = page.body.as_ref().expect("a page has a body");
            let cut = crate::sheets::tests::clipped_text_findings(&theme, body);
            assert!(cut.is_empty(), "{cut:?}");
            panel.dialog.create(&mut theme, "root", page);
            preview(&mut theme, &panel.dialog, name);
        }
        let _ = std::fs::remove_dir_all(cache);
    }
}
