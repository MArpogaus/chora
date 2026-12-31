//! The settings of every look in mc: the rows of [`chora_kit::rows`] in the
//! margin column, in the place and the style of the key list. A choice is
//! its two words, the one that holds in the color of the text; the volume
//! is the track of the Volume door, the text size and the terminal
//! their name and its place among the others. A click on a word takes it, one on the name
//! the next one, a drag on
//! the track sets the level; the arrows do the same while the page holds
//! the keyboard, which it takes from a window and gives back.

use chora_kit::{
    rows::{Act, Change, Control, List, Now, Row, places::sounding},
    words::Language,
};
use chora_scene::ipc::ClientError;

use crate::{
    Mc, config, keys,
    level::Bar,
    region::{Content, FULL_LIST_WORDS, Item, Kind, Put, Region},
};

/// The space from the first word of a choice to the second.
const SECOND: f64 = 92.0;
/// The length of the track of the volume.
const TRACK: f64 = 120.0;

/// The open settings.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Rows {
    list: List,
}

/// Makes a text of the settings: the end of its id, its words, and whether
/// it has the color of the text.
type Line<'a> = dyn Fn(String, &str, bool) -> Item + 'a;

/// The keys of the settings and what they do.
fn hints(language: Language) -> [[&'static str; 2]; 3] {
    let words = match language {
        Language::En => ["Choose", "Change", "Close"],
        Language::De => ["Wählen", "Ändern", "Schließen"],
    };
    [
        ["\u{2191}\u{2009}\u{2193}", words[0]],
        ["\u{2190}\u{2009}\u{2192}", words[1]],
        ["Esc", words[2]],
    ]
}

impl Mc {
    /// The length of the track of the volume in the text size of the person.
    pub(crate) fn rows_track(&self) -> f64 {
        TRACK * self.settings.value.zoom()
    }

    fn rows_now(&self) -> Now {
        let config = &self.settings.value;
        let dark = config.theme() == config::Theme::Dark;
        let list = self.rows.unwrap_or_default().list;
        Now::of(
            &config.common.system,
            dark,
            self.volume_reading,
            ("foot", list),
        )
    }

    /// The hit token of the row that the keys act on.
    pub(crate) fn rows_hit(&self) -> Option<String> {
        self.rows
            .map(|open| format!("row:{}", open.list.marked().id()))
    }

    /// The items of the open settings, which stand where the key list does.
    pub(crate) fn rows_items(
        &self,
        slot: i32,
        content: &Content,
        region: Region,
        open: Rows,
    ) -> Vec<Item> {
        let language = Language::of_session();
        let id = format!("{}-settings", self.region_id(region));
        let title = match language {
            Language::En => "Settings",
            Language::De => "Einstellungen",
        };
        let head = self.content_type(content, true).props(title);
        let mut items = vec![Item {
            put: Put::FootRule,
            ..Item::text(format!("{id}-title"), slot, head, true)
        }];
        let quiet = self.content_type(content, false);
        let mut strong = quiet.clone();
        strong.color = (self.settings.value.colors().get("text").copied()).unwrap_or(quiet.color);
        let line = |name: String, text: &str, on: bool| {
            let mut props = if on { &strong } else { &quiet }.props(text);
            props.weight = Some(if on { 500 } else { props.weight.unwrap_or(400) });
            Item::text(format!("{id}-{name}"), slot, props, false)
        };
        for row in Row::ALL {
            items.extend(self.row_items(row, row == open.list.marked(), &line));
        }
        for (i, [key, words]) in hints(language).into_iter().enumerate() {
            let gap = self.settings.value.scale().baseline;
            items.push(Item {
                put: Put::Foot,
                before: if i == 0 { gap } else { 0.0 },
                ..line(format!("hint-{i}-key"), key, true)
            });
            items.push(Item {
                put: Put::FootRow,
                x: FULL_LIST_WORDS,
                ..line(format!("hint-{i}-words"), words, false)
            });
        }
        items
    }

    /// The name of a row and its control.
    fn row_items(&self, row: Row, marked: bool, line: &Line) -> Vec<Item> {
        let language = Language::of_session();
        let name = row.id();
        let mut items = vec![Item {
            put: Put::Foot,
            hit: Some(format!("row:{name}")),
            ..line(format!("{name}-name"), row.name(language), marked)
        }];
        let words = match row.control(language) {
            Control::Choice(words) => words,
            Control::Level => {
                items.extend(self.sound_items(line));
                return items;
            }
            Control::Steps => {
                items.extend(self.step_items(row, line));
                return items;
            }
        };
        let chosen = self.rows_now().chosen(row);
        let places = [FULL_LIST_WORDS, FULL_LIST_WORDS + SECOND];
        items.extend(
            (words.into_iter().zip(places).enumerate()).map(|(i, (word, x))| Item {
                put: Put::FootRow,
                x,
                hit: Some(format!("row:{name}:{i}")),
                ..line(format!("{name}-{i}"), word, i == chosen)
            }),
        );
        items
    }

    /// The name that holds in a row with steps, and which of them it is when
    /// there is another.
    fn step_items(&self, row: Row, line: &Line) -> Vec<Item> {
        let language = Language::of_session();
        let now = self.rows_now();
        let id = row.id();
        let hit = Some(format!("row:{id}:next"));
        let mut items = vec![Item {
            put: Put::FootRow,
            x: FULL_LIST_WORDS,
            hit: hit.clone(),
            ..line(format!("{id}-program"), now.name(row, language), true)
        }];
        let (at, count) = now.place(row);
        let of = match language {
            Language::En => "of",
            Language::De => "von",
        };
        if let Some(at) = at.filter(|_| count > 1) {
            let place = format!("{} {of} {count}", at + 1);
            items.push(Item {
                put: Put::FootRow,
                x: FULL_LIST_WORDS + TRACK + 16.0,
                hit,
                ..line(format!("{id}-place"), &place, false)
            });
        }
        items
    }

    /// The track of the volume and its level in words, or why there is
    /// none.
    fn sound_items(&self, line: &Line) -> Vec<Item> {
        let now = self.rows_now();
        let words = (now.sound).map_or_else(String::new, |r| r.words(Language::of_session()));
        let Some(volume) = sounding(&now) else {
            return vec![Item {
                put: Put::FootRow,
                x: FULL_LIST_WORDS,
                ..line("sound-words".into(), &words, false)
            }];
        };
        let bar = Bar {
            percent: volume.percent.min(100),
            muted: volume.muted,
        };
        vec![
            Item {
                put: Put::FootRow,
                x: FULL_LIST_WORDS,
                hit: Some("row:sound:bar".into()),
                bar: Some(bar),
                ..line("sound-bar".into(), "", false)
            },
            Item {
                put: Put::FootRow,
                x: FULL_LIST_WORDS + TRACK + 16.0,
                ..line("sound-level".into(), &words, true)
            },
        ]
    }

    /// Opens the settings, or closes them. They bring the column back and
    /// close the chat, which stands in it; a question keeps its place.
    pub(crate) fn rows_toggle(&mut self) -> Result<(), ClientError> {
        if self.rows.is_some() {
            return self.rows_close();
        }
        if self.asked.is_some() {
            return Ok(());
        }
        self.level_close();
        self.chat_gives_way();
        self.sheet_takes_keyboard()?;
        self.keys = keys::List::Six;
        self.rows = Some(Rows {
            list: List::open(&mut self.rt.conn),
        });
        self.sheet_brings_column()?;
        self.render()
    }

    /// An open chat closes for a sheet in its place, which has the keyboard
    /// from now on.
    pub(crate) fn chat_gives_way(&mut self) {
        if self.chat.open {
            self.chat_close();
            self.chat.keys = false;
        }
    }

    /// The settings or the full key list bring a hidden column back.
    pub(crate) fn sheet_brings_column(&mut self) -> Result<(), ClientError> {
        if !self.column_is_off() {
            return Ok(());
        }
        self.brought = Some(Region::Right);
        self.toggle(Region::Right, Some(true), false).map(drop)
    }

    /// The column goes with the sheet that brought it.
    pub(crate) fn sheet_returns_column(&mut self) -> Result<(), ClientError> {
        match self.brought.take() {
            Some(region) => self.toggle(region, Some(false), false).map(drop),
            None => Ok(()),
        }
    }

    /// Whether the place of the key list, where both sheets stand, is on the
    /// screen: a question takes it, and so does a column that hides or has
    /// no room.
    fn sheet_has_place(&self) -> bool {
        let Some(name) = self.main_page() else {
            return true;
        };
        if self.asked.is_some() {
            return false;
        }
        let contents = &self.settings.value.contents;
        let shown = self.items(name);
        self.placed(name).iter().any(|(region, slots)| {
            let here = shown.contains_key(region) && self.shown(*region, name);
            let keys = |(_, c): &(i32, String)| contents[c].kind == Kind::Keys;
            here && self.has_place(*region, name) && slots.iter().any(keys)
        })
    }

    /// Closes the settings or the full key list once they are out of sight,
    /// so that they take no keys there: the window has its keyboard back.
    pub(crate) fn sheet_in_sight(&mut self) -> Result<(), ClientError> {
        let open = self.rows.is_some() || self.keys == keys::List::All;
        if !open || !self.built || self.sheet_has_place() {
            return Ok(());
        }
        self.rows = None;
        self.keys = keys::List::Six;
        self.sheet_gives_keyboard();
        self.sheet_returns_column()?;
        self.render()
    }

    /// The settings or the full key list open: the window of the page gives
    /// its keyboard to the page, so that Escape reaches the sheet.
    pub(crate) fn sheet_takes_keyboard(&mut self) -> Result<(), ClientError> {
        let Some(name) = self.current.clone() else {
            return Ok(());
        };
        let window = self.windows.get(&name).cloned();
        let held = window.is_some() && self.core_focus == window;
        if held && self.page_keys == keys::PageKeys::Plain {
            self.sheet_window.clone_from(&window);
            self.plain_turn = true;
            let commands = self.keyboard_to(&name, window);
            self.plain_turn = false;
            self.apply(commands)?;
        }
        Ok(())
    }

    /// The settings or the full key list close: the window that gave them
    /// the keyboard has it back.
    pub(crate) fn sheet_gives_keyboard(&mut self) {
        let Some(window) = self.sheet_window.take() else {
            return;
        };
        let page = self.windows.iter().find(|(_, s)| **s == window);
        if let Some(screen) = page.and_then(|(page, _)| self.screen_of(page)) {
            self.take_screen(&screen);
        }
        self.enter_window();
    }

    /// A window or another look took the keyboard: the sheet that had it
    /// goes, as Escape reaches it no more.
    pub(crate) fn sheet_goes(&mut self) -> Result<(), ClientError> {
        self.sheet_window = None;
        if self.keys == keys::List::All {
            self.keys = keys::List::Six;
            self.sheet_returns_column()?;
            self.render()?;
        }
        self.rows_close()
    }

    /// Closes the settings: the column goes if they brought it.
    pub(crate) fn rows_close(&mut self) -> Result<(), ClientError> {
        if self.rows.take().is_none() {
            return Ok(());
        }
        self.sheet_gives_keyboard();
        self.sheet_returns_column()?;
        self.render()
    }

    /// A key of the page while the settings are open, which take each.
    /// Whether they are.
    pub(crate) fn rows_key(&mut self, key: &str) -> bool {
        let now = self.rows_now();
        let Some(open) = &mut self.rows else {
            return false;
        };
        let act = open.list.key(key, &now);
        self.rows_act(act);
        true
    }

    /// A press where the pointer rested as it changed the text size takes
    /// the next size, whatever row grew under it: the rows stand on the foot
    /// of the column, and none can stay in its place.
    pub(crate) fn rows_press_again(&mut self, at: [f64; 2]) -> bool {
        if !chora_kit::zoom::rests(self.resized_at.take(), at) {
            return false;
        }
        let now = self.rows_now();
        let Some(open) = &mut self.rows else {
            return false;
        };
        open.list.point(Row::Text);
        let act = open.list.key("Return", &now);
        self.rows_act(act);
        self.resized_at = Some(at);
        true
    }

    /// A press of the pointer that rests at `at`, as [`Self::rows_press`].
    pub(crate) fn rows_press_at(&mut self, node: &str, x: f64, at: [f64; 2]) -> bool {
        let zoom = self.settings.value.zoom();
        let taken = self.rows_press(node, x);
        let resized = (self.settings.value.zoom() - zoom).abs() > f64::EPSILON;
        self.resized_at = resized.then_some(at);
        taken
    }

    /// A press or a drag on the control of a row, `x` from the start of
    /// its node; whether the node is of the settings.
    pub(crate) fn rows_press(&mut self, node: &str, x: f64) -> bool {
        let Some(token) = self.rows.and_then(|_| self.hit_token(node)) else {
            return false;
        };
        let Some(rest) = token.strip_prefix("row:") else {
            return false;
        };
        let (name, part) = rest.split_once(':').unwrap_or((rest, ""));
        let now = self.rows_now();
        let row = Row::ALL.into_iter().find(|r| r.id() == name);
        let track = self.rows_track();
        let (Some(row), Some(open)) = (row, &mut self.rows) else {
            return false;
        };
        let share = match part {
            "0" => Some(0.0),
            "1" => Some(1.0),
            "bar" => Some(x / track),
            _ => None,
        };
        open.list.point(row);
        let change = match share {
            Some(share) => open.list.press(row, share, &now),
            None if part == "next" => open.list.key("Return", &now),
            None => None,
        };
        let act = change.or(Some(Act::Moved));
        self.rows_act(act);
        true
    }

    /// Whether a node is the track of the volume, which a drag moves.
    pub(crate) fn rows_drags(&self, node: &str) -> bool {
        self.rows.is_some() && node.ends_with("-settings-sound-bar-hit")
    }

    /// Does what a key or a press asked for and shows it.
    fn rows_act(&mut self, act: Option<Act>) {
        let done = match act {
            None => return,
            Some(Act::Close) => self.rows_close(),
            Some(Act::Moved) => self.rows_marks(),
            Some(Act::Change(Change::Sound(change))) => {
                self.change_volume(change, false);
                self.rows_marks()
            }
            Some(Act::Change(change)) => {
                if let Err(why) = change.apply(self, |look| &look.volume) {
                    crate::log::log_warn!("the setting: {why}");
                }
                if let Some(open) = self.rows.as_mut() {
                    open.list = open.list.listen(&mut self.rt.conn);
                }
                self.rows_marks()
            }
        };
        if let Err(err) = done {
            crate::log::log_warn!("settings: {err}");
        }
    }

    /// The open rows show what became of the microphone.
    pub(crate) fn rows_hear(&mut self) -> Result<(), ClientError> {
        let open = self.rows.as_mut();
        if open.is_some_and(|open| open.list.follow(&self.helper)) {
            return self.rows_marks();
        }
        Ok(())
    }

    /// Draws the open rows again after a change of the settings that alters
    /// no page.
    pub(crate) fn rows_follow(&mut self) -> Result<(), ClientError> {
        if self.rows.is_some() {
            return self.rows_marks();
        }
        Ok(())
    }

    /// Draws the rows again, with the mark at the row of the keys.
    fn rows_marks(&mut self) -> Result<(), ClientError> {
        self.render()?;
        let Some(open) = self.rows else {
            return Ok(());
        };
        let id = format!("{}-settings", self.region_id(Region::Right));
        let marks = Row::ALL.map(|row| {
            let base = format!("{id}-{}-name", row.id());
            crate::region::mark_shown(&base, row == open.list.marked())
        });
        self.apply(marks.into())
    }
}

#[cfg(test)]
mod tests;
