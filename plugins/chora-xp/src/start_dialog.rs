//! Customize Start Menu, which the tab Start Menu of Taskbar and Start
//! Menu Properties opens, as XP lays it out: the tab General with the size
//! of the icons and the number of programs, and the tab Advanced with the
//! places of the right column. What chora-xp lacks is gray: a browser and
//! a mail program at the top, the marks of new programs and the recent
//! documents.

use std::{collections::BTreeSet, path::PathBuf};

use crate::{
    dialog::{self, BUTTON, Control, Dialog, Hit, Page, Stroke},
    theme::{Picture, Rect, Theme},
};

/// The most programs of the left column, as on XP.
pub const MOST: u32 = 30;

/// A place of the right column.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    serde::Deserialize,
    serde::Serialize,
    schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    ControlPanel,
    Help,
    Computer,
    Documents,
    Music,
    Pictures,
    Run,
    Search,
}

impl Place {
    /// Every place in the order of the list of XP, by its name.
    const ALL: [Self; 8] = [
        Self::ControlPanel,
        Self::Help,
        Self::Computer,
        Self::Documents,
        Self::Music,
        Self::Pictures,
        Self::Run,
        Self::Search,
    ];

    /// The name in the start menu.
    pub const fn title(self) -> &'static str {
        match self {
            Self::ControlPanel => "Control Panel",
            Self::Help => "Help and Support",
            Self::Computer => "My Computer",
            Self::Documents => "My Documents",
            Self::Music => "My Music",
            Self::Pictures => "My Pictures",
            Self::Run => "Run...",
            Self::Search => "Search",
        }
    }

    /// The name in the list of the dialog.
    const fn label(self) -> &'static str {
        match self {
            Self::Run => "Run command",
            _ => self.title(),
        }
    }
}

/// How large the icons of the programs are.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize, schemars::JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Icons {
    Large,
    Small,
}

/// The settings of the start menu.
#[derive(
    Clone, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize, schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    /// The icons of the programs: 32 or 16 pixels.
    pub icons: Icons,
    /// How many programs the left column lists below the terminal and the
    /// chat, at most 30, and no more than the screen has room for.
    pub count: u32,
    /// All Programs and the Control Panel open when the pointer rests on
    /// them; off, on a click.
    pub open_on_hover: bool,
    /// The places that the right column does not show.
    pub hidden: BTreeSet<Place>,
}

/// What a click asks the window manager to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Show the page again.
    Redraw,
    /// Close without a change.
    Close,
    /// Take the settings, and close.
    Take(Settings),
}

/// The client area.
const SIZE: [i32; 2] = [352, 392];
/// The white page below the tabs.
const PAGE: Rect = [6, 27, 338, 327];
const TABS: [&str; 2] = ["General", "Advanced"];
/// The number of programs, with its arrows inside.
const COUNT: Rect = [270, 184, 54, 21];
const COUNT_SPIN: Rect = [307, 185, 16, 19];
/// The list of the places and the height of a row.
const LIST: Rect = [30, 130, 290, 144];
const ROW: i32 = 17;

/// The open dialog.
pub struct StartDialog {
    /// The window.
    pub dialog: Dialog,
    tab: usize,
    shown: Settings,
    /// The icon of a program, for the samples of both sizes.
    sample: Option<PathBuf>,
}

impl StartDialog {
    /// The dialog for the settings of the session, in the middle of a work
    /// area.
    pub fn new(settings: Settings, sample: Option<PathBuf>, area: Rect) -> Self {
        Self {
            dialog: Dialog::new("start", "Customize Start Menu", SIZE, area),
            tab: 0,
            shown: settings,
            sample,
        }
    }

    /// The page of the current tab.
    pub fn page(&self, theme: &Theme) -> Page {
        let body = dialog::face(SIZE).svg(dialog::tab_page(PAGE));
        let mut controls = dialog::tabs(theme, [PAGE[0], PAGE[1]], &TABS, self.tab);
        let body = if self.tab == 0 {
            self.general(theme, body, &mut controls)
        } else {
            self.advanced(theme, body, &mut controls)
        };
        let [w, h] = SIZE;
        controls.extend([
            Control::push("ok", "OK", [w - 2 * BUTTON[0] - 14, h - 31]).default(),
            Control::push("cancel", "Cancel", [w - BUTTON[0] - 8, h - 31]),
        ]);
        Page {
            body: Some(body),
            controls,
        }
    }

    fn general(&self, theme: &Theme, body: Picture, controls: &mut Vec<Control>) -> Picture {
        let large = self.shown.icons == Icons::Large;
        let mut body = dialog::group_box(
            theme,
            body,
            [16, 38, 318, 74],
            "Select an icon size for programs",
        );
        if let Some(icon) = &self.sample {
            body = body
                .file(icon, [44, 62, 32, 32])
                .file(icon, [196, 70, 16, 16]);
        }
        controls.extend([
            Control::radio("large", "Large icons", [86, 70, 90, ROW], large),
            Control::radio("small", "Small icons", [222, 70, 90, ROW], !large),
        ]);
        body = dialog::group_box(theme, body, [16, 122, 318, 124], "Programs");
        body = lines(
            body,
            [30, 143],
            &[
                "The Start menu lists some programs for quick access.",
                "All Programs lists every one, whatever the number is.",
            ],
        );
        body = dialog::label(
            body,
            "Number of programs on Start menu:",
            [30, 188, 230, 13],
            true,
        );
        body = body.svg(dialog::field(COUNT)).text(dialog::field_text(
            &self.shown.count.to_string(),
            dialog::BLACK,
            COUNT,
            2,
        ));
        controls.extend([
            Control::area("count", COUNT_SPIN, dialog::spin(COUNT_SPIN)),
            Control::push("clear", "Clear List", [249, 213]).enabled(false),
        ]);
        body = dialog::group_box(theme, body, [16, 258, 318, 82], "Show on Start menu");
        for (name, label, y) in [("internet", "Internet:", 280), ("mail", "E-mail:", 308)] {
            let combo = dialog::combo([190, 21], "", false);
            controls.extend([
                Control::check(name, label, [30, y + 2, 90, ROW], false).enabled(false),
                Control::area(&format!("{name}-program"), [130, y, 190, 21], combo).enabled(false),
            ]);
        }
        body
    }

    fn advanced(&self, theme: &Theme, body: Picture, controls: &mut Vec<Control>) -> Picture {
        let mut body = dialog::group_box(theme, body, [16, 38, 318, 62], "Start menu settings");
        controls.extend([
            Control::check(
                "hover",
                "Open submenus when I pause on them with my mouse",
                [30, 56, 295, ROW],
                self.shown.open_on_hover,
            ),
            Control::check(
                "new",
                "Highlight newly installed programs",
                [30, 76, 295, ROW],
                false,
            )
            .enabled(false),
        ]);
        body = dialog::label(body, "Start menu items:", [18, 111, 200, 13], true);
        body = body.svg(dialog::field(LIST));
        for (place, row) in Place::ALL.into_iter().zip(0..) {
            let rect = [LIST[0] + 6, LIST[1] + 4 + row * ROW, LIST[2] - 12, ROW];
            let shown = !self.shown.hidden.contains(&place);
            controls.push(Control::check(place.title(), place.label(), rect, shown));
        }
        body = dialog::group_box(theme, body, [16, 284, 318, 60], "Recent documents");
        controls.extend([
            Control::check(
                "recent",
                "List my most recently opened documents",
                [30, 302, 220, ROW],
                false,
            )
            .enabled(false),
            Control::push("clear-documents", "Clear List", [249, 315]).enabled(false),
        ]);
        body
    }

    /// A click on a control, by the pointer or the keyboard.
    pub fn click(&mut self, hit: &Hit) -> Outcome {
        let name = match hit {
            Hit::Close => return Outcome::Close,
            Hit::Key(name, key) if name == "count" => {
                self.step(match key {
                    Stroke::Up | Stroke::Right => 1,
                    Stroke::Down | Stroke::Left => -1,
                    Stroke::Press => 0,
                });
                return Outcome::Redraw;
            }
            Hit::Control(name, [_, y]) if name == "count" => {
                self.step(if *y < COUNT_SPIN[3] / 2 { 1 } else { -1 });
                return Outcome::Redraw;
            }
            Hit::Control(name, _) => name.as_str(),
            Hit::Key(..) => return Outcome::Redraw,
        };
        match name {
            "tab-0" => self.tab = 0,
            "tab-1" => self.tab = 1,
            "large" => self.shown.icons = Icons::Large,
            "small" => self.shown.icons = Icons::Small,
            "hover" => self.shown.open_on_hover = !self.shown.open_on_hover,
            "ok" => return Outcome::Take(self.shown.clone()),
            "cancel" => return Outcome::Close,
            _ => self.toggle(name),
        }
        Outcome::Redraw
    }

    /// Shows or hides the place of a check box.
    fn toggle(&mut self, title: &str) {
        let Some(place) = Place::ALL.into_iter().find(|p| p.title() == title) else {
            return;
        };
        if !self.shown.hidden.remove(&place) {
            self.shown.hidden.insert(place);
        }
    }

    /// The arrows of the number of programs.
    fn step(&mut self, by: i32) {
        self.shown.count = self.shown.count.saturating_add_signed(by).min(MOST);
    }
}

/// Lines of text below each other, 13 pixels apart.
fn lines(mut body: Picture, [x, y]: [i32; 2], lines: &[&str]) -> Picture {
    for (line, i) in lines.iter().zip(0..) {
        body = dialog::label(body, line, [x, y + i * 13, 296, 13], true);
    }
    body
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialog::tests::{preview, theme};

    fn open() -> StartDialog {
        StartDialog::new(
            crate::config::defaults().start_menu,
            None,
            [0, 0, 1280, 770],
        )
    }

    fn click(panel: &mut StartDialog, name: &str) -> Outcome {
        panel.click(&Hit::Control(name.into(), [1, 1]))
    }

    /// Each control changes its setting, and OK gives all of them at once.
    #[test]
    fn ok_takes_what_the_controls_say() {
        let mut panel = open();
        let old = panel.shown.clone();
        for name in [
            "small", "count", "tab-1", "hover", "Search", "Run...", "Run...",
        ] {
            assert_eq!(click(&mut panel, name), Outcome::Redraw, "{name}");
        }
        let want = Settings {
            icons: Icons::Small,
            count: old.count + 1,
            open_on_hover: !old.open_on_hover,
            hidden: [Place::Search].into(),
        };
        assert_eq!(click(&mut panel, "ok"), Outcome::Take(want));
        assert_eq!(click(&mut panel, "cancel"), Outcome::Close);
        assert_eq!(panel.click(&Hit::Close), Outcome::Close);
    }

    /// The number stays between 0 and 30, by the arrows of the field and by
    /// the keyboard.
    #[test]
    fn the_number_of_programs_has_ends() {
        let mut panel = open();
        for _ in 0..40 {
            panel.click(&Hit::Key("count".into(), Stroke::Up));
        }
        assert_eq!(panel.shown.count, MOST);
        for _ in 0..40 {
            panel.click(&Hit::Control("count".into(), [3, 15]));
        }
        assert_eq!(panel.shown.count, 0);
    }

    /// No text of the page ends in an ellipsis.
    #[test]
    fn the_texts_fit_their_places() {
        let (theme, cache) = theme("start-texts");
        let mut panel = open();
        for tab in [0, 1] {
            panel.tab = tab;
            let page = panel.page(&theme);
            let body = page.body.expect("a page has a body");
            let cut = crate::sheets::tests::clipped_text_findings(&theme, &body);
            assert!(cut.is_empty(), "{cut:?}");
        }
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn the_tabs_look_like_xp() {
        let (mut theme, cache) = theme("start-dialog");
        let mut panel = open();
        panel.sample = Some(theme.path("winxp/user.svg"));
        for (tab, name) in [(0, "customize-general"), (1, "customize-advanced")] {
            panel.tab = tab;
            let page = panel.page(&theme);
            panel.dialog.create(&mut theme, "root", page);
            preview(&mut theme, &panel.dialog, name);
        }
        let _ = std::fs::remove_dir_all(cache);
    }
}
