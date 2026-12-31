//! The notices in the margin column. The session has one server of
//! notices: mc asks it with `notify.print` for its notices while the
//! column shows them, gets them as `notify.changed`, and prints them
//! between the chat and the keys, so that no notice covers the page or a
//! door. While the column hides, the server shows its card.

use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    ClientError, Mc, NAME,
    region::{Content, Item, Kind, Put, Region},
};

/// The client name of the notification server.
pub const SERVER: &str = "notify";
/// The most notices that the column prints; the head counts all.
const MOST: usize = 3;
/// The most letters of a text in the column, about two lines of it.
const LETTERS: usize = 88;

/// A notice as `notify.changed` lists it, and the time when it came.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct Notice {
    id: u32,
    summary: String,
    body: String,
    urgent: bool,
    #[serde(default)]
    at: String,
}

/// The notices of the server, and whether it knows that mc prints them.
#[derive(Debug, Default)]
pub struct Printed {
    notices: Vec<Notice>,
    /// Whether it prints them, and whether the chat folds them.
    told: Option<[bool; 2]>,
}

fn cut(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= LETTERS {
        return line;
    }
    let cut: String = line.chars().take(LETTERS).collect();
    format!("{}…", cut.trim_end())
}

impl Mc {
    /// Whether the column prints notices now: it shows, with a content of
    /// that kind.
    fn prints_notices(&self) -> bool {
        let Some(name) = self.main_page().cloned().filter(|_| self.built) else {
            return false;
        };
        let contents = &self.settings.value.contents;
        self.column_box().is_some()
            && (self.placed(&name).get(&Region::Right))
                .is_some_and(|slots| slots.iter().any(|(_, c)| contents[c].kind == Kind::Notices))
    }

    /// Tells the server when the column begins or ends to print notices, and
    /// when an open chat folds them, so that their time stands. A server that is not there says `notify.ready` when it comes.
    pub(crate) fn tell_printer(&mut self) {
        let on = self.prints_notices();
        let folded = on && self.chat.open;
        if self.printed.told.unwrap_or_default() == [on, folded] {
            return;
        }
        self.printed.told = Some([on, folded]);
        let say = json!({"view": NAME, "on": on, "folded": folded});
        let said: Result<Value, _> = self.rt.conn.call_method(SERVER, "notify.print", say);
        if let Err(err) = said {
            crate::log::log_warn!("notices: {err}");
        }
    }

    /// The server came: it knows of no view that prints.
    pub(crate) fn server_came(&mut self) -> Result<(), ClientError> {
        self.printed = Printed::default();
        self.render()
    }

    /// The server went, with its notices.
    pub(crate) fn server_gone(&mut self) -> Result<(), ClientError> {
        self.printed.notices.clear();
        self.render()
    }

    /// The notices changed. One that was there keeps the time it came.
    pub(crate) fn notices_changed(&mut self, data: &Value) -> Result<(), ClientError> {
        if data["view"] != NAME {
            return Ok(());
        }
        let Ok(mut new) = Vec::<Notice>::deserialize(&data["notices"]) else {
            crate::log::log_warn!("notices: {data}");
            return Ok(());
        };
        let now = self.time();
        for notice in &mut new {
            let old = self.printed.notices.iter().find(|n| n.id == notice.id);
            notice.at = old.map_or_else(|| now.clone(), |old| old.at.clone());
        }
        self.printed.notices = new;
        self.render()
    }

    /// A click on a notice does its action and takes it away, one on
    /// `Clear` takes them all away. The notice of a window that waits goes
    /// to its page.
    pub(crate) fn click_notice(&mut self, what: &str) {
        let ids: Vec<u32> = self.printed.notices.iter().map(|n| n.id).collect();
        let method = if what == "clear" {
            "notify.close"
        } else {
            "notify.press"
        };
        for id in ids {
            if what != "clear" && what != id.to_string() {
                continue;
            }
            let window = self.waits.remove(&id).filter(|_| what != "clear");
            if let Some(window) = window {
                self.turn_to(&window);
            }
            let id = json!({"id": id});
            let done: Result<Value, _> = self.rt.conn.call_method(SERVER, method, id);
            if let Err(err) = done {
                crate::log::log_warn!("{method}: {err}");
            }
        }
    }

    /// The line under the head of an open chat: how many notices wait, and
    /// `Show`, which closes the chat.
    pub(crate) fn notices_line(&self, slot: i32, id: &str) -> Vec<Item> {
        let count = self.printed.notices.len();
        if count == 0 {
            return Vec::new();
        }
        let words = if count == 1 { "notice" } else { "notices" };
        let margin = self.ty("margin", None);
        let line = margin.props(&format!("{count} {words}"));
        vec![
            Item::text(format!("{id}-notices"), slot, line, false),
            Item {
                put: Put::End,
                hit: Some("chat:close".into()),
                ..Item::text(
                    format!("{id}-notices-show"),
                    slot,
                    margin.props("Show"),
                    false,
                )
            },
        ]
    }

    /// The notices of a side, the urgent ones first, then
    /// the newest: the title and the time, and the text under them.
    pub(crate) fn notice_items(&self, slot: i32, id: &str, content: &Content) -> Vec<Item> {
        let mut list: Vec<&Notice> = self.printed.notices.iter().collect();
        if list.is_empty() || self.chat.open {
            return Vec::new();
        }
        list.sort_by_key(|n| (!n.urgent, std::cmp::Reverse(n.id)));
        let title = if content.title.is_empty() {
            "Notices"
        } else {
            &content.title
        };
        let head = match list.len() {
            1 => title.to_owned(),
            count => format!("{title}  {count}"),
        };
        let margin = self.content_type(content, false);
        let head = self.content_type(content, true).props(&head);
        let mut items = vec![
            Item::text(format!("{id}-title"), slot, head, true),
            Item {
                put: Put::End,
                hit: Some("notice:clear".into()),
                ..Item::text(format!("{id}-clear"), slot, margin.props("Clear"), false)
            },
        ];
        for (i, notice) in list.iter().take(MOST).enumerate() {
            items.extend(self.notice_rows(slot, &format!("{id}-{i}"), notice, i > 0));
        }
        items
    }

    /// The rows of one notice; `shed` when it may give way in a full side.
    /// Its text may always: the settings need the lines of the newest one.
    fn notice_rows(&self, slot: i32, id: &str, notice: &Notice, shed: bool) -> Vec<Item> {
        let margin = self.ty("margin", None);
        let mut name = self.ty("body", None);
        if notice.urgent {
            let red = self.settings.value.colors().get("red").copied();
            name.color = red.unwrap_or(name.color);
        }
        let hit = Some(format!("notice:{}", notice.id));
        let row = |part: &str, props| Item {
            shed,
            ..Item::text(format!("{id}-{part}"), slot, props, false)
        };
        let baseline = self.settings.value.scale().baseline;
        let mut items = vec![
            Item {
                before: if shed { baseline } else { 0.0 },
                end: margin.width(&notice.at) + baseline,
                hit: hit.clone(),
                ..row("name", name.props(&cut(&notice.summary)))
            },
            Item {
                put: Put::End,
                ..row("at", margin.props(&notice.at))
            },
        ];
        if !notice.body.trim().is_empty() {
            items.push(Item {
                hit,
                shed: true,
                ..row("text", margin.props(&cut(&notice.body)))
            });
        }
        items
    }
}

#[cfg(test)]
mod tests;
