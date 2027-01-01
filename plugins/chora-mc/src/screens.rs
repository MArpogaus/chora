//! The screens of mc. Each shows a page of its own, with its header and its
//! footer, from the one list of pages; the margin column, the left side and
//! the drawer stand on one of them, the main one.
//!
//! mc works on one screen at a time, the one at hand: its page, its trail and
//! its drawn regions are the fields of [`Mc`], and those of the other screens
//! wait in [`Screen`]. At rest the screen that the person uses is at hand, as
//! the core tells it (`in_use` of `output.list`).

use std::collections::{BTreeMap, HashMap};

use chora_kit::wm::focus::{Holder, held_by_another_look, withdrawn};
use chora_scene::{
    Command, Event, Node, OutputInfo, PropsUpdate, ROOT, claimant_at,
    ipc::{ClientError, RpcError},
};

use serde_json::Value;

use crate::{Mc, NAME, region::Region, scene_id};

/// The start of the id of the root group of a screen that is not the main
/// one; the name of its output follows.
pub(crate) const SIDE: &str = "mc-screen-";

/// The key in the meta of a root group with the name of its screen.
pub(crate) const SCREEN: &str = "screen.name";
/// The key with the page that the screen shows.
const PAGE: &str = "screen.page";
/// The key in the meta of the root group of mc with the page that has the
/// keyboard. The core forgets it with the connection of mc, and then names
/// the window that had the keyboard before.
const KEYS: &str = "keys.page";

/// For how many turns of the volume timer, of half a second each, mc looks
/// for the claim of a window manager that came or went. The core keeps the
/// nodes of one that went for 10 s, and its claim with them, so mc looks for
/// longer than that.
const CLAIM_TURNS: u32 = 30;

/// What a screen showed before a restart of mc.
pub(crate) struct Before {
    screen: String,
    page: String,
    window: Option<String>,
}

/// The page of each screen in the nodes that the core kept over a restart,
/// with its window.
pub(crate) fn before(kept: &[Value], surfaces: &[Value]) -> Vec<Before> {
    let noted = kept.iter().filter_map(|root| {
        let note = |key: &str| root["meta"][key].as_str();
        let (screen, page) = note(SCREEN).zip(note(PAGE))?;
        let group = scene_id(page);
        let window = surfaces.iter().find(|s| s["parent"] == group.as_str());
        Some(Before {
            screen: screen.into(),
            page: page.into(),
            window: window.and_then(|s| s["id"].as_str()).map(Into::into),
        })
    });
    noted.collect()
}

/// The node of the page that had the keyboard before the restart.
pub(crate) fn keys_before(kept: &[Value]) -> Option<String> {
    let page = kept.iter().find_map(|root| root["meta"][KEYS].as_str());
    page.filter(|page| !page.is_empty()).map(Into::into)
}

/// A screen that is not at hand.
pub(crate) struct Screen {
    pub(crate) output: OutputInfo,
    /// The page that it shows.
    pub(crate) page: Option<String>,
    /// The pages that Escape goes back along there.
    pub(crate) trail: Vec<String>,
    rendered: Option<Vec<String>>,
    set: u8,
    left: Option<Vec<String>>,
    sigs: BTreeMap<Region, String>,
}

impl Screen {
    fn new(output: OutputInfo) -> Self {
        Self {
            output,
            page: None,
            trail: Vec::new(),
            rendered: None,
            set: 0,
            left: None,
            sigs: BTreeMap::new(),
        }
    }
}

/// The root group of the screen `output`.
pub(crate) fn side_root(output: &str) -> String {
    format!("{SIDE}{output}")
}

/// Whether a node is the root group of a screen beside the main one.
pub(crate) fn is_root(id: &str) -> bool {
    id.strip_prefix(SIDE)
        .is_some_and(|name| !name.ends_with("-bg") && !name.ends_with("-regions"))
}

impl Mc {
    /// Every screen, the one at hand first, with the page that it shows.
    pub(crate) fn screens(&self) -> impl Iterator<Item = (&OutputInfo, Option<&String>)> {
        let hand = self.output.as_ref().map(|o| (o, self.current.as_ref()));
        let others = self.others.iter().map(|s| (&s.output, s.page.as_ref()));
        hand.into_iter().chain(others)
    }

    /// The main screen, which has the margin column.
    pub(crate) fn main_output(&self) -> Option<&OutputInfo> {
        let named = |(output, _): &(&OutputInfo, _)| Some(&output.name) == self.main.as_ref();
        let found = self.screens().find(named).map(|(output, _)| output);
        found.or(self.output.as_ref())
    }

    /// The page on the main screen.
    pub(crate) fn main_page(&self) -> Option<&String> {
        let main = self.main_output()?;
        (self.screens().find(|(output, _)| output.name == main.name))?.1
    }

    /// Whether the main screen is at hand.
    pub(crate) fn at_main(&self) -> bool {
        let main = self.main_output().map(|o| &o.name);
        main == self.output.as_ref().map(|o| &o.name)
    }

    /// The page that the person uses, also while mc works on another screen.
    pub(crate) fn used_page(&self) -> Option<&String> {
        let Some(used) = &self.aside else {
            return self.current.as_ref();
        };
        (self.screens().find(|(output, _)| output.name == *used))?.1
    }

    /// The name of the screen that shows a page.
    pub(crate) fn screen_of(&self, page: &str) -> Option<String> {
        let shows = |(_, shown): &(_, Option<&String>)| shown.is_some_and(|p| p == page);
        self.screens().find(shows).map(|(o, _)| o.name.clone())
    }

    /// Whether a page shows, on any screen.
    pub(crate) fn shows(&self, page: &str) -> bool {
        self.current.as_deref() == Some(page) || self.screen_of(page).is_some()
    }

    /// The rule that a page stands on one screen: whether another screen than
    /// the one at hand shows it. Every way to a page asks here, and
    /// [`Mc::show`], which all of them take, goes to that screen.
    pub(crate) fn elsewhere(&self, page: &str) -> bool {
        self.others.iter().any(|s| s.page.as_deref() == Some(page))
    }

    /// Whether a surface is the window of a page that shows, or a docked app
    /// of a region that shows.
    pub(crate) fn in_sight(&self, surface: &str) -> bool {
        let shown = |(page, window): (&String, &String)| window == surface && self.shows(page);
        if self.windows.iter().any(shown) {
            return true;
        }
        let Some(name) = self.main_page() else {
            return false;
        };
        let docked =
            |(region, (_, dock)): (&Region, &(Vec<crate::region::Item>, Option<String>))| {
                let app = dock.as_ref().and_then(|content| self.docks.get(content));
                app.is_some_and(|app| app == surface) && self.shown(*region, name)
            };
        self.items(name).iter().any(docked)
    }

    /// The screen that a page is built for: the one that showed it last,
    /// else the main one.
    pub(crate) fn home(&self, page: &str) -> Option<&OutputInfo> {
        let built = self.homes.get(page);
        let found = built.and_then(|name| self.screens().find(|(output, _)| output.name == *name));
        found
            .map(|(output, _)| output)
            .or_else(|| self.main_output())
    }

    /// Whether a page is built for the main screen.
    pub(crate) fn at_home_on_main(&self, page: &str) -> bool {
        self.home(page).map(|o| &o.name) == self.main_output().map(|o| &o.name)
    }

    /// The root group of a screen: the one of the main screen is `mc`, where
    /// other plugins look for it.
    pub(crate) fn root_of(&self, output: &OutputInfo) -> String {
        if self
            .main_output()
            .is_none_or(|main| main.name == output.name)
        {
            NAME.into()
        } else {
            side_root(&output.name)
        }
    }

    /// The root group that a page is built in.
    pub(crate) fn root_of_page(&self, page: &str) -> String {
        self.home(page)
            .map_or_else(|| NAME.into(), |output| self.root_of(output))
    }

    /// The root group of the screen at hand.
    pub(crate) fn root_at_hand(&self) -> String {
        (self.output.as_ref()).map_or_else(|| NAME.into(), |output| self.root_of(output))
    }

    /// The page that is built from now on for the screen at hand.
    pub(crate) fn settle_page(&mut self, page: &str) {
        match self.output.as_ref().map(|o| o.name.clone()) {
            Some(output) if !self.at_main() => self.homes.insert(page.into(), output),
            _ => self.homes.remove(page),
        };
    }

    /// Builds a page that is built for another screen for the one at hand;
    /// its window waits under the root of the scene meanwhile.
    pub(crate) fn bring_page(&mut self, page: &str) -> Vec<Command> {
        let here = self.output.as_ref().map(|o| &o.name);
        if self.home(page).map(|o| &o.name) == here {
            return Vec::new();
        }
        self.settle_page(page);
        self.over.remove(page);
        let most = self.scroll_most(page);
        if let Some(scroll) = self.scroll.get_mut(page) {
            *scroll = scroll.min(most);
        }
        let window = self.windows.get(page).map(|surface| Command::Move {
            id: surface.clone(),
            parent: Some(ROOT.into()),
            index: None,
        });
        let old = Command::Remove {
            id: scene_id(page),
            to: None,
        };
        let root = self.root_at_hand();
        let regions = self.regions_over(&root);
        (window.into_iter().chain([old]))
            .chain(self.scene_commands(page))
            .chain([regions])
            .collect()
    }

    /// Takes the screen `output` at hand; the one before waits.
    pub(crate) fn take_screen(&mut self, output: &str) {
        let Some(other) = self.others.iter_mut().find(|s| s.output.name == output) else {
            return;
        };
        let Some(hand) = self.output.as_mut() else {
            return;
        };
        std::mem::swap(hand, &mut other.output);
        std::mem::swap(&mut self.current, &mut other.page);
        std::mem::swap(&mut self.trail, &mut other.trail);
        std::mem::swap(&mut self.rendered, &mut other.rendered);
        std::mem::swap(&mut self.set, &mut other.set);
        std::mem::swap(&mut self.left, &mut other.left);
        std::mem::swap(&mut self.sigs, &mut other.sigs);
    }

    /// Does `work` with the screen `output` at hand, and takes the one
    /// before again.
    pub(crate) fn on<T>(&mut self, output: &str, work: impl FnOnce(&mut Self) -> T) -> T {
        let before = self.output.as_ref().map(|o| o.name.clone());
        let outermost = self.aside.is_none();
        if outermost {
            self.aside.clone_from(&before);
        }
        self.take_screen(output);
        let done = work(self);
        if let Some(before) = before {
            self.take_screen(&before);
        }
        if outermost {
            self.aside = None;
        }
        done
    }

    /// Does `work` for each screen, the one at hand first.
    pub(crate) fn each_screen(
        &mut self,
        mut work: impl FnMut(&mut Self) -> Result<(), ClientError>,
    ) -> Result<(), ClientError> {
        work(self)?;
        let others: Vec<String> = self.others.iter().map(|s| s.output.name.clone()).collect();
        others.iter().try_for_each(|name| self.on(name, &mut work))
    }

    /// Takes the screen that the person uses now at hand, after a key or a
    /// press: the column names the keys that work there. Whether another one
    /// was at hand.
    /// While a claim is expected, mc looks for it first: a screen that
    /// another look took is no place for the page that the person asks for.
    pub(crate) fn follow_person(&mut self) -> Result<bool, ClientError> {
        self.sync_expected()?;
        let hand = self.output.as_ref().map(|o| o.name.clone());
        let used = self.screen_in_use()?.filter(|_| !self.others.is_empty());
        let Some(used) = used.filter(|used| Some(used) != hand.as_ref()) else {
            return Ok(false);
        };
        self.take_screen(&used);
        self.render()?;
        Ok(true)
    }

    /// The screen where the person works, as the core tells it; the one at
    /// hand when that is none of mc.
    pub(crate) fn screen_in_use(&mut self) -> Result<Option<String>, ClientError> {
        let hand = self.output.as_ref().map(|o| o.name.clone());
        if self.others.is_empty() {
            return Ok(hand);
        }
        let used = self.rt.outputs_in_use_first()?.into_iter().next();
        let ours = used.filter(|used| self.screens().any(|(o, _)| o.name == used.name));
        Ok(ours.map(|used| used.name).or(hand))
    }

    /// The page that a screen shows.
    pub(crate) fn page_on(&self, output: &str) -> Option<&String> {
        (self.screens().find(|(o, _)| o.name == output))?.1
    }

    /// Whether the step of a page is on the screen that the person uses, not
    /// on another one that mc works on meanwhile.
    pub(crate) fn steps_in_use(&self) -> bool {
        let hand = self.output.as_ref().map(|o| &o.name);
        self.aside.is_none() || self.aside.as_ref() == hand
    }

    /// Takes the screen at hand that shows the window that has the keyboard
    /// now.
    pub(crate) fn follow_window(&mut self, surface: &str) -> Result<(), ClientError> {
        let page = (self.windows.iter()).find_map(|(page, s)| (s == surface).then_some(page));
        if let Some(page) = page.filter(|page| self.elsewhere(page))
            && let Some(screen) = self.screen_of(page)
        {
            self.take_screen(&screen);
            self.render()?;
        }
        Ok(())
    }

    /// The page of a window of mc.
    fn page_with(&self, surface: &str) -> Option<String> {
        let page = self.windows.iter().find(|(_, s)| *s == surface);
        page.map(|(name, _)| name.clone())
    }

    /// The person asked for a window that is open already, as with a link
    /// that they clicked in another program: mc turns to its page, but not
    /// while they hold a window.
    pub(crate) fn turn_to(&mut self, surface: &str) {
        let Some(page) = self.page_with(surface).filter(|_| self.dragged.is_none()) else {
            return;
        };
        self.chat.keys = false;
        if let Err(err) = self.go_to(&page) {
            crate::log::log_warn!("{page}: {}", err.message);
        }
    }

    /// The page of the window in use goes to the screen that it names for
    /// its full screen.
    pub(crate) fn goes_to(&mut self, surface: &str, output: Option<&str>) {
        let sent = self.focus.surface.as_deref() == Some(surface);
        if sent && !self.focus.lost_to_other(NAME) {
            self.move_to_screen(surface, output);
        }
    }

    /// The person dropped a window at a point of the scene: its page goes to
    /// the screen of mc there.
    pub(crate) fn dropped_at(&mut self, surface: &str, [x, y]: [f64; 2]) {
        let holds = |o: &OutputInfo| {
            let [left, top] = o.position.map(f64::from);
            let [w, h] = o.size.map(f64::from);
            (left..left + w).contains(&x) && (top..top + h).contains(&y)
        };
        let screen = self.screens().find(|(o, _)| holds(o));
        let screen = screen.map(|(o, _)| o.name.clone());
        self.move_to_screen(surface, screen.as_deref());
    }

    /// The page of a window goes to a screen of mc with the keyboard, when
    /// the screen that it leaves has another page to show, the one from
    /// before if it can, which starts no program.
    fn move_to_screen(&mut self, surface: &str, output: Option<&str>) {
        let screen = output.filter(|name| self.screens().any(|(o, _)| o.name == *name));
        let page = self.page_with(surface);
        let from = page.as_ref().and_then(|page| self.screen_of(page));
        let (Some(page), Some(from), Some(screen)) = (page, from, screen) else {
            return;
        };
        if from == screen {
            return;
        }
        let left = self.on(&from, |mc| {
            let next = Some(mc.after(&page)).filter(|next| *next != page);
            let next = next.filter(|next| !mc.elsewhere(next) && !mc.starts_program(next));
            next.map(|next| mc.show(&next, false))
        });
        let Some(left) = left else {
            return;
        };
        self.take_screen(screen);
        if let Err(err) = left.and_then(|()| self.show(&page, true)) {
            crate::log::log_warn!("{page} on {screen}: {}", err.message);
        }
    }

    /// The first page of the order that can show on the screen at hand and
    /// starts no program, else the first that can.
    pub(crate) fn free_page(&self) -> Option<String> {
        let free: Vec<String> = (self.order().into_iter())
            .filter(|page| !self.elsewhere(page) && self.current.as_ref() != Some(page))
            .collect();
        let quiet = free.iter().find(|page| !self.starts_program(page)).cloned();
        quiet.or_else(|| free.into_iter().next())
    }

    /// Whether a page starts its program as it shows.
    pub(crate) fn starts_program(&self, page: &str) -> bool {
        let app = self.scenes.get(page).is_some_and(|s| s.app.is_some());
        app && !self.windows.contains_key(page)
    }

    /// Whether mc fills every screen: as a window manager without `--output`.
    fn takes_all(&self) -> bool {
        self.manage_windows && !self.rt.filters()
    }

    /// The outputs that mc can fill: real ones that no other window manager
    /// claims.
    fn free_outputs(&mut self) -> Result<Vec<OutputInfo>, ClientError> {
        let mut outputs = self.rt.outputs()?;
        outputs.retain(|o| o.is_virtual != Some(true));
        if outputs.len() < 2 {
            return Ok(outputs);
        }
        let nodes: Vec<Node> = self.rt.conn.query("*")?;
        outputs.retain(|output| {
            let [x, y] = output.position.map(f64::from);
            let [w, h] = output.size.map(f64::from);
            let middle = [x + w / 2.0, y + h / 2.0];
            claimant_at(&nodes, middle, |owner| owner != NAME).is_none()
        });
        Ok(outputs)
    }

    /// The screens at the start, before the first build: the first output is
    /// the main one.
    pub(crate) fn first_screens(&mut self) -> Result<(), ClientError> {
        let hand = self.output.as_ref().map(|o| o.name.clone());
        self.first_main.clone_from(&hand);
        if self.takes_all() {
            let mut free = self.free_outputs()?;
            free.retain(|o| Some(&o.name) != hand.as_ref());
            self.main = hand;
            self.others = free.into_iter().map(Screen::new).collect();
            self.claims_due = CLAIM_TURNS;
        }
        Ok(())
    }

    /// The screens after a change of the outputs or of the claims of the
    /// other window managers: mc takes those that came or got free, and
    /// leaves those that another one claims, but never its main screen.
    pub(crate) fn sync_screens(&mut self) -> Result<(), ClientError> {
        let Some(main) = self.main_output().map(|o| o.name.clone()) else {
            return Ok(());
        };
        if !self.takes_all() {
            return Ok(());
        }
        let free = self.free_outputs()?;
        let known: Vec<String> = self.screens().map(|(o, _)| o.name.clone()).collect();
        for name in &known {
            if *name != main && free.iter().all(|o| o.name != *name) {
                self.drop_screen(name)?;
            }
        }
        self.first_main.get_or_insert_with(|| main.clone());
        self.main.get_or_insert(main);
        for output in free.into_iter().filter(|o| !known.contains(&o.name)) {
            self.add_screen(output)?;
        }
        self.fill_screens();
        Ok(())
    }

    /// Another window manager came or went: its claim follows, which no
    /// event tells.
    pub(crate) fn expect_claims(&mut self, client: &str) {
        let look = (chora_kit::give::KEYS.iter()).any(|(_, look)| *look == client);
        if look && client != NAME {
            self.claims_due = CLAIM_TURNS;
        }
    }

    /// Looks for the claims that are expected, before mc acts on a page.
    fn sync_expected(&mut self) -> Result<(), ClientError> {
        if self.claims_due == 0 {
            return Ok(());
        }
        self.sync_screens()
    }

    /// Looks for the claims that are expected, at each turn of a timer.
    pub(crate) fn watch_claims(&mut self) -> Result<(), ClientError> {
        if self.claims_due == 0 {
            return Ok(());
        }
        self.claims_due -= 1;
        self.sync_screens()
    }

    /// Makes `output` the main screen. The page that shows on the one before
    /// keeps its screen; the hidden ones go with the column.
    fn set_main(&mut self, output: &str) {
        let before = self.main_output().map(|o| o.name.clone());
        let page = self.main_page().cloned();
        self.main = Some(output.to_owned());
        if let (Some(before), Some(page)) = (before, page) {
            self.homes.insert(page, before);
        }
        let there: Vec<String> = self.screens().map(|(o, _)| o.name.clone()).collect();
        (self.homes).retain(|_, home| home != output && there.contains(home));
    }

    /// A screen comes. The first main screen is the main one again: the
    /// column moves, so every page has another room; else no page changes.
    fn add_screen(&mut self, output: OutputInfo) -> Result<(), ClientError> {
        let name = output.name.clone();
        let mut screen = Screen::new(output);
        let used =
            |set: &u8| self.set & !1 == *set || self.others.iter().any(|s| s.set & !1 == *set);
        screen.set = (1..=u8::MAX / 2)
            .map(|n| 2 * n)
            .find(|set| !used(set))
            .unwrap_or(2);
        self.others.push(screen);
        let main = self.first_main.as_ref() == Some(&name);
        if main {
            self.set_main(&name);
        }
        if self.measure_room() || main {
            return self.build();
        }
        self.raise_screen(&name)
    }

    /// Creates the root group of a screen beside the main one and the pages
    /// that are built for it.
    fn raise_screen(&mut self, name: &str) -> Result<(), ClientError> {
        let output = self.screens().find(|(o, _)| o.name == name);
        let Some(output) = output.map(|(o, _)| o.clone()) else {
            return Ok(());
        };
        let pages = self.pages_at(name);
        self.over.retain(|page| !pages.contains(page));
        let mut commands = Vec::from(self.side_screen(&output));
        commands.extend(pages.iter().flat_map(|page| self.scene_commands(page)));
        let root = self.root_of(&output);
        commands.push(self.regions_over(&root));
        self.apply(commands)?;
        self.built_sides.insert(name.into());
        pages.iter().try_for_each(|page| self.align(page))
    }

    /// The pages that are built for a screen beside the main one.
    fn pages_at(&self, name: &str) -> Vec<String> {
        let here = self.homes.iter().filter(|(_, home)| *home == name);
        here.map(|(page, _)| page.clone())
            .filter(|page| self.scenes.contains_key(page))
            .collect()
    }

    /// The commands that remove the root group of a screen beside the main
    /// one; the windows of `pages` wait under the root of the scene. The
    /// other nodes of the pages go with it, and what is written there ends.
    fn raze_screen(&mut self, name: &str, pages: &[String]) -> Vec<Command> {
        if !self.built_sides.remove(name) {
            return Vec::new();
        }
        let windows = pages.iter().filter_map(|page| self.windows.get(page));
        let moves = windows.map(|surface| Command::Move {
            id: surface.clone(),
            parent: Some(ROOT.into()),
            index: None,
        });
        let removed = |id: String| Command::Remove { id, to: None };
        let commands = moves.chain([removed(side_root(name))]).collect();
        let with_it = pages.iter().map(|page| removed(scene_id(page)));
        self.note_writes(&with_it.collect::<Vec<_>>());
        commands
    }

    /// Leaves a screen that is not the only one. Its page leaves the sight
    /// and stays in the list with its window. When it was at hand, another
    /// one is, and Escape goes back to that page there. When it was the main
    /// one, the first that stays gets the column; else only the pages that
    /// were built for it change.
    fn drop_screen(&mut self, name: &str) -> Result<(), ClientError> {
        let held = self.held_page();
        let hand = self.output.as_ref().is_some_and(|o| o.name == name);
        let foreign = self.focus.holder(NAME, |s| self.holds(s)) == Holder::Foreign;
        let main = self.main_output().map(|o| o.name.clone());
        let was_main = main.as_deref() == Some(name);
        if hand {
            let first = self.others.first().map(|s| s.output.name.clone());
            let Some(next) = main.filter(|_| !was_main).or(first) else {
                return Ok(());
            };
            self.take_screen(&next);
        }
        let Some(at) = self.others.iter().position(|s| s.output.name == name) else {
            return Ok(());
        };
        let pages = self.pages_at(name);
        let razed = self.raze_screen(name, &pages);
        let gone = self.others.remove(at);
        if let Some(page) = gone.page {
            if hand {
                self.trail.push(page.clone());
            }
            self.last_pages.insert(name.into(), page);
        }
        self.homes.retain(|_, home| home != name);
        if was_main {
            let next = self.output.as_ref().map(|o| o.name.clone());
            self.set_main(&next.unwrap_or_default());
        }
        if self.measure_room() || was_main {
            self.apply(razed)?;
            self.build()?;
            return self.keys_after_drop(hand && !foreign);
        }
        self.over.retain(|page| !pages.contains(page));
        let mut commands = razed;
        commands.extend(pages.iter().flat_map(|page| self.scene_commands(page)));
        commands.push(self.regions_over(NAME));
        self.apply(commands)?;
        self.render()?;
        self.hold_page(held.filter(|_| !hand))?;
        self.keys_after_drop(hand && !foreign)
    }

    /// The keyboard of a screen that went goes to the page at hand (`ours`),
    /// so that no hidden program gets it.
    fn keys_after_drop(&mut self, ours: bool) -> Result<(), ClientError> {
        if !ours || self.chat.keys {
            return Ok(());
        }
        let commands = self.keyboard_back();
        self.apply(commands)
    }

    /// Shows a page on each screen that has none.
    pub(crate) fn fill_screens(&mut self) {
        let empty: Vec<String> = (self.others.iter())
            .filter(|s| s.page.is_none())
            .map(|s| s.output.name.clone())
            .collect();
        for screen in empty {
            let before = self.last_pages.get(&screen).cloned();
            self.on(&screen, |mc| {
                let known = |page: &String| mc.scenes.contains_key(page) && !mc.elsewhere(page);
                let page = before.filter(known).or_else(|| mc.free_page());
                if let Some(page) = page
                    && let Err(err) = mc.show(&page, false)
                {
                    crate::log::log_warn!("{page}: {}", err.message);
                }
            });
        }
    }

    /// After a restart each screen shows again what it showed `before`, and
    /// the page `keys` or the window `held` that had the keyboard has it, or
    /// the page of the screen in use, unless another look has it. A page whose
    /// program ended does not start it again.
    pub(crate) fn show_again(
        &mut self,
        before: &[Before],
        keys: Option<&str>,
        held: Option<String>,
    ) -> Result<(), ClientError> {
        let page = |before: &Before| match &before.window {
            Some(window) => self.page_of(window),
            None => (self.scenes.contains_key(&before.page) && !self.starts_program(&before.page))
                .then(|| before.page.clone()),
        };
        let pages: HashMap<String, String> = (before.iter())
            .filter_map(|before| Some((before.screen.clone(), page(before)?)))
            .collect();
        let screens: Vec<String> = self.screens().map(|(o, _)| o.name.clone()).collect();
        if !screens.iter().any(|screen| pages.contains_key(screen)) {
            return Ok(());
        }
        for screen in screens {
            self.take_screen(&screen);
            if let Some(page) = pages.get(&screen) {
                self.step_to(page);
                self.settle_page(page);
            } else if self
                .current
                .as_ref()
                .is_some_and(|p| pages.values().any(|q| q == p))
            {
                self.current = None;
                self.current = self.free_page();
            }
        }
        self.build()?;
        let had_keys = |before: &&Before| Some(self.page_node(&before.page).as_str()) == keys;
        let page = before.iter().find(had_keys);
        let held = held.filter(|surface| page.is_none() && self.in_sight(surface));
        let used = match held.as_ref().map(|surface| self.page_of(surface)) {
            Some(page) => page.and_then(|page| self.screen_of(&page)),
            None => match page.filter(|page| self.screens().any(|(o, _)| o.name == page.screen)) {
                Some(page) => Some(page.screen.clone()),
                None => self.screen_in_use()?,
            },
        };
        if let Some(used) = used {
            self.take_screen(&used);
        }
        let commands = match (held, page) {
            (Some(surface), _) => vec![self.focus.to(Some(surface))],
            (None, Some(page)) if self.current.as_ref() == Some(&page.page) => {
                let node = keys.map(Into::into);
                vec![self.focus.to(None), self.focus.to_node(node)]
            }
            _ if held_by_another_look(&mut self.rt.conn, NAME)? => Vec::new(),
            _ => self.keyboard_back(),
        };
        self.apply(commands)?;
        self.render()
    }

    /// The meta of the root group of a screen that shows `page`: what a
    /// restart reads back, and the tag of a pane on the main one.
    pub(crate) fn root_meta(
        &self,
        output: &OutputInfo,
        page: Option<&str>,
    ) -> BTreeMap<String, String> {
        let page = page.unwrap_or_default().to_owned();
        let mut meta = BTreeMap::from([(SCREEN.into(), output.name.clone())]);
        if self.root_of(output) == NAME {
            meta.insert("pane".into(), page.clone());
            meta.insert(KEYS.into(), self.keys_node.clone().unwrap_or_default());
        }
        meta.insert(PAGE.into(), page);
        meta
    }

    /// The core told which node has the keyboard: the root group of mc notes
    /// it for a restart. A layer surface or the lock takes the keys from a
    /// page for a while, and the core still focuses the page under it.
    pub(crate) fn note_keys(
        &mut self,
        node: Option<&str>,
        owner: Option<&str>,
    ) -> Result<(), ClientError> {
        self.keys_node = if node.is_some() {
            node.filter(|_| owner == Some(NAME)).map(Into::into)
        } else {
            let mut focus = self.focus.clone();
            focus.refresh_node(&mut self.rt.conn, NAME);
            focus.node().map(Into::into)
        };
        if !self.built {
            return Ok(());
        }
        let page = self.keys_node.clone().unwrap_or_default();
        self.apply(vec![Command::Update {
            id: NAME.into(),
            props: PropsUpdate {
                meta: Some(BTreeMap::from([(KEYS.into(), page)])),
                ..PropsUpdate::default()
            },
        }])
    }

    /// The root group of the screen at hand notes the page that shows now.
    pub(crate) fn note_page(&self, page: &str) -> Option<Command> {
        let output = self.output.as_ref()?;
        Some(Command::Update {
            id: self.root_of(output),
            props: PropsUpdate {
                meta: Some(self.root_meta(output, Some(page))),
                ..PropsUpdate::default()
            },
        })
    }

    /// The page of a window.
    fn page_of(&self, surface: &str) -> Option<String> {
        let page = self.windows.iter().find(|(_, s)| *s == surface);
        page.map(|(page, _)| page.clone())
    }

    /// `scene.show`: shows a page on the screen `output`, or on the one that
    /// the person uses; a page that another screen shows stays there.
    pub(crate) fn show_on(&mut self, name: &str, output: Option<&str>) -> Result<(), RpcError> {
        self.sync_expected().map_err(RpcError::rejected)?;
        let used = self.screen_in_use().map_err(RpcError::rejected)?;
        let Some(output) = output.map(str::to_owned).or(used) else {
            return self.show(name, false);
        };
        if !self.screens().any(|(o, _)| o.name == output) {
            return Err(RpcError::invalid_params(format!(
                "mc fills no output {output}"
            )));
        }
        self.on(&output, |mc| mc.show(name, false))
    }

    /// The page of each screen, by output.
    pub(crate) fn shown_pages(&self) -> BTreeMap<&String, Option<&String>> {
        self.screens().map(|(o, page)| (&o.name, page)).collect()
    }

    /// An output came or changed: only its own pages are built again.
    pub(crate) fn output_changed(&mut self, output: OutputInfo) -> Result<(), ClientError> {
        let name = output.name.clone();
        let free = self.book.output_back(&name, &mut self.rt.conn)?;
        if self.output.is_none() {
            let page = self.last_pages.get(&name);
            let page = page.filter(|page| self.scenes.contains_key(*page));
            self.current = page.cloned().or(self.current.take());
            self.first_main.get_or_insert(name);
            self.output = Some(output);
            self.build()?;
            self.sync_screens()?;
            free.iter().try_for_each(|event| self.lifecycle(event))?;
            if self.current.is_none() {
                self.show(&self.after(""), false)?;
            }
            return Ok(());
        }
        let main = self.main_output().is_some_and(|o| o.name == name);
        let hand = self.output.iter_mut();
        let known = hand
            .chain(self.others.iter_mut().map(|s| &mut s.output))
            .find(|o| o.name == name);
        let Some(known) = known else {
            return self.sync_screens();
        };
        let same = *known == output;
        *known = output;
        if self.measure_room() {
            self.build()
        } else if main {
            self.build_screens(false)
        } else if same {
            Ok(())
        } else {
            self.build_side(&name)
        }
    }

    /// Builds a screen beside the main one again, with its pages.
    fn build_side(&mut self, name: &str) -> Result<(), ClientError> {
        self.end_writes()?;
        let held = self.held_page();
        let pages = self.pages_at(name);
        let razed = self.raze_screen(name, &pages);
        self.apply(razed)?;
        self.on(name, Self::draw_anew);
        self.raise_screen(name)?;
        self.render()?;
        self.hold_page(held)
    }

    /// An output is gone. The next one that stays takes the scenes of the
    /// only one (W11). An mc of certain screens lets its windows go without
    /// them, so that another look shows them, and claims none: another look
    /// may have the one that comes to the same place.
    pub(crate) fn output_left(&mut self, gone: &str) -> Result<(), ClientError> {
        if !self.screens().any(|(output, _)| output.name == gone) {
            return Ok(());
        }
        if self.others.is_empty() {
            let page = self.current.clone().map(|page| (gone.to_owned(), page));
            self.last_pages.extend(page);
            self.output = (self.rt.outputs()?.into_iter()).find(|o| o.name != gone);
            self.main = None;
            if self.output.is_some() {
                return self.build();
            }
            if self.manage_windows && self.rt.filters() {
                self.current = None;
                self.apply(withdrawn(NAME))?;
            }
            let name = gone.to_owned();
            return self.lifecycle(&Event::OutputRemoved { name });
        }
        self.drop_screen(gone)
    }

    /// The regions of the screen at hand have no nodes any more.
    fn draw_anew(&mut self) {
        self.rendered = None;
        self.left = None;
        self.sigs.clear();
    }

    /// Numbers the sets of the regions, two for each screen: the main one
    /// has the first two. Without `sides` only that one draws anew.
    pub(crate) fn number_sets(&mut self, sides: bool) {
        if !sides {
            let main = self.main_output().map(|o| o.name.clone());
            return self.on(&main.unwrap_or_default(), Self::draw_anew);
        }
        let mut next = 0;
        let main = self.main_output().map(|o| o.name.clone());
        let mut number = |output: &str, set: u8| {
            if Some(output) == main.as_deref() {
                return set & 1;
            }
            next += 2;
            next | (set & 1)
        };
        if let Some(output) = &self.output {
            self.set = number(&output.name, self.set);
        }
        self.draw_anew();
        for screen in &mut self.others {
            screen.set = number(&screen.output.name, screen.set);
            screen.rendered = None;
            screen.left = None;
            screen.sigs.clear();
        }
    }

    /// The set of the regions of the main screen.
    pub(crate) fn main_set(&self) -> u8 {
        if self.at_main() {
            return self.set;
        }
        let main = self.main_output().map(|o| &o.name);
        let found = (self.others.iter()).find(|s| Some(&s.output.name) == main);
        found.map_or(self.set, |s| s.set)
    }
}

#[cfg(test)]
mod tests;
