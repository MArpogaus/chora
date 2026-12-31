//! The panel as a client of the core: it draws what its window manager
//! says and tells it what the person does there.

use std::time::{Instant, SystemTime};

use chora_draw::{
    block::{self, Block},
    fade::Fade,
    menu::Key,
    theme::{Rect, Theme},
};
use chora_kit::{
    clock, desktop_entry,
    icons::Icons,
    part::Link,
    runtime::{self, Plugin, Runtime},
};
use chora_panel::{
    apps, control,
    startmenu::{self, Action, Menu},
    talk::{Behind, Open, Order as Told, Say, State, TOPIC},
    taskbar::{Bar, DESKTOPS, Look, Part, Strip},
    tooltip::Tooltip,
};
use chora_scene::{
    Command, Event, NodeKind, Order, PropsUpdate, ROOT, Transform,
    ipc::{ClientError, RpcError},
};
use serde_json::{Value, json};

/// The root group of the taskbars.
const BARS: &str = "xp-bars";
/// The root group of the start menu and the tooltips, above the taskbars.
const FRONT: &str = "xp-front";
const LEFT_BUTTON: u32 = 272;
const RIGHT_BUTTON: u32 = 273;
/// The longest step of a slide, after which it goes on from where it is.
const LONGEST_STEP: f64 = 0.05;
/// The events of the core that the panel hears, besides those of its
/// window manager.
const EVENTS: [&str; 4] = [
    "pointer.pressed",
    "pointer.released",
    "pointer.entered",
    "pointer.left",
];

/// The panel on its connection.
pub struct Panel {
    rt: Runtime<()>,
    link: Link,
    theme: Theme,
    images: Icons,
    strips: Vec<Strip>,
    tip: Tooltip,
    fade: Fade,
    /// What shows, and the start menu that it lists; none until the window
    /// manager says it.
    shown: Option<(State, Menu)>,
    /// When the programs that the start menu lists were installed.
    installed: Vec<Option<SystemTime>>,
    /// The start menu whose entry acted last: it is shut for good.
    acted: Option<u64>,
    /// The node under the pointer.
    hover: Option<String>,
    /// When the taskbars slid last.
    slid: Instant,
    /// The window manager ended.
    done: bool,
}

fn remove(id: &str) -> Command {
    Command::Remove {
        id: id.into(),
        to: None,
    }
}

fn update(id: &str, props: PropsUpdate) -> Command {
    Command::Update {
        id: id.into(),
        props,
    }
}

/// The two root groups in the text size of the person.
fn sized(zoom: f64) -> [Command; 2] {
    let grown = PropsUpdate {
        transform: Some(Transform::scale(zoom, zoom, 1.0)),
        ..PropsUpdate::default()
    };
    [BARS, FRONT].map(|id| update(id, grown.clone()))
}

/// A root group above the windows.
fn root(id: &str) -> Command {
    Command::Create {
        id: id.into(),
        kind: NodeKind::Group,
        parent: ROOT.into(),
        props: PropsUpdate {
            order: Some(Order::Overlay),
            ..PropsUpdate::default()
        },
    }
}

/// The taskbars above every window, or below them all.
fn layer(on_top: bool) -> [Command; 2] {
    let order = if on_top {
        Order::Overlay
    } else {
        Order::Normal
    };
    [
        update(
            BARS,
            PropsUpdate {
                order: Some(order),
                ..PropsUpdate::default()
            },
        ),
        Command::Move {
            id: BARS.into(),
            parent: None,
            index: Some(0),
        },
    ]
}

fn look<'a>(state: &'a State, hover: Option<&'a str>) -> Look<'a> {
    Look {
        clock: &state.clock,
        icons: state.icons,
        hover,
        open: state.menu.as_ref().map(|menu| menu.output.as_str()),
    }
}

/// The taskbar of the output whose start menu is open, or of the first.
fn menu_bar(state: &State) -> Option<&Bar> {
    let open = state.menu.as_ref().map(|menu| &menu.output);
    let named = open.and_then(|output| state.bars.iter().find(|b| b.output == *output));
    named.or_else(|| state.bars.first())
}

/// The start menu with the programs that fit above the taskbar where it
/// opens.
fn menu(state: &State, theme: &Theme, images: &mut Icons) -> Menu {
    let apps = apps::load(&state.start.terminal, state.start.editor.as_deref());
    let height = menu_bar(state).map_or(i32::MAX, |bar| bar.usable()[3]);
    Menu::new(&state.start, apps, theme, images, height)
}

/// Whether the start menu lists something else now.
fn stale(menu: &Menu, old: &State, new: &State) -> bool {
    let room = |bar: &Bar| startmenu::room(&new.start.settings, bar.usable()[3]) != menu.count();
    old.start != new.start || (new.menu.is_some() && menu_bar(new).is_some_and(room))
}

impl Panel {
    /// Connects and asks the window manager `manager` what to show.
    pub fn start(manager: &str, theme: Theme) -> Result<Self, ClientError> {
        Self::on(Runtime::connect(TOPIC, Vec::new())?, manager, theme)
    }

    /// As [`Self::start`], on a runtime that is connected already.
    pub fn on(mut rt: Runtime<()>, manager: &str, theme: Theme) -> Result<Self, ClientError> {
        let link = block::connect(&mut rt, manager, TOPIC, &EVENTS)?;
        let images = chora_draw::icons::with_drawn(&theme.path("icons"));
        let mut panel = Self {
            rt,
            link,
            theme,
            images,
            strips: Vec::new(),
            tip: Tooltip::default(),
            fade: Fade::default(),
            shown: None,
            installed: Vec::new(),
            acted: None,
            hover: None,
            slid: clock::now(),
            done: false,
        };
        panel.ask();
        Ok(panel)
    }

    /// Asks the window manager what to show. One that is not there yet, or
    /// starts again, is asked with the next tick.
    fn ask(&mut self) {
        let Some(state) = self.link.say(&mut self.rt.conn, &Say::Ready) else {
            return;
        };
        if let Err(err) = self.build(state) {
            runtime::report(TOPIC, &err);
        }
    }

    fn apply(&mut self, mut commands: Vec<Command>) -> Result<(), ClientError> {
        let outputs: Vec<Rect> = self.strips.iter().map(|s| s.bar().area).collect();
        (self.theme).whole_pixels(&mut commands, &outputs, |_| false);
        self.theme.apply(&mut self.rt.conn, commands)
    }

    fn say(&mut self, say: &Say) {
        let _: Option<Value> = self.link.say(&mut self.rt.conn, say);
    }

    /// Builds the panel, in the place of the nodes that an earlier one
    /// left, in one transaction, so that the taskbar never goes.
    fn build(&mut self, state: State) -> Result<(), ClientError> {
        let nodes = self.rt.conn.query(&format!("owner:{TOPIC}"))?;
        let mut commands: Vec<Command> = (nodes.iter())
            .filter(|n| n.id == BARS || n.id == FRONT)
            .map(|n| remove(&n.id))
            .collect();
        commands.extend([BARS, FRONT].map(root));
        commands.extend(layer(state.on_top));
        commands.extend(sized(state.zoom).into_iter().filter(|_| state.zoom > 1.0));
        self.theme.set_scale(state.scale);
        self.strips.clear();
        self.tip = Tooltip::default();
        self.fade = Fade::default();
        let shut = State {
            bars: Vec::new(),
            visible: true,
            menu: None,
            behind: Behind::Nothing,
            ..state.clone()
        };
        self.installed = desktop_entry::installed_at();
        let mut menu = menu(&state, &self.theme, &mut self.images);
        commands.extend(menu.create(&mut self.theme, FRONT));
        self.shown = Some((shut, menu));
        commands.extend(self.follow(state));
        self.apply(commands)
    }

    /// The commands from the state that shows to another one.
    fn follow(&mut self, mut state: State) -> Vec<Command> {
        state.menu = (state.menu).filter(|menu| self.acted != Some(menu.number));
        let Some((old, mut menu)) = self.shown.take() else {
            return Vec::new();
        };
        self.rt.accept_injected(state.injected);
        let mut commands = Vec::new();
        if old.visible != state.visible {
            let visible = PropsUpdate {
                visible: Some(state.visible),
                ..PropsUpdate::default()
            };
            commands.push(update(BARS, visible));
        }
        if old.on_top != state.on_top {
            commands.extend(layer(state.on_top));
        }
        if (old.zoom - state.zoom).abs() > f64::EPSILON {
            commands.extend(sized(state.zoom));
        }
        let rescaled = self.theme.set_scale(state.scale);
        if rescaled {
            self.strips.iter_mut().for_each(Strip::forget);
        }
        commands.extend(self.follow_menu(&mut menu, &old, &state, rescaled));
        commands.extend(self.follow_bars(&state));
        commands.extend(self.follow_tip(&state));
        commands.extend((self.fade).set(
            &mut self.theme,
            state.behind == Behind::Gray,
            &[BARS, FRONT],
        ));
        self.shown = Some((state, menu));
        commands.extend(self.gray());
        commands
    }

    fn follow_bars(&mut self, state: &State) -> Vec<Command> {
        let said = |output: &str| state.bars.iter().any(|b| b.output == output);
        let (stay, gone): (Vec<Strip>, Vec<Strip>) =
            (self.strips.drain(..)).partition(|strip| said(&strip.bar().output));
        let mut commands: Vec<Command> = gone.iter().map(Strip::remove).collect();
        self.strips = stay;
        for bar in &state.bars {
            let look = look(state, self.hover.as_deref());
            let mut strips = self.strips.iter_mut();
            if let Some(strip) = strips.find(|s| s.bar().output == bar.output) {
                commands.extend(strip.follow(&mut self.theme, bar, look));
                continue;
            }
            let (mut strip, nodes) = Strip::create(bar.clone(), BARS);
            commands.extend(nodes);
            commands.extend(strip.draw(&mut self.theme, look));
            self.strips.push(strip);
        }
        commands
    }

    /// The start menu opens, shuts and holds an entry as the state says, and
    /// lists other programs: also those that came since it was open last.
    fn follow_menu(
        &mut self,
        menu: &mut Menu,
        old: &State,
        state: &State,
        rescaled: bool,
    ) -> Vec<Command> {
        let installed = (state.menu.is_some() && !menu.is_open())
            .then(desktop_entry::installed_at)
            .filter(|now| *now != self.installed);
        let theme = &mut self.theme;
        let mut commands = Vec::new();
        let output = |state: &State| state.menu.as_ref().map(|menu| menu.output.clone());
        let replace = rescaled || installed.is_some() || stale(menu, old, state);
        self.installed = installed.unwrap_or_else(|| std::mem::take(&mut self.installed));
        if replace || output(old) != output(state) {
            commands.extend(menu.close(theme));
        }
        if replace {
            let new = self::menu(state, theme, &mut self.images);
            commands.extend(menu.replace(new, theme));
        }
        let Some(Open { output, held, .. }) = &state.menu else {
            return commands;
        };
        if let Some(bar) = menu_bar(state).filter(|_| !menu.is_open()) {
            commands.extend(menu.open(output, bar.origin(), bar.usable(), control::menu()));
        }
        if old.menu.as_ref().and_then(|menu| menu.held.as_ref()) != held.as_ref() {
            commands.extend(menu.hold(theme, held.as_deref()));
        }
        commands
    }

    /// A tooltip of the notification area says the new words.
    fn follow_tip(&mut self, state: &State) -> Vec<Command> {
        let text = match self.tip.node().and_then(Part::of) {
            Some(Part::Speaker(_)) => &state.tips.speaker,
            Some(Part::Helper(_)) => &state.tips.helper,
            _ => return Vec::new(),
        };
        self.tip.retext(text)
    }

    fn gray(&self) -> Vec<Command> {
        let areas: Vec<Rect> = self.strips.iter().map(|s| s.bar().area).collect();
        self.fade.frame(&[BARS, FRONT], &areas, clock::now())
    }

    /// The key of the Control Panel.
    fn control(&mut self) -> Vec<Command> {
        let (theme, images) = (&mut self.theme, &mut self.images);
        let opened = match &mut self.shown {
            Some((_, menu)) if menu.is_open() && !menu.shows_control() => {
                menu.open_control(theme, images)
            }
            _ => None,
        };
        opened.unwrap_or_else(|| {
            self.say(&Say::Shut);
            Vec::new()
        })
    }

    /// A button went down. The window manager hears it too: it opens and
    /// shuts the start menu and acts on the task buttons, the desktops, the
    /// speaker and the clock.
    fn pressed(&mut self, node: &str, button: u32, at: [f64; 2]) -> Vec<Command> {
        let mut commands = self.tip.cancel(None);
        let Some((state, menu)) = self
            .shown
            .as_mut()
            .filter(|(state, _)| state.behind == Behind::Nothing)
        else {
            return commands;
        };
        let owned = state.bars.iter().any(|bar| bar.owns(node));
        if button == LEFT_BUTTON && Menu::owns(node) {
            commands.extend(menu.press(&mut self.theme, node));
        } else if button == LEFT_BUTTON && owned && matches!(Part::of(node), Some(Part::Helper(_)))
        {
            let token = self.rt.conn.activation_token();
            self.say(&Say::Helper { token });
        } else if button == RIGHT_BUTTON
            && let Some(item) = menu.item(node, &mut self.images)
        {
            let node = node.into();
            self.say(&Say::Item { node, item, at });
        }
        commands
    }

    /// The person clicked an entry: its program gets the token of the
    /// click, which the core gave to the client of the clicked node.
    fn released(&mut self, at: [f64; 2]) -> Result<(), ClientError> {
        let Some((state, menu)) =
            (self.shown.as_mut()).filter(|(state, _)| state.behind == Behind::Nothing)
        else {
            return Ok(());
        };
        let at = at.map(|side| side / state.zoom);
        let (commands, action) = menu.release(&mut self.theme, &mut self.images, at);
        self.apply(commands)?;
        let Some(action) = action else {
            return Ok(());
        };
        let token = match action {
            Action::Run(_) => self.rt.conn.activation_token(),
            _ => None,
        };
        self.act(action, token)
    }

    /// An entry acts. The start menu shuts first and does not wait for the
    /// window manager, so that no dialog opens beside it. When the window
    /// manager does not answer, the panel asks it again what shows.
    fn act(&mut self, action: Action, token: Option<String>) -> Result<(), ClientError> {
        let shown = self.shown.as_ref();
        let name = shown.and_then(|(_, menu)| menu.program_name(&action));
        let state = shown.map(|(state, _)| state.clone());
        let commands = state.map_or_else(Vec::new, |state| {
            self.acted = state.menu.as_ref().map(|menu| menu.number);
            self.follow(state)
        });
        self.apply(commands)?;
        let act = Say::Act {
            action,
            token,
            name,
        };
        if self.link.say::<Value>(&mut self.rt.conn, &act).is_none() {
            self.shown = None;
        }
        Ok(())
    }

    /// The pointer entered or left a node: buttons light up under it, and
    /// so do the entries of the start menu.
    fn hovered(&mut self, node: &str, on: bool) -> Vec<Command> {
        if on {
            self.hover = Some(node.into());
        } else if self.hover.as_deref() == Some(node) {
            self.hover = None;
        }
        let mut commands = if on {
            self.rest_on(node);
            Vec::new()
        } else {
            self.tip.cancel(Some(node))
        };
        let Some((state, menu)) = &mut self.shown else {
            return commands;
        };
        if Menu::owns(node) {
            commands.extend(menu.hover(&mut self.theme, node, on));
        }
        let look = look(state, self.hover.as_deref());
        for strip in self.strips.iter_mut().filter(|s| s.bar().owns(node)) {
            commands.extend(strip.draw(&mut self.theme, look));
        }
        commands
    }

    /// The pointer came to a part that has a tooltip: it waits.
    fn rest_on(&mut self, node: &str) {
        let Some((state, menu)) = &self.shown else {
            return;
        };
        let tip = if Menu::owns(node) {
            menu.cut_title(&self.theme, node)
        } else {
            (state.bars.iter())
                .find(|bar| bar.owns(node))
                .and_then(|bar| tip_of(bar, state, node))
        };
        if let Some((text, target)) = tip {
            self.tip.rest(node, text, target, clock::now());
        }
    }
}

/// The tooltip of a part of a taskbar, and the part that it stands above.
fn tip_of(bar: &Bar, state: &State, node: &str) -> Option<(String, Rect)> {
    if node.starts_with("xp-tray-") {
        return Some((state.tips.clock.clone(), bar.clock_rect()?));
    }
    match Part::of(node)? {
        Part::Pager(desktop) => Some((
            format!("Desktop {} of {DESKTOPS}", desktop + 1),
            bar.pager_rect(desktop),
        )),
        Part::Speaker(_) => Some((state.tips.speaker.clone(), bar.speaker_rect()?)),
        Part::Helper(_) => Some((state.tips.helper.clone(), bar.helper_rect())),
        Part::Start(_) | Part::Task(_) => None,
    }
}

impl Plugin for Panel {
    type Action = ();

    fn runtime(&mut self) -> &mut Runtime<()> {
        &mut self.rt
    }

    fn event(&mut self, event: Event) -> Result<(), ClientError> {
        let commands = match event {
            Event::PointerEntered { node, .. } => self.hovered(&node, true), // injected: from_person drops an injected event unless the panel accepts them
            Event::PointerLeft { node } => self.hovered(&node, false),
            Event::PointerPressed {
                node,
                button,
                position,
                .. // injected: from_person drops an injected press unless the panel accepts them
            } => self.pressed(&node, button, position),
            Event::PointerReleased { position, .. } => return self.released(position), // injected: from_person drops an injected release unless the panel accepts them
            _ => return Ok(()),
        };
        self.apply(commands)
    }

    /// The runs of text of the panel, and what moves.
    fn state(&self) -> Option<Value> {
        let mut busy = Vec::new();
        if self.fade.runs(clock::now()) {
            busy.push("fade");
        }
        if self.strips.iter().any(Strip::sliding) {
            busy.push("slide");
        }
        Some(json!({"texts": self.theme.texts(), "busy": busy}))
    }

    fn method(&mut self, method: &str, params: Value) -> Result<Value, RpcError> {
        block::call(self, method, params)
    }
}

impl Block for Panel {
    type Order = Told;

    fn told(&mut self, order: Told) -> Result<(), ClientError> {
        let commands = match order {
            Told::Show(state) if self.shown.is_some() => self.follow(*state),
            Told::Show(state) => return self.build(*state),
            Told::Key(key) => {
                let (theme, images) = (&mut self.theme, &mut self.images);
                let Some((_, menu)) = self.shown.as_mut().filter(|(_, m)| m.is_open()) else {
                    return Ok(());
                };
                match menu.key(theme, images, &key) {
                    Key::Commands(commands) => commands,
                    Key::Act(action) => return self.act(action, None),
                    Key::Close => {
                        self.say(&Say::Shut);
                        Vec::new()
                    }
                }
            }
            Told::Control => self.control(),
            Told::Leave => {
                self.done = true;
                [BARS, FRONT].map(remove).into()
            }
        };
        self.apply(commands)
    }

    fn moves(&self) -> bool {
        self.fade.runs(clock::now()) || self.strips.iter().any(Strip::sliding)
    }

    fn frame(&mut self) -> Result<(), ClientError> {
        let now = clock::now();
        let dt = now.saturating_duration_since(self.slid).as_secs_f64();
        self.slid = now;
        let step = |strip: &mut Strip| strip.slide(dt.min(LONGEST_STEP));
        let mut commands: Vec<Command> = self.strips.iter_mut().filter_map(step).collect();
        if self.fade.on() {
            commands.extend(self.gray());
        }
        self.apply(commands)
    }

    fn due(&self) -> Option<Instant> {
        let menu = self.shown.as_ref().and_then(|(_, menu)| menu.due());
        menu.into_iter().chain(self.tip.due()).min()
    }

    /// Opens or closes the cascade where the pointer rests, and shows the
    /// tooltip of the part that it rests on.
    fn rest(&mut self) -> Result<(), ClientError> {
        let now = clock::now();
        let Some((state, menu)) = &mut self.shown else {
            return Ok(());
        };
        let mut commands = menu.rest(&mut self.theme, &mut self.images, now);
        let hover = self.hover.as_deref().unwrap_or_default();
        let on = state.bars.iter().find(|bar| bar.owns(hover));
        if let Some(bar) = on.or_else(|| menu_bar(state)) {
            commands.extend(self.tip.show(&mut self.theme, FRONT, bar.area, now));
        }
        self.apply(commands)
    }

    /// Asks a window manager that has not answered again.
    fn tick(&mut self) -> Result<(), ClientError> {
        if self.shown.is_none() {
            self.ask();
        }
        Ok(())
    }

    fn link(&self) -> &Link {
        &self.link
    }

    fn forget(&mut self) {
        self.shown = None;
        self.acted = None;
    }

    fn done(&self) -> bool {
        self.done
    }
}

#[cfg(test)]
mod tests;
