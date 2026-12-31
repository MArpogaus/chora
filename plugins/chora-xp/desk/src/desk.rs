//! The desktop as a client of the core: it draws what its window manager
//! says and tells it what the person does there.

use chora_desk::{
    icons::{DesktopIcons, GROUP},
    talk::{Layout, Order as Told, Say, State, TOPIC},
    wallpaper,
};
use chora_draw::{
    block::{self, Block},
    fade::Fade,
    theme::{Rect, Theme},
};
use chora_kit::{
    clock,
    icons::Icons,
    part::Link,
    runtime::{self, Plugin, Runtime},
    zoom,
};
use chora_scene::{
    Command, Event, NodeKind, Order, PropsUpdate, ROOT, Transform,
    ipc::{ClientError, RpcError},
};
use serde_json::{Value, json};

/// The root group of the desktop, in the background order (D89).
const DESKTOP: &str = "xp-desktop";
const WALLPAPERS: &str = "xp-wallpapers";
const LEFT_BUTTON: u32 = 272;
const RIGHT_BUTTON: u32 = 273;
/// The events of the core that the desktop hears, besides those of its
/// window manager.
const EVENTS: [&str; 3] = ["pointer.pressed", "pointer.moved", "pointer.released"];

/// The desktop on its connection.
pub struct Desk {
    rt: Runtime<()>,
    link: Link,
    theme: Theme,
    images: Icons,
    icons: DesktopIcons,
    fade: Fade,
    /// What shows; none until the window manager says it.
    state: Option<State>,
    /// How the icons stand, as the window manager knows it.
    told: Layout,
    /// The window manager ended.
    done: bool,
}

/// The commands that remove the kept nodes of an earlier desktop.
fn remove(id: &str) -> Command {
    Command::Remove {
        id: id.into(),
        to: None,
    }
}

/// The icons in the text size of the person.
fn sized(zoom: f64) -> Command {
    Command::Update {
        id: GROUP.into(),
        props: PropsUpdate {
            transform: Some(Transform::scale(zoom, zoom, 1.0)),
            ..PropsUpdate::default()
        },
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
        let link = block::connect(&mut rt, manager, TOPIC, &EVENTS)?;
        let images = chora_draw::icons::with_drawn(&theme.path("icons"));
        let mut desk = Self {
            rt,
            link,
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

    /// Whether the desktop turns gray right now.
    fn fades(&self) -> bool {
        self.fade.runs(clock::now())
    }

    fn gray(&self) -> Vec<Command> {
        let areas: Vec<Rect> = (self.state.iter())
            .flat_map(|s| s.outputs.iter().map(|o| o.area))
            .collect();
        self.fade.frame(&[DESKTOP], &areas, clock::now())
    }

    /// The factor of the text size of the person.
    fn zoom(&self) -> f64 {
        self.state.as_ref().map_or(1.0, |state| state.zoom)
    }

    /// A point of the scene in the units of the icons.
    fn units(&self, at: [f64; 2]) -> [f64; 2] {
        at.map(|side| side / self.zoom())
    }

    /// How the icons stand, in the pixels of the scene.
    fn stand(&self) -> Layout {
        let stand = self.icons.stand();
        let Some(area) = self.state.as_ref().and_then(|state| state.icons) else {
            return stand;
        };
        let pixels = |[x, y]: [i32; 2]| {
            let [x, y, ..] = zoom::pixels([x, y, 0, 0], self.zoom());
            [x, y]
        };
        Layout {
            area,
            strip: pixels([stand.strip, 0])[0],
            selected: stand.selected.map(|(key, at)| (key, pixels(at))),
        }
    }

    /// Applies commands and tells the window manager how the icons stand
    /// now; not in the middle of a drag, which moves them on.
    fn show(&mut self, commands: Vec<Command>) -> Result<(), ClientError> {
        self.theme.apply(&mut self.rt.conn, commands)?;
        let stand = self.stand();
        if !self.icons.pressed() && stand != self.told {
            self.told = stand.clone();
            let _: Option<Value> = self.link.say(&mut self.rt.conn, &Say::Icons(stand));
        }
        Ok(())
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

    /// The commands from the state that shows to another one. The wallpaper
    /// has no text: it is drawn for the scale of the outputs alone.
    fn follow(&mut self, state: State) -> Vec<Command> {
        let old = self.state.take();
        self.rt.accept_injected(state.injected);
        let same = |of: fn(&State) -> f64| {
            (old.as_ref()).is_none_or(|old| (of(old) - of(&state)).abs() < f64::EPSILON)
        };
        let [resized, rescaled] = [!same(|s| s.scale), !same(|s| s.scale / s.zoom)];
        self.theme.set_scale(state.scale / state.zoom);
        let mut commands = Vec::new();
        if (old.as_ref().map_or(1.0, |s| s.zoom) - state.zoom).abs() > f64::EPSILON {
            commands.push(sized(state.zoom));
        }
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
        self.theme.set_scale(state.scale);
        commands.extend(self.follow_icons(&state, resized));
        commands.extend((self.fade).set(&mut self.theme, state.gray, &[DESKTOP]));
        self.state = Some(state);
        commands.extend(self.gray());
        commands
    }

    fn follow_icons(&mut self, state: &State, rescaled: bool) -> Vec<Command> {
        let (theme, images) = (&mut self.theme, &mut self.images);
        self.icons.terminal.clone_from(&state.terminal);
        let mut commands = self.icons.focus(theme, images, state.focused);
        if let Some(area) = state.icons {
            let area = zoom::around(area, state.zoom);
            commands.extend(self.icons.refresh(theme, images, area));
        }
        if rescaled {
            commands.extend(self.icons.reload(theme, images));
        }
        commands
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
        if self.link.say(&mut self.rt.conn, &press) != Some(true) {
            return Vec::new();
        }
        let at = self.units(at);
        let (theme, images) = (&mut self.theme, &mut self.images);
        match (button, icon) {
            (LEFT_BUTTON, Some(_)) => {
                let (commands, open) = self.icons.press(theme, images, node, at);
                if let Some(icon) = open {
                    let token = self.rt.conn.activation_token();
                    let open = Say::Open { icon, token };
                    let _: Option<Value> = self.link.say(&mut self.rt.conn, &open);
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
        let place = self.units(at);
        let point = chora_draw::theme::pixel(place);
        let refused =
            |desk: &mut Self| desk.link.say(&mut desk.rt.conn, &Say::Drop { at }) == Some(false);
        if self.icons.moves() && (self.icons.on_trash(point) || refused(self)) {
            return self.icons.drop_out().unwrap_or_default();
        }
        self.icons.release(&mut self.theme, &mut self.images, place)
    }
}

impl Plugin for Desk {
    type Action = ();

    fn runtime(&mut self) -> &mut Runtime<()> {
        &mut self.rt
    }

    fn event(&mut self, event: Event) -> Result<(), ClientError> {
        let commands = match event {
            Event::PointerPressed {
                node,
                button,
                position,
                .. // injected: from_person drops an injected press unless the desktop accepts them
            } => self.pressed(&node, button, position),
            Event::PointerMoved { position, .. } if self.icons.pressed() => { // injected: from_person drops an injected move unless the desktop accepts them
                let at = self.units(position);
                self.icons.drag(&mut self.theme, &mut self.images, at)
            }
            Event::PointerReleased { position, .. } => self.released(position), // injected: from_person drops an injected release unless the desktop accepts them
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
        block::call(self, method, params)
    }
}

impl Block for Desk {
    type Order = Told;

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

    fn moves(&self) -> bool {
        self.fades()
    }

    fn frame(&mut self) -> Result<(), ClientError> {
        let commands = self.gray();
        self.rt.conn.apply(commands)
    }

    /// Looks at the Desktop folder and the trash, and asks a window
    /// manager that has not answered again.
    fn tick(&mut self) -> Result<(), ClientError> {
        let Some(area) = self.state.as_ref().map(|s| s.icons) else {
            self.ask();
            return Ok(());
        };
        let area = area.map(|area| zoom::around(area, self.zoom()));
        let commands = area.map(|area| self.icons.refresh(&mut self.theme, &mut self.images, area));
        self.show(commands.unwrap_or_default())
    }

    fn link(&self) -> &Link {
        &self.link
    }

    fn forget(&mut self) {
        self.state = None;
    }

    fn done(&self) -> bool {
        self.done
    }
}

#[cfg(test)]
mod tests;
