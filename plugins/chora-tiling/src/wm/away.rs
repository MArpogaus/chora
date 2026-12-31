//! Outputs that come and go: where the windows of an output that went stay
//! until it is back.

use std::collections::BTreeMap;

use super::{Home, KeptTag, Output, Params, Rect, TAGS_KEY, Tag, Window, Wm, nonzero};

use chora_kit::wm::lodging::Lodging;
use chora_scene::ListedOutput;

/// The output and the tags of a window, and where a drag put it there.
type Place = (Home, Option<[i32; 2]>);

/// A window whose output went.
pub(super) type Away = Lodging<Place, Place>;

/// How the windows lay before an output went, for the time when all that
/// went are back.
#[derive(Clone, Debug)]
pub(super) struct Desk {
    /// The outputs that went since.
    gone: Vec<String>,
    /// The windows by their last raise, as it was and as the trip left it.
    raised: Vec<String>,
    left: Vec<String>,
    /// The windows in full screen.
    pub(super) full: Vec<String>,
}

/// Leaves only the tags that the configuration has.
pub(super) fn mask(away: &mut Away, mask: u16) {
    for place in [&mut away.home.0, &mut away.spot.0] {
        place.tags = nonzero(place.tags & mask);
    }
}

impl Window {
    fn place(&self) -> Place {
        let home = Home {
            output: self.output.clone(),
            tags: self.tags,
        };
        (home, self.at)
    }

    /// Goes to another output until its own is back.
    fn lodge(&mut self, to: Home) {
        let left = self.place();
        Lodging::lodge(&mut self.away, left.clone(), &left, (to.clone(), None));
        (self.output, self.tags, self.at) = (to.output, to.tags, None);
    }

    /// Goes back to the output `name` if it was there before; whether it did.
    fn go_back(&mut self, name: &str) -> bool {
        let place = self.place();
        let back = Lodging::go_home(&mut self.away, &place, |(home, _)| home.output == name);
        let goes = back.is_some();
        if let Some((home, at)) = back {
            (self.output, self.tags, self.at) = (home.output, home.tags, at);
        }
        goes
    }
}

impl Output {
    /// Takes the shown tags and the tags from the meta of the group; false
    /// when it has none that parse.
    pub(super) fn recall(&mut self, group: &BTreeMap<String, String>) -> bool {
        let kept = group
            .get(&format!("{TAGS_KEY}{}", self.name))
            .and_then(|t| serde_json::from_str::<(u16, u16, Vec<KeptTag>)>(t).ok());
        let Some((selected, previous, tags)) = kept else {
            return false;
        };
        (self.selected, self.previous) = (selected, previous);
        let tags = tags.into_iter();
        self.tags = tags
            .map(|(layout, master_width, masters, columns)| Tag {
                layout,
                params: Params {
                    master_width,
                    masters,
                    columns,
                },
            })
            .collect();
        true
    }
}

impl Wm {
    /// Adds an output, or changes its areas. One that was there before
    /// comes back with its tags, its layouts and its windows. The windows
    /// that have no output go to a new one; the only output takes over the
    /// tags of the one that went last.
    pub fn set_output(&mut self, name: &str, area: Rect, full: Rect) {
        if let Some(output) = self.outputs.iter_mut().find(|o| o.name == name) {
            (output.area, output.full) = (area, full);
            return;
        }
        let was = self.gone.iter().position(|o| o.name == name);
        let was = was.map(|at| self.gone.remove(at));
        let last = self.gone.last().filter(|_| self.outputs.is_empty());
        let (selected, previous, tags) = was.as_ref().or(last).map_or_else(
            || (1, 1, vec![self.new_tag(); self.config.tags]),
            |o| (o.selected, o.previous, o.tags.clone()),
        );
        self.outputs.push(Output {
            name: name.into(),
            area,
            full,
            panel: None,
            selected,
            previous,
            tags,
        });
        self.lodge_in(self.outputs.len() - 1);
        self.bring_back(name);
        self.set_desk(name);
    }

    /// Notes how the windows lie before the output `name` goes.
    fn note_desk(&mut self, name: &str) {
        let full = self.windows.iter().filter(|w| w.fullscreen);
        let full = full.map(|w| w.id.clone()).collect();
        let raised = &self.raised;
        let desk = self.desk.get_or_insert_with(|| Desk {
            gone: Vec::new(),
            raised: raised.clone(),
            left: raised.clone(),
            full,
        });
        desk.gone.push(name.into());
    }

    /// Puts the window with the keyboard in front of those that an output
    /// that went brought together. The focus that follows the pointer raised
    /// nothing, and the keys would go on into a hidden window.
    fn keyed_in_front(&mut self) {
        let same = self.desk.as_ref().is_some_and(|d| d.left == self.raised);
        if let Some(id) = self.focused().map(String::from) {
            self.raise(&id);
        }
        if let Some(desk) = self.desk.as_mut().filter(|_| same) {
            desk.left.clone_from(&self.raised);
        }
    }

    /// The output `name` came. With the last one that went all lies as
    /// before, except what the person raised or took out of the full screen
    /// meanwhile. Another output is another desk.
    fn set_desk(&mut self, name: &str) {
        let Some(mut desk) = self.desk.take() else {
            return;
        };
        let known = desk.gone.len();
        desk.gone.retain(|gone| gone != name);
        if desk.gone.len() == known {
            return;
        }
        if !desk.gone.is_empty() {
            self.desk = Some(desk);
            self.keyed_in_front();
            return;
        }
        if desk.left == self.raised {
            self.raised = desk.raised;
        }
        for window in &mut self.windows {
            window.fullscreen |= desk.full.contains(&window.id);
        }
    }

    /// Reads the monitors before a new output comes.
    pub fn meet_monitors(&mut self, outputs: &[ListedOutput]) {
        for (from, to) in self.monitors.meet(outputs) {
            self.rename_gone(&from, &to);
        }
    }

    /// An output that went has another name from now on: its monitor came
    /// back on another connector, or another monitor has its connector.
    fn rename_gone(&mut self, from: &str, to: &str) {
        let there = self.outputs.iter().any(|o| o.name == from);
        for output in self.gone.iter_mut().filter(|o| o.name == from) {
            output.name = to.into();
        }
        for window in &mut self.windows {
            let mut names = Vec::new();
            if let Some(away) = &mut window.away {
                names.push(&mut away.home.0.output);
                names.extend((!there).then_some(&mut away.spot.0.output));
            }
            names.extend((!there).then_some(&mut window.output));
            for name in names.into_iter().filter(|name| **name == from) {
                *name = to.into();
            }
        }
        let desk = self.desk.iter_mut().flat_map(|desk| &mut desk.gone);
        for name in desk.filter(|name| **name == from) {
            *name = to.into();
        }
    }

    /// Puts the windows of an output that is there again back on it, and the
    /// dialogs that they opened meanwhile, if they show there. The keyboard
    /// goes along with its window, if that one shows there.
    pub(super) fn bring_back(&mut self, name: &str) {
        let focused = self.focused().map(String::from);
        let windows = self.windows.iter_mut();
        let back = windows.filter_map(|w| w.go_back(name).then(|| w.id.clone()));
        let mut back: Vec<String> = back.collect();
        while let Some(parent) = back.pop() {
            back.extend(self.bring_dialogs(&parent));
        }
        let focused = focused.and_then(|id| self.window(&id).filter(|w| self.shows(w)));
        let output = focused.map(|w| &w.output);
        if let Some(index) = (self.outputs.iter()).position(|o| Some(&o.name) == output) {
            self.current = index;
        }
    }

    /// Puts the dialogs that `parent` opened on another output since one went
    /// beside it, if it shows; their names.
    fn bring_dialogs(&mut self, parent: &str) -> Vec<String> {
        let before = self.desk.as_ref().map(|desk| desk.raised.clone());
        let before = before.unwrap_or_default();
        let shown = self.window(parent).filter(|w| self.shows(w));
        let Some((output, tags)) = shown.map(|w| (w.output.clone(), w.tags)) else {
            return Vec::new();
        };
        let dialogs = self.windows.iter_mut();
        let left = dialogs.filter(|w| {
            let away = w.floating && w.output != output && !before.contains(&w.id);
            away && w.parent.as_deref() == Some(parent)
        });
        left.map(|w| {
            (w.output, w.tags, w.at) = (output.clone(), tags, None);
            w.id.clone()
        })
        .collect()
    }

    /// Reads the outputs that went from the meta of the group, which keeps
    /// their tags.
    pub(super) fn recall_gone(&mut self, group: &BTreeMap<String, String>) {
        let names = group.keys().filter_map(|key| key.strip_prefix(TAGS_KEY));
        for name in names.filter(|name| !self.outputs.iter().any(|o| o.name == **name)) {
            let mut output = Output {
                name: name.into(),
                area: [0; 4],
                full: [0; 4],
                panel: None,
                selected: 1,
                previous: 1,
                tags: Vec::new(),
            };
            if output.recall(group) {
                self.gone.push(output);
            }
        }
    }

    /// Removes an output; its windows go to the first other output until
    /// it is back, or wait for the next new output. The window with the
    /// keyboard keeps it.
    pub fn remove_output(&mut self, name: &str) {
        let Some(at) = self.outputs.iter().position(|o| o.name == name) else {
            return;
        };
        self.note_desk(name);
        if let Some(id) = self.focused().map(String::from) {
            self.focused_last(&id);
        }
        let current = self.outputs.get(self.current).map(|o| o.name.clone());
        self.gone.push(self.outputs.remove(at));
        self.current = self
            .outputs
            .iter()
            .position(|o| Some(&o.name) == current.as_ref())
            .unwrap_or(0);
        self.lodge_in(0);
        self.keyed_in_front();
    }

    /// Puts the windows that have no output on this one. A window keeps
    /// its tags when they did not show, so that a person finds it by its
    /// number; one that showed goes on showing.
    pub(super) fn lodge_in(&mut self, index: usize) {
        let Some(host) = self.outputs.get(index) else {
            return;
        };
        let there = |name: &str| self.outputs.iter().any(|o| o.name == name);
        for window in self.windows.iter_mut().filter(|w| !there(&w.output)) {
            let gone = self.gone.iter().find(|o| o.name == window.output);
            let hidden = gone.is_some_and(|o| o.selected & window.tags == 0);
            let stays = hidden || window.tags & host.selected != 0;
            window.lodge(Home {
                output: host.name.clone(),
                tags: if stays { window.tags } else { host.selected },
            });
        }
    }
}

#[cfg(test)]
mod tests;
