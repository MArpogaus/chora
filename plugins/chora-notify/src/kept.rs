//! The notices without an end over a restart of the server. The core keeps
//! the nodes of a client that died for its grace time, so each of these
//! notices is also a node that draws nothing, with its text in the meta
//! data. The next server reads them and shows the notices again.

use std::collections::BTreeMap;

use chora_scene::{Command, MAX_META_VALUE, Node, NodeKind, PropsUpdate, ROOT};
use serde::{Deserialize, Serialize};

use crate::bus::{Life, Note};

/// The key of the meta data.
const KEY: &str = "notice";
/// The most notices that come back.
const NOTICES: usize = 16;
/// How often a notice comes back. One that ends the server each time must
/// not do so for ever.
const TIMES: u8 = 3;

/// A notice in the meta data of its node.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Entry {
    note: Note,
    /// How often it came back.
    back: u8,
}

/// The notices that the core keeps, by id.
#[derive(Debug, Default)]
pub struct Kept {
    told: BTreeMap<u32, Note>,
    back: BTreeMap<u32, u8>,
}

fn node_of(id: u32) -> String {
    format!("notify-kept-{id}")
}

/// The meta data of a notice; a text that is too long for it is cut.
fn meta(note: &Note, back: u8) -> Option<PropsUpdate> {
    let mut entry = Entry {
        note: note.clone(),
        back,
    };
    let mut json = serde_json::to_string(&entry).ok()?;
    while json.len() > MAX_META_VALUE {
        let note = &mut entry.note;
        let text = [&mut note.body, &mut note.summary, &mut note.icon]
            .into_iter()
            .find(|text| !text.is_empty())?;
        let half = text.chars().count() / 2;
        *text = text.chars().take(half).collect();
        json = serde_json::to_string(&entry).ok()?;
    }
    Some(PropsUpdate {
        meta: Some(BTreeMap::from([(KEY.into(), json)])),
        ..PropsUpdate::default()
    })
}

impl Kept {
    /// The notices of a server that died, from the nodes of its name, the
    /// oldest first.
    pub fn back<'a>(&mut self, nodes: impl IntoIterator<Item = &'a Node>) -> Vec<Note> {
        let entries = nodes
            .into_iter()
            .filter_map(|node| serde_json::from_str::<Entry>(node.props.meta.get(KEY)?).ok());
        let mut list: Vec<Note> = Vec::new();
        for entry in entries.filter(|entry| entry.back < TIMES) {
            self.back.insert(entry.note.id, entry.back + 1);
            list.push(entry.note);
        }
        list.sort_by_key(|note| note.id);
        list
    }

    /// The commands after which the core keeps those of `notes` that have
    /// no end.
    pub fn follow<'a>(&mut self, notes: impl Iterator<Item = &'a Note>) -> Vec<Command> {
        let now: BTreeMap<u32, &Note> = notes
            .filter(|note| note.life == Life::UntilClosed)
            .take(NOTICES)
            .map(|note| (note.id, note))
            .collect();
        let gone: Vec<u32> = (self.told.keys().copied())
            .filter(|id| !now.contains_key(id))
            .collect();
        let mut commands = Vec::new();
        for id in gone {
            self.told.remove(&id);
            self.back.remove(&id);
            commands.push(Command::Remove {
                id: node_of(id),
                to: None,
            });
        }
        for (id, note) in now {
            if self.told.get(&id) == Some(note) {
                continue;
            }
            let Some(props) = meta(note, self.back.get(&id).copied().unwrap_or(0)) else {
                continue;
            };
            let id_of_node = node_of(id);
            commands.push(if self.told.insert(id, note.clone()).is_some() {
                Command::Update {
                    id: id_of_node,
                    props,
                }
            } else {
                Command::Create {
                    id: id_of_node,
                    kind: NodeKind::Group,
                    parent: ROOT.into(),
                    props,
                }
            });
        }
        commands
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(id: u32, body: &str, life: Life) -> Note {
        Note {
            id,
            icon: String::new(),
            summary: "Update".into(),
            body: body.into(),
            actions: Vec::new(),
            life,
            urgent: false,
        }
    }

    #[test]
    fn only_a_change_of_a_notice_without_an_end_is_told() {
        let mut kept = Kept::default();
        let (stays, ends) = (
            note(1, "a", Life::UntilClosed),
            note(2, "b", Life::Standard),
        );
        let first = kept.follow([&stays, &ends].into_iter());
        assert!(matches!(&first[..], [Command::Create { id, .. }] if id == "notify-kept-1"));
        assert_eq!(kept.follow([&stays, &ends].into_iter()), []);
        let other = note(1, "c", Life::UntilClosed);
        assert!(matches!(
            &kept.follow([&other].into_iter())[..],
            [Command::Update { .. }]
        ));
        assert!(matches!(
            &kept.follow([].into_iter())[..],
            [Command::Remove { .. }]
        ));
    }

    #[test]
    fn a_long_text_is_cut_to_what_the_meta_data_takes() {
        let long = note(1, &"ä\"".repeat(4000), Life::UntilClosed);
        let meta = meta(&long, 0).unwrap().meta.unwrap();
        assert!(meta[KEY].len() <= MAX_META_VALUE);
        let entry: Entry = serde_json::from_str(&meta[KEY]).unwrap();
        assert!(entry.note.body.len() > 100 && entry.note.summary == "Update");
    }
}
