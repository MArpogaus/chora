//! The keyboard of a dialog, as XP has it: Tab and Shift+Tab go from control to control, the space bar presses the one with the
//! focus, Enter presses the default button, and the arrows choose a tab, a radio button or a step of a control that its owner
//! draws. The dotted frame of the focus shows from the first key on.

use super::{Content, Control, Dialog, Hit, Kind};
use crate::theme::Theme;

use chora_scene::Command;
use std::borrow::Cow;

/// A key on a control that its owner draws, such as a list or a slider.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stroke {
    Left,
    Right,
    Up,
    Down,
    /// The space bar, or Enter without a default button.
    Press,
}

impl Stroke {
    fn arrow(key: &str) -> Option<Self> {
        Some(match key {
            "Left" => Self::Left,
            "Right" => Self::Right,
            "Up" => Self::Up,
            "Down" => Self::Down,
            _ => return None,
        })
    }

    /// One back for Left and Up, one on for Right and Down.
    pub const fn step(self) -> i64 {
        match self {
            Self::Left | Self::Up => -1,
            Self::Right | Self::Down => 1,
            Self::Press => 0,
        }
    }
}

/// The place `step` after `at` in a ring of `count`.
pub fn around(at: usize, step: i64, count: usize) -> usize {
    let count = i64::try_from(count.max(1)).unwrap_or(1);
    let next = i64::try_from(at).unwrap_or(0) + step;
    usize::try_from(next.rem_euclid(count)).unwrap_or(0)
}

impl Control {
    /// Whether Tab stops here: at the selected tab of a row, at the chosen radio button of a group, at every other control.
    const fn stop(&self) -> bool {
        self.enabled && !matches!(self.kind, Kind::Tab(false) | Kind::Radio(false))
    }

    /// The click of a control by the keyboard.
    fn pressed(&self) -> Hit {
        match self.kind {
            Kind::Area(_) | Kind::Link(_) | Kind::Slider { .. } => {
                Hit::Key(self.name.clone(), Stroke::Press)
            }
            _ => Hit::Control(self.name.clone(), [0, 0]),
        }
    }
}

impl Content {
    fn focused(&self) -> Option<&Control> {
        let name = self.focus.as_ref()?;
        self.page.controls.iter().find(|c| c.name == *name)
    }

    /// Gives the focus to a control; `cues` shows its frame.
    pub(super) fn focus_on(&mut self, theme: &mut Theme, name: &str, cues: bool) -> Vec<Command> {
        self.cues |= cues;
        let old = self.focus.replace(name.into());
        let mut commands = Vec::new();
        if let Some(old) = old.filter(|old| old != name) {
            commands.extend(self.relook(theme, &old));
        }
        commands.extend(self.relook(theme, name));
        if let Some(ok) = self.default_button().filter(|ok| self.cues && ok != name) {
            commands.extend(self.relook(theme, &ok));
        }
        commands
    }

    /// A control as it shows: while the keyboard is on a button, that one has the blue rim of the default button, and no other.
    pub(super) fn as_default<'a>(&self, control: &'a Control) -> Cow<'a, Control> {
        let button = |c: &&Control| self.cues && matches!(c.kind, Kind::Push { .. });
        let Some(focused) = self.focused().filter(button) else {
            return Cow::Borrowed(control);
        };
        let default = focused.name == control.name;
        if !matches!(control.kind, Kind::Push { default: is } if is != default) {
            return Cow::Borrowed(control);
        }
        let mut shown = control.clone();
        shown.kind = Kind::Push { default };
        Cow::Owned(shown)
    }

    /// The name of the default button.
    fn default_button(&self) -> Option<String> {
        let default = |c: &&Control| c.kind == Kind::Push { default: true };
        (self.page.controls.iter().find(default)).map(|c| c.name.clone())
    }

    /// Tab goes to the next control and Shift+Tab to the one before, around the page. The first one goes to the first control
    /// below the tabs.
    fn tab(&mut self, theme: &mut Theme, step: i64) -> Vec<Command> {
        let stops: Vec<&Control> = self.page.controls.iter().filter(|c| c.stop()).collect();
        let at = (self.focused()).and_then(|f| stops.iter().position(|c| c.name == f.name));
        let next = match at {
            Some(at) => around(at, step, stops.len()),
            None if step < 0 => stops.len().saturating_sub(1),
            None => (stops.iter())
                .position(|c| !matches!(c.kind, Kind::Tab(_)))
                .unwrap_or(0),
        };
        let Some(name) = stops.get(next).map(|c| c.name.clone()) else {
            return Vec::new();
        };
        self.focus_on(theme, &name, true)
    }

    /// Enter presses the button with the focus, else the default one, else what has the focus.
    fn enter(&self) -> Option<Hit> {
        let default = |c: &&Control| c.enabled && c.kind == Kind::Push { default: true };
        (self
            .focused()
            .filter(|c| matches!(c.kind, Kind::Push { .. })))
        .or_else(|| self.page.controls.iter().find(default))
        .or_else(|| self.focused())
        .map(Control::pressed)
    }

    /// An arrow chooses the tab or the radio button beside the one with the focus, goes to the next button or check box, and
    /// goes to the owner for a control that it draws.
    fn arrow(&mut self, theme: &mut Theme, key: Stroke) -> (Vec<Command>, Option<Hit>) {
        let Some(control) = self.focused() else {
            return (self.tab(theme, key.step()), None);
        };
        let ring = |of: fn(&Kind) -> bool| {
            let mut ring: Vec<&Control> = self.page.controls.iter().collect();
            ring.retain(|c| c.enabled && of(&c.kind));
            ring.sort_by_key(|c| (c.rect[1] / 8, c.rect[0]));
            let at = ring.iter().position(|c| c.name == control.name)?;
            Some(ring[around(at, key.step(), ring.len())].name.clone())
        };
        let next = match &control.kind {
            Kind::Tab(_) => ring(|k| matches!(k, Kind::Tab(_))),
            Kind::Radio(_) => ring(|k| matches!(k, Kind::Radio(_))),
            Kind::Area(_) | Kind::Slider { .. } => {
                return (Vec::new(), Some(Hit::Key(control.name.clone(), key)));
            }
            Kind::Push { .. } | Kind::Check(_) | Kind::Link(_) => {
                return (self.tab(theme, key.step()), None);
            }
        };
        let Some(next) = next else {
            return (Vec::new(), None);
        };
        let commands = self.focus_on(theme, &next, true);
        (commands, Some(Hit::Control(next, [0, 0])))
    }

    fn key(&mut self, theme: &mut Theme, key: &str) -> (Vec<Command>, Option<Hit>) {
        match key {
            "Tab" => (self.tab(theme, 1), None),
            "ISO_Left_Tab" => (self.tab(theme, -1), None),
            "space" => (Vec::new(), self.focused().map(Control::pressed)),
            "Return" | "KP_Enter" => (Vec::new(), self.enter()),
            _ => match Stroke::arrow(key) {
                Some(key) => self.arrow(theme, key),
                None => (Vec::new(), None),
            },
        }
    }
}

impl Dialog {
    /// A key while the dialog has the keyboard: what changes, and what it clicked.
    pub fn key(&mut self, theme: &mut Theme, key: &str) -> (Vec<Command>, Option<Hit>) {
        self.content.key(theme, key)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{preview, theme};
    use super::super::{Page, face, tabs};
    use super::*;

    fn dialog(theme: &mut Theme) -> Dialog {
        let mut dialog = Dialog::new("k", "Test", [398, 316], [0, 0, 1280, 800]);
        let mut controls = tabs(theme, [6, 27], &["One", "Two"], 0);
        controls.extend([
            Control::check("lock", "Lock the taskbar", [24, 60, 160, 17], true),
            Control::check("off", "Off", [24, 80, 160, 17], true).enabled(false),
            Control::radio("a", "Start menu", [24, 100, 160, 17], true),
            Control::radio("b", "Classic Start menu", [24, 120, 160, 17], false),
            Control::area("list", [24, 150, 100, 60], face([100, 60])),
            Control::push("ok", "OK", [156, 285]).default(),
            Control::push("cancel", "Cancel", [237, 285]),
        ]);
        let body = Some(face([398, 316]));
        dialog.create(theme, "root", Page { body, controls });
        dialog
    }

    /// What a row of keys clicks, the last one.
    fn hit(dialog: &mut Dialog, theme: &mut Theme, keys: &[&str]) -> Option<Hit> {
        let mut last = None;
        for key in keys {
            last = dialog.key(theme, key).1;
        }
        last
    }

    fn control(name: &str) -> Hit {
        Hit::Control(name.into(), [0, 0])
    }

    /// Enter presses OK wherever the focus is, but on a button it presses that one.
    #[test]
    fn enter_presses_the_default_button_or_the_one_with_the_focus() {
        let (mut theme, cache) = theme("key-enter");
        let mut d = dialog(&mut theme);
        assert_eq!(hit(&mut d, &mut theme, &["Return"]), Some(control("ok")));
        assert_eq!(
            hit(&mut d, &mut theme, &["Tab", "Return"]),
            Some(control("ok"))
        );
        let back = ["ISO_Left_Tab", "ISO_Left_Tab"];
        assert_eq!(hit(&mut d, &mut theme, &back), None);
        assert_eq!(d.content.focus.as_deref(), Some("cancel"), "around the end");
        assert_eq!(
            hit(&mut d, &mut theme, &["Return"]),
            Some(control("cancel"))
        );
        let shown = |d: &Dialog, name: &str| {
            let control = d.content.page.controls.iter().find(|c| c.name == name);
            d.content.as_default(control.unwrap()).kind.clone()
        };
        assert_eq!(shown(&d, "cancel"), Kind::Push { default: true });
        assert_eq!(shown(&d, "ok"), Kind::Push { default: false });
        let _ = std::fs::remove_dir_all(cache);
    }

    /// Tab skips what is disabled and stops once in a group of radio buttons.
    #[test]
    fn tab_goes_from_control_to_control() {
        let (mut theme, cache) = theme("key-tab");
        let mut d = dialog(&mut theme);
        let mut seen = Vec::new();
        for _ in 0..7 {
            let (commands, _) = d.key(&mut theme, "Tab");
            assert!(!commands.is_empty(), "the frame of the focus moves");
            seen.push(d.content.focus.clone().unwrap());
        }
        assert_eq!(seen, ["lock", "a", "list", "ok", "cancel", "tab-0", "lock"]);
        d.key(&mut theme, "Tab");
        preview(&mut theme, &d, "key-tab");
        let _ = std::fs::remove_dir_all(cache);
    }

    /// The space bar flips a check box, the arrows choose a radio button and a tab, and a control that its owner draws gets them.
    #[test]
    fn space_and_the_arrows_work_the_control_with_the_focus() {
        let (mut theme, cache) = theme("key-space");
        let mut d = dialog(&mut theme);
        assert_eq!(hit(&mut d, &mut theme, &["space"]), None, "no focus yet");
        assert_eq!(
            hit(&mut d, &mut theme, &["Tab", "space"]),
            Some(control("lock"))
        );
        assert_eq!(
            hit(&mut d, &mut theme, &["Tab", "Down"]),
            Some(control("b"))
        );
        d.content.focus = Some("list".into());
        let key = |key| Some(Hit::Key("list".into(), key));
        assert_eq!(hit(&mut d, &mut theme, &["Down"]), key(Stroke::Down));
        assert_eq!(hit(&mut d, &mut theme, &["space"]), key(Stroke::Press));
        d.content.focus = Some("tab-0".into());
        assert_eq!(hit(&mut d, &mut theme, &["Right"]), Some(control("tab-1")));
        let _ = std::fs::remove_dir_all(cache);
    }
}
