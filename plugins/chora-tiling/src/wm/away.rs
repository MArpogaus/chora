//! Outputs that come and go: where the windows of an output that went stay
//! until it is back.

use std::collections::BTreeMap;

use super::{Home, KeptTag, Output, Params, Rect, TAGS_KEY, Tag, Window, Wm, nonzero};

use serde::{Deserialize, Serialize};

/// A window whose output went.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub(super) struct Away {
    /// Where it was, and its place there after a drag.
    home: Home,
    at: Option<[i32; 2]>,
    /// Where it was put meanwhile: one that the person moved from there
    /// stays where they put it.
    to: Home,
}

impl Away {
    /// Leaves only the tags that the configuration has.
    pub(super) fn mask(&mut self, mask: u16) {
        for place in [&mut self.home, &mut self.to] {
            place.tags = nonzero(place.tags & mask);
        }
    }
}

impl Window {
    fn place(&self) -> Home {
        Home {
            output: self.output.clone(),
            tags: self.tags,
        }
    }

    /// Goes to another output until its own is back.
    fn lodge(&mut self, to: Home) {
        let left = self.place();
        let away = self.away.take().filter(|away| away.to == left);
        let (home, at) = away.map_or((left, self.at), |away| (away.home, away.at));
        (self.output, self.tags, self.at) = (to.output.clone(), to.tags, None);
        self.away = Some(Away { home, at, to });
    }

    /// Goes back to the output `name` if it was there before. One that the
    /// person moved since belongs where it is from now on.
    fn go_back(&mut self, name: &str) {
        let place = self.place();
        let away = self.away.take_if(|away| away.home.output == name);
        if let Some(away) = away.filter(|away| away.to == place) {
            (self.output, self.tags, self.at) = (away.home.output, away.home.tags, away.at);
        }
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
    }

    /// Puts the windows of an output that is there again back on it. The
    /// keyboard goes along with its window, if that one shows there.
    pub(super) fn bring_back(&mut self, name: &str) {
        let focused = self.focused().map(String::from);
        for window in &mut self.windows {
            window.go_back(name);
        }
        let focused = focused.and_then(|id| self.window(&id).filter(|w| self.shows(w)));
        let output = focused.map(|w| &w.output);
        if let Some(index) = (self.outputs.iter()).position(|o| Some(&o.name) == output) {
            self.current = index;
        }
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
    /// it is back, or wait for the next new output.
    pub fn remove_output(&mut self, name: &str) {
        let Some(at) = self.outputs.iter().position(|o| o.name == name) else {
            return;
        };
        let current = self.outputs.get(self.current).map(|o| o.name.clone());
        self.gone.push(self.outputs.remove(at));
        self.current = self
            .outputs
            .iter()
            .position(|o| Some(&o.name) == current.as_ref())
            .unwrap_or(0);
        self.lodge_in(0);
    }

    /// Puts the windows that have no output on this one. A window keeps
    /// its tags when they did not show, so that a person finds it by its
    /// number; one that showed goes on showing.
    fn lodge_in(&mut self, index: usize) {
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
mod tests {
    use super::super::{Layout, Own, Wm, tests::wm};

    const B: [i32; 4] = [100, 0, 100, 60];

    /// `a` on the output `A`; on `B`, which shows tag 2 in the layout fair,
    /// `mail` on tag 1 and `edit` on tag 2.
    fn desk() -> Wm {
        let mut wm = wm(&["a"]);
        wm.set_output("B", B, B);
        wm.act(&Own::FocusNextOutput);
        wm.add_window("mail");
        wm.act(&Own::ViewTag(2));
        wm.add_window("edit");
        wm.set_layout(Layout::Fair);
        wm
    }

    fn place(wm: &Wm, id: &str) -> (String, u16) {
        let window = wm.window(id).unwrap();
        (window.output.clone(), window.tags)
    }

    fn on(output: &str, tags: u16) -> (String, u16) {
        (output.to_owned(), tags)
    }

    /// A trip to a meeting: the cable goes, and all ten windows of the
    /// monitor lay on the tag that the laptop showed, for good.
    #[test]
    fn the_windows_of_an_output_keep_their_tags_and_go_back_with_it() {
        let mut wm = desk();
        wm.remove_output("B");
        assert_eq!(place(&wm, "edit"), on("A", 1), "it showed, so it shows");
        assert_eq!(wm.focused(), Some("edit"));
        wm.set_output("B", B, B);
        assert_eq!(place(&wm, "a"), on("A", 1));
        assert_eq!(place(&wm, "mail"), on("B", 1));
        assert_eq!(place(&wm, "edit"), on("B", 2));
        assert_eq!(wm.focused(), Some("edit"), "the keys stay with it");
        assert_eq!(wm.current().unwrap().0, Layout::Fair);
        assert_eq!(wm.current_tag_index(), 1);
    }

    #[test]
    fn a_window_of_a_hidden_tag_stays_hidden_on_the_other_output() {
        let mut wm = desk();
        wm.act(&Own::ViewTag(1));
        wm.remove_output("B");
        assert_eq!(place(&wm, "edit"), on("A", 2));
        assert_eq!(wm.shown_windows(), ["mail", "a"]);
    }

    /// A person who put a window elsewhere meanwhile finds it there.
    #[test]
    fn a_window_that_the_person_moved_meanwhile_stays() {
        let mut wm = desk();
        wm.remove_output("B");
        wm.move_to_tag("edit", 4);
        wm.set_output("B", B, B);
        assert_eq!(place(&wm, "edit"), on("A", 8));
    }

    /// The internal screen goes before the monitor of the dock comes: the
    /// monitor takes over what it showed, and gives it back.
    #[test]
    fn the_only_output_gives_its_tags_to_the_next_one() {
        let mut wm = desk();
        wm.remove_output("A");
        wm.remove_output("B");
        wm.set_output("C", B, B);
        assert_eq!(place(&wm, "mail"), on("C", 1));
        assert_eq!(place(&wm, "edit"), on("C", 2));
        assert_eq!(wm.current_tag_index(), 1);
        assert_eq!(wm.shown_windows(), ["edit", "a"], "what showed");
        wm.remove_output("C");
        wm.set_output("B", B, B);
        assert_eq!(place(&wm, "mail"), on("B", 1));
        assert_eq!(place(&wm, "edit"), on("B", 2));
    }

    /// A window that stayed belongs there: the next trip takes it nowhere.
    #[test]
    fn a_window_that_stayed_once_is_not_taken_away_later() {
        let mut wm = desk();
        wm.remove_output("B");
        wm.move_to_tag("edit", 4);
        wm.set_output("B", B, B);
        wm.move_to_tag("edit", 1);
        wm.remove_output("B");
        wm.set_output("B", B, B);
        assert_eq!(place(&wm, "edit"), on("A", 1));
    }

    /// The window with the keyboard goes back to a tag that does not show:
    /// the keyboard stays on the output where the person is.
    #[test]
    fn a_window_that_goes_back_out_of_sight_takes_no_keyboard_along() {
        let mut wm = desk();
        wm.act(&Own::ViewTag(3));
        wm.remove_output("B");
        wm.focus("mail");
        wm.set_output("B", B, B);
        assert_eq!(place(&wm, "mail"), on("B", 1));
        assert_eq!(wm.focused(), Some("a"));
    }

    /// Tiling starts again while the output is away, which comes back
    /// after or before the start.
    #[test]
    fn an_output_comes_back_whole_after_a_restart_of_tiling() {
        for before in [false, true] {
            let mut old = desk();
            let mut group = old.group_meta();
            old.remove_output("B");
            group.extend(old.group_meta());
            let mut new = wm(&[]);
            if before {
                new.set_output("B", B, B);
            }
            new.restore(&group, &old.window_meta());
            new.set_output("B", B, B);
            assert_eq!(place(&new, "mail"), on("B", 1), "{before}");
            assert_eq!(place(&new, "edit"), on("B", 2), "{before}");
            assert_eq!(new.focused(), Some("edit"), "{before}");
            assert_eq!(new.current().unwrap().0, Layout::Fair, "{before}");
        }
    }

    /// The configuration has fewer tags when the output is back.
    #[test]
    fn an_output_comes_back_with_the_tags_of_the_configuration() {
        let mut wm = desk();
        wm.remove_output("B");
        let mut config = wm.config.clone();
        config.tags = 1;
        wm.reconfigure(config);
        wm.set_output("B", B, B);
        assert_eq!(place(&wm, "edit"), on("B", 1));
        assert_eq!(wm.current_tag_index(), 0);
    }
}
