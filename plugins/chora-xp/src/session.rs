//! XP's Log Off and Turn off computer dialogs: a dark blue title
//! band with the flag, a light blue band with the big buttons, and Cancel
//! below. They sit in the middle of the overlay root of an output, above a
//! clear shield that takes the clicks outside. The measurements follow the
//! XP screenshots and `SessionDialogView.qml` of the reference.

use chora_kit::zoom;
use chora_scene::{Command, InputMode, NodeKind, PropsUpdate, text_meta};

use crate::{
    decoration::TITLE_SHADOW,
    dialog::around,
    text::{Font, Text},
    theme::{Picture, Rect, Theme},
};

/// The dialog with its one pixel black border.
pub const SIZE: [i32; 2] = [314, 200];
/// The big buttons: the icon and the label below it.
const BUTTON: [i32; 2] = [76, 54];
const ICON: i32 = 33;
const ICON_Y: i32 = 81;
/// The place of Cancel, larger than its face so that it is easy to hit.
const CANCEL: Rect = [234, 164, 72, 28];
/// The face of Cancel in its place, in the size of XP.
const CANCEL_FACE: Rect = [10, 5, 58, 18];
const GROUP: &str = "xp-session";
const SHIELD: &str = "xp-session-shield";
const DIALOG: &str = "xp-session-dialog";
const FRAME: &str = "xp-session-frame";

/// Which dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Log Off: Lock, in the place of Switch User, and Log Off.
    LogOff,
    /// Turn off computer: Stand By, Turn Off and Restart, as in XP.
    TurnOff,
}

/// What a button of a dialog does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    /// Locks the screen with the shared power script.
    Lock,
    /// Runs the command of the settings, by default the shared power
    /// script.
    LogOff,
    /// Runs the command of the settings, by default `systemctl suspend`.
    StandBy,
    /// Runs the command of the settings, by default the shared power
    /// script.
    TurnOff,
    /// Runs the command of the settings, by default the shared power
    /// script.
    Restart,
    /// Closes the dialog.
    Cancel,
}

/// A button of a dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Button {
    /// What it does.
    pub choice: Choice,
    /// The label.
    pub title: &'static str,
    /// The icon file of the theme, none for Cancel.
    pub icon: Option<&'static str>,
    /// A disabled button looks pale and does nothing.
    pub enabled: bool,
    /// The rectangle in the dialog.
    pub rect: Rect,
}

/// A button as the table lists it: the choice, the label, the icon file,
/// whether it is enabled, and the left edge of its icon.
type Spec = (Choice, &'static str, &'static str, bool, i32);

/// The buttons of a dialog, Cancel last. Stand By is enabled only when its
/// command is on `$PATH`. chora has no second session to switch to, so Lock
/// stands where XP has Switch User.
///
/// The left edges of the icons are those of XP's screenshots.
pub fn buttons(mode: Mode, suspend: bool) -> Vec<Button> {
    let list: &[Spec] = match mode {
        Mode::LogOff => &[
            (Choice::Lock, "Lock", "winxp/lock.svg", true, 84),
            (Choice::LogOff, "Log Off", "winxp/log-off.svg", true, 199),
        ],
        Mode::TurnOff => &[
            (
                Choice::StandBy,
                "Stand By",
                "winxp/stand-by.svg",
                suspend,
                55,
            ),
            (Choice::TurnOff, "Turn Off", "winxp/turn-off.svg", true, 141),
            (Choice::Restart, "Restart", "winxp/restart.svg", true, 226),
        ],
    };
    let mut out: Vec<Button> = list
        .iter()
        .map(|&(choice, title, icon, enabled, x)| Button {
            choice,
            title,
            icon: Some(icon),
            enabled,
            rect: [x - (BUTTON[0] - ICON) / 2, ICON_Y, BUTTON[0], BUTTON[1]],
        })
        .collect();
    out.push(Button {
        choice: Choice::Cancel,
        title: "Cancel",
        icon: None,
        enabled: true,
        rect: CANCEL,
    });
    out
}

/// The top-left corner of the dialog in the middle of an output.
pub fn center([w, h]: [i32; 2], zoom: f64) -> [i32; 2] {
    let [_, _, dw, dh] = zoom::pixels([0, 0, SIZE[0], SIZE[1]], zoom);
    [(w - dw) / 2, (h - dh) / 2]
}

/// An open dialog.
pub struct Dialog {
    /// The output it shows on.
    pub output: String,
    mode: Mode,
    /// The size of the output.
    size: [i32; 2],
    origin: [i32; 2],
    /// The factor of the text size of the person.
    zoom: f64,
    buttons: Vec<Button>,
    hovered: Option<usize>,
    pressed: Option<usize>,
    /// The button that the keyboard chose.
    focus: Option<usize>,
}

impl Dialog {
    /// The node that holds the keyboard while the dialog shows, so that
    /// Escape cancels it.
    pub const FOCUS: &'static str = GROUP;

    /// A dialog in the middle of an output of a size.
    pub fn new(mode: Mode, output: &str, size: [i32; 2], suspend: bool) -> Self {
        Self {
            output: output.into(),
            mode,
            size,
            origin: center(size, 1.0),
            zoom: 1.0,
            buttons: buttons(mode, suspend),
            hovered: None,
            pressed: None,
            focus: None,
        }
    }

    /// The dialog in a text size of the person.
    #[must_use]
    pub fn sized(mut self, zoom: f64) -> Self {
        self.zoom = zoom;
        self.origin = center(self.size, zoom);
        self
    }

    /// Whether a node belongs to a dialog.
    pub fn owns(node: &str) -> bool {
        node.starts_with(GROUP)
    }

    /// Creates the shield, the dialog and its buttons on the overlay root
    /// of the output.
    /// Clear, so that the desktop shows through; it takes the
    /// clicks outside the dialog.
    pub fn create(&self, theme: &mut Theme) -> Vec<Command> {
        let title = title(self.mode);
        let frame = Picture::new(SIZE[0], SIZE[1])
            .file(&theme.path("winxp/dialog.svg"), [0, 0, SIZE[0], SIZE[1]])
            .text(Text::new(
                title,
                Font::Dialog,
                [255, 255, 255, 255],
                [13, 1, 250, 43],
            ))
            .file(&theme.path("winxp/start-mark.svg"), [269, 5, 38, 38]);
        let size = self.size.map(f64::from);
        let mut commands = vec![
            Command::Create {
                id: GROUP.into(),
                kind: NodeKind::Group,
                parent: format!("screen:{}", self.output),
                props: PropsUpdate::default(),
            },
            Command::Create {
                id: SHIELD.into(),
                kind: NodeKind::Rect,
                parent: GROUP.into(),
                props: PropsUpdate {
                    size: Some(size),
                    color: Some([0.0, 0.0, 0.0, 0.0]),
                    input: Some(InputMode::Accept),
                    ..PropsUpdate::default()
                },
            },
            Command::Create {
                id: DIALOG.into(),
                kind: NodeKind::Group,
                parent: GROUP.into(),
                props: PropsUpdate {
                    transform: Some(zoom::at(self.origin.map(f64::from), self.zoom)),
                    ..PropsUpdate::default()
                },
            },
            Command::Create {
                id: FRAME.into(),
                kind: NodeKind::Image,
                parent: DIALOG.into(),
                props: PropsUpdate {
                    image: Some(theme.render(&frame)),
                    ..PropsUpdate::default()
                },
            },
        ];
        commands.extend((0..self.buttons.len()).map(|i| self.create_button(theme, i)));
        commands
    }

    fn create_button(&self, theme: &mut Theme, i: usize) -> Command {
        let button = &self.buttons[i];
        Command::Create {
            id: button_id(i),
            kind: NodeKind::Image,
            parent: DIALOG.into(),
            props: PropsUpdate {
                image: Some(self.render(theme, i)),
                meta: Some(text_meta(button.title)),
                ..PropsUpdate::at([button.rect[0], button.rect[1]])
            },
        }
    }

    /// Removes the dialog.
    pub fn remove() -> Command {
        Command::Remove {
            id: GROUP.into(),
            to: None,
        }
    }

    /// A button lights up under the pointer.
    pub fn hover(&mut self, theme: &mut Theme, node: &str, on: bool) -> Vec<Command> {
        let Some(i) = self.button_of(node) else {
            return Vec::new();
        };
        if on {
            self.hovered = Some(i);
        } else if self.hovered == Some(i) {
            self.hovered = None;
        }
        vec![self.look(theme, i)]
    }

    /// A press: on a button it goes down, on the dialog nothing happens.
    /// `None` for a press outside the dialog, which closes it.
    /// A disabled button is part of the dialog too.
    pub fn press(&mut self, theme: &mut Theme, node: &str) -> Option<Vec<Command>> {
        if let Some(i) = self.button_of(node) {
            self.pressed = Some(i);
            return Some(vec![self.look(theme, i)]);
        }
        (node == FRAME || node.starts_with("xp-session-button-")).then(Vec::new)
    }

    /// The choice of the button that went down, if the pointer is still on
    /// it, in output coordinates.
    pub fn release(
        &mut self,
        theme: &mut Theme,
        [px, py]: [f64; 2],
    ) -> (Vec<Command>, Option<Choice>) {
        let Some(index) = self.pressed.take() else {
            return (Vec::new(), None);
        };
        let [x, y, w, h] = self.buttons[index].rect;
        let [px, py] = [
            (px - f64::from(self.origin[0])) / self.zoom,
            (py - f64::from(self.origin[1])) / self.zoom,
        ];
        let inside = (f64::from(x)..f64::from(x + w)).contains(&px)
            && (f64::from(y)..f64::from(y + h)).contains(&py);
        (
            vec![self.look(theme, index)],
            inside.then_some(self.buttons[index].choice),
        )
    }

    /// A key: Tab and the arrows light the next button up, Enter and the
    /// space bar choose the lit one. No button is lit at first, so that
    /// Enter alone ends no session.
    pub fn key(&mut self, theme: &mut Theme, key: &str) -> (Vec<Command>, Option<Choice>) {
        let step = match key {
            "Tab" | "Right" | "Down" => 1,
            "ISO_Left_Tab" | "Left" | "Up" => -1,
            "Return" | "KP_Enter" | "space" => {
                return (Vec::new(), self.focus.map(|i| self.buttons[i].choice));
            }
            _ => return (Vec::new(), None),
        };
        let stops: Vec<usize> = (0..self.buttons.len())
            .filter(|i| self.buttons[*i].enabled)
            .collect();
        let at = self.focus.and_then(|f| stops.iter().position(|i| *i == f));
        let next = match at {
            Some(at) => around(at, step, stops.len()),
            None if step < 0 => stops.len() - 1,
            None => 0,
        };
        let old = self.focus.replace(stops[next]);
        let looks = [old, self.focus].into_iter().flatten();
        (looks.map(|i| self.look(theme, i)).collect(), None)
    }

    fn button_of(&self, node: &str) -> Option<usize> {
        let i: usize = node.strip_prefix("xp-session-button-")?.parse().ok()?;
        (i < self.buttons.len() && self.buttons[i].enabled).then_some(i)
    }

    fn look(&self, theme: &mut Theme, i: usize) -> Command {
        Command::Update {
            id: button_id(i),
            props: PropsUpdate {
                image: Some(self.render(theme, i)),
                ..PropsUpdate::default()
            },
        }
    }

    /// A button: the icon with its label, or Cancel, normal, under the
    /// pointer, down or disabled.
    fn render(&self, theme: &mut Theme, i: usize) -> String {
        let button = &self.buttons[i];
        let [_, _, w, h] = button.rect;
        let under = self.hovered == Some(i);
        let down = self.pressed == Some(i) && under;
        let hovered = under || self.focus == Some(i);
        let shift = i32::from(down);
        let file = |name: &str| theme.path(name);
        let picture = match button.icon {
            None => {
                let face = match (down, hovered) {
                    (true, _) => "winxp/dialog-button-pressed.svg",
                    (false, true) => "winxp/dialog-button-hover.svg",
                    (false, false) => "winxp/dialog-button.svg",
                };
                let mut line = CANCEL_FACE;
                line[0] += shift;
                line[1] += shift;
                Picture::new(w, h)
                    .file(&file(face), CANCEL_FACE)
                    .text(Text::new(button.title, Font::Ui, [0, 0, 0, 255], line).centered())
            }
            Some(icon) => {
                let rect = [(w - ICON) / 2 + shift, shift, ICON, ICON];
                let mut picture = Picture::new(w, h).file(&file(icon), rect);
                let overlay = if !button.enabled {
                    Some("winxp/dialog-icon-disabled.svg")
                } else if hovered && !down {
                    Some("winxp/dialog-icon-hover.svg")
                } else {
                    None
                };
                if let Some(overlay) = overlay {
                    picture = picture.file(&file(overlay), rect);
                }
                let color = if button.enabled {
                    [255, 255, 255, 255]
                } else {
                    [178, 196, 240, 255]
                };
                let mut label =
                    Text::new(button.title, Font::BodyBold, color, [0, 37, w, 16]).centered();
                if button.enabled {
                    label = label.shadow(TITLE_SHADOW);
                }
                picture.text(label)
            }
        };
        theme.render(&picture)
    }
}

fn button_id(i: usize) -> String {
    format!("xp-session-button-{i}")
}

/// Runs a shell command of the settings in a thread, since polkit may ask
/// first and the loop must go on. A failure only logs.
pub fn run(command: String) {
    drop(std::thread::spawn(
        move || match std::process::Command::new("sh")
            .args(["-c", &command])
            .status()
        {
            Ok(status) if !status.success() => crate::log::log_warn!("{command}: {status}"),
            Ok(_) => {}
            Err(err) => crate::log::log_error!("{command}: {err}"),
        },
    ));
}

/// The title of the dialog of a mode.
fn title(mode: Mode) -> &'static str {
    match mode {
        Mode::LogOff => "Log Off",
        Mode::TurnOff => "Turn off computer",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_titles_do_not_name_windows() {
        assert_eq!(title(Mode::LogOff), "Log Off");
        assert_eq!(title(Mode::TurnOff), "Turn off computer");
    }

    #[test]
    fn cancel_has_the_face_of_xp_in_a_larger_place() {
        let [x, y, w, h] = CANCEL_FACE;
        assert_eq!([CANCEL[0] + x, CANCEL[1] + y, w, h], [244, 169, 58, 18]);
        assert!(CANCEL[0] + CANCEL[2] <= SIZE[0] - 8 && CANCEL[1] + CANCEL[3] <= SIZE[1] - 8);
    }

    /// Stand By is disabled without a way to suspend.
    #[test]
    fn the_buttons_sit_where_xp_has_them() {
        let turn_off = buttons(Mode::TurnOff, true);
        let lefts: Vec<i32> = turn_off.iter().map(|b| b.rect[0]).collect();
        assert_eq!(lefts, [55 - 21, 141 - 21, 226 - 21, 234]);
        let titles = |mode| {
            buttons(mode, true)
                .iter()
                .map(|b| b.title)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            titles(Mode::TurnOff),
            ["Stand By", "Turn Off", "Restart", "Cancel"]
        );
        assert_eq!(titles(Mode::LogOff), ["Lock", "Log Off", "Cancel"]);
        assert!(!buttons(Mode::TurnOff, false)[0].enabled);
    }

    #[test]
    fn every_caption_of_a_big_button_fits_it_at_14_px() {
        let (theme, cache) = crate::dialog::tests::theme("session-captions");
        for mode in [Mode::LogOff, Mode::TurnOff] {
            for button in buttons(mode, true).iter().filter(|b| b.icon.is_some()) {
                let width = theme.text_width(button.title, Font::BodyBold);
                assert!(
                    width <= f64::from(button.rect[2]),
                    "{} is {width} px wide in a button of {}",
                    button.title,
                    button.rect[2]
                );
            }
        }
        assert!(theme.fonts().size(Font::BodyBold) >= 14);
        let _ = std::fs::remove_dir_all(cache);
    }

    /// A caption is centered in its button.
    #[test]
    fn neighbouring_captions_of_the_big_buttons_keep_4_px_apart_rxm1_1() {
        let (theme, cache) = crate::dialog::tests::theme("session-gaps");
        for mode in [Mode::LogOff, Mode::TurnOff] {
            let big: Vec<Button> = buttons(mode, true)
                .into_iter()
                .filter(|b| b.icon.is_some())
                .collect();
            for pair in big.windows(2) {
                let edge = |b: &Button, side: f64| {
                    let [x, _, w, _] = b.rect;
                    let half = theme.text_width(b.title, Font::BodyBold) / 2.0;
                    f64::from(x) + f64::from(w) / 2.0 + side * half
                };
                let gap = edge(&pair[1], -1.0) - edge(&pair[0], 1.0);
                assert!(
                    gap >= 4.0,
                    "{} and {} are {gap:.1} px apart, XP leaves a visible gap of 4 or more",
                    pair[0].title,
                    pair[1].title
                );
            }
        }
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn the_dialog_sits_in_the_middle() {
        assert_eq!(center([1280, 800], 1.0), [483, 300]);
        assert_eq!(center([1280, 800], 1.5), [404, 250]);
    }

    #[test]
    fn disabled_buttons_take_no_press() {
        let dialog = Dialog::new(Mode::TurnOff, "o", [800, 600], false);
        assert_eq!(dialog.button_of("xp-session-button-0"), None);
        assert_eq!(dialog.button_of("xp-session-button-1"), Some(1));
        assert_eq!(dialog.button_of("xp-session-button-9"), None);
        assert!(Dialog::owns(SHIELD));
    }
}
