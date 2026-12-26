//! The Control Panel as a window, laid out as XP's: menus, toolbar and
//! address bar, the blue pane with its two boxes, and beside it either the
//! categories (Category View), the tasks and icons of one category, or an
//! icon for each dialog (Classic View).
//!
//! Every category, task and icon opens a dialog of chora-xp; a category of
//! XP without one is left out. What the window cannot do is gray.

mod draw;

use std::{
    collections::HashMap,
    path::PathBuf,
    time::{Duration, Instant},
};

use chora_kit::icons::Icons;
use chora_panel::{
    apps::Kind,
    control::{self, Setting},
};

use crate::{
    context::{Act, Entry},
    dialog::{Click, Dialog, Hit, Page},
    theme::{Rect, Theme},
};

/// The title of the window, also on its task button.
pub const TITLE: &str = "Control Panel";
/// The icon of the window and of its task button.
pub const ICON: &str = "preferences-system";
/// The client area, as on XP.
const SIZE: [i32; 2] = [676, 479];
/// Two clicks on an icon within this time open it.
const DOUBLE_CLICK: Duration = Duration::from_millis(500);

/// A task of a category: its words, and the dialog and the tab it opens.
struct Task {
    words: &'static str,
    setting: Setting,
    tab: usize,
}

/// A category of the Control Panel.
struct Category {
    title: &'static str,
    icon: &'static str,
    /// The tasks; a category without one opens its dialog at once, as Add
    /// or Remove Programs does on XP.
    tasks: &'static [Task],
    /// The dialogs of the category.
    settings: &'static [Setting],
}

/// The categories of XP that chora-xp has a dialog for, in the order of XP.
const CATEGORIES: [Category; 4] = [
    Category {
        title: "Appearance and Themes",
        icon: "preferences-desktop-theme",
        tasks: &[
            Task {
                words: "Change the desktop background",
                setting: Setting::Display,
                tab: 1,
            },
            Task {
                words: "Change the effects and dark mode",
                setting: Setting::Display,
                tab: 3,
            },
            Task {
                words: "Change the screen resolution",
                setting: Setting::Display,
                tab: 4,
            },
        ],
        settings: &[Setting::Display, Setting::Taskbar],
    },
    Category {
        title: "Add or Remove Programs",
        icon: "system-software-install",
        tasks: &[],
        settings: &[Setting::Defaults],
    },
    Category {
        title: "Date, Time, Language, and Regional Options",
        icon: "x-office-calendar",
        tasks: &[Task {
            words: "Show the date, the time and the time zone",
            setting: Setting::DateTime,
            tab: 0,
        }],
        settings: &[Setting::DateTime],
    },
    Category {
        title: "Sounds, Speech, and Audio Devices",
        icon: "audio-volume-medium",
        tasks: &[
            Task {
                words: "Adjust the system volume",
                setting: Setting::Sounds,
                tab: 0,
            },
            Task {
                words: "Change the sound scheme",
                setting: Setting::Sounds,
                tab: 1,
            },
        ],
        settings: &[Setting::Sounds],
    },
];

/// What the window shows beside its pane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    /// Pick a category.
    Categories,
    /// The tasks and the icons of a category, by index.
    Category(usize),
    /// An icon for each dialog.
    Classic,
}

/// A row of the menus of the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    /// File > Close.
    Close,
    /// View > Category View.
    Categories,
    /// View > Classic View.
    Classic,
    /// Help > Help and Support Center.
    Help,
}

/// What a click asks the window manager to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Open a dialog, on a tab if one is named.
    Open(Setting, Option<usize>),
    /// Open Help and Support.
    Help,
    /// Open My Computer in the file manager.
    Computer,
    /// Open the home folder there, as Search of the start menu does.
    Search,
}

/// An icon of the Classic View.
struct Item {
    title: String,
    icon: String,
    setting: Setting,
}

/// The open window.
pub struct ControlPanel {
    /// The window.
    pub dialog: Dialog,
    /// What it shows.
    pub view: View,
    /// The category that Forward shows again.
    ahead: Option<usize>,
    /// The boxes of the pane that are folded: Control Panel and See Also.
    folded: [bool; 2],
    items: Vec<Item>,
    /// The chosen icon of the Classic View, and when a click chose it.
    chosen: Option<(usize, Instant)>,
    /// The files of the icons, by name and size.
    art: HashMap<(String, i32), PathBuf>,
}

impl ControlPanel {
    /// The window on a view, in the middle of a work area.
    pub fn new(view: View, icons: &mut Icons, area: Rect) -> Self {
        let items: Vec<Item> = (control::menu().into_iter())
            .filter_map(|node| match node.kind {
                Kind::Pick(setting) => Some(Item {
                    title: node.title,
                    icon: node.icon,
                    setting,
                }),
                _ => None,
            })
            .collect();
        let names = (items.iter().map(|item| item.icon.as_str()))
            .chain(CATEGORIES.iter().map(|category| category.icon))
            .chain(draw::ICONS);
        let mut art = HashMap::new();
        for (name, size) in names.flat_map(|name| [16_i32, 24, 32, 48].map(|size| (name, size))) {
            if let Some(file) = icons.find_sized(name, size.unsigned_abs()) {
                art.insert((name.to_owned(), size), file);
            }
        }
        let icon = art.get(&(ICON.into(), 16)).cloned();
        Self {
            dialog: Dialog::window("control", TITLE, icon, (SIZE, area)),
            view,
            ahead: None,
            folded: [false; 2],
            items,
            chosen: None,
            art,
        }
    }

    /// The page of the view.
    pub fn page(&self, theme: &Theme) -> Page {
        draw::page(self, theme)
    }

    /// The view for the next time: the categories, or the Classic View.
    pub fn kept(&self) -> View {
        match self.view {
            View::Classic => View::Classic,
            _ => View::Categories,
        }
    }

    /// Shows a view; Forward then leads nowhere.
    fn show(&mut self, view: View) {
        self.view = view;
        self.ahead = None;
        self.chosen = None;
    }

    /// Shows the view that a row of the menus or a link names.
    pub fn switch(&mut self, classic: bool) {
        self.show(if classic {
            View::Classic
        } else {
            View::Categories
        });
    }

    /// A click on a control, by the pointer or the keyboard.
    pub fn click(&mut self, hit: &Hit, now: Instant) -> Click<Ask> {
        match hit {
            Hit::Close => Click::Close,
            Hit::Key(name, _) => self.open(name),
            Hit::Control(name, _) => match number(name, "item-") {
                Some(i) if self.view == View::Classic => self.choose(i, now),
                _ => self.open(name),
            },
        }
    }

    /// A click on an icon of the Classic View chooses it, and the second
    /// one of a double click opens it.
    fn choose(&mut self, i: usize, now: Instant) -> Click<Ask> {
        let before = self.chosen.replace((i, now));
        let double = before.is_some_and(|(b, at)| b == i && now.duration_since(at) < DOUBLE_CLICK);
        if double {
            return self.open(&format!("item-{i}"));
        }
        Click::Redraw
    }

    /// Does what a control says.
    fn open(&mut self, name: &str) -> Click<Ask> {
        if let Some(i) = number(name, "category-") {
            return self.open_category(i);
        }
        if let Some(i) = number(name, "item-") {
            let setting = self.settings().get(i).cloned();
            return setting.map_or(Click::Redraw, |to| Click::Own(Ask::Open(to, None)));
        }
        if let (Some(i), View::Category(at)) = (number(name, "task-"), self.view) {
            return CATEGORIES[at].tasks.get(i).map_or(Click::Redraw, |task| {
                Click::Own(Ask::Open(task.setting.clone(), Some(task.tab)))
            });
        }
        if let Some(i) = number(name, "fold-").filter(|i| *i < 2) {
            self.folded[i] = !self.folded[i];
            return Click::Redraw;
        }
        match name {
            "switch" => self.switch(self.view != View::Classic),
            "back" => self.back(),
            "forward" => {
                if let Some(i) = self.ahead.take() {
                    self.view = View::Category(i);
                }
            }
            "help" => return Click::Own(Ask::Help),
            "up" => return Click::Own(Ask::Computer),
            "search" => return Click::Own(Ask::Search),
            "menu-File" | "menu-View" | "menu-Help" => return self.menu(name),
            _ => {}
        }
        Click::Redraw
    }

    /// Back to the categories; Forward leads to the category again.
    const fn back(&mut self) {
        if let View::Category(i) = self.view {
            self.view = View::Categories;
            self.ahead = Some(i);
        }
    }

    fn open_category(&mut self, i: usize) -> Click<Ask> {
        let Some(category) = CATEGORIES.get(i) else {
            return Click::Redraw;
        };
        if category.tasks.is_empty() {
            return Click::Own(Ask::Open(category.settings[0].clone(), None));
        }
        self.show(View::Category(i));
        Click::Redraw
    }

    /// The dialogs of the icons that the view shows.
    fn settings(&self) -> Vec<Setting> {
        match self.view {
            View::Categories => Vec::new(),
            View::Category(i) => CATEGORIES[i].settings.to_vec(),
            View::Classic => self.items.iter().map(|item| item.setting.clone()).collect(),
        }
    }

    /// A menu of the menu bar.
    fn menu(&self, name: &str) -> Click<Ask> {
        let row = |title: &str, row| Entry::item(title, Act::Control(row));
        let classic = self.view == View::Classic;
        let entries = match name {
            "menu-File" => vec![row("Close", Row::Close)],
            "menu-View" => vec![
                row("Category View", Row::Categories).checked(!classic),
                row("Classic View", Row::Classic).checked(classic),
            ],
            _ => vec![row("Help and Support Center", Row::Help)],
        };
        let [x, y, _, h] = draw::menu_rect(name);
        Click::List([x, y, 0, h], entries)
    }
}

/// The number at the end of the name of a control.
fn number(name: &str, prefix: &str) -> Option<usize> {
    name.strip_prefix(prefix)?.parse().ok()
}

#[cfg(test)]
mod tests;
