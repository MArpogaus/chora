//! The desktop as a client of the core: it draws what its window manager
//! says and tells it what the person does there.

use std::time::Duration;

use chora_desk::{
    icons::{DesktopIcons, GROUP},
    talk::{self, Layout, Order as Told, Say, State, TOPIC},
    wallpaper,
};
use chora_draw::{
    fade::Fade,
    theme::{Rect, Theme},
};
use chora_kit::{
    clock,
    icons::Icons,
    runtime::{self, Plugin, Runtime},
};
use chora_scene::{
    Command, Event, NodeKind, Order, PropsUpdate, ROOT,
    ipc::{ClientError, RpcError},
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::log::log_warn;

/// The root group of the desktop, in the background order (D89).
const DESKTOP: &str = "xp-desktop";
const WALLPAPERS: &str = "xp-wallpapers";
const LEFT_BUTTON: u32 = 272;
const RIGHT_BUTTON: u32 = 273;
/// The events of the core that the desktop hears, besides those of its
/// window manager.
const EVENTS: [&str; 4] = [
    "pointer.pressed",
    "pointer.moved",
    "pointer.released",
    "client.connected",
];

/// The desktop on its connection.
pub struct Desk {
    rt: Runtime<()>,
    manager: String,
    theme: Theme,
    images: Icons,
    icons: DesktopIcons,
    fade: Fade,
    /// What shows; none until the window manager says it.
    state: Option<State>,
    /// How the icons stand, as the window manager knows it.
    told: Layout,
    /// The window manager ended.
    pub done: bool,
}

/// The commands that remove the kept nodes of an earlier desktop.
fn remove(id: &str) -> Command {
    Command::Remove {
        id: id.into(),
        to: None,
    }
}

fn group(id: &str, parent: &str, order: Option<Order>) -> Command {
    Command::Create {
        id: id.into(),
        kind: NodeKind::Group,
        parent: parent.into(),
        props: PropsUpdate {
            order,
            ..PropsUpdate::default()
        },
    }
}

impl Desk {
    /// Connects and asks the window manager `manager` what to show.
    pub fn start(manager: &str, theme: Theme) -> Result<Self, ClientError> {
        Self::on(Runtime::connect(TOPIC, Vec::new())?, manager, theme)
    }

    /// As [`Self::start`], on a runtime that is connected already.
    pub fn on(mut rt: Runtime<()>, manager: &str, theme: Theme) -> Result<Self, ClientError> {
        let event = talk::event(manager);
        let mut events = EVENTS.to_vec();
        events.push(&event);
        rt.announce(&events, vec![runtime::state_method(), clock::method()])?;
        let images = chora_draw::icons::with_drawn(&theme.path("icons"));
        let mut desk = Self {
            rt,
            manager: manager.into(),
            theme,
            images,
            icons: DesktopIcons::new(""),
            fade: Fade::default(),
            state: None,
            told: Layout::default(),
            done: false,
        };
        desk.ask();
        Ok(desk)
    }

    /// Handles the next event, or none after a time.
    pub fn hear(&mut self, timeout: Duration) -> Result<(), ClientError> {
        let Some(event) = self.rt.conn.next_event_timeout(timeout)? else {
            return Ok(());
        };
        let (event, next) = runtime::last_move(&mut self.rt.conn, event)?;
        runtime::dispatch(self, event)?;
        match next {
            Some(next) => runtime::dispatch(self, next),
            None => Ok(()),
        }
    }

    /// Whether the desktop turns gray right now.
    pub fn fades(&self) -> bool {
        self.fade.runs(clock::now())
    }

    /// The next frame of the fade.
    pub fn frame(&mut self) -> Result<(), ClientError> {
        let commands = self.gray();
        self.rt.conn.apply(commands)
    }

    fn gray(&self) -> Vec<Command> {
        let areas: Vec<Rect> = (self.state.iter())
            .flat_map(|s| s.outputs.iter().map(|o| o.area))
            .collect();
        self.fade.frame(&[DESKTOP], &areas, clock::now())
    }

    /// Looks at the Desktop folder and the trash, and asks a window
    /// manager that has not answered again.
    pub fn tick(&mut self) -> Result<(), ClientError> {
        let Some(area) = self.state.as_ref().map(|s| s.icons) else {
            self.ask();
            return Ok(());
        };
        let commands = area.map(|area| self.icons.refresh(&mut self.theme, &mut self.images, area));
        self.show(commands.unwrap_or_default())
    }

    /// Applies commands and tells the window manager how the icons stand
    /// now; not in the middle of a drag, which moves them on.
    fn show(&mut self, mut commands: Vec<Command>) -> Result<(), ClientError> {
        if !commands.is_empty() {
            self.theme.size_images(&mut commands);
            self.rt.conn.apply(commands)?;
        }
        let stand = self.icons.stand();
        if !self.icons.pressed() && stand != self.told {
            self.told = stand.clone();
            let _: Option<Value> = self.say(&Say::Icons(stand));
        }
        Ok(())
    }

    /// Asks the window manager what to show. One that is not there yet, or
    /// starts again, is asked with the next tick.
    fn ask(&mut self) {
        let Some(state) = self.say::<State>(&Say::Ready) else {
            return;
        };
        if let Err(err) = self.build(state) {
            log_warn!("the desktop: {err}");
        }
    }

    /// Calls the window manager; none when it refuses or does not answer.
    fn say<T: DeserializeOwned>(&mut self, say: &Say) -> Option<T> {
        match self.rt.conn.call_method(&self.manager, TOPIC, say) {
            Ok(answer) => Some(answer),
            Err(err) => {
                log_warn!("{}.{TOPIC}: {err}", self.manager);
                None
            }
        }
    }

    /// Builds the desktop, in the place of the nodes that an earlier one
    /// left, in one transaction, so that the picture never goes.
    fn build(&mut self, state: State) -> Result<(), ClientError> {
        let nodes = self.rt.conn.query(&format!("owner:{TOPIC}"))?;
        let mut commands: Vec<Command> = (nodes.iter())
            .filter(|n| n.id == DESKTOP)
            .map(|n| remove(&n.id))
            .collect();
        commands.push(group(DESKTOP, ROOT, Some(Order::Background)));
        for id in [WALLPAPERS, GROUP] {
            commands.push(group(id, DESKTOP, None));
        }
        self.icons = DesktopIcons::new(&state.terminal);
        self.state = None;
        self.told = Layout::default();
        commands.extend(self.follow(state));
        self.show(commands)
    }

    /// The commands from the state that shows to another one.
    fn follow(&mut self, state: State) -> Vec<Command> {
        let old = self.state.take();
        self.rt.accept_injected(state.injected);
        let rescaled = self.theme.set_scale(state.scale);
        let mut commands = Vec::new();
        for gone in old.iter().flat_map(|s| &s.outputs) {
            if state.outputs.iter().all(|o| o.name != gone.name) {
                commands.push(remove(&wallpaper::id(&gone.name)));
            }
        }
        for output in &state.outputs {
            let was = (old.iter().flat_map(|s| &s.outputs)).find(|o| o.name == output.name);
            let same = old.as_ref().is_some_and(|s| s.wallpaper == state.wallpaper);
            if was.is_none() {
                commands.push(wallpaper::create(&output.name, WALLPAPERS));
            }
            if was != Some(output) || !same || rescaled {
                let look = wallpaper::update(
                    &mut self.theme,
                    &state.wallpaper,
                    (&output.name, output.area),
                );
                commands.push(look);
            }
        }
        commands.extend(self.follow_icons(&state, rescaled));
        if state.gray != self.fade.on() {
            commands.extend(self.follow_gray(state.gray));
        }
        self.state = Some(state);
        commands.extend(self.gray());
        commands
    }

    fn follow_icons(&mut self, state: &State, rescaled: bool) -> Vec<Command> {
        let (theme, images) = (&mut self.theme, &mut self.images);
        self.icons.terminal.clone_from(&state.terminal);
        let mut commands = self.icons.focus(theme, images, state.focused);
        if let Some(area) = state.icons {
            commands.extend(self.icons.refresh(theme, images, area));
        }
        if rescaled {
            commands.extend(self.icons.reload(theme, images));
        }
        commands
    }

    fn follow_gray(&mut self, gray: bool) -> Vec<Command> {
        if !gray {
            return self.fade.end(&[DESKTOP]);
        }
        if let Err(err) = self.fade.start(&mut self.theme, clock::now()) {
            log_warn!("the shader of the fade: {err}");
        }
        Vec::new()
    }

    /// Does what the window manager says.
    fn told(&mut self, order: Told) -> Result<(), ClientError> {
        let (theme, images) = (&mut self.theme, &mut self.images);
        let commands = match order {
            Told::Show(state) if self.state.is_some() => self.follow(*state),
            Told::Show(state) => return self.build(*state),
            Told::Arrange { by_type } => self.icons.arrange(theme, images, by_type),
            Told::Refresh => self.icons.reload(theme, images),
            Told::Leave => {
                self.done = true;
                vec![remove(DESKTOP)]
            }
        };
        self.show(commands)
    }

    /// A button went down on the desktop. The window manager hears it
    /// first: it takes the keyboard for the desktop or opens its menu, or
    /// refuses the press, as in the claim of another look.
    fn pressed(&mut self, node: &str, button: u32, at: [f64; 2]) -> Vec<Command> {
        let icon = self.icons.item(node).map(|item| item.key);
        if icon.is_none() && !wallpaper::owns(node) {
            return Vec::new();
        }
        let press = Say::Press {
            button,
            at,
            icon: icon.clone(),
        };
        if self.say(&press) != Some(true) {
            return Vec::new();
        }
        let (theme, images) = (&mut self.theme, &mut self.images);
        match (button, icon) {
            (LEFT_BUTTON, Some(_)) => {
                let (commands, open) = self.icons.press(theme, images, node, at);
                if let Some(icon) = open {
                    let token = self.rt.conn.activation_token();
                    let _: Option<Value> = self.say(&Say::Open { icon, token });
                }
                commands
            }
            (LEFT_BUTTON, None) => self.icons.press_empty(theme, images, at),
            (RIGHT_BUTTON, Some(icon)) => self.icons.select_for_menu(theme, images, icon),
            _ => Vec::new(),
        }
    }

    /// The release after a press on the desktop: icons dropped on a window
    /// or on the Recycle Bin go back to their places, as XP shows "not
    /// allowed" there; else they go into their cells.
    fn released(&mut self, at: [f64; 2]) -> Vec<Command> {
        let point = chora_draw::theme::pixel(at);
        if self.icons.moves()
            && (self.icons.on_trash(point) || self.say(&Say::Drop { at }) == Some(false))
        {
            return self.icons.drop_out().unwrap_or_default();
        }
        self.icons.release(&mut self.theme, &mut self.images, at)
    }
}

impl Plugin for Desk {
    type Action = ();

    fn runtime(&mut self) -> &mut Runtime<()> {
        &mut self.rt
    }

    fn event(&mut self, event: Event) -> Result<(), ClientError> {
        if !runtime::from_person(&event, self.rt.accepts_injected()) {
            return Ok(());
        }
        let commands = match event {
            Event::PointerPressed {
                node,
                button,
                position,
                .. // injected: from_person drops an injected press unless the desktop accepts them
            } => self.pressed(&node, button, position),
            Event::PointerMoved { position, .. } if self.icons.pressed() => { // injected: from_person drops an injected move unless the desktop accepts them
                self.icons.drag(&mut self.theme, &mut self.images, position)
            }
            Event::PointerReleased { position, .. } => self.released(position), // injected: from_person drops an injected release unless the desktop accepts them
            Event::ClientConnected { name } if name == self.manager => {
                self.state = None;
                return Ok(());
            }
            Event::Emitted { event, client, data }
                if client == self.manager && event == talk::event(&self.manager) =>
            {
                return match serde_json::from_value(data) {
                    Ok(order) => self.told(order),
                    Err(err) => {
                        log_warn!("{event}: {err}");
                        Ok(())
                    }
                };
            }
            _ => return Ok(()),
        };
        self.show(commands)
    }

    /// The runs of text of the icons, and the fade while it runs.
    fn state(&self) -> Option<Value> {
        let busy: &[&str] = if self.fades() { &["fade"] } else { &[] };
        Some(json!({"texts": self.theme.texts(), "busy": busy}))
    }

    fn method(&mut self, method: &str, params: Value) -> Result<Value, RpcError> {
        if method != clock::METHOD {
            return Err(RpcError::method_not_found(method));
        }
        let answer = clock::step(params)?;
        self.frame().map_err(RpcError::rejected)?;
        Ok(answer)
    }
}

#[cfg(test)]
mod tests;
