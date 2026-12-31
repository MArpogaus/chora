//! The context that picks the HUD folder (`docs/hud.md`): which window
//! manager owns the focused window, the space around it, the focused app,
//! the state of the voice agent and its helpers. The host keeps one record
//! and re-evaluates it [`DEBOUNCE`] after the first change of a burst. It
//! never switches while a question waits or the chat field has the
//! keyboard.

use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

use crate::{Agent, assistant::Assistant, card, folders};
use chora_kit::hud::Context;
use chora_scene::{
    Command, OutputInfo,
    ipc::{ClientError, Filter, Query},
};

use serde_json::Value;

/// How long the host waits after the last change before it re-evaluates.
pub const DEBOUNCE: Duration = Duration::from_millis(150);

/// The longest that a burst of changes can keep the host from evaluating.
pub const MAX_WAIT: Duration = Duration::from_secs(1);

/// The shortest time that a context shows before the next switch.
pub const DWELL: Duration = Duration::from_secs(1);

/// A claim of a window manager: its owner and its area in scene
/// coordinates.
pub type Claim = (String, [f64; 4]);

/// Where the focus is: the fields of the context that the scene tells.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Place {
    /// The window manager of the focused window.
    pub wm: String,
    /// The window manager of the space that shows the window.
    pub space: String,
    /// The `app_id` of the focused window.
    pub app: String,
    /// The output that shows the focused window.
    pub output: String,
    /// A window has the focus.
    pub focused: bool,
    /// The screens: the outputs that are not virtual.
    pub screens: Vec<String>,
    /// The outputs that the focused window fills from edge to edge.
    pub filled: Vec<String>,
}

/// The claims of the nodes of a query: owner and area, for each visible node
/// that claims one.
#[must_use]
pub fn claims_of(nodes: &[Value]) -> Vec<Claim> {
    nodes
        .iter()
        .filter(|node| node["visible"].as_bool().unwrap_or(true))
        .filter_map(|node| {
            let owner = node["owner"].as_str()?.to_owned();
            let area = node["claim"].as_array()?;
            let mut numbers = area.iter().filter_map(Value::as_f64);
            let area = [
                numbers.next()?,
                numbers.next()?,
                numbers.next()?,
                numbers.next()?,
            ];
            Some((owner, area))
        })
        .collect()
}

/// The output that shows most of a window, from the `rects` of its node.
fn output_of(node: &Value) -> Option<String> {
    let area = |rect: &Value| {
        let side = |at: usize| rect[at].as_f64().unwrap_or(0.0);
        side(2) * side(3)
    };
    node["rects"]
        .as_object()?
        .iter()
        .max_by(|(_, a), (_, b)| area(a).total_cmp(&area(b)))
        .map(|(name, _)| name.clone())
}

/// Whether a window shows on all of an output, its bars too.
fn fills(node: &Value, output: &OutputInfo) -> bool {
    let rect = &node["rects"][&output.name];
    let side = |at: usize| rect[at].as_f64().unwrap_or(0.0);
    let [w, h] = output.size.map(f64::from);
    rect.is_array()
        && side(0) <= 0.0
        && side(1) <= 0.0
        && side(0) + side(2) >= w
        && side(1) + side(3) >= h
}

/// The owner of the largest claim that contains a point: the window
/// manager of the whole space, around those of its panes. Of equal claims,
/// the owner that comes first by name.
fn claimant(claims: &[Claim], [px, py]: [f64; 2]) -> Option<&str> {
    claims
        .iter()
        .filter(|(_, [x, y, w, h])| (*x..x + w).contains(&px) && (*y..y + h).contains(&py))
        .max_by(|(owner_a, a), (owner_b, b)| {
            (a[2] * a[3])
                .total_cmp(&(b[2] * b[3]))
                .then_with(|| owner_b.cmp(owner_a))
        })
        .map(|(owner, _)| owner.as_str())
}

/// The place of the focus, from the focused surface of a query (none: no
/// focus), the claims and the outputs. Without a focus, the window manager
/// is the one that claims the first output and the app is empty; the
/// [`Switcher`] keeps the space of before. The [`Switcher`] keeps the
/// output of the HUD while it is a screen, so that the HUD does not jump
/// between screens with the focus. The output is
/// never a virtual one: its content shows only where a pane of its owner
/// draws it.
#[must_use]
pub fn place_of(focused: Option<&Value>, claims: &[Claim], outputs: &[OutputInfo]) -> Place {
    let named = focused.and_then(output_of);
    let mut screens = outputs.iter().filter(|o| o.is_virtual != Some(true));
    let first = screens.clone().next();
    let output = named
        .as_deref()
        .and_then(|name| screens.find(|o| o.name == name))
        .or(first);
    let space = output
        .and_then(|output| {
            let [x, y, w, h] = output.layout_area().map(f64::from);
            claimant(claims, [x + w / 2.0, y + h / 2.0])
        })
        .unwrap_or_default();
    let wm = focused
        .and_then(|node| node["owner"].as_str())
        .unwrap_or(space);
    Place {
        wm: wm.to_owned(),
        space: space.to_owned(),
        app: focused
            .and_then(|node| node["surface"]["app_id"].as_str())
            .unwrap_or_default()
            .to_owned(),
        output: output.map(|o| o.name.clone()).unwrap_or_default(),
        focused: focused.is_some(),
        screens: (outputs.iter())
            .filter(|o| o.is_virtual != Some(true))
            .map(|o| o.name.clone())
            .collect(),
        filled: (outputs.iter())
            .filter(|o| focused.is_some_and(|node| fills(node, o)))
            .map(|o| o.name.clone())
            .collect(),
    }
}

/// `none`, `any`, `working` or `question`, for the states of the helpers.
#[must_use]
pub fn agents_of<'a>(states: impl IntoIterator<Item = &'a str>) -> &'static str {
    states.into_iter().fold("none", |found, state| {
        let rank = |name| {
            ["none", "any", "working", "question"]
                .iter()
                .position(|n| *n == name)
        };
        let this = match state {
            "question" => "question",
            "working" | "thinking" => "working",
            _ => "any",
        };
        if rank(this) > rank(found) {
            this
        } else {
            found
        }
    })
}

/// What a new context does to the look on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// Nothing.
    Keep,
    /// The values are picked again from the folder, and the figure is built
    /// again if they differ.
    Pick,
    /// The figure is built again on another output, with the values that
    /// the context picks (the theme may change with the output).
    Move,
    /// Another folder loads.
    Reload,
}

/// The change for a new context. `now` is the folder on the screen,
/// `wanted` the folder that the rules name and `failed` a folder that did
/// not load, which is not asked for again. `watches` are the fields that
/// the panels of the folder read.
#[must_use]
pub fn change(
    (now, wanted, failed): (&str, &str, Option<&str>),
    watches: &std::collections::BTreeSet<String>,
    (old, new): (&Context, &Context),
) -> Change {
    if wanted != now && failed != Some(wanted) {
        Change::Reload
    } else if old.output != new.output {
        Change::Move
    } else if watches.iter().any(|key| old.get(key) != new.get(key)) {
        Change::Pick
    } else {
        Change::Keep
    }
}

/// The context of the host, and the time of its next re-evaluation.
#[derive(Debug)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "four independent holds of one record"
)]
pub struct Switcher {
    applied: Context,
    wanted: Context,
    due: Option<Instant>,
    first: Option<Instant>,
    switched: Option<Instant>,
    focused: Option<String>,
    app: String,
    /// The size of the focused window, as it last told.
    size: Option<[i32; 2]>,
    /// The outputs that the focused window fills.
    filled: Vec<String>,
    /// The outputs that each look told as covered.
    covered: BTreeMap<String, Vec<String>>,
    scene: bool,
    question: bool,
    field: bool,
    /// The theme that each window manager named, by client.
    themes: BTreeMap<String, String>,
    /// Dark mode of the settings of the system (`appearance.dark`): when
    /// set, the theme of every look, whatever it named.
    system_dark: Option<bool>,
    /// The client that holds the slot of the chat of the folder: its theme
    /// is the look's where no window manager claims the screen.
    look: Option<String>,
    /// The camera stands in a face of the cube: the look of the focused
    /// window is the look on the screen, whatever space holds the cube.
    face: String,
    /// The folder and the theme that `assistant.look` last told.
    told: Option<(String, bool)>,
}

impl Default for Switcher {
    fn default() -> Self {
        Self::new()
    }
}

impl Switcher {
    /// A host that has seen nothing yet: the agent sleeps, no helper works
    /// and no chat is open.
    #[must_use]
    pub fn new() -> Self {
        let context = Context {
            state: "asleep".into(),
            agents: "none".into(),
            chat: "none".into(),
            theme: "light".into(),
            ..Context::default()
        };
        Self {
            applied: context.clone(),
            wanted: context,
            due: None,
            first: None,
            switched: None,
            focused: None,
            app: String::new(),
            size: None,
            filled: Vec::new(),
            covered: BTreeMap::new(),
            scene: true,
            question: false,
            field: false,
            themes: BTreeMap::new(),
            system_dark: None,
            look: None,
            face: String::new(),
            told: None,
        }
    }

    /// Whether the folder and the theme differ from the last that were
    /// told; they are the last told from now on.
    pub fn look_told(&mut self, folder: &str, dark: bool) -> bool {
        let now = (folder.to_owned(), dark);
        self.told.replace(now.clone()).as_ref() != Some(&now)
    }

    /// A listener came that heard no look: the next one is told in any case.
    pub fn forget_told(&mut self) {
        self.told = None;
    }

    /// The camera stands in a face of a manager.
    #[must_use]
    pub fn in_face(&self) -> bool {
        !self.face.is_empty()
    }

    /// The camera of the construct stands in the face of a manager, named
    /// by `construct.view {face}`, or leaves it (an empty name). The host
    /// evaluates at once: a step in or back is one move of the person and
    /// no burst, and the figure of a face that stays through [`DEBOUNCE`]
    /// and [`DWELL`] hangs over the space while the camera flies.
    pub fn set_face(&mut self, face: &str, now: Instant) {
        if self.face == face {
            return;
        }
        face.clone_into(&mut self.face);
        self.switched = None;
        self.first = now.checked_sub(MAX_WAIT);
        self.touch(now);
    }

    /// The context that the HUD shows.
    #[must_use]
    pub fn applied(&self) -> &Context {
        &self.applied
    }

    /// The HUD goes to another screen. False when it is there.
    fn go_to(&mut self, output: &str, now: Instant) -> bool {
        if self.wanted.output == output {
            return false;
        }
        output.clone_into(&mut self.wanted.output);
        self.touch(now);
        true
    }

    /// Something of the scene changed: re-evaluate [`DEBOUNCE`] after the
    /// last change of the burst, at the latest [`MAX_WAIT`] after its first
    /// and [`DWELL`] after the last switch.
    pub fn touch(&mut self, now: Instant) {
        self.scene = true;
        self.schedule(now);
    }

    fn schedule(&mut self, now: Instant) {
        let first = *self.first.get_or_insert(now);
        let due = (now + DEBOUNCE).min(first + MAX_WAIT);
        self.due = Some(self.switched.map_or(due, |at| due.max(at + DWELL)));
    }

    /// The keyboard focus moved to a surface, or to none.
    pub fn focus_changed(&mut self, surface: Option<&str>, now: Instant) {
        self.focused = surface.map(str::to_owned);
        self.touch(now);
    }

    /// Whether the focused window fills the output of the HUD, or a look
    /// told that a window covers it.
    #[must_use]
    pub fn full_screen(&self) -> bool {
        let output = &self.applied.output;
        let mut told = self.covered.values();
        self.filled.contains(output) || told.any(|covered| covered.contains(output))
    }

    /// The outputs that a look says are covered by a window on the full
    /// screen (`look.view {covered}`); none when the look went.
    pub fn set_covered(&mut self, look: &str, covered: Vec<String>) {
        self.covered.insert(look.to_owned(), covered);
    }

    /// A surface changed its title, size or app id: only the app id and the
    /// size of the focused window, when they differ, change the context.
    pub fn surface_changed(
        &mut self,
        surface: &str,
        (app_id, size): (Option<&str>, Option<[i32; 2]>),
        now: Instant,
    ) {
        let app = app_id.unwrap_or_default();
        let same = self.app == app && self.size == size;
        if self.focused.as_deref() == Some(surface) && !same {
            app.clone_into(&mut self.app);
            self.size = size;
            self.touch(now);
        }
    }

    /// The state of the voice agent, as the context names it.
    pub fn set_state(&mut self, state: &str, now: Instant) {
        self.set(|context| &mut context.state, state, now);
    }

    /// A chat view shows or not.
    pub fn set_chat(&mut self, open: bool, now: Instant) {
        self.set(
            |context| &mut context.chat,
            if open { "open" } else { "none" },
            now,
        );
    }

    /// The state of the helpers, as the context names it.
    pub fn set_agents(&mut self, agents: &str, now: Instant) {
        self.set(|context| &mut context.agents, agents, now);
    }

    /// A window manager named its theme, `light` or `dark`; another word
    /// changes nothing.
    pub fn set_theme(&mut self, client: &str, theme: &str, now: Instant) {
        if !["light", "dark"].contains(&theme) {
            return;
        }
        self.themes.insert(client.to_owned(), theme.to_owned());
        let theme = self.theme_of(&self.wanted);
        self.set(|context| &mut context.theme, &theme, now);
    }

    /// The settings of the system changed: dark mode of every look, or
    /// unset, the theme that each look named.
    pub fn set_system_dark(&mut self, dark: Option<bool>, now: Instant) {
        self.system_dark = dark;
        let theme = self.theme_of(&self.wanted);
        self.set(|context| &mut context.theme, &theme, now);
    }

    /// The folder of a look that named itself with `look.theme`: the one
    /// of the space of the context, else of its window manager, when
    /// `exists` finds it. A look ships its folder in its own directory,
    /// so the rules need no line for it.
    pub fn look_folder(&self, context: &Context, exists: impl Fn(&str) -> bool) -> Option<String> {
        [&context.space, &context.wm]
            .into_iter()
            .find(|name| self.themes.contains_key(name.as_str()) && exists(name))
            .cloned()
    }

    /// The client that the folder on the screen names as the holder of the
    /// slot of its chat, none when it names no slot.
    pub fn set_look_client(&mut self, client: Option<String>, now: Instant) {
        if self.look == client {
            return;
        }
        self.look = client;
        let theme = self.theme_of(&self.wanted);
        self.set(|context| &mut context.theme, &theme, now);
    }

    /// The theme of the space, else of the window manager, else of the
    /// client of the slot, else light.
    fn theme_of(&self, context: &Context) -> String {
        if let Some(dark) = self.system_dark {
            return (if dark { "dark" } else { "light" }).to_owned();
        }
        let look = self
            .look
            .as_ref()
            .and_then(|client| self.themes.get(client));
        (self.themes.get(&context.space))
            .or_else(|| self.themes.get(&context.wm))
            .or(look)
            .map_or_else(|| "light".to_owned(), String::clone)
    }

    fn set(&mut self, field: fn(&mut Context) -> &mut String, value: &str, now: Instant) {
        let slot = field(&mut self.wanted);
        if slot != value {
            value.clone_into(slot);
            self.schedule(now);
        }
    }

    /// A question waits or not: the context stays while one does.
    pub fn hold_question(&mut self, on: bool, now: Instant) {
        let was = self.held();
        self.question = on;
        self.after_hold(was, now);
    }

    /// The chat field has the keyboard or not: the context stays while it
    /// has.
    pub fn hold_field(&mut self, on: bool, now: Instant) {
        let was = self.held();
        self.field = on;
        self.after_hold(was, now);
    }

    fn held(&self) -> bool {
        self.question || self.field
    }

    fn after_hold(&mut self, was: bool, now: Instant) {
        if was && !self.held() && self.due.is_some() {
            self.first = Some(now);
            self.due = Some(now + DEBOUNCE);
        }
    }

    /// When to re-evaluate; never while a question waits or the field has
    /// the keyboard.
    ///
    /// The one change that the field does not hold is the theme: a look
    /// that names its theme late (a slow start) would stay in the wrong
    /// one until the chat closes (sh-126), so the theme moves alone. Before
    /// the first look the field holds nothing: a chat opened right after
    /// the login would keep the neutral folder.
    #[must_use]
    pub fn due(&self) -> Option<Instant> {
        self.due
            .filter(|_| !self.question && (!self.theme_only() || self.theme_pending()))
    }

    /// The theme that is wanted is not the one that shows.
    fn theme_pending(&self) -> bool {
        self.wanted.theme != self.applied.theme
    }

    /// Whether the scene changed since the last evaluation, so that the
    /// place of the focus is to be read again.
    #[must_use]
    pub fn wants_place(&self) -> bool {
        self.scene && !self.theme_only()
    }

    /// The field has the keyboard and no question waits: only the theme
    /// is evaluated, the rest of the context waits for the field, once a
    /// look shows.
    fn theme_only(&self) -> bool {
        self.field && !self.question && !self.applied.space.is_empty()
    }

    /// Ends a burst with the place of the focus, when it was read. The new
    /// context, when it differs from the one that shows. While no window
    /// manager claims the screen, the place is read again after
    /// [`MAX_WAIT`], since a claim sends no event.
    pub fn resolve(&mut self, place: Option<Place>, now: Instant) -> Option<Context> {
        if self.theme_only() {
            return self.resolve_theme(now);
        }
        self.due = None;
        self.first = None;
        self.scene = false;
        if let Some(place) = place {
            self.app.clone_from(&place.app);
            self.filled = place.filled;
            let kept = place.screens.contains(&self.wanted.output);
            if place.focused || !kept || place.output == self.wanted.output {
                let stepped = !self.face.is_empty();
                let held = place.focused && !place.wm.is_empty();
                self.wanted.space = if stepped {
                    self.face.clone()
                } else {
                    place.space
                };
                self.wanted.wm = if stepped && !held {
                    self.face.clone()
                } else {
                    place.wm
                };
            }
            if !kept {
                self.wanted.output = place.output;
            } else if !place.focused {
                self.wanted.wm.clone_from(&self.wanted.space);
            }
            self.wanted.app = place.app;
            self.wanted.theme = self.theme_of(&self.wanted);
        }
        if self.wanted.space.is_empty() {
            self.scene = true;
            self.due = Some(now + MAX_WAIT);
        }
        (self.wanted != self.applied).then(|| {
            self.switched = Some(now);
            self.applied = self.wanted.clone();
            self.applied.clone()
        })
    }
}

impl Switcher {
    /// The evaluation while the field has the keyboard: the context that
    /// shows takes the theme that is wanted and nothing else. What else
    /// changed stays due, held until the field lets go.
    fn resolve_theme(&mut self, now: Instant) -> Option<Context> {
        let mut shown = self.applied.clone();
        shown.theme.clone_from(&self.wanted.theme);
        self.first = None;
        self.due = (shown != self.wanted || self.scene).then_some(now + DEBOUNCE);
        (shown != self.applied).then(|| {
            self.switched = Some(now);
            self.applied = shown.clone();
            shown
        })
    }
}

impl Agent {
    /// When the context is evaluated next, if something changed.
    pub fn switch_due(&mut self, now: Instant) -> Option<Instant> {
        self.switcher.hold_question(self.card.is_some(), now);
        self.switcher.hold_field(self.chat.keyboard(), now);
        self.switcher.due()
    }

    /// Evaluates the context when its burst of changes has ended.
    pub fn switch_step(&mut self, now: Instant) -> Result<(), ClientError> {
        if !self.deferred.is_empty() && self.card.is_none() {
            self.deferred.clear();
            let commands = self.replace_assistant()?;
            self.apply(commands)?;
            self.chat_restyle()?;
            for old in std::mem::take(&mut self.stale) {
                let _ = std::fs::remove_dir_all(old);
            }
        }
        if self.switch_due(now).is_some_and(|due| due <= now) {
            self.evaluate(now)?;
        }
        Ok(())
    }

    /// Reads the place of the focus and, when the context changed, builds
    /// the look of the folder that its rule names. The question card is not
    /// touched: no evaluation runs while one waits.
    pub fn evaluate(&mut self, now: Instant) -> Result<(), ClientError> {
        let place = if self.switcher.wants_place() {
            Some(self.read_place()?)
        } else {
            None
        };
        let Some(context) = self.switcher.resolve(place, now) else {
            return match self.shown_figure() {
                Some(shown) => self.apply(vec![shown]),
                None => Ok(()),
            };
        };
        let mut commands = self.restyle(&context)?;
        commands.extend(self.shown_figure());
        self.apply(commands)?;
        if self.card.is_none() {
            for old in std::mem::take(&mut self.stale) {
                let _ = std::fs::remove_dir_all(old);
            }
        }
        Ok(())
    }

    /// The chat opens: the HUD goes to the screen that the person works on,
    /// or to the one where the look of that screen keeps a place for the
    /// chat; an open chat and a question on the screen stay as they are.
    ///
    /// # Errors
    ///
    /// The socket fails.
    pub fn go_to_the_person(&mut self) -> Result<(), ClientError> {
        if self.chat.is_open() || self.card.is_some() {
            return Ok(());
        }
        let mut outputs = self.rt.outputs_in_use_first()?;
        outputs.retain(|o| o.is_virtual != Some(true));
        let kept = self.line_slot.as_ref().or(self.slot.as_ref());
        let place = kept.and_then(|(client, output, _)| {
            let place = outputs.iter().find(|o| o.name == *output)?;
            Some((client.clone(), place.clone()))
        });
        let mut screen = outputs.into_iter().next();
        if let (Some(used), Some((client, place))) = (&screen, place) {
            let area = [used.position, used.size].concat();
            let area = [0, 1, 2, 3].map(|side| f64::from(area[side]));
            let same_look = self.rt.conn.claims_over(&client, area);
            if used.name != place.name && same_look.unwrap_or(false) {
                screen = Some(place);
            }
        }
        let now = chora_kit::clock::now();
        self.switcher.hold_field(false, now);
        if screen.is_some_and(|o| self.switcher.go_to(&o.name, now)) {
            self.evaluate(now)?;
        }
        Ok(())
    }

    /// The look took its place for the HUD from the screen `before` to
    /// another one: a HUD that stood on that screen goes along, but not from
    /// an open chat or a question.
    pub fn go_with_the_place(&mut self, before: Option<String>) {
        let stood = before.is_some_and(|output| self.switcher.applied().output == output);
        if let Some((_, output, _)) = &self.line_slot
            && stood
            && !self.chat.is_open()
            && self.card.is_none()
        {
            self.switcher.go_to(output, chora_kit::clock::now());
        }
    }

    /// The place of the focus: the focused window and the claims of the
    /// window managers.
    fn read_place(&mut self) -> Result<Place, ClientError> {
        let focused = Query {
            selector: "kind:surface".into(),
            filter: Some(Filter {
                focused: true,
                ..Filter::default()
            }),
        };
        let focused: Vec<Value> = self.rt.conn.call("scene.query", focused)?;
        let groups: Vec<Value> = self.rt.conn.call("scene.query", Query::new("kind:group"))?;
        let outputs = self.rt.outputs()?;
        Ok(place_of(focused.first(), &claims_of(&groups), &outputs))
    }

    /// The folder that draws in a context: that of the first rule that
    /// matches, a rule `@look` giving the folder of a look that named
    /// itself and ships one; `hud` when no rule does.
    fn wanted_folder(&self, context: &Context) -> String {
        let roots = &self.source.roots;
        self.settings.value.folder_of_looks(context, |context| {
            let ships = |name: &str| folders::find(roots, name).is_some();
            self.switcher.look_folder(context, ships)
        })
    }

    /// The values that the folder picks in a context.
    fn repicked(&self, context: &Context) -> Option<crate::config::Values> {
        let theme = &self.theme;
        self.values.repick(context, |sheet| theme.sheet_size(sheet))
    }

    /// The island that a new look drew crossfades from the theme of the look
    /// before, so that the pill does not snap with the space (dj1-11).
    fn fade_island(&mut self, was_dark: Option<bool>) -> Vec<Command> {
        let (Some(dark), Some(a)) = (was_dark, self.assistant.as_mut()) else {
            return Vec::new();
        };
        let now = chora_kit::clock::now();
        a.fade_from(dark, now);
        a.fade_frame(&mut self.theme, now)
    }

    /// The commands that show the context: the look of the folder of the
    /// rules when the folder changed, the values picked again when a field
    /// that a panel reads changed, the figure on the output of the focus. A
    /// folder that fails to load leaves the look as it is and is not asked
    /// for again. The cache of the old look goes with the stale ones: the
    /// figure on the screen draws with its files, the ring shader among
    /// them, until the commands are applied.
    pub fn restyle(&mut self, context: &Context) -> Result<Vec<Command>, ClientError> {
        let wanted = if self.source.assets.is_some() {
            self.folder.clone()
        } else {
            self.wanted_folder(context)
        };
        let shown = (
            self.folder.as_str(),
            wanted.as_str(),
            self.failed.as_deref(),
        );
        let how = change(shown, &self.values.watches, (&self.look_context, context));
        self.look_context = context.clone();
        let mut was_dark = None;
        match how {
            Change::Keep => return Ok(Vec::new()),
            Change::Move => {
                if let Some(picked) = self.repicked(context) {
                    self.values = picked;
                }
            }
            Change::Pick => match self.repicked(context).filter(|p| *p != self.values) {
                Some(picked) => self.values = picked,
                None => return Ok(Vec::new()),
            },
            Change::Reload => match self.source.load(&wanted, context) {
                Ok((theme, values, cache)) => {
                    was_dark = Some(self.values.dark);
                    self.theme = theme;
                    self.values = values;
                    self.folder = wanted;
                    self.failed = None;
                    let old = std::mem::replace(&mut self.look_cache, cache);
                    self.stale.push(old);
                    self.watch_slot()?;
                }
                Err(err) => {
                    crate::log::log_warn!("chora-assistant: hud {wanted}: {err}; the look stays");
                    self.failed = Some(wanted);
                    return Ok(Vec::new());
                }
            },
        }
        self.redraw(was_dark)
    }

    /// The commands that draw the look again after it changed: the old
    /// island and badge go, the new ones follow, the chat and the other
    /// clients are told.
    fn redraw(&mut self, was_dark: Option<bool>) -> Result<Vec<Command>, ClientError> {
        let mut commands = Vec::new();
        if self.assistant.take().is_some() {
            commands.push(Assistant::remove());
        }
        if std::mem::take(&mut self.badge) {
            commands.push(Command::Remove {
                id: card::BADGE.into(),
                to: None,
            });
        }
        commands.extend(self.sync_assistant(chora_kit::clock::now())?);
        self.greet_on_entry(chora_kit::clock::now());
        commands.extend(self.fade_island(was_dark));
        commands.extend(self.say_again(chora_kit::clock::now()));
        commands.extend(self.sync_badge()?);
        commands.extend(self.sync_row()?);
        self.chat_restyle()?;
        self.tell_look()?;
        Ok(commands)
    }
}

#[cfg(test)]
mod tests {
    use chora_kit::hud::When;
    use serde_json::json;

    use super::*;
    use crate::config::Config;

    fn output(name: &str, position: [i32; 2]) -> OutputInfo {
        OutputInfo {
            name: name.into(),
            position,
            size: [1280, 800],
            scale: 1.0,
            camera: chora_scene::Transform::default(),
            work_area: [position[0], position[1], 1280, 800],
            default_work_area: [position[0], position[1], 1280, 800],
            is_virtual: None,
            owner: None,
        }
    }

    fn window(owner: &str, app: &str, output: &str) -> Value {
        json!({"id": "s1", "owner": owner, "focused": true,
            "surface": {"app_id": app}, "rects": {output: [10, 10, 300, 200]}})
    }

    fn group(owner: &str, claim: [f64; 4]) -> Value {
        json!({"id": format!("{owner}-root"), "owner": owner, "claim": claim})
    }

    fn rules(yaml: &str) -> Config {
        chora_kit::settings::parse(&format!(
            "enabled: true\nposition: null\nhud: neutral\n{yaml}"
        ))
        .unwrap()
    }

    const SHIPPED_AND_LOOKS: &str = "huds:\n  - {when: {space: construct}, folder: construct}\n  - {folder: '@look'}\n  - {when: {wm: mc}, folder: mc}\n";
    const SHIPPED: &str = "huds:\n  - {when: {space: construct}, folder: construct}\n  - {when: \
        {wm: mc}, folder: mc}\n  - {when: {wm: xp}, folder: xp}\n  - {when: {space: \
        tiling}, folder: tiling}\n";

    fn context(place: &Place) -> Context {
        let mut switcher = Switcher::new();
        switcher.resolve(Some(place.clone()), Instant::now());
        switcher.applied().clone()
    }

    #[test]
    fn the_theme_is_that_of_the_space_else_of_the_window_manager() {
        let now = Instant::now();
        let mut switcher = Switcher::new();
        let place = |wm: &str, space: &str| Place {
            wm: wm.into(),
            space: space.into(),
            app: "foot".into(),
            output: "HEADLESS-1".into(),
            focused: true,
            screens: vec!["HEADLESS-1".into()],
            filled: Vec::new(),
        };
        switcher.set_theme("mc", "dark", now);
        switcher.set_theme("construct", "light", now);
        switcher.set_theme("mc", "purple", now);
        switcher.resolve(Some(place("mc", "mc")), now);
        assert_eq!(switcher.applied().theme, "dark");
        switcher.resolve(Some(place("mc", "construct")), now);
        assert_eq!(switcher.applied().theme, "light", "a pane of the construct");
        switcher.resolve(Some(place("mc", "tiling")), now);
        assert_eq!(switcher.applied().theme, "dark", "tiling names no theme");
        switcher.set_theme("mc", "light", now);
        assert!(switcher.due().is_some());
        switcher.resolve(None, now);
        assert_eq!(switcher.applied().theme, "light");
    }

    /// sh-126: the chat opens and takes the keyboard before mc names its
    /// theme (a slow start under load: the host starts in `light`), and the
    /// panel stays light until the chat closes, since nothing switches
    /// while the field has the keyboard.
    #[test]
    fn a_theme_that_arrives_while_the_field_has_the_keyboard_is_applied() {
        let now = Instant::now();
        let mut switcher = Switcher::new();
        let mc = Place {
            wm: "mc".into(),
            space: "mc".into(),
            app: "foot".into(),
            output: "HEADLESS-1".into(),
            focused: true,
            screens: vec!["HEADLESS-1".into()],
            filled: Vec::new(),
        };
        switcher.resolve(Some(mc), now);
        assert_eq!(switcher.applied().theme, "light", "no theme named yet");
        switcher.hold_field(true, now);
        switcher.set_theme("mc", "dark", now);
        let due = switcher
            .due()
            .expect("a theme named while the field has the keyboard is due");
        let shown = switcher.resolve(None, due).expect("the new theme");
        assert_eq!(shown.theme, "dark");
        assert_eq!(shown.space, "mc", "nothing but the theme changed");
    }

    #[test]
    fn only_the_theme_moves_while_the_field_has_the_keyboard() {
        let now = Instant::now();
        let mut switcher = Switcher::new();
        let place = |space: &str| Place {
            wm: "mc".into(),
            space: space.into(),
            app: "foot".into(),
            output: "HEADLESS-1".into(),
            focused: true,
            screens: vec!["HEADLESS-1".into()],
            filled: Vec::new(),
        };
        switcher.resolve(Some(place("mc")), now);
        switcher.hold_field(true, now);
        switcher.touch(now);
        assert_eq!(switcher.due(), None, "a change of the scene waits");
        switcher.set_theme("mc", "dark", now);
        let due = switcher.due().expect("the theme is due");
        assert!(!switcher.wants_place(), "the place is not read");
        let shown = switcher
            .resolve(Some(place("tiling")), due)
            .expect("the theme");
        assert_eq!((shown.theme.as_str(), shown.space.as_str()), ("dark", "mc"));
        assert_eq!(switcher.due(), None, "the rest waits for the field");
        switcher.hold_field(false, due);
        assert!(
            switcher.due().is_some(),
            "and is due when the field lets go"
        );
        assert!(switcher.wants_place());
    }

    #[test]
    fn a_fifth_look_that_named_itself_gets_the_folder_of_its_name() {
        let now = Instant::now();
        let mut switcher = Switcher::new();
        let place = |wm: &str, space: &str| Place {
            wm: wm.into(),
            space: space.into(),
            app: "foot".into(),
            output: "HEADLESS-1".into(),
            focused: true,
            screens: vec!["HEADLESS-1".into()],
            filled: Vec::new(),
        };
        let fifth = context(&place("fifth", "fifth"));
        let ships = |name: &str| name == "fifth" || name == "mc";
        assert_eq!(switcher.look_folder(&fifth, ships), None, "not named yet");
        switcher.set_theme("fifth", "dark", now);
        assert_eq!(
            switcher.look_folder(&fifth, ships).as_deref(),
            Some("fifth")
        );
        assert_eq!(switcher.look_folder(&fifth, |_| false), None, "no folder");
        let open = rules(SHIPPED_AND_LOOKS);
        assert_eq!(open.folder(&fifth), "neutral", "no rule names it");
        let of_look = |config: &Config, context: &Context| {
            config.folder_of_looks(context, |c| switcher.look_folder(c, ships))
        };
        assert_eq!(of_look(&open, &fifth), "fifth");
        assert_eq!(of_look(&rules(SHIPPED), &fifth), "neutral", "no rule @look");
        let inside = context(&place("mc", "fifth"));
        switcher.set_theme("mc", "light", now);
        assert_eq!(
            switcher.look_folder(&inside, ships).as_deref(),
            Some("fifth"),
            "the space wins over the window manager"
        );
        let mc = context(&place("mc", "tiling"));
        assert_eq!(switcher.look_folder(&mc, ships).as_deref(), Some("mc"));
    }

    #[test]
    fn the_client_of_the_slot_gives_the_theme_where_no_manager_claims_the_screen() {
        let now = Instant::now();
        let mut switcher = Switcher::new();
        switcher.set_theme("mc", "dark", now);
        switcher.resolve(None, now);
        assert_eq!(switcher.applied().theme, "light", "no claim, no slot");
        switcher.set_look_client(Some("mc".into()), now);
        switcher.resolve(None, now);
        assert_eq!(switcher.applied().theme, "dark", "mc owns the look");
        switcher.set_look_client(None, now);
        switcher.resolve(None, now);
        assert_eq!(switcher.applied().theme, "light");
    }

    #[test]
    fn dark_mode_of_the_system_gives_the_theme_of_every_look() {
        let now = Instant::now();
        let mut switcher = Switcher::new();
        switcher.set_theme("mc", "dark", now);
        switcher.set_look_client(Some("mc".into()), now);
        switcher.resolve(None, now);
        assert_eq!(switcher.applied().theme, "dark", "what mc named");
        switcher.set_system_dark(Some(false), now);
        switcher.resolve(None, now);
        assert_eq!(switcher.applied().theme, "light", "the system names it");
        switcher.set_system_dark(None, now);
        switcher.resolve(None, now);
        assert_eq!(switcher.applied().theme, "dark", "unset: what mc named");
    }

    #[test]
    fn a_screen_that_no_window_manager_claims_yet_is_read_again() {
        let start = Instant::now();
        let mut switcher = Switcher::new();
        let desk = |space: &str| Place {
            wm: space.into(),
            space: space.into(),
            app: String::new(),
            output: "HEADLESS-1".into(),
            focused: false,
            screens: vec!["HEADLESS-1".into()],
            filled: Vec::new(),
        };
        switcher.resolve(Some(desk("")), start);
        assert!(switcher.wants_place());
        assert_eq!(switcher.due(), Some(start + MAX_WAIT), "xp claims later");
        let later = start + MAX_WAIT;
        let shown = switcher
            .resolve(Some(desk("xp")), later)
            .expect("a new look");
        assert_eq!((shown.wm.as_str(), shown.space.as_str()), ("xp", "xp"));
        assert_eq!(switcher.due(), None);
    }

    #[test]
    fn focus_on_an_xp_window_picks_xp() {
        let claims = claims_of(&[group("xp", [0.0, 0.0, 1280.0, 800.0])]);
        let place = place_of(
            Some(&window("xp", "notepad", "HEADLESS-1")),
            &claims,
            &[output("HEADLESS-1", [0, 0])],
        );
        assert_eq!(place.wm, "xp");
        assert_eq!(place.space, "xp");
        assert_eq!(place.app, "notepad");
        assert_eq!(place.output, "HEADLESS-1");
        let config = rules(SHIPPED);
        assert_eq!(config.folder(&context(&place)), "xp");
        let tiling = Place {
            wm: "tiling".into(),
            space: "tiling".into(),
            ..place
        };
        assert_eq!(config.folder(&context(&tiling)), "tiling");
    }

    #[test]
    fn the_look_is_told_when_its_folder_or_theme_changes() {
        let mut switcher = Switcher::new();
        assert!(switcher.look_told("mc", false), "the first look");
        assert!(!switcher.look_told("mc", false), "the same again");
        assert!(switcher.look_told("mc", true), "the dark theme");
        assert!(switcher.look_told("xp", true), "another folder");
        switcher.forget_told();
        assert!(switcher.look_told("xp", true), "a listener that came later");
    }

    #[test]
    fn a_face_stepped_into_wears_its_own_look() {
        let claims = claims_of(&[group("construct", [0.0, 0.0, 1280.0, 800.0])]);
        let place = place_of(
            Some(&window("xp", "notepad", "HEADLESS-1")),
            &claims,
            &[output("HEADLESS-1", [0, 0])],
        );
        let (shipped, now) = (rules(SHIPPED), Instant::now());
        let mut switcher = Switcher::new();
        switcher.resolve(Some(place.clone()), now);
        assert_eq!(
            shipped.folder(switcher.applied()),
            "construct",
            "standing back"
        );
        switcher.set_face("xp", now);
        switcher.resolve(Some(place.clone()), now);
        assert_eq!(
            shipped.folder(switcher.applied()),
            "xp",
            "stepped into the xp face"
        );
        switcher.set_face("", now);
        switcher.resolve(Some(place), now);
        assert_eq!(
            shipped.folder(switcher.applied()),
            "construct",
            "stepped out again"
        );
    }

    /// Owner 12-23: the paperclip hung over the space for a second after
    /// the step back from the xp face. The look changes with the first
    /// step, also right after a switch, and a focus that moves in the same
    /// moment does not put it off.
    #[test]
    fn a_step_out_of_a_face_changes_the_look_at_once() {
        let claims = claims_of(&[group("construct", [0.0, 0.0, 1280.0, 800.0])]);
        let place = place_of(None, &claims, &[output("HEADLESS-1", [0, 0])]);
        let now = Instant::now();
        let mut switcher = Switcher::new();
        switcher.set_face("xp", now);
        switcher.resolve(Some(place), now).expect("the xp look");
        let step = now + Duration::from_millis(200);
        switcher.set_face("", step);
        switcher.focus_changed(None, step);
        let due = switcher.due().expect("a change waits");
        assert!(due <= step, "it waits for {:?}", due - step);
    }

    #[test]
    fn a_face_without_a_focus_still_wears_its_look() {
        let claims = claims_of(&[group("construct", [0.0, 0.0, 1280.0, 800.0])]);
        let place = place_of(None, &claims, &[output("HEADLESS-1", [0, 0])]);
        let (shipped, now) = (rules(SHIPPED), Instant::now());
        let mut switcher = Switcher::new();
        switcher.set_face("xp", now);
        switcher.resolve(Some(place.clone()), now);
        assert_eq!(
            shipped.folder(switcher.applied()),
            "xp",
            "nothing has the focus"
        );
        switcher.set_face("tiling", now);
        switcher.resolve(Some(place), now);
        assert_eq!(
            shipped.folder(switcher.applied()),
            "tiling",
            "the next face"
        );
    }

    #[test]
    fn a_wm_in_a_construct_pane_keeps_space_construct() {
        let claims = claims_of(&[
            group("construct", [0.0, 0.0, 1280.0, 800.0]),
            group("tiling", [200.0, 100.0, 800.0, 600.0]),
        ]);
        let place = place_of(
            Some(&window("tiling", "foot", "HEADLESS-1")),
            &claims,
            &[output("HEADLESS-1", [0, 0])],
        );
        assert_eq!(
            (place.wm.as_str(), place.space.as_str()),
            ("tiling", "construct")
        );
        assert_eq!(rules(SHIPPED).folder(&context(&place)), "construct");
    }

    #[test]
    fn the_space_is_the_claimant_of_the_output_that_shows_the_window() {
        let claims = claims_of(&[
            group("mc", [0.0, 0.0, 1280.0, 800.0]),
            group("xp", [1280.0, 0.0, 1280.0, 800.0]),
        ]);
        let outputs = [output("A", [0, 0]), output("B", [1280, 0])];
        let on_b = place_of(Some(&window("xp", "x", "B")), &claims, &outputs);
        assert_eq!((on_b.space.as_str(), on_b.output.as_str()), ("xp", "B"));
        let on_a = place_of(Some(&window("mc", "x", "A")), &claims, &outputs);
        assert_eq!(on_a.space, "mc");
    }

    /// M4: the HUD stays on its screen while the focus moves between
    /// window managers on two screens; only the look follows the focus.
    /// When its screen goes, it moves to the screen of the focus.
    #[test]
    fn the_hud_keeps_its_screen_while_the_focus_moves() {
        let claims = claims_of(&[
            group("tiling", [0.0, 0.0, 1280.0, 800.0]),
            group("xp", [1280.0, 0.0, 1280.0, 800.0]),
        ]);
        let both = [output("A", [0, 0]), output("B", [1280, 0])];
        let mut switcher = Switcher::new();
        let now = Instant::now();
        let mut focus = |wm: &str, on: &str, outputs: &[OutputInfo]| {
            switcher.touch(now);
            let place = place_of(Some(&window(wm, "x", on)), &claims, outputs);
            switcher.resolve(Some(place), now);
            let applied = switcher.applied();
            (applied.wm.clone(), applied.output.clone())
        };
        assert_eq!(focus("tiling", "A", &both), ("tiling".into(), "A".into()));
        assert_eq!(focus("xp", "B", &both), ("xp".into(), "A".into()));
        assert_eq!(focus("xp", "B", &both[1..]), ("xp".into(), "B".into()));
    }

    #[test]
    fn without_a_focus_the_claimant_of_the_first_output_stands_in() {
        let claims = claims_of(&[group("mc", [0.0, 0.0, 1280.0, 800.0])]);
        let place = place_of(None, &claims, &[output("HEADLESS-1", [0, 0])]);
        assert_eq!(place.wm, "mc");
        assert_eq!(place.space, "mc");
        assert_eq!(place.app, "");
        assert_eq!(place.output, "HEADLESS-1");
        assert_eq!(place_of(None, &[], &[]), Place::default());
    }

    /// The chat opened before a window manager claimed the screen, right
    /// after the login: it takes the look when that comes, and the field
    /// holds only from then on.
    #[test]
    fn a_chat_open_before_the_first_look_takes_it() {
        let start = Instant::now();
        let mut switcher = Switcher::new();
        switcher.resolve(Some(Place::default()), start);
        switcher.hold_field(true, start);
        let due = switcher.due().expect("the place is read again");
        assert!(switcher.wants_place());
        let claimed = |look: &str| Place {
            wm: look.into(),
            space: look.into(),
            ..Place::default()
        };
        let mc = switcher.resolve(Some(claimed("mc")), due);
        assert_eq!(mc.map(|context| context.wm), Some("mc".into()));
        switcher.touch(due);
        assert_eq!(switcher.due(), None, "the field holds the look");
        assert!(switcher.resolve(Some(claimed("xp")), due).is_none());
    }

    #[test]
    fn a_burst_of_focus_changes_switches_once() {
        let start = Instant::now();
        let mut switcher = Switcher::new();
        for step in 0..10_u32 {
            switcher.touch(start + Duration::from_millis(u64::from(step) * 10));
        }
        let due = switcher.due().expect("a change is pending");
        assert_eq!(
            due,
            start + Duration::from_millis(90) + DEBOUNCE,
            "the burst waits for its end"
        );
        let xp = Place {
            wm: "xp".into(),
            space: "xp".into(),
            ..Place::default()
        };
        assert!(switcher.resolve(Some(xp.clone()), start).is_some());
        assert_eq!(switcher.due(), None);
        assert!(
            switcher.resolve(Some(xp), start).is_none(),
            "the same place switches nothing"
        );
    }

    #[test]
    fn a_burst_that_ends_where_it_began_switches_nothing() {
        let now = Instant::now();
        let mut switcher = Switcher::new();
        let tiling = Place {
            wm: "tiling".into(),
            ..Place::default()
        };
        assert!(switcher.resolve(Some(tiling.clone()), now).is_some());
        switcher.touch(now);
        assert!(switcher.resolve(Some(tiling), now).is_none());
    }

    #[test]
    fn nothing_switches_while_a_question_waits() {
        let start = Instant::now();
        let mut switcher = Switcher::new();
        switcher.hold_question(true, start);
        switcher.touch(start);
        assert_eq!(switcher.due(), None);
        let later = start + Duration::from_secs(5);
        switcher.hold_question(false, later);
        assert_eq!(switcher.due(), Some(later + DEBOUNCE), "it waits once more");
        let mut idle = Switcher::new();
        idle.hold_question(true, start);
        idle.hold_question(false, later);
        assert_eq!(
            idle.due(),
            None,
            "a hold without a change waits for nothing"
        );
    }

    /// A switcher that shows the look of tiling.
    fn on_a_look(now: Instant) -> Switcher {
        let mut switcher = Switcher::new();
        let tiling = Place {
            wm: "tiling".into(),
            space: "tiling".into(),
            ..Place::default()
        };
        switcher.resolve(Some(tiling), now);
        switcher
    }

    #[test]
    fn the_context_stays_while_the_field_has_the_keyboard() {
        let start = Instant::now();
        let mut switcher = on_a_look(start);
        switcher.hold_field(true, start);
        switcher.touch(start);
        assert_eq!(switcher.due(), None);
        switcher.hold_question(true, start);
        switcher.hold_field(false, start);
        assert_eq!(switcher.due(), None, "a question still holds");
        switcher.hold_question(false, start);
        assert_eq!(switcher.due(), Some(start + DEBOUNCE));
    }

    #[test]
    fn a_state_that_changes_a_rule_is_a_change() {
        let now = Instant::now();
        let mut switcher = Switcher::new();
        let tiling = Place {
            space: "tiling".into(),
            ..Place::default()
        };
        switcher.resolve(Some(tiling), now);
        switcher.set_state("listening", now);
        assert!(switcher.due().is_some());
        assert!(!switcher.wants_place(), "a state needs no new place");
        switcher.resolve(None, now);
        assert_eq!(switcher.applied().state, "listening");
        switcher.set_state("listening", now);
        assert_eq!(switcher.due(), None, "the same state is no change");
        switcher.set_agents("working", now);
        switcher.resolve(None, now);
        assert_eq!(switcher.applied().agents, "working");
    }

    #[test]
    fn the_agents_field_names_the_busiest_helper() {
        assert_eq!(agents_of([]), "none");
        assert_eq!(agents_of(["idle"]), "any");
        assert_eq!(agents_of(["idle", "working"]), "working");
        assert_eq!(agents_of(["working", "question", "idle"]), "question");
    }

    #[test]
    fn a_rule_reads_each_field_of_the_context() {
        let place = Place {
            wm: "xp".into(),
            space: "construct".into(),
            app: "foot".into(),
            output: "DP-1".into(),
            focused: true,
            screens: vec!["DP-1".into()],
            filled: Vec::new(),
        };
        let context = context(&place);
        for key in chora_kit::hud::CONTEXT_KEYS {
            let value = context.get(key).unwrap();
            let same =
                |value: &str| -> When { serde_json::from_value(json!({ key: value })).unwrap() };
            assert!(same(value).matches(&context), "{key} equals {value:?}");
            assert!(!same("no such value").matches(&context), "{key}");
        }
        assert_eq!(
            (
                context.state.as_str(),
                context.agents.as_str(),
                context.chat.as_str()
            ),
            ("asleep", "none", "none"),
        );
    }

    #[test]
    fn the_host_reads_the_context_at_its_start() {
        let mut switcher = Switcher::new();
        assert!(
            switcher.wants_place(),
            "the first evaluation reads the scene"
        );
        let place = Place {
            wm: "xp".into(),
            space: "xp".into(),
            ..Place::default()
        };
        let context = switcher.resolve(Some(place), Instant::now()).unwrap();
        assert_eq!(rules(SHIPPED).folder(&context), "xp");
    }

    fn alternating(place: u64) -> Place {
        let wm = if place.is_multiple_of(2) { "xp" } else { "mc" };
        Place {
            wm: wm.into(),
            space: wm.into(),
            ..Place::default()
        }
    }

    fn switches(from: u64, to: u64, touching: impl Fn(u64) -> bool) -> Vec<u64> {
        let start = Instant::now();
        let mut switcher = Switcher::new();
        switcher.resolve(Some(Place::default()), start);
        let mut found = Vec::new();
        for ms in (from..to).step_by(10) {
            let now = start + Duration::from_millis(ms);
            if touching(ms) {
                switcher.touch(now);
            }
            if switcher.due().is_some_and(|due| due <= now)
                && switcher.resolve(Some(alternating(ms / 10)), now).is_some()
            {
                found.push(ms);
            }
        }
        found
    }

    #[test]
    fn a_burst_gives_exactly_one_switch() {
        let found = switches(0, 3000, |ms| ms < 100);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0] >= 100 + 150 - 10,
            "{found:?}: after the end of the burst"
        );
    }

    #[test]
    fn a_long_burst_switches_at_most_once_a_second() {
        let found = switches(0, 5000, |ms| ms < 4000);
        assert!(found.len() <= 5, "{found:?}");
        assert!(
            found.windows(2).all(|pair| pair[1] - pair[0] >= 1000),
            "{found:?}: a dwell of a second"
        );
    }

    #[test]
    fn only_the_focused_window_changing_its_app_is_a_change() {
        let now = Instant::now();
        let mut switcher = Switcher::new();
        switcher.focus_changed(Some("s1"), now);
        switcher.resolve(
            Some(Place {
                app: "foot".into(),
                space: "tiling".into(),
                ..Place::default()
            }),
            now,
        );
        switcher.surface_changed("s2", (Some("firefox"), None), now);
        assert_eq!(switcher.due(), None, "another window");
        switcher.surface_changed("s1", (Some("foot"), None), now);
        assert_eq!(switcher.due(), None, "the same app");
        switcher.surface_changed("s1", (Some("vim"), None), now);
        assert!(switcher.due().is_some());
        switcher.resolve(Some(Place::default()), now);
        switcher.surface_changed("s1", (Some(""), Some([1280, 800])), now);
        assert!(switcher.wants_place(), "its size may fill the screen");
    }

    #[test]
    fn equal_claims_go_to_the_owner_first_by_name_and_a_hidden_claim_is_none() {
        let area = [0.0, 0.0, 1280.0, 800.0];
        let outputs = [output("A", [0, 0])];
        let pick = |claims: Vec<Value>| place_of(None, &claims_of(&claims), &outputs).space;
        let both = vec![group("xp", area), group("mc", area)];
        assert_eq!(pick(both.clone()), "mc");
        assert_eq!(pick(both.into_iter().rev().collect()), "mc");
        let mut hidden = group("mc", area);
        hidden["visible"] = json!(false);
        assert_eq!(pick(vec![hidden, group("xp", area)]), "xp");
    }

    #[test]
    fn without_a_focus_the_output_and_the_space_stay() {
        let now = Instant::now();
        let mut switcher = Switcher::new();
        let on_b = Place {
            wm: "tiling".into(),
            space: "xp".into(),
            app: "foot".into(),
            output: "B".into(),
            focused: true,
            screens: vec!["A".into(), "B".into()],
            filled: Vec::new(),
        };
        switcher.resolve(Some(on_b), now);
        let none = Place {
            wm: "mc".into(),
            space: "mc".into(),
            output: "A".into(),
            screens: vec!["A".into(), "B".into()],
            ..Place::default()
        };
        switcher.touch(now);
        let kept = switcher.resolve(Some(none), now).unwrap();
        assert_eq!((kept.output.as_str(), kept.space.as_str()), ("B", "xp"));
        assert_eq!(kept.app, "");
    }

    fn at(wm: &str, output: &str, state: &str) -> Context {
        Context {
            wm: wm.into(),
            output: output.into(),
            state: state.into(),
            ..Context::default()
        }
    }

    fn reads(keys: &[&str]) -> std::collections::BTreeSet<String> {
        keys.iter().map(|key| (*key).to_owned()).collect()
    }

    #[test]
    fn the_folder_loads_again_only_when_the_folder_changes() {
        let watches = reads(&["wm", "state"]);
        let same = at("xp", "A", "idle");
        let ask = |now, wanted, failed, new: &Context| {
            change((now, wanted, failed), &watches, (&same, new))
        };
        assert_eq!(ask("xp", "xp", None, &at("xp", "A", "idle")), Change::Keep);
        assert_eq!(
            ask("neutral", "xp", None, &at("xp", "A", "idle")),
            Change::Reload
        );
        assert_eq!(
            ask("xp", "xp", None, &at("tiling", "A", "idle")),
            Change::Pick
        );
        assert_eq!(
            ask("xp", "xp", None, &at("xp", "A", "speaking")),
            Change::Pick
        );
        assert_eq!(ask("xp", "xp", None, &at("xp", "B", "idle")), Change::Move);
    }

    #[test]
    fn a_field_that_no_panel_reads_changes_nothing() {
        let old = at("xp", "A", "idle");
        let new = at("xp", "A", "speaking");
        assert_eq!(
            change(("xp", "xp", None), &reads(&["wm"]), (&old, &new)),
            Change::Keep
        );
    }

    #[test]
    fn a_folder_that_failed_is_not_asked_for_again() {
        let old = at("xp", "A", "idle");
        let new = at("tiling", "A", "idle");
        let watches = reads(&[]);
        assert_eq!(
            change(("neutral", "xp", Some("xp")), &watches, (&old, &new)),
            Change::Keep
        );
        assert_eq!(
            change(("neutral", "mc", Some("xp")), &watches, (&old, &new)),
            Change::Reload
        );
    }

    /// A card on a virtual output would show only inside a pane, where a
    /// shader can draw over it: the place is always on a screen.
    #[test]
    fn the_place_is_never_a_virtual_output() {
        let face = OutputInfo {
            is_virtual: Some(true),
            owner: Some("construct".into()),
            ..output("VIRTUAL-1", [-262_144, -262_144])
        };
        let outputs = [face, output("A", [0, 0])];
        let on_the_face = place_of(Some(&window("xp", "x", "VIRTUAL-1")), &[], &outputs);
        assert_eq!(on_the_face.output, "A");
        assert_eq!(place_of(None, &[], &outputs).output, "A");
    }
}
