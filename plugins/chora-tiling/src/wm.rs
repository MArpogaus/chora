//! The state of the window manager: outputs with tags, windows with their
//! tags and states, and the focus history. It knows nothing of IPC; the
//! plugin turns its placements into commands.

use std::collections::BTreeMap;

use crate::{
    config::{Config, Focus, NewWindow, Own, SHARE},
    layout::{self, Layout, Params, Rect},
};
use chora_kit::switch::Walk;
use chora_scene::SurfaceRequest;

use serde::{Deserialize, Serialize};

mod away;
mod cover;
mod drop;
mod free;
mod switch;

/// The stacking ranks, from the bottom. As in awesome, the last raised
/// window of an output covers the others, and only windows on top cover a
/// fullscreen one; what it covers and what floats over it: `wm/cover.rs`.
const FULLSCREEN: u8 = 0;
const TILED: u8 = 1;
const MAXIMIZED: u8 = 2;
/// The last raised window that tiles, and the one that the max, fullscreen
/// and magnifier layouts show: below the floating ones, which it would hide
/// for good, as no key and no list brings them back.
const TILED_TOP: u8 = 3;
const FLOATING: u8 = 4;
/// A fullscreen window that a floating one was raised over, and those over
/// it.
const FULLSCREEN_COVER: u8 = 5;
const OVER_COVER: u8 = 6;
const TOP: u8 = 7;
const FULLSCREEN_TOP: u8 = 8;
const ON_TOP: u8 = 9;

/// An output and the tags of it that a window opens on.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Home {
    output: String,
    tags: u16,
}

/// A tiled or floating window.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "independent states, as in awesome"
)]
pub struct Window {
    /// The meta of the node holds the rest, so it needs no id.
    #[serde(skip)]
    pub id: String,
    pub output: String,
    /// One bit per tag.
    pub tags: u16,
    pub floating: bool,
    pub fullscreen: bool,
    /// Maximized horizontally and vertically.
    pub maximized: (bool, bool),
    pub minimized: bool,
    /// Another client hid the window with the opacity 0 (D58): it has no
    /// slot, frame or focus fill until its opacity comes back.
    #[serde(skip)]
    pub vanished: bool,
    pub on_top: bool,
    /// The window asked for attention.
    pub urgent: bool,
    /// The size that the client chose.
    pub size: Option<[i32; 2]>,
    /// Where a drag put a window that does not tile, relative to the work
    /// area of its output; centered without. The placement clamps it into
    /// the work area, so that it never ends off-screen.
    #[serde(default)]
    pub at: Option<[i32; 2]>,
    /// The window that opened this one as its dialog: the dialog lies over
    /// it, whichever of the two was raised last.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// Where the window goes back to when its output is there again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    away: Option<away::Away>,
    /// The window did not show yet, see [`Wm::make_room`].
    #[serde(skip)]
    fresh: bool,
    /// The size that a window which fills the screen has afterwards.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    free: Option<[i32; 2]>,
}

#[derive(Clone, Copy, Debug)]
struct Tag {
    layout: Layout,
    params: Params,
}

/// An output and its tags.
#[derive(Clone, Debug)]
pub struct Output {
    pub name: String,
    /// The work area in scene coordinates.
    pub area: Rect,
    /// The whole output in scene coordinates.
    pub full: Rect,
    /// The open helper panel at a side: the tiles keep clear of it.
    panel: Option<Rect>,
    /// One bit per shown tag.
    selected: u16,
    previous: u16,
    tags: Vec<Tag>,
}

impl Output {
    /// The area that the tiles share, beside the open helper panel.
    fn tiles(&self, edge: [i32; 2]) -> Rect {
        layout::shrink(layout::beside(self.area, self.panel), edge)
    }

    /// Whether a window of its shown tags is minimized.
    fn hides(&self, window: &Window) -> bool {
        window.minimized && window.output == self.name && window.tags & self.selected != 0
    }
}

/// The tags of an output, as `tiling.get_tags` answers them.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct OutputTags {
    pub name: String,
    /// The output has the focus.
    pub focused: bool,
    pub tags: Vec<TagState>,
}

/// The state of one tag of an output.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "independent marks of a panel"
)]
pub struct TagState {
    /// The tag number, from 1.
    pub tag: usize,
    /// The output shows the tag.
    pub shown: bool,
    /// The output shows the tag and has the focus.
    pub focused: bool,
    /// A window of the output is on the tag.
    pub occupied: bool,
    /// A window of the output on the tag asked for attention.
    pub urgent: bool,
}

/// Where a window shows, and the size to ask its client for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placement {
    pub id: String,
    /// `None` hides the window.
    pub at: Option<[i32; 2]>,
    /// The client decides when `None`.
    pub size: Option<[i32; 2]>,
    pub states: States,
    /// The radius of the corners; 0 for square ones.
    pub radius: u16,
    /// The size of the frame of the window: its size, or the size that its
    /// client chose.
    pub frame: [i32; 2],
    /// The width of the border around the window; 0 for none.
    pub border: u16,
    /// Which colour the border has.
    pub mark: Mark,
}

/// The colour of the border of a window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mark {
    /// The line colour: a window without the focus.
    #[default]
    Line,
    /// The accent: the window with the focus.
    Focus,
    /// A window that asked for attention.
    Urgent,
}

/// How the tiles of a layout look: how far the work area shrinks at its
/// start (left, top) and its end (right, bottom) to reach the outer gap,
/// the same for the inset of a cell, which is half the inner gap plus the
/// border (the odd pixel of an odd gap goes to the end), the two halves of
/// the inner gap alone, the radius and the border.
#[derive(Default)]
struct TileLook {
    edge: [i32; 2],
    half: [i32; 2],
    space: [i32; 2],
    radius: u16,
    border: u16,
}

/// The toplevel states of a window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools, reason = "the states of xdg-shell")]
pub struct States {
    pub tiled: bool,
    pub maximized: bool,
    pub fullscreen: bool,
    pub activated: bool,
}

/// What the plugin must do after an action.
#[derive(Debug, PartialEq, Eq)]
pub enum Effect {
    Relayout,
    Reload,
}

/// The meta key of a window node with its state, see [`Wm::window_meta`].
pub const WINDOW_KEY: &str = "window";
/// The meta key of the group with the current output.
const CURRENT_KEY: &str = "current";
/// The prefix of a meta key of the group with the tags of an output.
const TAGS_KEY: &str = "tags:";

/// Whether a meta key is one that tiling wrote before the versioned key
/// of [`crate::kept`]: its restart reads them, and a foreign update does
/// not change them.
pub fn legacy_key(key: &str) -> bool {
    key == WINDOW_KEY || key == CURRENT_KEY || key.starts_with(TAGS_KEY)
}

/// A tag in meta: the layout, the master width, the masters and the
/// columns. Short, so that 16 tags fit into the 1 KiB of a meta value.
type KeptTag = (Layout, f64, usize, usize);
/// A window in meta: its states, its place among the windows, and its
/// places in the focus history and in the raise order.
type KeptWindow = (Window, usize, Option<usize>, Option<usize>);

#[derive(Clone)]
pub struct Wm {
    pub config: Config,
    pub windows: Vec<Window>,
    pub outputs: Vec<Output>,
    /// The outputs that went, as they were: one that comes back shows the
    /// tags and the layouts that it had.
    gone: Vec<Output>,
    /// The index of the output with the focus.
    current: usize,
    /// Window ids, the most recent focus last.
    history: Vec<String>,
    /// Alt+Tab through the shown windows.
    walk: Walk,
    /// Window ids, the last raised one last. A click or a binding raises
    /// the window that it focuses; the focus that follows the pointer does
    /// not.
    raised: Vec<String>,
    /// The gap that `set_layout` set; a new configuration keeps it, as it
    /// keeps the layouts of the tags.
    gap: Option<u16>,
}

impl Wm {
    pub fn new(config: Config) -> Self {
        Self {
            gap: None,
            config,
            windows: Vec::new(),
            outputs: Vec::new(),
            gone: Vec::new(),
            current: 0,
            history: Vec::new(),
            walk: Walk::default(),
            raised: Vec::new(),
        }
    }

    /// Whether the helper panel is open on an output.
    pub fn panel_open(&self) -> bool {
        self.outputs.iter().any(|output| output.panel.is_some())
    }

    /// Reserves the width of the helper panel `rect` on the output `name`
    /// (none gives it back); whether anything changed.
    pub fn set_panel(&mut self, name: &str, rect: Option<Rect>) -> bool {
        let mut changed = false;
        for output in &mut self.outputs {
            let wanted = if output.name == name { rect } else { None };
            changed |= output.panel != wanted;
            output.panel = wanted;
        }
        changed
    }

    /// Adds a new window on the shown tags of the current output, and
    /// focuses it.
    pub fn add_window(&mut self, id: &str) {
        let (output, tags) = self
            .home()
            .map_or((String::new(), 1), |home| (home.output, home.tags));
        let window = Window {
            id: id.into(),
            output,
            tags,
            floating: false,
            fullscreen: false,
            maximized: (false, false),
            minimized: false,
            vanished: false,
            on_top: false,
            urgent: false,
            size: None,
            at: None,
            parent: None,
            away: None,
            fresh: true,
            free: None,
        };
        match self.config.new_window {
            NewWindow::Master => self.windows.insert(0, window),
            NewWindow::Stack => self.windows.push(window),
        }
        self.focus(id);
    }

    /// Where a window that opens now belongs.
    pub fn home(&self) -> Option<Home> {
        self.outputs.get(self.current).map(|o| Home {
            output: o.name.clone(),
            tags: o.selected.max(1),
        })
    }

    /// Puts a window where it belongs, if that output is still there.
    pub fn send_home(&mut self, id: &str, home: Home) {
        let there = self.outputs.iter().any(|o| o.name == home.output);
        if let Some(window) = self.window_mut(id).filter(|_| there) {
            window.output = home.output;
            window.tags = home.tags;
        }
    }

    pub fn remove_window(&mut self, id: &str) {
        self.windows.retain(|w| w.id != id);
        self.history.retain(|h| h != id);
        self.walk.gone(id);
        self.raised.retain(|h| h != id);
    }

    pub fn has(&self, id: &str) -> bool {
        self.window(id).is_some()
    }

    /// The size that the client of a window has committed last.
    #[must_use]
    pub fn committed(&self, id: &str) -> Option<[i32; 2]> {
        self.window(id).and_then(|w| w.size)
    }

    /// Notes the size that a client chose. True when a window that does not
    /// tile must move to keep its place.
    pub fn set_size(&mut self, id: &str, size: [i32; 2]) -> bool {
        let floats = self.window(id).is_some_and(|w| !self.tiles(w));
        let fills = self.fills_area(id, size);
        let Some(window) = self.window_mut(id) else {
            return false;
        };
        let changed = window.size != Some(size);
        window.size = Some(size);
        if changed && !window.fills() && (!fills || window.free == Some(size)) {
            window.free = None;
        }
        changed && (floats || (window.fresh && shown(size)))
    }

    /// The place that a drag gave a window in the work area; none for one in
    /// the centre.
    pub fn spot(&self, id: &str) -> Option<[i32; 2]> {
        self.window(id)?.at
    }

    /// Puts a window that a drag moved back to a [`Wm::spot`].
    pub fn put_at(&mut self, id: &str, spot: Option<[i32; 2]>) {
        if let Some(window) = self.window_mut(id) {
            window.at = spot;
        }
    }

    /// Whether a window floats by itself; none where that changes nothing:
    /// on the floating layout, in fullscreen and maximized.
    pub fn floats(&self, id: &str) -> Option<bool> {
        let window = self.window(id)?;
        let fills = window.fills();
        let free = self.layout_of(window) == Some(Layout::Floating);
        (!fills && !free).then_some(window.floating)
    }

    /// Takes a window out of the tiles, or puts it back into them.
    pub fn set_floating(&mut self, id: &str, floating: bool) {
        if let Some(window) = self.window_mut(id) {
            window.floating = floating;
        }
        self.focus(id);
    }

    /// Lets a window float over the one that opened it.
    pub fn float_over(&mut self, id: &str, parent: &str) {
        if let Some(window) = self.window_mut(id) {
            window.parent = Some(parent.into());
        }
        self.set_floating(id, true);
    }

    /// Hides a window that another client asked to hide with the opacity 0,
    /// or shows it again: a hidden window takes no slot.
    pub fn vanish(&mut self, id: &str, vanished: bool) -> bool {
        self.window_mut(id)
            .is_some_and(|w| std::mem::replace(&mut w.vanished, vanished) != vanished)
    }

    /// The focused window: the top window of the current output.
    pub fn focused(&self) -> Option<&str> {
        self.last_on(self.current, &self.history)
    }

    /// Focuses and raises a window, and focuses its output. A window that
    /// shows nowhere only gets the urgent mark, as when it asks for
    /// attention.
    pub fn focus(&mut self, id: &str) {
        if !self.window(id).is_some_and(|w| self.shows(w)) {
            if let Some(window) = self.window_mut(id) {
                window.urgent = true;
            }
            return;
        }
        self.raise(id);
        self.focus_only(id);
    }

    fn raise(&mut self, id: &str) {
        self.raised.retain(|h| h != id);
        self.raised.push(id.into());
    }

    /// Raises the focused window, which the pointer may have focused
    /// without a raise: a window that fills the screen from now on is the
    /// one with the keyboard.
    fn raise_focused(&mut self) {
        if let Some(id) = self.focused().map(String::from) {
            self.focus(&id);
        }
    }

    /// A window that asks for the person without a press of theirs gets the
    /// urgent mark, unless it has the focus: they may type elsewhere.
    pub fn wants(&mut self, id: &str) {
        if self.focused() == Some(id) {
            return;
        }
        if let Some(window) = self.window_mut(id) {
            window.urgent = true;
        }
    }

    /// The mark of a window that asks for the person goes once they are
    /// there: on a tag that they come to, the focused window has it no
    /// more.
    pub fn answer_urgent(&mut self) {
        self.with_focused(|window| window.urgent = false);
    }

    /// Focuses a window and its output, without a raise.
    fn focus_only(&mut self, id: &str) {
        let Some(window) = self.window_mut(id) else {
            return;
        };
        window.urgent = false;
        let output = window.output.clone();
        if self.walk.chosen() != Some(id) {
            self.switched();
        }
        self.focused_last(id);
        if let Some(index) = self.outputs.iter().position(|o| o.name == output) {
            self.current = index;
        }
    }

    fn focused_last(&mut self, id: &str) {
        self.history.retain(|h| h != id);
        self.history.push(id.into());
    }

    /// Focuses a window under the pointer, as the configuration says. A
    /// pointer that stood still focuses nothing. `lost`: another window
    /// manager has the focus, so the focused window takes it again.
    pub fn pointer_focus(&mut self, id: &str, clicked: bool, moved: bool, lost: bool) -> bool {
        let follow = self.config.focus == Focus::FollowMouse
            && moved
            && self
                .current_tag()
                .is_some_and(|t| t.layout != Layout::Magnifier);
        let shown = self.window(id).is_some_and(|w| self.shows(w));
        let index = self.current;
        let done = !lost
            && if clicked {
                self.last_on(index, &self.raised) == Some(id) && self.focused() == Some(id)
            } else {
                self.focused() == Some(id)
            };
        if !shown || !(clicked || follow) || done {
            return false;
        }
        if clicked {
            self.focus(id);
        } else {
            self.focus_only(id);
        }
        true
    }

    /// A request of a client, for example from its title bar. A program
    /// that asks for maximize before its window showed gets a tile: it asks
    /// at each start, whatever the person has open.
    pub fn request(&mut self, id: &str, request: SurfaceRequest) {
        if request == SurfaceRequest::Activate {
            self.focus(id);
            return;
        }
        if request == SurfaceRequest::Maximize && !self.committed(id).is_some_and(shown) {
            return;
        }
        self.change(id, |window| match request {
            SurfaceRequest::Fullscreen => window.fullscreen = true,
            SurfaceRequest::Unfullscreen => window.fullscreen = false,
            SurfaceRequest::Maximize => window.maximized = (true, true),
            SurfaceRequest::Unmaximize => window.maximized = (false, false),
            SurfaceRequest::Minimize => window.minimized = true,
            SurfaceRequest::Activate | SurfaceRequest::Close => {}
        });
        let raises = match request {
            SurfaceRequest::Fullscreen => self.has(id),
            SurfaceRequest::Maximize => self.focused() == Some(id),
            _ => false,
        };
        if raises {
            self.raise(id);
        }
    }

    /// Runs an action of a binding.
    pub fn act(&mut self, action: &Own) -> Option<Effect> {
        match action {
            Own::Reload => return Some(Effect::Reload),
            Own::Swallow | Own::Resize => return None,
            Own::FocusNext => self.focus_next(),
            Own::FocusPrevious => self.focus_prev(),
            Own::FocusBack => self.switch_window(1),
            Own::FocusForward => self.switch_window(-1),
            Own::FocusUrgent => self.focus_urgent(),
            Own::SwapNext => self.swap(1),
            Own::SwapPrevious => self.swap(-1),
            Own::MoveToMaster => {
                if let Some(id) = self.focused().map(String::from) {
                    self.swap_master(&id);
                }
            }
            Own::ToggleFloating => {
                self.toggle(|w| &mut w.floating);
                self.raise_focused();
            }
            Own::ToggleFullscreen => {
                self.toggle(|w| &mut w.fullscreen);
                self.raise_focused();
            }
            Own::ToggleMaximized => {
                self.with_focused(toggle_maximized);
                self.raise_focused();
            }
            Own::ToggleMaximizedHorizontal => self.toggle(|w| &mut w.maximized.0),
            Own::ToggleMaximizedVertical => self.toggle(|w| &mut w.maximized.1),
            Own::ToggleOnTop => self.toggle(|w| &mut w.on_top),
            Own::Minimize => self.with_focused(|w| w.minimized = true),
            Own::RestoreMinimized => self.restore_minimized(),
            Own::MoveToTag(n) => {
                if let Some(id) = self.focused().map(String::from) {
                    self.move_to_tag(&id, *n);
                }
            }
            Own::ToggleWindowTag(n) => self.with_focused(|w| toggle_tag(w, *n)),
            Own::IncMasterWidth(d) => self.with_tag(|t, _| t.params.master_width = share(t, *d)),
            Own::IncMasters(d) => {
                self.with_tag(|t, _| t.params.masters = add(t.params.masters, *d, 0));
            }
            Own::IncColumns(d) => {
                self.with_tag(|t, _| t.params.columns = add(t.params.columns, *d, 1));
            }
            Own::NextLayout => self.with_tag(|t, all| t.layout = cycle(all, t.layout, 1)),
            Own::PreviousLayout => self.with_tag(|t, all| t.layout = cycle(all, t.layout, -1)),
            Own::FocusNextOutput => self.focus_output(1),
            Own::FocusPreviousOutput => self.focus_output(-1),
            Own::MoveToNextOutput => self.move_to_next_output(),
            Own::ViewTag(n) => self.view_tag(*n),
            Own::ToggleTagView(n) => self.view(|tags, _| tags ^ bit(*n)),
            Own::ViewNext => self.view(|tags, count| 1 << wrap(first_tag(tags), 1, count)),
            Own::ViewPrevious => self.view(|tags, count| 1 << wrap(first_tag(tags), -1, count)),
            Own::ViewBack => self.view_back(),
        }
        Some(Effect::Relayout)
    }

    /// Changes the layout of the current tag, from the exported method.
    pub fn set_layout(&mut self, layout: Layout) {
        self.with_tag(|t, _| t.layout = layout);
    }

    /// Shows only this tag on the current output, from `tiling.view_tag`.
    pub fn view_tag(&mut self, tag: usize) {
        self.view(|_, _| bit(tag));
    }

    /// Puts a window on this tag only, as `move_to_tag` does for the
    /// focused window. False when tiling has no such window.
    pub fn move_to_tag(&mut self, id: &str, tag: usize) -> bool {
        let Some(window) = self.window_mut(id) else {
            return false;
        };
        window.tags = bit(tag);
        true
    }

    /// Focuses the next window that shows on the current output.
    pub fn focus_next(&mut self) {
        self.focus_step(1);
    }

    /// Focuses the previous window that shows on the current output.
    pub fn focus_prev(&mut self) {
        self.focus_step(-1);
    }

    /// Swaps a window with the master of its output, as `move_to_master`
    /// does for the focused window. False when the window shows nowhere.
    pub fn swap_master(&mut self, id: &str) -> bool {
        let Some(output) = self.window(id).map(|w| w.output.clone()) else {
            return false;
        };
        let Some(index) = self.outputs.iter().position(|o| o.name == output) else {
            return false;
        };
        let shown = self.shown_on(index);
        let Some(at) = shown.iter().position(|&i| self.windows[i].id == id) else {
            return false;
        };
        self.windows.swap(shown[at], shown[0]);
        true
    }

    /// Swaps two windows that show on the same output, so that each takes
    /// the place of the other in the layout. False for a window that shows
    /// nowhere, or the two on different outputs.
    pub fn swap_windows(&mut self, a: &str, b: &str) -> bool {
        let Some(output) = self.window(a).map(|w| w.output.clone()) else {
            return false;
        };
        let Some(index) = self.outputs.iter().position(|o| o.name == output) else {
            return false;
        };
        let shown = self.shown_on(index);
        let at = |id: &str| shown.iter().copied().find(|&i| self.windows[i].id == id);
        let (Some(first), Some(second)) = (at(a), at(b)) else {
            return false;
        };
        self.windows.swap(first, second);
        true
    }

    /// The layout and the parameters of the current tag.
    pub fn current(&self) -> Option<(Layout, Params)> {
        self.current_tag().map(|t| (t.layout, t.params))
    }

    /// The first shown tag of the current output, from 0.
    pub fn current_tag_index(&self) -> usize {
        self.outputs
            .get(self.current)
            .map_or(0, |o| first_tag(o.selected))
    }

    /// The name and the size of the current output.
    pub fn current_output(&self) -> Option<(String, [f64; 2])> {
        let output = self.outputs.get(self.current)?;
        Some((
            output.name.clone(),
            [f64::from(output.full[2]), f64::from(output.full[3])],
        ))
    }

    /// The windows that show on the current output, in their order.
    pub fn shown_windows(&self) -> Vec<String> {
        self.shown_on(self.current)
            .into_iter()
            .map(|i| self.windows[i].id.clone())
            .collect()
    }

    /// The tags of each output, for a panel.
    pub fn tags(&self) -> Vec<OutputTags> {
        self.outputs
            .iter()
            .enumerate()
            .map(|(index, output)| OutputTags {
                name: output.name.clone(),
                focused: index == self.current,
                tags: (1..=self.config.tags)
                    .map(|tag| {
                        let on = |w: &&Window| w.output == output.name && w.tags & bit(tag) != 0;
                        let shown = output.selected & bit(tag) != 0;
                        TagState {
                            tag,
                            shown,
                            focused: shown && index == self.current,
                            occupied: self.windows.iter().any(|w| on(&w)),
                            urgent: self.windows.iter().filter(on).any(|w| w.urgent),
                        }
                    })
                    .collect(),
            })
            .collect()
    }

    /// Takes a new configuration; tags beyond the new count go.
    pub fn reconfigure(&mut self, config: Config) {
        let count = config.tags;
        let mask = u16::MAX >> (16 - count);
        self.config = config;
        if let Some(gap) = self.gap {
            self.set_gap(gap);
        }
        let tag = self.new_tag();
        for output in self.outputs.iter_mut().chain(&mut self.gone) {
            output.tags.resize(count, tag);
            output.selected = nonzero(output.selected & mask);
            output.previous = nonzero(output.previous & mask);
        }
        for window in &mut self.windows {
            window.tags = nonzero(window.tags & mask);
            if let Some(away) = &mut window.away {
                away.mask(mask);
            }
        }
    }

    /// Sets the gap of the old look; the outer and the inner gap of the
    /// look follow it, and a new configuration keeps it.
    pub fn set_gap(&mut self, gap: u16) {
        self.gap = Some(gap);
        self.config.gap = gap;
        self.config.look.gap_outer = None;
        self.config.look.gap_inner = None;
    }

    /// Where each window shows, from the bottom to the top.
    /// A stable sort keeps the order of the layout within a rank.
    pub fn arrange(&self) -> Vec<Placement> {
        let mut shown: Vec<(u8, Placement)> = (0..self.outputs.len())
            .flat_map(|index| self.arrange_output(index))
            .collect();
        shown.sort_by_key(|(rank, _)| *rank);
        let hidden: Vec<Placement> = self
            .windows
            .iter()
            .filter(|w| !shown.iter().any(|(_, p)| p.id == w.id))
            .map(|w| Placement {
                id: w.id.clone(),
                at: None,
                size: None,
                states: States::default(),
                radius: 0,
                frame: [1, 1],
                border: 0,
                mark: Mark::Line,
            })
            .collect();
        hidden
            .into_iter()
            .chain(shown.into_iter().map(|(_, p)| p))
            .collect()
    }

    /// The placements of the windows of one output, with their rank in the
    /// stacking order. A fullscreen window that covers the others keeps its
    /// tile, so that none moves under it.
    fn arrange_output(&self, index: usize) -> Vec<(u8, Placement)> {
        let output = &self.outputs[index];
        let tag = output.tags[first_tag(output.selected)];
        let focused = self.focused();
        let top = self.last_on(index, &self.raised);
        let cover = self.cover_on(index);
        let shown = self.shown_on(index).into_iter();
        let windows: Vec<&Window> = shown.map(|i| &self.windows[i]).collect();
        let tiled = self.tiled_on(index);
        let top_at = self.focused_among(&tiled);
        let stacks = matches!(
            tag.layout,
            Layout::Max | Layout::Fullscreen | Layout::Magnifier
        );
        let raised = tiled.iter().find(|w| Some(&*w.id) == top);
        let front = if stacks { tiled.get(top_at) } else { raised };
        let TileLook {
            edge,
            half,
            radius,
            border,
            ..
        } = self.look_of(tag.layout);
        let cells = layout::arrange(
            tag.layout,
            tiled.len(),
            (output.tiles(edge), output.full),
            Some(top_at),
            tag.params,
        );
        let mut placed = Vec::new();
        let placed_in = tiled.iter().zip(cells);
        for (window, cell) in placed_in.filter(|(w, _)| !w.fullscreen) {
            let [x, y, w, h] = layout::inset_by(cell, half);
            let states = States {
                tiled: true,
                activated: Some(&*window.id) == focused,
                ..States::default()
            };
            let rank = tiled_rank(window, front.is_some_and(|w| w.id == window.id));
            let mut placed_window = placement(window, [x, y], Some([w, h]), states);
            placed_window.radius = radius;
            placed_window.border = border;
            placed.push((rank, placed_window));
        }
        for window in windows.iter().filter(|w| !self.tiles(w)) {
            let id = Some(&*window.id);
            let rank = if window.fullscreen {
                cover::full_rank(window, id == top, id == cover)
            } else {
                let over = cover.is_some_and(|c| self.raised_after(&window.id, c));
                let keyed = stacks && id == focused && window.fills();
                cover::float_rank(window, id == top, over).max(if keyed { TILED_TOP } else { 0 })
            };
            placed.push((rank, self.stepped(window, output, id == focused)));
        }
        self.over_parents(placed)
    }

    /// The windows of an output that take a tile. A fullscreen window that
    /// covers the others keeps its own.
    fn tiled_on(&self, index: usize) -> Vec<&Window> {
        let top = self.last_on(index, &self.raised);
        let cover = self.cover_on(index);
        let covers = |w: &Window| w.fullscreen && [top, cover].contains(&Some(&*w.id));
        let shown = self.shown_on(index).into_iter();
        shown
            .map(|i| &self.windows[i])
            .filter(|w| self.fits_tiles(w) && (!w.fullscreen || covers(w)))
            .collect()
    }

    /// The space between the masters and the stack of each output, by the
    /// name of the output. `None` where the layout has no such space.
    pub fn seams(&self) -> Vec<(String, Option<Rect>)> {
        let outputs = self.outputs.iter().enumerate();
        outputs
            .map(|(index, output)| (output.name.clone(), self.seam_of(index)))
            .collect()
    }

    fn seam_of(&self, index: usize) -> Option<Rect> {
        let output = &self.outputs[index];
        let tag = output.tags[first_tag(output.selected)];
        let look = self.look_of(tag.layout);
        let [first, last] = look.space;
        let count = self.tiled_on(index).len();
        let area = output.tiles(look.edge);
        let [x, y, w, h] = layout::seam(tag.layout, count, area, tag.params)?;
        let space = first + last;
        let rect = if w == 0 {
            [x - last, y + first, space, h - space]
        } else {
            [x + first, y - last, w - space, space]
        };
        (rect[2] > 0 && rect[3] > 0).then_some(rect)
    }

    /// Brings the middle of the space between the masters and the stack of
    /// an output to a point. True when the share changed.
    pub fn move_seam(&mut self, name: &str, point: [f64; 2]) -> bool {
        let Some(index) = self.outputs.iter().position(|o| o.name == name) else {
            return false;
        };
        let output = &self.outputs[index];
        let first = first_tag(output.selected);
        let layout = output.tags[first].layout;
        let area = output.tiles(self.look_of(layout).edge);
        let Some(share) = layout::share_at(layout, area, point) else {
            return false;
        };
        let share = share.clamp(*SHARE.start(), *SHARE.end());
        let params = &mut self.outputs[index].tags[first].params;
        let moved = (params.master_width - share).abs() > f64::EPSILON;
        params.master_width = share;
        moved
    }

    /// The gaps, the radius and the border of the tiles of a layout: the
    /// max and fullscreen layouts have none.
    fn look_of(&self, layout: Layout) -> TileLook {
        if matches!(layout, Layout::Max | Layout::Fullscreen) {
            return TileLook::default();
        }
        let (outer, inner) = self.config.gaps();
        let border = i32::from(self.config.look.border);
        let (first, last) = (inner / 2, inner - inner / 2);
        TileLook {
            edge: [outer - first, outer - last],
            half: [first + border, last + border],
            space: [first, last],
            radius: self.config.look.radius,
            border: self.config.look.border,
        }
    }

    fn tiles(&self, window: &Window) -> bool {
        !window.fullscreen && self.fits_tiles(window)
    }

    /// Whether a window tiles as soon as it is no longer fullscreen.
    fn fits_tiles(&self, window: &Window) -> bool {
        self.layout_of(window)
            .is_some_and(|l| l != Layout::Floating)
            && !window.floating
            && window.maximized == (false, false)
    }

    /// The layout of the output of a window.
    fn layout_of(&self, window: &Window) -> Option<Layout> {
        let output = self.outputs.iter().find(|o| o.name == window.output)?;
        Some(output.tags[first_tag(output.selected)].layout)
    }

    /// Whether a window shows on its output.
    fn shows(&self, window: &Window) -> bool {
        !window.minimized
            && !window.vanished
            && self
                .outputs
                .iter()
                .any(|o| o.name == window.output && o.selected & window.tags != 0)
    }

    /// The indices of the windows that show on an output, in their order.
    fn shown_on(&self, output: usize) -> Vec<usize> {
        let Some(name) = self.outputs.get(output).map(|o| &o.name) else {
            return Vec::new();
        };
        (0..self.windows.len())
            .filter(|&i| &self.windows[i].output == name && self.shows(&self.windows[i]))
            .collect()
    }

    /// The position of the window among `windows` that had the focus last,
    /// or 0. The max, fullscreen and magnifier layouts show this tile, so
    /// that the keys never go to one that they hide.
    fn focused_among(&self, windows: &[&Window]) -> usize {
        self.history
            .iter()
            .rev()
            .find_map(|id| windows.iter().position(|w| w.id == *id))
            .unwrap_or(0)
    }

    /// The last window of a history that shows on an output.
    fn last_on<'a>(&'a self, output: usize, history: &'a [String]) -> Option<&'a str> {
        let name = &self.outputs.get(output)?.name;
        history
            .iter()
            .rev()
            .find(|id| {
                self.window(id)
                    .is_some_and(|w| &w.output == name && self.shows(w))
            })
            .map(String::as_str)
    }

    fn focus_step(&mut self, step: isize) {
        let shown = self.shown_on(self.current);
        if shown.is_empty() {
            return;
        }
        let at = self.focused_position(&shown).unwrap_or(0);
        let id = self.windows[shown[wrap(at, step, shown.len())]].id.clone();
        self.focus(&id);
    }

    /// Shows a window that asked for attention, with its tag, and focuses
    /// it; a minimized one comes back.
    fn focus_urgent(&mut self) {
        let Some(window) = self.windows.iter_mut().find(|w| w.urgent) else {
            return;
        };
        window.minimized = false;
        let (id, name, tags) = (window.id.clone(), window.output.clone(), window.tags);
        if let Some(output) = self.outputs.iter_mut().find(|o| o.name == name)
            && output.selected & tags == 0
        {
            output.previous = output.selected;
            output.selected = 1 << first_tag(tags);
        }
        self.focus(&id);
    }

    /// Swaps the focused window with the next or previous one that shows.
    fn swap(&mut self, step: isize) {
        let shown = self.shown_on(self.current);
        if let Some(at) = self.focused_position(&shown) {
            self.windows
                .swap(shown[at], shown[wrap(at, step, shown.len())]);
        }
    }

    /// The position of the focused window among the indices of windows.
    fn focused_position(&self, shown: &[usize]) -> Option<usize> {
        let focused = self.focused()?;
        shown.iter().position(|&i| self.windows[i].id == focused)
    }

    /// The person pressed a button on an output: the next window opens
    /// there. Whether another output was current.
    pub fn press_output(&mut self, name: &str) -> bool {
        let pressed = self.outputs.iter().position(|o| o.name == name);
        let changed = pressed.is_some_and(|index| index != self.current);
        self.current = pressed.unwrap_or(self.current);
        changed
    }

    fn focus_output(&mut self, step: isize) {
        if self.outputs.is_empty() {
            return;
        }
        self.current = wrap(self.current, step, self.outputs.len());
    }

    fn move_to_next_output(&mut self) {
        let Some(id) = self.focused().map(String::from) else {
            return;
        };
        let next = wrap(self.current, 1, self.outputs.len());
        self.move_to_output(&id, next);
    }

    /// A window that asks for the full screen goes to the output that it
    /// names, when tiling has it. The window in use stays the one in use.
    pub fn goes_to(&mut self, id: &str, output: &str) {
        let used = self.focused() == Some(id);
        if let Some(index) = self.outputs.iter().position(|o| o.name == output)
            && self.put_on_output(id, index)
            && used
        {
            self.focus(id);
        }
    }

    /// Moves a window to another output, on the tags that it shows, and
    /// focuses it there. False on the same output.
    fn move_to_output(&mut self, id: &str, index: usize) -> bool {
        let moved = self.put_on_output(id, index);
        if moved {
            self.focus(id);
        }
        moved
    }

    /// Puts a window on another output, on the tags that it shows. False on
    /// the same output.
    fn put_on_output(&mut self, id: &str, index: usize) -> bool {
        let Some(to) = self.outputs.get(index) else {
            return false;
        };
        let (name, tags) = (to.name.clone(), nonzero(to.selected));
        let Some(window) = self.window_mut(id).filter(|w| w.output != name) else {
            return false;
        };
        (window.output, window.tags, window.at) = (name, tags, None);
        true
    }

    /// Whether the window is minimized on the current tags, so that
    /// `restore_minimized` brings it back.
    fn restores(&self, window: &Window) -> bool {
        (self.outputs.get(self.current)).is_some_and(|output| output.hides(window))
    }

    /// The layout of each output and how many windows of its shown tags are
    /// minimized, for a panel.
    pub fn layouts(&self) -> Vec<(Layout, usize)> {
        let outputs = self.outputs.iter();
        let of = |output: &Output| {
            let hidden = self.windows.iter().filter(|w| output.hides(w)).count();
            (output.tags[first_tag(output.selected)].layout, hidden)
        };
        outputs.map(of).collect()
    }

    /// How many windows of the current tags are minimized.
    pub fn minimized(&self) -> usize {
        self.windows.iter().filter(|w| self.restores(w)).count()
    }

    /// Shows the most recently minimized window of the current tags.
    fn restore_minimized(&mut self) {
        let restored = self
            .history
            .iter()
            .rev()
            .chain(self.windows.iter().map(|w| &w.id))
            .find(|id| self.window(id).is_some_and(|w| self.restores(w)))
            .cloned();
        if let Some(id) = restored
            && let Some(window) = self.window_mut(&id)
        {
            window.minimized = false;
            self.focus(&id);
        }
    }

    /// Flips a state of the focused window.
    fn toggle(&mut self, state: impl FnOnce(&mut Window) -> &mut bool) {
        self.with_focused(|w| *state(w) ^= true);
    }

    fn with_focused(&mut self, change: impl FnOnce(&mut Window)) {
        if let Some(id) = self.focused().map(String::from) {
            self.change(&id, change);
        }
    }

    /// Changes the current tag of the current output.
    fn with_tag(&mut self, change: impl FnOnce(&mut Tag, &[Layout])) {
        let layouts = &self.config.layouts;
        if let Some(output) = self.outputs.get_mut(self.current) {
            let first = first_tag(output.selected);
            change(&mut output.tags[first], layouts);
        }
    }

    /// Shows other tags on the current output, from the shown tags and their
    /// count. At least one tag stays shown, or new windows would get no tag
    /// that shows.
    fn view(&mut self, select: impl FnOnce(u16, usize) -> u16) {
        if let Some(output) = self.outputs.get_mut(self.current) {
            let selected = select(output.selected, output.tags.len());
            if selected != 0 && selected != output.selected {
                output.previous = output.selected;
                output.selected = selected;
            }
        }
    }

    fn view_back(&mut self) {
        if let Some(output) = self.outputs.get_mut(self.current) {
            (output.selected, output.previous) = (output.previous, output.selected);
        }
    }

    fn current_tag(&self) -> Option<&Tag> {
        let output = self.outputs.get(self.current)?;
        output.tags.get(first_tag(output.selected))
    }

    fn new_tag(&self) -> Tag {
        Tag {
            layout: self.config.layouts[0],
            params: Params {
                master_width: self.config.master_width,
                masters: self.config.masters,
                columns: self.config.columns,
            },
        }
    }

    /// The whole box of the output of a window, in scene coordinates.
    pub fn output_box_of(&self, id: &str) -> Option<[f64; 4]> {
        self.output_of(id).map(|(_, area)| area)
    }

    /// The name of the output of a window, and its whole box in scene
    /// coordinates.
    pub fn output_of(&self, id: &str) -> Option<(String, [f64; 4])> {
        let name = &self.window(id)?.output;
        let output = self.outputs.iter().find(|o| &o.name == name)?;
        Some((name.clone(), output.full.map(f64::from)))
    }

    /// The name of the output of tiling under a point in scene coordinates,
    /// and its whole box.
    pub fn screen_at(&self, point: [f64; 2]) -> Option<(String, [f64; 4])> {
        let output = &self.outputs[self.output_at(point)?];
        Some((output.name.clone(), output.full.map(f64::from)))
    }

    /// The tags of an output, and whether each one shows.
    pub fn tags_of(&self, output: &str) -> Vec<(usize, bool)> {
        let shown = (self.outputs.iter())
            .find(|o| o.name == output)
            .map_or(0, |o| o.selected);
        (1..=self.config.tags)
            .map(|tag| (tag, shown & bit(tag) != 0))
            .collect()
    }

    /// The work area around a window that keeps the size of its client:
    /// none for one that tiles, fills the screen or is maximized.
    pub fn free_area(&self, id: &str) -> Option<[i32; 4]> {
        let window = self.window(id)?;
        let fills = window.fills();
        let output = self.outputs.iter().find(|o| o.name == window.output)?;
        (!fills && !self.tiles(window)).then_some(output.area)
    }

    /// The window that gets the focus when `gone` leaves: the one focused
    /// before it on the current output, as [`Wm::focused`] says once
    /// `gone` is gone.
    pub fn focused_without(&self, gone: &str) -> Option<&str> {
        let name = &self.outputs.get(self.current)?.name;
        (self.history.iter().rev())
            .filter(|id| *id != gone)
            .find(|id| {
                self.window(id)
                    .is_some_and(|w| &w.output == name && self.shows(w))
            })
            .map(String::as_str)
    }

    /// The output of tiling under a point in scene coordinates. The claim
    /// is one box around all outputs and may hold outputs of other window
    /// managers in between, so a drop tests the outputs themselves.
    pub fn output_at(&self, [px, py]: [f64; 2]) -> Option<usize> {
        self.outputs.iter().position(|o| {
            let [x, y, w, h] = o.full.map(f64::from);
            (x..x + w).contains(&px) && (y..y + h).contains(&py)
        })
    }

    /// The claim of the plugin (D55): the box around the work areas of
    /// its outputs. ponytail: one box, so the gaps between outputs of
    /// another shape count too, for new toplevels under the pointer; a
    /// drop uses [`Wm::output_at`].
    pub fn claim(&self) -> Option<[f64; 4]> {
        let areas = self.outputs.iter().map(|o| o.area);
        let [x0, y0] = [
            areas.clone().map(|a| a[0]).min()?,
            areas.clone().map(|a| a[1]).min()?,
        ];
        let x1 = areas.clone().map(|a| a[0] + a[2]).max()?;
        let y1 = areas.map(|a| a[1] + a[3]).max()?;
        Some([x0, y0, x1 - x0, y1 - y0].map(f64::from))
    }

    /// What a restart needs of the outputs, as meta of the group: the
    /// current output, and the shown tags and the tags of each output.
    pub fn group_meta(&self) -> BTreeMap<String, String> {
        let mut meta = BTreeMap::new();
        if let Some(output) = self.outputs.get(self.current) {
            meta.insert(CURRENT_KEY.into(), output.name.clone());
        }
        for o in &self.outputs {
            let tags: Vec<KeptTag> = o
                .tags
                .iter()
                .map(|t| {
                    (
                        t.layout,
                        t.params.master_width,
                        t.params.masters,
                        t.params.columns,
                    )
                })
                .collect();
            meta.insert(
                format!("{TAGS_KEY}{}", o.name),
                json(&(o.selected, o.previous, tags)),
            );
        }
        meta
    }

    /// What a restart needs of each window, as the meta value of
    /// [`WINDOW_KEY`] by window id.
    pub fn window_meta(&self) -> Vec<(String, String)> {
        let rank = |list: &[String], id: &str| list.iter().position(|h| h == id);
        self.windows
            .iter()
            .enumerate()
            .map(|(i, w)| {
                let kept = (w, i, rank(&self.history, &w.id), rank(&self.raised, &w.id));
                (w.id.clone(), json(&kept))
            })
            .collect()
    }

    /// Rebuilds the model after a restart from the meta of the group and
    /// of the windows by id, once the outputs are known. Meta that does not
    /// parse is skipped; the configuration may have other tags now.
    pub fn restore(&mut self, group: &BTreeMap<String, String>, windows: &[(String, String)]) {
        for output in &mut self.outputs {
            output.recall(group);
        }
        self.recall_gone(group);
        let mut kept: Vec<KeptWindow> = windows
            .iter()
            .filter_map(|(id, text)| {
                let mut window: KeptWindow = serde_json::from_str(text).ok()?;
                window.0.id.clone_from(id);
                Some(window)
            })
            .collect();
        kept.sort_by_key(|k| k.1);
        let by_rank = |rank: fn(&KeptWindow) -> Option<usize>| {
            let mut ranked: Vec<(usize, String)> = kept
                .iter()
                .filter_map(|k| Some((rank(k)?, k.0.id.clone())))
                .collect();
            ranked.sort();
            ranked.into_iter().map(|(_, id)| id).collect()
        };
        self.history = by_rank(|k| k.2);
        self.raised = by_rank(|k| k.3);
        self.windows = kept.into_iter().map(|k| k.0).collect();
        self.current = group
            .get(CURRENT_KEY)
            .and_then(|name| self.outputs.iter().position(|o| &o.name == name))
            .unwrap_or(0);
        self.reconfigure(self.config.clone());
        self.lodge_in(0);
        let names: Vec<String> = self.outputs.iter().map(|o| o.name.clone()).collect();
        for name in names {
            self.bring_back(&name);
        }
    }

    fn window(&self, id: &str) -> Option<&Window> {
        self.windows.iter().find(|w| w.id == id)
    }

    fn window_mut(&mut self, id: &str) -> Option<&mut Window> {
        self.windows.iter_mut().find(|w| w.id == id)
    }
}

#[allow(clippy::expect_used, reason = "the model has string keys only")]
fn json(value: &impl Serialize) -> String {
    serde_json::to_string(value).expect("the model always serializes")
}

/// The stacking rank of a tiled window: `front` is the last raised one, or
/// the one that a stacking layout shows.
fn tiled_rank(window: &Window, front: bool) -> u8 {
    if window.on_top {
        ON_TOP
    } else if front {
        TILED_TOP
    } else {
        TILED
    }
}

/// The placement of a window that does not tile: the whole output for a
/// fullscreen one, else inside the work area; a window as large as the room of the tiles or
/// larger is asked to fit there, and one that does not obey is at the top
/// left of that room.
fn float(
    window: &Window,
    output: &Output,
    activated: bool,
    (gap, radius, border): (i32, u16, u16),
) -> Placement {
    if window.fullscreen {
        let [x, y, w, h] = output.full;
        let states = States {
            fullscreen: true,
            activated,
            ..States::default()
        };
        return placement(window, [x, y], Some([w, h]), states);
    }
    let (radius, border) = if window.maximized == (true, true) {
        (0, 0)
    } else {
        (radius, border)
    };
    let [ax, ay, aw, ah] = output.area;
    let [sw, sh] = window.free.or(window.size).unwrap_or([aw / 2, ah / 2]);
    let (mx, my) = window.maximized;
    let (rw, rh) = (aw - 2 * gap, ah - 2 * gap);
    let asks = mx || my || sw >= rw || sh >= rh || window.free.is_some();
    let (w, h) = (
        if mx { aw } else { sw.min(rw) },
        if my { ah } else { sh.min(rh) },
    );
    let at = match window.at {
        Some([x, y]) if !(mx || my) => [
            (ax + x).min(ax + aw - w).max(ax),
            (ay + y).min(ay + ah - h).max(ay),
        ],
        _ => [ax + (aw - w) / 2, ay + (ah - h) / 2],
    };
    let states = States {
        maximized: mx && my,
        activated,
        ..States::default()
    };
    let mut placed = placement(window, at, asks.then_some([w, h]), states);
    placed.radius = radius;
    placed.border = border;
    placed
}

/// Adds or removes a tag of a window, but keeps its last tag.
fn toggle_tag(window: &mut Window, n: usize) {
    if window.tags != bit(n) {
        window.tags ^= bit(n);
    }
}

fn toggle_maximized(window: &mut Window) {
    let both = window.maximized != (true, true);
    window.maximized = (both, both);
}

/// The master share of a tag plus a change, within its range.
fn share(tag: &Tag, delta: f64) -> f64 {
    (tag.params.master_width + delta).clamp(*SHARE.start(), *SHARE.end())
}

/// A count plus a change, at least `least`.
fn add(count: usize, delta: isize, least: usize) -> usize {
    count.saturating_add_signed(delta).max(least)
}

/// The layout `step` places after a layout in a list.
fn cycle(layouts: &[Layout], layout: Layout, step: isize) -> Layout {
    let index = layouts.iter().position(|l| *l == layout).unwrap_or(0);
    layouts[wrap(index, step, layouts.len())]
}

fn placement(window: &Window, at: [i32; 2], size: Option<[i32; 2]>, states: States) -> Placement {
    Placement {
        id: window.id.clone(),
        at: Some(at),
        size,
        states,
        radius: 0,
        frame: size.or(window.size).unwrap_or([1, 1]),
        border: 0,
        mark: if window.urgent {
            Mark::Urgent
        } else if states.activated {
            Mark::Focus
        } else {
            Mark::Line
        },
    }
}

/// Whether a window with this size has a picture.
fn shown([w, h]: [i32; 2]) -> bool {
    w > 0 && h > 0
}

/// The bit of a tag by its number, from 1.
fn bit(n: usize) -> u16 {
    1 << (n - 1)
}

/// The index of the first tag of a set, or 0 for no tag.
fn first_tag(tags: u16) -> usize {
    if tags == 0 {
        0
    } else {
        tags.trailing_zeros() as usize
    }
}

fn nonzero(tags: u16) -> u16 {
    if tags == 0 { 1 } else { tags }
}

/// An index `step` places further, wrapping around.
fn wrap(index: usize, step: isize, len: usize) -> usize {
    let step_len = step.unsigned_abs() % len;
    if step < 0 {
        (index + len - step_len) % len
    } else {
        (index + step_len) % len
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::DEFAULT;

    #[test]
    fn wrap_goes_around_both_ways() {
        assert_eq!(wrap(2, 1, 3), 0);
        assert_eq!(wrap(0, -1, 3), 2);
        assert_eq!(wrap(1, -4, 3), 0);
        assert_eq!(wrap(1, 5, 3), 0);
    }

    pub(super) fn wm(windows: &[&str]) -> Wm {
        let mut wm = Wm::new(chora_kit::settings::parse::<Config>(DEFAULT).unwrap());
        wm.config.look = crate::config::Look {
            gap_outer: Some(0),
            gap_inner: Some(0),
            radius: 0,
            border: 0,
            ..crate::config::Look::default()
        };
        wm.set_output("A", [0, 0, 100, 60], [0, 0, 100, 80]);
        for id in windows {
            wm.add_window(id);
        }
        wm
    }

    #[test]
    fn a_panel_is_reserved_on_one_output_only() {
        let mut wm = wm(&[]);
        wm.set_output("B", [100, 0, 100, 60], [100, 0, 100, 80]);
        let rect = Some([60, 0, 40, 60]);
        assert!(wm.set_panel("A", rect));
        assert!(!wm.set_panel("A", rect), "unchanged");
        assert!(wm.set_panel("B", rect), "moves to B and leaves A");
        assert!(!wm.set_panel("B", rect));
        assert!(wm.set_panel("B", None));
        assert!(!wm.set_panel("A", None), "A was cleared by the move");
    }

    fn shown(wm: &Wm) -> Vec<(String, Option<[i32; 2]>)> {
        wm.arrange().into_iter().map(|p| (p.id, p.at)).collect()
    }

    /// The gaps of the design are measured between the outer edges of the
    /// borders: 12 px to the edge of the work area, 10 px between two tiles.
    #[test]
    fn the_gaps_count_from_the_outside_of_the_border() {
        let mut wm = wm(&["a", "b"]);
        wm.config.look = crate::config::Look::default();
        wm.set_output("A", [0, 40, 1280, 760], [0, 0, 1280, 800]);
        let placed = wm.arrange();
        let frame = |id: &str| {
            let found = placed.iter().find(|p| p.id == id).unwrap();
            let [left, top] = found.at.unwrap();
            let [width, height] = found.size.unwrap();
            let ring = i32::from(found.border);
            [
                left - ring,
                top - ring,
                left + width + ring,
                top + height + ring,
            ]
        };
        let (left, right) = (frame("b"), frame("a"));
        assert_eq!(
            (left[0], left[1], left[3]),
            (12, 52, 788),
            "left, top, bottom"
        );
        assert_eq!(right[2], 1268, "right edge");
        assert_eq!(right[0] - left[2], 12, "between the tiles");
    }

    #[test]
    fn a_gap_that_set_layout_set_outlives_a_new_configuration() {
        let mut wm = wm(&["a"]);
        wm.set_gap(7);
        assert_eq!(wm.config.gaps(), (7, 14));
        wm.reconfigure(chora_kit::settings::parse::<Config>(DEFAULT).unwrap());
        assert_eq!(wm.config.gaps(), (7, 14));
    }

    #[test]
    fn an_odd_inner_gap_is_exact_too() {
        for inner in [0u16, 1, 5, 11] {
            let mut wm = wm(&["a", "b"]);
            wm.config.look = crate::config::Look {
                gap_outer: Some(12),
                gap_inner: Some(inner),
                radius: 0,
                border: 2,
                ..crate::config::Look::default()
            };
            wm.set_output("A", [0, 0, 1280, 800], [0, 0, 1280, 800]);
            let placed = wm.arrange();
            let frame = |id: &str| {
                let found = placed.iter().find(|p| p.id == id).unwrap();
                let [left, top] = found.at.unwrap();
                let [width, height] = found.size.unwrap();
                [left - 2, top - 2, left + width + 2, top + height + 2]
            };
            let (left, right) = (frame("b"), frame("a"));
            assert_eq!([left[0], left[1], left[3]], [12, 12, 788], "{inner}");
            assert_eq!(right[2], 1268, "{inner}");
            assert_eq!(right[0] - left[2], i32::from(inner), "{inner}");
        }
    }

    /// The focused master lies on top.
    #[test]
    fn a_new_window_becomes_the_focused_master() {
        let wm = wm(&["a", "b"]);
        assert_eq!(wm.shown_windows(), ["b", "a"]);
        assert_eq!(wm.focused(), Some("b"));
        let master = wm.arrange().pop().unwrap();
        assert_eq!((master.id.as_str(), master.at), ("b", Some([0, 0])));
        assert_eq!(master.size, Some([50, 60]));
        assert!(master.states.tiled && master.states.activated);
    }

    /// The last shown tag stays shown.
    /// From tags 1 and 2, the next tag is 2, then 3.
    #[test]
    fn tags_hide_and_show_windows() {
        let mut wm = wm(&["a"]);
        wm.act(&Own::MoveToTag(2));
        assert_eq!(shown(&wm), [("a".into(), None)]);
        assert_eq!(wm.focused(), None);
        wm.act(&Own::ToggleTagView(2));
        assert_eq!(wm.focused(), Some("a"));
        wm.act(&Own::ToggleTagView(1));
        wm.act(&Own::ToggleTagView(2));
        assert_eq!(wm.shown_windows(), ["a"]);
        wm.act(&Own::ToggleTagView(1));
        wm.act(&Own::ViewTag(3));
        wm.act(&Own::ViewBack);
        assert_eq!(wm.shown_windows(), ["a"]);
        wm.act(&Own::ViewNext);
        assert_eq!(wm.shown_windows(), ["a"]);
        wm.act(&Own::ViewNext);
        assert_eq!(wm.shown_windows(), Vec::<String>::new());
    }

    /// As in awesome, the focused window swaps with the master.
    #[test]
    fn focus_moves_back_and_swaps() {
        let mut wm = wm(&["a", "b", "c"]);
        wm.act(&Own::FocusNext);
        assert_eq!(wm.focused(), Some("b"));
        wm.act(&Own::FocusBack);
        wm.switched();
        assert_eq!(wm.focused(), Some("c"));
        wm.act(&Own::SwapNext);
        assert_eq!(wm.shown_windows(), ["b", "c", "a"]);
        wm.act(&Own::FocusNext);
        wm.act(&Own::MoveToMaster);
        assert_eq!(wm.shown_windows(), ["a", "c", "b"]);
    }

    /// Alt+Tab goes by the last use, as in the other looks: between the
    /// last two windows, and with Alt held further back. A window that the
    /// person takes otherwise ends the walk.
    #[test]
    fn alt_tab_goes_through_the_windows_by_last_use() {
        let mut wm = wm(&["a", "b", "c"]);
        for id in ["c", "a", "b"] {
            wm.focus(id);
        }
        for wanted in ["a", "b"] {
            wm.act(&Own::FocusBack);
            wm.switched();
            assert_eq!(wm.focused(), Some(wanted));
        }
        for wanted in ["a", "c", "b"] {
            wm.act(&Own::FocusBack);
            assert_eq!(wm.focused(), Some(wanted));
        }
        wm.act(&Own::FocusForward);
        wm.switched();
        assert_eq!(wm.history, ["a", "b", "c"]);
        wm.act(&Own::FocusBack);
        wm.focus("a");
        assert_eq!(wm.walk.chosen(), None);
        assert_eq!(wm.history, ["c", "b", "a"]);
    }

    #[test]
    fn view_tag_shows_only_that_tag_on_the_current_output() {
        let mut wm = wm(&["a"]);
        wm.act(&Own::MoveToTag(2));
        assert_eq!(wm.shown_windows(), Vec::<String>::new());
        wm.view_tag(2);
        assert_eq!(wm.shown_windows(), ["a"]);
        wm.view_tag(3);
        assert_eq!(wm.shown_windows(), Vec::<String>::new());
    }

    #[test]
    fn move_to_tag_puts_a_window_on_one_tag_only() {
        let mut wm = wm(&["a", "b"]);
        assert!(wm.move_to_tag("a", 2));
        assert!(!wm.move_to_tag("x", 2));
        assert_eq!(wm.shown_windows(), ["b"], "a leaves the shown tag");
        wm.view_tag(2);
        assert_eq!(wm.shown_windows(), ["a"]);
    }

    /// b shows nowhere, so it gets the urgent mark.
    #[test]
    fn tags_tell_shown_focused_occupied_and_urgent() {
        let mut wm = wm(&["a", "b"]);
        wm.set_output("B", [100, 0, 100, 60], [100, 0, 100, 80]);
        assert!(wm.move_to_tag("a", 2));
        wm.act(&Own::Minimize);
        wm.focus("b");
        let tags = wm.tags();
        let marks = |o: &OutputTags| -> Vec<_> {
            o.tags
                .iter()
                .map(|t| (t.tag, t.shown, t.focused, t.occupied, t.urgent))
                .collect()
        };
        assert_eq!(tags.len(), 2);
        assert_eq!((tags[0].name.as_str(), tags[0].focused), ("A", true));
        assert_eq!(
            &marks(&tags[0])[..3],
            [
                (1, true, true, true, true),
                (2, false, false, true, false),
                (3, false, false, false, false),
            ]
        );
        assert_eq!(marks(&tags[0]).len(), wm.config.tags);
        assert_eq!((tags[1].name.as_str(), tags[1].focused), ("B", false));
        assert_eq!(marks(&tags[1])[0], (1, true, false, false, false));
    }

    #[test]
    fn focus_focuses_and_raises_a_window() {
        let mut wm = wm(&["a", "f"]);
        wm.act(&Own::ToggleMaximized);
        wm.focus("a");
        assert_eq!(wm.focused(), Some("a"));
        assert_eq!(wm.arrange().pop().unwrap().id, "a", "focus raises");
    }

    #[test]
    fn focusing_a_window_that_shows_nowhere_marks_it_urgent() {
        let mut wm = wm(&["a", "b"]);
        wm.act(&Own::Minimize);
        assert_eq!(wm.focused(), Some("a"));
        wm.focus("b");
        assert_eq!(wm.focused(), Some("a"), "a hidden window gains no focus");
        assert_eq!(wm.arrange().last().unwrap().id, "a", "and no raise");
        assert!(wm.windows.iter().any(|w| w.id == "b" && w.urgent));
    }

    #[test]
    fn focus_next_and_prev_step_through_the_shown_windows() {
        let mut wm = wm(&["a", "b", "c"]);
        wm.focus_next();
        assert_eq!(wm.focused(), Some("b"));
        wm.focus_prev();
        assert_eq!(wm.focused(), Some("c"));
        wm.focus_prev();
        assert_eq!(wm.focused(), Some("a"), "stepping wraps around");
    }

    #[test]
    fn swap_windows_exchanges_the_places_of_two_shown_windows_ti_60() {
        let mut wm = wm(&["a", "b", "c"]);
        let before = wm.shown_windows();
        assert!(wm.swap_windows("a", "c"));
        let swapped = wm.shown_windows();
        let at = |list: &[String], id: &str| list.iter().position(|w| w == id);
        assert_eq!(at(&swapped, "a"), at(&before, "c"));
        assert_eq!(at(&swapped, "c"), at(&before, "a"));
        assert!(wm.swap_windows("a", "c"));
        assert_eq!(wm.shown_windows(), before);
        assert!(!wm.swap_windows("a", "nope"));
    }

    #[test]
    fn a_vanished_window_takes_no_slot_until_it_shows_again() {
        let mut wm = wm(&["a", "b"]);
        assert!(wm.vanish("a", true));
        assert!(!wm.vanish("a", true), "no change the second time");
        let placed: Vec<_> = wm
            .arrange()
            .into_iter()
            .filter(|p| p.at.is_some())
            .collect();
        assert_eq!(placed.len(), 1, "only b has a slot");
        assert_eq!(placed[0].id, "b");
        assert!(wm.vanish("a", false));
        assert_eq!(wm.arrange().iter().filter(|p| p.at.is_some()).count(), 2);
    }

    #[test]
    fn swap_master_swaps_a_window_with_the_master_of_its_output() {
        let mut wm = wm(&["a", "b", "c"]);
        assert!(!wm.swap_master("x"));
        assert!(wm.swap_master("b"));
        assert_eq!(wm.shown_windows(), ["b", "c", "a"]);
        wm.act(&Own::MoveToTag(2));
        assert!(!wm.swap_master("c"), "c shows nowhere");
    }

    #[test]
    fn states_take_a_window_out_of_the_tiles() {
        let mut wm = wm(&["a", "b"]);
        let tile = wm.arrange()[0].size;
        wm.act(&Own::ToggleFullscreen);
        let top = wm.arrange().pop().unwrap();
        assert_eq!(
            (top.id.as_str(), top.at, top.size),
            ("b", Some([0, 0]), Some([100, 80]))
        );
        assert!(top.states.fullscreen);
        assert_eq!(wm.arrange()[0].size, tile, "a stays still under b");
        wm.act(&Own::FocusNext);
        let front = wm.arrange().pop().unwrap();
        assert_eq!(front.size, Some([100, 60]), "in front of b, a tiles alone");
        wm.act(&Own::FocusNext);
        wm.act(&Own::ToggleFullscreen);
        wm.act(&Own::Minimize);
        assert_eq!(wm.focused(), Some("a"));
        wm.act(&Own::RestoreMinimized);
        assert_eq!(wm.focused(), Some("b"));
    }

    #[test]
    fn layouts_and_parameters_belong_to_the_tag() {
        let mut wm = wm(&["a", "b"]);
        wm.act(&Own::NextLayout);
        wm.act(&Own::IncMasterWidth(0.1));
        assert_eq!(wm.current().unwrap().0, Layout::TileLeft);
        wm.act(&Own::ViewTag(2));
        assert_eq!(wm.current().unwrap().0, Layout::Tile);
        wm.act(&Own::PreviousLayout);
        assert_eq!(wm.current().unwrap().0, Layout::Floating);
        wm.act(&Own::ViewTag(1));
        let (layout, params) = wm.current().unwrap();
        assert_eq!(layout, Layout::TileLeft);
        assert!((params.master_width - 0.6).abs() < 1e-9);
    }

    #[test]
    fn urgent_windows_and_other_outputs() {
        let mut wm = wm(&["a", "b"]);
        wm.act(&Own::MoveToTag(2));
        wm.focus("b");
        assert_eq!(wm.focused(), Some("a"));
        wm.act(&Own::FocusUrgent);
        assert_eq!(wm.focused(), Some("b"));
        wm.set_output("B", [100, 0, 100, 60], [100, 0, 100, 60]);
        wm.act(&Own::MoveToNextOutput);
        assert_eq!(wm.focused(), Some("b"));
        assert_eq!(wm.arrange().last().unwrap().at, Some([100, 0]));
        wm.remove_output("B");
        assert_eq!(wm.windows.iter().filter(|w| w.output == "A").count(), 2);
    }

    #[test]
    fn floating_windows_center_at_their_size() {
        let mut wm = wm(&["a"]);
        wm.act(&Own::ToggleFloating);
        assert!(wm.set_size("a", [40, 20]));
        let placed = wm.arrange().pop().unwrap();
        assert_eq!((placed.at, placed.size), (Some([30, 20]), None));
    }

    /// A dialog larger than the screen is asked to fit and stays asked
    /// once it does, else it would grow again; the one that does not obey
    /// shows its title and its left edge.
    #[test]
    fn a_floating_window_larger_than_the_screen_is_asked_to_fit() {
        let mut wm = wm(&["a"]);
        wm.act(&Own::ToggleFloating);
        let asked = |wm: &Wm| {
            let placed = wm.arrange().pop().unwrap();
            (placed.at.unwrap(), placed.size)
        };
        wm.set_size("a", [40, 300]);
        assert_eq!(asked(&wm), ([30, 0], Some([40, 60])));
        wm.set_size("a", [40, 60]);
        assert_eq!(asked(&wm), ([30, 0], Some([40, 60])));
        wm.set_size("a", [400, 300]);
        assert_eq!(asked(&wm), ([0, 0], Some([100, 60])));
        wm.set_gap(5);
        assert_eq!(asked(&wm), ([5, 5], Some([90, 50])), "as the tiles");
    }

    #[test]
    fn a_drag_places_only_a_window_that_does_not_tile() {
        let mut wm = wm(&["a"]);
        let pointer = [10.0, 10.0];
        assert!(!wm.place("a", [5, 6], pointer), "a tiles");
        wm.act(&Own::ToggleFloating);
        assert!(wm.place("a", [5, 6], pointer));
        assert!(!wm.place("a", [5, 6], pointer), "no change");
        assert_eq!(wm.arrange().pop().unwrap().at, Some([5, 6]));
    }

    /// A floating window stays in the work area of its output: after a
    /// drag past its edge, a move of the output, a drag onto another
    /// output that then goes, and a failed hand-over (2.4).
    /// 50 x 30, half the work area: dragged past the right edge.
    #[test]
    fn a_floating_window_never_ends_off_screen() {
        let mut wm = wm(&["a"]);
        wm.act(&Own::ToggleFloating);
        let at = |wm: &Wm| wm.arrange().pop().unwrap().at;
        wm.place("a", [500, 6], [99.0, 10.0]);
        assert_eq!(at(&wm), Some([50, 6]));
        wm.set_output("A", [1000, 0, 100, 60], [1000, 0, 100, 80]);
        assert_eq!(at(&wm), Some([1050, 6]), "it moves with its output");
        wm.set_output("B", [0, 0, 100, 60], [0, 0, 100, 80]);
        assert!(wm.place("a", [10, 20], [20.0, 20.0]));
        assert_eq!(wm.windows[0].output, "B");
        assert_eq!(at(&wm), Some([10, 20]));
        wm.remove_output("B");
        assert_eq!(at(&wm), Some([1025, 15]), "centered on A");
        wm.place("a", [1060, 6], [1070.0, 10.0]);
        wm.put_at("a", None);
        assert_eq!(at(&wm), Some([1025, 15]));
    }

    #[test]
    fn a_fullscreen_window_covers_others_only_with_the_focus() {
        let mut wm = wm(&["a", "b"]);
        wm.act(&Own::ToggleFullscreen);
        wm.act(&Own::FocusNext);
        assert_eq!(wm.focused(), Some("a"));
        assert_eq!(wm.arrange().pop().unwrap().id, "a");
    }

    #[test]
    fn windows_survive_a_change_of_all_outputs() {
        let mut wm = wm(&["a"]);
        wm.remove_output("A");
        wm.add_window("b");
        wm.set_output("B", [0, 0, 100, 60], [0, 0, 100, 60]);
        assert_eq!(wm.shown_windows(), ["b", "a"]);
    }

    #[test]
    fn the_current_output_stays_after_another_goes() {
        let mut wm = wm(&[]);
        wm.set_output("B", [100, 0, 100, 60], [100, 0, 100, 60]);
        wm.set_output("C", [200, 0, 100, 60], [200, 0, 100, 60]);
        wm.act(&Own::FocusNextOutput);
        wm.add_window("b");
        wm.remove_output("A");
        assert_eq!(wm.focused(), Some("b"));
    }

    #[test]
    fn the_shown_tag_again_keeps_the_history() {
        let mut wm = wm(&["a"]);
        wm.act(&Own::ViewTag(2));
        wm.act(&Own::ViewTag(1));
        wm.act(&Own::ViewTag(1));
        wm.act(&Own::ViewBack);
        assert_eq!(wm.shown_windows(), Vec::<String>::new());
        wm.act(&Own::ViewBack);
        wm.act(&Own::ToggleWindowTag(1));
        assert_eq!(wm.windows[0].tags, 1, "the last tag stays");
    }

    #[test]
    fn a_maximized_window_has_no_border_and_square_corners() {
        let mut wm = wm(&["a", "b"]);
        wm.act(&Own::ToggleMaximized);
        let top = wm.arrange().pop().unwrap();
        assert!(top.states.maximized);
        assert_eq!((top.border, top.radius), (0, 0));
    }

    #[test]
    fn the_minimized_windows_of_the_current_tags_count() {
        let mut wm = wm(&["a", "b"]);
        assert_eq!(wm.minimized(), 0);
        wm.act(&Own::Minimize);
        assert_eq!(wm.minimized(), 1);
        wm.view_tag(2);
        assert_eq!(wm.minimized(), 0, "tag 2 has none");
        wm.view_tag(1);
        wm.act(&Own::RestoreMinimized);
        assert_eq!(wm.minimized(), 0);
    }

    #[test]
    fn an_urgent_minimized_window_comes_back() {
        let mut wm = wm(&["a", "b"]);
        wm.act(&Own::Minimize);
        wm.request("b", SurfaceRequest::Activate);
        wm.act(&Own::FocusUrgent);
        assert_eq!(wm.focused(), Some("b"));
        assert_eq!(wm.shown_windows(), ["b", "a"]);
    }

    /// A window that shows asks on its own while the person types in
    /// another one: it gets the mark and no focus. The focused window
    /// needs no mark.
    #[test]
    fn a_window_that_asks_on_its_own_takes_no_focus() {
        let mut wm = wm(&["a", "b"]);
        wm.wants("a");
        assert_eq!(wm.focused(), Some("b"));
        let mark = |wm: &Wm, id: &str| wm.arrange().iter().find(|t| t.id == id).unwrap().mark;
        assert_eq!(mark(&wm, "a"), Mark::Urgent);
        wm.wants("b");
        assert_eq!(mark(&wm, "b"), Mark::Focus);
        wm.act(&Own::FocusUrgent);
        assert_eq!(wm.focused(), Some("a"));
        assert_eq!(mark(&wm, "a"), Mark::Focus);
    }

    #[test]
    fn a_window_that_asks_loses_its_mark_when_the_person_comes_to_its_tag() {
        let mut wm = wm(&["a"]);
        wm.act(&Own::ViewTag(2));
        wm.request("a", SurfaceRequest::Activate);
        wm.answer_urgent();
        assert!(wm.tags()[0].tags[0].urgent, "nobody saw it");
        wm.act(&Own::ViewTag(1));
        wm.answer_urgent();
        assert!(!wm.tags()[0].tags[0].urgent);
        assert_eq!(wm.arrange()[0].mark, Mark::Focus);
    }

    #[test]
    fn the_focused_window_covers_others_and_on_top_covers_all() {
        let mut wm = wm(&["a", "b"]);
        wm.act(&Own::ToggleMaximized);
        wm.act(&Own::FocusNext);
        assert_eq!(
            wm.arrange().pop().unwrap().id,
            "a",
            "tiled a covers maximized b"
        );
        wm.act(&Own::ToggleOnTop);
        wm.act(&Own::FocusNext);
        wm.act(&Own::ToggleFullscreen);
        assert_eq!(
            wm.arrange().pop().unwrap().id,
            "a",
            "on top covers fullscreen"
        );
    }

    #[test]
    fn one_output_keeps_the_tags_of_a_moved_window() {
        let mut wm = wm(&["a"]);
        wm.act(&Own::ToggleWindowTag(2));
        wm.act(&Own::MoveToNextOutput);
        assert_eq!(wm.windows[0].tags, 0b11);
    }

    #[test]
    fn a_floating_window_stays_above_the_tiles() {
        let mut wm = wm(&["a", "f", "g"]);
        wm.act(&Own::ToggleFloating);
        wm.pointer_focus("f", false, true, false);
        wm.act(&Own::ToggleFloating);
        assert_eq!(wm.arrange().pop().unwrap().id, "f", "it comes to the front");
        wm.pointer_focus("a", true, true, false);
        let ids: Vec<String> = wm.arrange().into_iter().map(|p| p.id).collect();
        assert_eq!(ids[0], "a", "a click on a tile hides none of them");
    }

    #[test]
    fn the_focus_that_follows_the_pointer_raises_nothing() {
        let mut wm = wm(&["a", "f"]);
        wm.act(&Own::ToggleMaximized);
        wm.pointer_focus("a", false, true, false);
        assert_eq!(wm.focused(), Some("a"));
        assert_eq!(wm.arrange().pop().unwrap().id, "f");
        wm.pointer_focus("a", true, true, false);
        assert_eq!(wm.arrange().pop().unwrap().id, "a", "a click raises");
    }

    #[test]
    fn the_magnifier_shows_its_window_behind_a_floating_one() {
        let mut wm = wm(&["a", "b", "c"]);
        wm.set_layout(Layout::Magnifier);
        wm.act(&Own::ToggleFloating);
        let ids: Vec<String> = wm.arrange().into_iter().map(|p| p.id).collect();
        assert_eq!(
            ids,
            ["a", "b", "c"],
            "b, the first tiled window, lies over a"
        );
    }

    #[test]
    fn max_shows_the_last_raised_tiled_window() {
        let mut wm = wm(&["a", "b", "c"]);
        wm.set_layout(Layout::Max);
        wm.act(&Own::FocusNext);
        assert_eq!(wm.focused(), Some("b"));
        wm.add_window("f");
        wm.act(&Own::ToggleFloating);
        let ids: Vec<String> = wm.arrange().into_iter().map(|p| p.id).collect();
        assert_eq!(ids, ["c", "a", "b", "f"], "b stays behind the floating f");
    }

    #[test]
    fn a_fullscreen_window_rises_with_a_click_only() {
        let mut wm = wm(&["a", "b", "o"]);
        wm.act(&Own::ToggleOnTop);
        wm.act(&Own::FocusNext);
        wm.act(&Own::ToggleFullscreen);
        wm.pointer_focus("o", false, true, false);
        let ids: Vec<String> = wm.arrange().into_iter().map(|p| p.id).collect();
        assert_eq!(ids, ["a", "b", "o"], "the fullscreen b stays over a");
        wm.pointer_focus("a", true, true, false);
        wm.pointer_focus("b", false, true, false);
        assert_eq!(wm.arrange()[1].id, "a", "the pointer does not raise b");
        wm.pointer_focus("b", true, true, false);
        assert_eq!(wm.arrange()[1].id, "b", "a click does");
    }

    #[test]
    fn a_restart_rebuilds_the_model_from_meta() {
        let mut old = wm(&["a", "b", "c"]);
        old.act(&Own::MoveToTag(2));
        old.act(&Own::ViewTag(2));
        old.act(&Own::NextLayout);
        old.act(&Own::ToggleFloating);
        old.act(&Own::ViewTag(1));
        let mut new = wm(&[]);
        new.restore(&old.group_meta(), &old.window_meta());
        assert_eq!(new.arrange(), old.arrange());
        assert_eq!(new.focused(), old.focused());
        new.act(&Own::ViewTag(2));
        old.act(&Own::ViewTag(2));
        assert_eq!(new.current(), old.current());
        assert_eq!(new.arrange(), old.arrange());
    }

    #[test]
    fn the_claim_holds_the_work_areas_of_all_outputs() {
        let mut wm = wm(&[]);
        assert_eq!(wm.claim(), Some([0.0, 0.0, 100.0, 60.0]));
        wm.set_output("B", [100, 10, 50, 40], [100, 0, 50, 50]);
        assert_eq!(wm.claim(), Some([0.0, 0.0, 150.0, 60.0]));
    }

    /// Tiling on outputs 1 and 3, another window manager on 2: a drop on
    /// 2 lies in the claim of tiling, but on no output of it (2.3).
    #[test]
    fn a_drop_between_the_outputs_of_tiling_is_on_none_of_them() {
        let mut wm = wm(&[]);
        wm.set_output("C", [200, 0, 100, 80], [200, 0, 100, 80]);
        assert_eq!(wm.output_at([150.0, 10.0]), None);
        assert_eq!(wm.output_at([50.0, 70.0]), Some(0), "the panel too");
        assert_eq!(wm.output_at([250.0, 10.0]), Some(1));
    }
}
