//! The order of the scenes and their numbers: `order` of the settings
//! first, then the other scenes in the order they appeared. The number of
//! a scene is its place in that order.

use crate::{Mc, chapter_id, config::Layout, scene, title_of, wheel_id};
use chora_kit::give::Give;
use chora_kit::settings::Store as _;
use chora_scene::{
    Command,
    ipc::{ClientError, RpcError},
};

use serde::Deserialize;
use serde_json::Value;

/// The scene that lists all scenes.
pub const OVERVIEW: &str = "overview";
/// The panel of the overview with one line per scene.
const LIST: &str = "scenes";

/// Parameters of `scene.rename`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rename {
    name: String,
    to: String,
}

/// Parameters of `scene.move`: `to` is the new number, from 1.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Move {
    name: String,
    to: usize,
}

impl Mc {
    /// The names of the scenes in their order. The page of a dialog stands
    /// behind the page of its program, after the dialogs before it.
    pub fn order(&self) -> Vec<String> {
        let first = &self.settings.value.order;
        let rest = self.appeared.iter().filter(|n| !first.contains(n));
        let (mut order, dialogs): (Vec<String>, Vec<String>) = (first.iter().chain(rest))
            .filter(|n| self.scenes.contains_key(*n))
            .cloned()
            .partition(|n| self.program_of(n) == n);
        for page in dialogs {
            let program = self.program_of(&page);
            let last = order.iter().rposition(|n| self.program_of(n) == program);
            order.insert(last.map_or(order.len(), |at| at + 1), page);
        }
        order
    }

    /// The number of a scene: its own, or its place in the order, where the
    /// page of a dialog has the number of its program.
    pub fn number(&self, name: &str) -> String {
        let own = self.scenes.get(name).and_then(|s| s.chapter.number.clone());
        own.unwrap_or_else(|| {
            let order = self.order();
            let mut programs = order.iter().filter(|n| self.program_of(n) == *n);
            let at = programs.position(|n| n == self.program_of(name));
            at.map_or_else(String::new, |at| (at + 1).to_string())
        })
    }

    /// The line that points to the page after a scene, as the footer
    /// shows it when no entry is next: the arrow, the number and the title.
    pub fn next_page_line(&self, name: &str) -> Option<String> {
        self.page_line(name, 1, "→")
    }

    /// The line that points to the page before a scene.
    pub fn previous_page_line(&self, name: &str) -> Option<String> {
        self.page_line(name, -1, "←")
    }

    fn page_line(&self, name: &str, step: isize, arrow: &str) -> Option<String> {
        let names = self.order();
        let at = names.iter().position(|n| n == name)?;
        let count = isize::try_from(names.len()).ok()?;
        let at = isize::try_from(at).ok()?;
        let turned = |n: isize| usize::try_from((at + n * step).rem_euclid(count)).ok();
        let mut round = (1..=count).filter_map(|n| names.get(turned(n)?));
        let target = round.find(|page| !self.elsewhere(page))?;
        let scene = self.scenes.get(target)?;
        let title = (scene.chapter.title.clone()).unwrap_or_else(|| crate::title_of(target));
        Some(format!("{arrow} {}  {title}", self.number(target)))
    }

    /// Adds a scene at the end of the order, or replaces one in place.
    pub fn add_scene(&mut self, name: &str, scene: scene::Scene) {
        if self.scenes.insert(name.into(), scene).is_none() {
            self.appeared.retain(|n| n != name);
            self.appeared.push(name.into());
        }
    }

    /// The lines of the overview: `N | Title` for each scene.
    fn overview_lines(&self) -> Vec<String> {
        (self.order().iter())
            .map(|name| {
                let title =
                    (self.scenes[name].chapter.title.clone()).unwrap_or_else(|| title_of(name));
                format!("{}  {title}", self.number(name))
            })
            .collect()
    }

    /// The list panel of the overview with the scenes now, if the scene
    /// has one.
    pub fn overview_panel(&self) -> Option<scene::Panel> {
        let scene = self.scenes.get(OVERVIEW)?;
        let panel = scene.panels.iter().find(|p| p.id == LIST)?;
        Some(scene::Panel {
            lines: self.overview_lines(),
            ..panel.clone()
        })
    }

    /// Shows the numbers of the order now: in each head, in the running
    /// head and in the overview, all in one go. Without a screen nothing
    /// shows, and the next build writes them.
    pub fn renumber(&mut self) -> Result<(), ClientError> {
        if self.output.is_none() {
            return Ok(());
        }
        if let Some(panel) = self.overview_panel()
            && let Err(err) = self.replace_panel(OVERVIEW, &panel, false)
        {
            chora_kit::runtime::report(crate::NAME, &format_args!("{}: {}", OVERVIEW, err.message));
        }
        let numbered = |s: &scene::Scene| Self::has_chapter(s) && self.layout(s) == Layout::Number;
        let (heads, updates): (Vec<String>, Vec<Command>) = (self.scenes.iter())
            .filter(|(_, scene)| numbered(scene))
            .map(|(name, scene)| {
                let [ty, _] = self.head_types(name, scene);
                let number = Command::Update {
                    id: chapter_id(name, "number"),
                    props: ty.props(&self.number(name)),
                };
                (name.clone(), number)
            })
            .unzip();
        if self.built {
            self.apply(updates)?;
            heads.iter().try_for_each(|name| self.align(name))?;
        }
        self.render()
    }

    /// Shows the scene before `name`, or the default scene, when `name`
    /// shows; that scene takes the keyboard when `keyboard` says so.
    pub fn leave(&mut self, name: &str, keyboard: bool) {
        if self.elsewhere(name)
            && let Some(screen) = self.screen_of(name)
        {
            return self.on(&screen, |mc| mc.leave(name, false));
        }
        if self.current.as_deref() != Some(name) {
            return;
        }
        let back = self.after(name);
        let shown = if keyboard {
            self.go_to(&back)
        } else {
            self.show(&back, false)
        };
        if let Err(err) = shown {
            chora_kit::runtime::report(crate::NAME, &format_args!("{}: {}", back, err.message));
        }
    }

    /// The scene that shows once `name` leaves ([`Self::leave`]): the last
    /// one of the trail that is still there, else the default scene; the
    /// scene that shows when it is another one. One that would only start
    /// its program again does not count.
    pub(crate) fn after(&self, name: &str) -> String {
        if let Some(current) = self.current.as_deref().filter(|c| *c != name) {
            return current.to_owned();
        }
        let default = self.settings.value.default_scene.clone();
        let lives = |page: &&String| {
            let there = self.scenes.contains_key(*page) && !self.starts_program(page);
            *page != name && there && !self.elsewhere(page)
        };
        (self.trail.iter().rev().find(lives).cloned())
            .or_else(|| Some(default.clone()).filter(|p| !self.elsewhere(p)))
            .or_else(|| self.free_page())
            .unwrap_or(default)
    }

    /// `window.give`: hands the window of a scene to another window
    /// manager (D55). The scene of an app goes with it; another scene
    /// stays without its window. With `stay` and without a drag, a give
    /// of the person ([`Self::hand_kept`]).
    pub fn give(&mut self, give: Give) -> Result<Value, RpcError> {
        let Give {
            surface,
            to,
            grab,
            stay,
        } = give;
        if stay && grab.is_none() {
            return self.hand_kept(&surface, &to);
        }
        self.hand_dragged(&surface, &to, grab)
    }

    /// A give of the person (a give key, D119): as [`Self::give`], and
    /// the keyboard stays with mc when `to` is on another output
    /// ([`Self::keep_keys`]); when the give fails, the window takes the
    /// keyboard back.
    pub(crate) fn hand_kept(&mut self, surface: &str, to: &str) -> Result<Value, RpcError> {
        let kept = self.keep_keys(surface, to).map_err(RpcError::rejected)?;
        let given = self.hand_dragged(surface, to, None);
        if given.is_err() && kept {
            let back = self.focus.to(Some(surface.into()));
            self.apply(vec![back]).map_err(RpcError::rejected)?;
        }
        given
    }

    /// Before the focused window (the one that the core focuses, also when
    /// mc sent the keyboard to its page, mc-65) goes to a look whose claim
    /// lies on no part of the output of mc, the window of the scene that shows next
    /// takes the keyboard, or without one the root node of mc, in a
    /// transaction of its own, so that the receiver hears of the holder
    /// before the window comes (D119, [`chora_kit::wm::focus::Focus::keep`]).
    /// A query that fails keeps nothing. True when mc kept it.
    fn keep_keys(&mut self, surface: &str, to: &str) -> Result<bool, ClientError> {
        let focused = self.focus.core() == Some(surface);
        let held = focused || (!self.focus.lost && self.focus.surface.as_deref() == Some(surface));
        let (Some(output), true) = (&self.output, held) else {
            return Ok(false);
        };
        let ([x, y], [w, h]) = (output.position, output.size);
        let area = [x, y, w, h].map(f64::from);
        if self.rt.conn.claims_over(to, area).unwrap_or(true) {
            return Ok(false);
        }
        let name = (self.windows.iter()).find_map(|(n, s)| (s == surface).then(|| n.clone()));
        let next = name.and_then(|name| self.windows.get(&self.after(&name)).cloned());
        let keep = self.focus.keep(next.filter(|s| s != surface), crate::NAME);
        self.apply(vec![keep]).map(|()| true)
    }

    /// Hands the window of a scene to `to`, with the drag `grab`; the
    /// answer of `window.give`.
    fn hand_dragged(
        &mut self,
        surface: &str,
        to: &str,
        grab: Option<chora_scene::GivenGrab>,
    ) -> Result<Value, RpcError> {
        let name = (self.windows.iter())
            .find(|(_, s)| **s == surface)
            .map(|(n, _)| n.clone())
            .ok_or_else(|| RpcError::rejected(format!("mc has no window {surface}")))?;
        let (answer, given) = (self.book).hand(&mut self.rt.conn, surface, to, grab)?;
        self.settle(given, &crate::windows::Named::Ask)
            .map_err(RpcError::rejected)?;
        self.gave(&name, surface).map_err(RpcError::rejected)?;
        Ok(answer)
    }

    /// A window of a scene went to another window manager: the receiver
    /// focuses it, so mc takes no keyboard; the scene of an app goes with
    /// it.
    fn gave(&mut self, name: &str, surface: &str) -> Result<(), ClientError> {
        self.windows.remove(name);
        self.full.remove(surface);
        self.focus.gave(surface);
        self.leave(name, false);
        if self.transient.contains(name) {
            self.remove_scene(name)?;
        }
        Ok(())
    }

    /// Removes a scene whose app ended, with its nodes; the scenes after
    /// it move up.
    pub fn remove_scene(&mut self, name: &str) -> Result<(), ClientError> {
        self.leave(name, true);
        self.scenes.remove(name);
        self.appeared.retain(|n| n != name);
        self.transient.remove(name);
        self.pids.remove(name);
        self.scroll.remove(name);
        self.homes.remove(name);
        self.over.remove(name);
        self.windows.remove(name);
        self.apply(vec![Command::Remove {
            id: crate::scene_id(name),
            to: None,
        }])?;
        self.renumber()
    }

    /// A click of the user: on the window of the page that shows or a
    /// docked app it gives that the keyboard, on the window of a page that
    /// still fades out it does nothing, on a line of the overview it shows that scene, on the mark
    /// of a page that goes on it scrolls to the next screen. A press of
    /// `input.inject` does neither, unless the plugin accepts injected
    /// input.
    pub fn click(&mut self, node: &str, at: [f64; 2], injected: bool) -> Result<(), ClientError> {
        if injected && !self.rt.accepts_injected() {
            return Ok(());
        }
        let shown = self.current.as_ref().and_then(|c| self.windows.get(c));
        if shown
            .into_iter()
            .chain(self.docks.values())
            .any(|s| s == node)
        {
            if self.focus.lost_to_other(crate::NAME) {
                self.focus.reclaim();
            }
            if self.focus.sends(Some(node)) {
                self.focus(Some(node.into()))?;
            }
            return Ok(());
        }
        let current = self.current.as_deref();
        if current.is_some_and(|name| format!("{}-hit", crate::layout::more_id(name)) == node) {
            self.scroll_key("Page_Down");
            return Ok(());
        }
        self.click_overview(node, at);
        Ok(())
    }

    /// A click on a line of the overview, or on the margin before it, shows
    /// that scene.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a row of a screen"
    )]
    fn click_overview(&mut self, node: &str, [x, y]: [f64; 2]) {
        let on = self.current.as_deref() == Some(OVERVIEW) && node == wheel_id(OVERVIEW);
        let (Some(panel), true) = (self.overview_panel(), on) else {
            return;
        };
        let (Some([left, top, width, _]), Some(output)) =
            (self.place(OVERVIEW, &panel), &self.output)
        else {
            return;
        };
        if x - f64::from(output.position[0]) > left + width {
            return;
        }
        let scroll = self.scroll.get(OVERVIEW).copied().unwrap_or_default();
        let line = self.ty("body", panel.style.as_ref()).line;
        let at = y - f64::from(output.position[1]) + scroll - top - self.lines_top(&panel);
        let name = (at >= 0.0)
            .then(|| self.order().get((at / line) as usize).cloned())
            .flatten();
        if let Some(name) = name
            && let Err(err) = self.go_to(&name)
        {
            chora_kit::runtime::report(crate::NAME, &format_args!("{}: {}", name, err.message));
        }
    }

    /// Moves a scene to the number `to` and saves the order.
    pub fn move_scene(&mut self, Move { name, to }: Move) -> Result<(), RpcError> {
        let mut order = self.order();
        let at = (order.iter().position(|n| *n == name))
            .ok_or_else(|| RpcError::invalid_params(format!("no scene {name}")))?;
        if self.transient.contains(&name) {
            return Err(RpcError::invalid_params(format!(
                "{name} ends with its app; it stays at the end"
            )));
        }
        if to == 0 {
            return Err(RpcError::invalid_params("to: a number from 1"));
        }
        order.remove(at);
        order.insert((to - 1).min(order.len()), name);
        order.retain(|n| !self.transient.contains(n));
        self.save_order(order)?;
        self.renumber().map_err(RpcError::rejected)
    }

    /// Takes a new order into the settings and their file.
    fn save_order(&mut self, order: Vec<String>) -> Result<(), RpcError> {
        let old = std::mem::replace(&mut self.settings.value.order, order);
        self.settings.save().inspect_err(|_| {
            self.settings.value.order = old;
        })
    }

    /// Renames a scene: its file, its entry in the order and the scene.
    /// A built-in scene without a file has nothing to rename.
    /// A file that did not parse is no scene, but it is a file.
    pub fn rename_scene(&mut self, Rename { name, to }: Rename) -> Result<(), RpcError> {
        scene::check_name(&to).map_err(|e| RpcError::invalid_params(format!("to: {e}")))?;
        if !self.scenes.contains_key(&name) {
            return Err(RpcError::invalid_params(format!("no scene {name}")));
        }
        if self.scenes.contains_key(&to) {
            return Err(RpcError::invalid_params(format!("a scene {to} exists")));
        }
        let path = self.dir.join(format!("{to}.yaml"));
        if path.exists() {
            return Err(RpcError::invalid_params(format!(
                "{} exists",
                path.display()
            )));
        }
        let from = self.dir.join(format!("{name}.yaml"));
        let on_disk = !self.transient.contains(&name);
        if on_disk {
            if !from.exists() {
                return Err(RpcError::invalid_params(format!(
                    "{name} is built in and has no file; scene.save it first"
                )));
            }
            std::fs::rename(&from, &path)
                .map_err(|e| RpcError::rejected(format!("{}: {e}", path.display())))?;
        }
        if self.settings.value.order.contains(&name) {
            let order = (self.settings.value.order.iter())
                .map(|n| if *n == name { to.clone() } else { n.clone() })
                .collect();
            self.save_order(order).inspect_err(|_| {
                if on_disk && let Err(err) = std::fs::rename(&path, &from) {
                    chora_kit::runtime::report("mc", &err);
                }
            })?;
        }
        self.rename_in_memory(&name, &to);
        self.build().map_err(RpcError::rejected)
    }

    /// Moves everything that the plugin keeps by the name of a scene to
    /// its new name; the nodes follow with a build.
    pub(crate) fn rename_in_memory(&mut self, name: &str, to: &str) {
        let rename = |n: &mut String| {
            if n == name {
                to.clone_into(n);
            }
        };
        if let Some(scene) = self.scenes.remove(name) {
            self.scenes.insert(to.into(), scene);
        }
        self.appeared.iter_mut().for_each(rename);
        self.current.iter_mut().for_each(rename);
        for screen in &mut self.others {
            screen.page.iter_mut().for_each(rename);
            screen.trail.iter_mut().for_each(rename);
        }
        self.trail.iter_mut().for_each(rename);
        self.last_pages.values_mut().for_each(rename);
        self.over.remove(name);
        if let Some(home) = self.homes.remove(name) {
            self.homes.insert(to.into(), home);
        }
        self.launched.iter_mut().for_each(|(n, _)| rename(n));
        for target in self.starting.values_mut() {
            if let crate::Target::Scene(n) = target {
                rename(n);
            }
        }
        if let Some(v) = self.windows.remove(name) {
            self.windows.insert(to.into(), v);
        }
        if let Some(v) = self.pids.remove(name) {
            self.pids.insert(to.into(), v);
        }
        if let Some(v) = self.scroll.remove(name) {
            self.scroll.insert(to.into(), v);
        }
        if self.transient.remove(name) {
            self.transient.insert(to.into());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Move, Rename};
    use crate::{chapter_id, region::Region, scene, scene::Scene, scene_id, testing};

    /// The order of the settings first, then the scenes as they appeared;
    /// a new scene keeps the numbers before it, and a new order shows in
    /// the heads and the running head at once.
    #[test]
    fn the_numbers_follow_the_order() {
        let (mut mc, model) = testing::mc("order", [1920, 1080]);
        assert_eq!(
            mc.order(),
            [
                "agenda", "morning", "agents", "mission", "terminal", "overview"
            ]
        );
        mc.add_scene("news", Scene::app("foot"));
        mc.add_scene("alpha", Scene::app("foot"));
        mc.build().unwrap();
        assert_eq!(mc.number("terminal"), "5");
        assert_eq!(mc.number("news"), "7");
        assert_eq!(mc.number("alpha"), "8", "in the order it appeared");
        mc.show("agenda", true).unwrap();
        mc.settings.value.order = vec!["mission".into(), "agenda".into()];
        mc.renumber().unwrap();
        assert_eq!(mc.number("agents"), "3", "alphabetical among the rest");
        let number = testing::text(&model, &chapter_id("agenda", "number"));
        assert_eq!(number.as_deref(), Some("2"));
        let head = format!("{}-head", mc.region_id(Region::Header));
        assert_eq!(testing::text(&model, &head).as_deref(), Some("2  AGENDA"));
    }

    fn rename(name: &str, to: &str) -> Rename {
        Rename {
            name: name.into(),
            to: to.into(),
        }
    }

    /// A rename takes the file, the entry in the order, the number and
    /// the nodes along; a built-in scene without a file has none.
    #[test]
    fn a_rename_moves_the_file_and_the_order_entry() {
        let (mut mc, model) = testing::mc("rename", [1920, 1080]);
        let day = Scene::app("foot");
        scene::save(&mc.dir, "day", &day).unwrap();
        mc.add_scene("day", day);
        mc.settings.value.order.insert(1, "day".into());
        mc.build().unwrap();
        mc.rename_scene(rename("day", "week")).unwrap();
        assert!(mc.dir.join("week.yaml").exists() && !mc.dir.join("day.yaml").exists());
        assert_eq!(mc.settings.value.order[1], "week");
        let saved = std::fs::read_to_string(mc.settings.file()).unwrap();
        assert!(saved.contains("week"), "{saved}");
        assert_eq!(mc.number("week"), "2");
        assert!(testing::has(&model, &scene_id("week")));
        assert!(!testing::has(&model, &scene_id("day")));
        assert!(mc.rename_scene(rename("agenda", "today")).is_err());
        assert!(mc.rename_scene(rename("week", "agents")).is_err());
        assert!(mc.rename_scene(rename("week", "../x")).is_err());
    }

    /// The new order cannot be saved over an edit of the settings file: the
    /// scene keeps its old name on the disk too.
    #[test]
    fn a_rename_that_is_not_saved_leaves_the_file() {
        let (mut mc, _) = testing::mc("rename-edited", [1920, 1080]);
        let day = Scene::app("foot");
        scene::save(&mc.dir, "day", &day).unwrap();
        mc.add_scene("day", day);
        mc.settings.value.order.insert(1, "day".into());
        let edit = "order: [mission]\n";
        std::fs::write(mc.settings.file(), edit).unwrap();
        assert!(mc.rename_scene(rename("day", "week")).is_err());
        assert!(mc.dir.join("day.yaml").exists() && !mc.dir.join("week.yaml").exists());
        assert_eq!(mc.settings.value.order[1], "day");
        assert_eq!(std::fs::read_to_string(mc.settings.file()).unwrap(), edit);
    }

    /// A file that did not parse is no scene, but a rename keeps it.
    #[test]
    fn a_rename_keeps_a_file_that_did_not_parse() {
        let (mut mc, _) = testing::mc("rename-broken", [1920, 1080]);
        let day = Scene::app("foot");
        scene::save(&mc.dir, "day", &day).unwrap();
        mc.add_scene("day", day);
        std::fs::write(mc.dir.join("broken.yaml"), "panels: [").unwrap();
        assert!(mc.rename_scene(rename("day", "broken")).is_err());
        assert!(mc.dir.join("day.yaml").exists());
        let broken = std::fs::read_to_string(mc.dir.join("broken.yaml")).unwrap();
        assert_eq!(broken, "panels: [");
    }

    /// A move saves the whole order and shows the new numbers at once;
    /// the scene of an app stays at the end.
    #[test]
    fn a_move_renumbers_and_saves_the_order() {
        let (mut mc, model) = testing::mc("move", [1920, 1080]);
        mc.show("agenda", true).unwrap();
        let to = |name: &str, to| Move {
            name: name.into(),
            to,
        };
        mc.move_scene(to("mission", 1)).unwrap();
        let order = [
            "mission", "agenda", "morning", "agents", "terminal", "overview",
        ];
        assert_eq!(mc.settings.value.order, order);
        let saved = std::fs::read_to_string(mc.settings.file()).unwrap();
        assert!(saved.contains("- mission\n- agenda"), "{saved}");
        let number = testing::text(&model, &chapter_id("agenda", "number"));
        assert_eq!(number.as_deref(), Some("2"));
        let head = format!("{}-head", mc.region_id(Region::Header));
        assert_eq!(testing::text(&model, &head).as_deref(), Some("2  AGENDA"));
        mc.move_scene(to("mission", 99)).unwrap();
        assert_eq!(mc.order().last().map(String::as_str), Some("mission"));
        mc.transient.insert("agenda".into());
        assert!(mc.move_scene(to("agenda", 1)).is_err());
        assert!(mc.move_scene(to("nothing", 1)).is_err());
    }

    /// The overview lists every scene as `N | Title`, anew after a move,
    /// and a click on a line shows its scene.
    #[test]
    fn the_overview_lists_the_scenes_and_a_click_shows_one() {
        let (mut mc, model) = testing::mc("overview", [1920, 1080]);
        let lines = || {
            testing::text(
                &model,
                &format!("{}-lines", crate::panel_id(super::OVERVIEW, super::LIST)),
            )
        };
        let first = lines().unwrap();
        assert!(
            first.starts_with("1  Agenda\n2  The Morning\n3  Helpers"),
            "{first}"
        );
        mc.show(super::OVERVIEW, true).unwrap();
        mc.move_scene(Move {
            name: "agents".into(),
            to: 1,
        })
        .unwrap();
        assert!(lines().unwrap().starts_with("1  Helpers\n2  Agenda"));
        let panel = mc.overview_panel().unwrap();
        let [_, top, _, _] = mc.place(super::OVERVIEW, &panel).unwrap();
        let line = mc.ty("body", None).line;
        mc.click(
            &crate::wheel_id(super::OVERVIEW),
            [400.0, top + 1.5 * line],
            false,
        )
        .unwrap();
        assert_eq!(mc.current.as_deref(), Some("agenda"));
        mc.show(super::OVERVIEW, true).unwrap();
        let [left, _, width, _] = mc.place(super::OVERVIEW, &panel).unwrap();
        let beside = [left + width + 1.0, top + 1.5 * line];
        mc.click(&crate::wheel_id(super::OVERVIEW), beside, false)
            .unwrap();
        assert_eq!(
            mc.current.as_deref(),
            Some(super::OVERVIEW),
            "the empty column beside the list is no line of it"
        );
    }

    /// A press of `input.inject` on a line of the overview showed a scene
    /// and on a window gave it the keyboard, as a binding does that ignores
    /// injected keys (review security a r1): a click acts for the person.
    #[test]
    fn an_injected_press_on_the_overview_or_a_window_does_nothing() {
        let (mut mc, model) = testing::mc("injected-click", [1920, 1080]);
        mc.show(super::OVERVIEW, true).unwrap();
        let panel = mc.overview_panel().unwrap();
        let [_, top, _, _] = mc.place(super::OVERVIEW, &panel).unwrap();
        let line = mc.ty("body", None).line;
        let on_line = [400.0, top + 1.5 * line];
        let wheel = crate::wheel_id(super::OVERVIEW);
        mc.click(&wheel, on_line, true).unwrap();
        assert_eq!(mc.current.as_deref(), Some(super::OVERVIEW), "a scene");
        mc.windows.insert(super::OVERVIEW.into(), "s1".into());
        let focuses = || model.lock().unwrap().focuses.len();
        let before = focuses();
        mc.click("s1", on_line, true).unwrap();
        assert_eq!(focuses(), before, "a window took the keyboard");
        assert_eq!(mc.focus.surface, None);
        mc.click("s1", on_line, false).unwrap();
        assert_eq!(
            mc.focus.surface.as_deref(),
            Some("s1"),
            "the press of the person"
        );
        mc.click(&wheel, on_line, false).unwrap();
        assert_eq!(mc.current.as_deref(), Some("morning"), "the person");
    }

    /// A click on a window of mc that another client took the keyboard
    /// from gives it back, even when mc sent that window before (sh-42,
    /// rsf1-3).
    #[test]
    fn a_click_reclaims_the_keyboard_from_a_foreign_node() {
        let (mut mc, model) = testing::mc("reclaim", [1920, 1080]);
        mc.show("agenda", true).unwrap();
        mc.windows.insert("agenda".into(), "s1".into());
        mc.click("s1", [0.0, 0.0], false).unwrap();
        let focuses = || model.lock().unwrap().focuses.len();
        let sent = focuses();
        mc.click("s1", [0.0, 0.0], false).unwrap();
        assert_eq!(focuses(), sent, "it holds the keys: nothing to send");
        mc.focus.moved(Some("foreign"));
        assert!(mc.focus.lost_to_other(crate::NAME));
        mc.click("s1", [0.0, 0.0], false).unwrap();
        assert_eq!(focuses(), sent + 1, "the click sends the focus again");
        let last = model.lock().unwrap().focuses.last().cloned().flatten();
        assert_eq!(last.as_deref(), Some("s1"));
    }

    /// Live: a key that switched to the terminal, an app of the launcher
    /// and the scene after a closed window had no keyboard. A new window
    /// takes it, except one of app.open; the scene after a closed window
    /// takes it too.
    /// A key started the terminal of its scene.
    /// app.open of voice or an agent.
    /// Its window closes: the scene before it takes the keyboard.
    #[test]
    fn a_new_window_takes_the_keyboard_unless_app_open_started_it() {
        let (mut mc, model) = testing::mc("keyboard", [1920, 1080]);
        let surface = |id: &str| {
            let info = chora_scene::SurfaceInfo::default();
            model.lock().unwrap().scene.add_surface(id, info);
        };
        let last = || model.lock().unwrap().focuses.last().cloned().flatten();
        mc.show("agenda", true).unwrap();
        surface("s1");
        mc.starting
            .insert("t1".into(), crate::Target::Scene("terminal".into()));
        mc.adopt("s1", Some("foot"), Some("t1"), true).unwrap();
        assert_eq!(last().as_deref(), Some("s1"));
        surface("s2");
        mc.adopt("s2", Some("firefox"), None, true).unwrap();
        assert_eq!(last().as_deref(), Some("s2"));
        let count = model.lock().unwrap().focuses.len();
        let open = mc.app_scene("foot -e top").unwrap();
        mc.starting
            .insert("t3".into(), crate::Target::Scene(open.clone()));
        mc.quiet.insert("t3".into());
        surface("s3");
        mc.adopt("s3", Some("foot"), Some("t3"), true).unwrap();
        assert_eq!(mc.current.as_deref(), Some(open.as_str()));
        assert_eq!(model.lock().unwrap().focuses.len(), count);
        mc.forget("s3").unwrap();
        assert_eq!(mc.current.as_deref(), Some("firefox"));
        assert_eq!(last().as_deref(), Some("s2"));
    }

    /// The scene of app.open has its head at once, with the next number;
    /// it goes when its app ended: ls without a window, foot after its
    /// window closed. A scene of a file stays.
    #[test]
    fn an_app_scene_has_a_head_and_goes_with_its_app() {
        let (mut mc, model) = testing::mc("apps", [1920, 1080]);
        let ls = mc.app_scene("ls -l").unwrap();
        let number = testing::text(&model, &chapter_id(&ls, "number"));
        assert_eq!(number.as_deref(), Some("7"));
        assert!(testing::has(&model, &chapter_id(&ls, "title")));
        mc.launched.push((ls.clone(), None));
        mc.look_at_launched().unwrap();
        assert!(!mc.scenes.contains_key(&ls) && !testing::has(&model, &scene_id(&ls)));
        assert!(!mc.order().contains(&ls));
        let foot = mc.app_scene("foot").unwrap();
        assert_eq!(mc.number(&foot), "7", "the place of ls is free again");
        mc.windows.insert(foot.clone(), "s1".into());
        mc.forget("s1").unwrap();
        assert!(!mc.scenes.contains_key(&foot) && !testing::has(&model, &scene_id(&foot)));
        mc.windows.insert("terminal".into(), "s2".into());
        mc.forget("s2").unwrap();
        assert!(mc.scenes.contains_key("terminal"));
    }
}
