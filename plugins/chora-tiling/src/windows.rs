//! Adopting, laying out and forgetting the windows of tiling.

use std::collections::{BTreeMap, HashMap};

use crate::kept;
use crate::{
    NAME, Tiling, closer,
    commands::{
        border_of, changes, clip_of, configure, fit_of, frame_nodes, group_of, meta_change, styled,
        update,
    },
    dress::{self, Dress},
    theme,
    wm::{Placement, WINDOW_KEY},
};
use chora_kit::wm::Why;
use chora_scene::{Command, Event, NodeKind, PropsUpdate, ipc::ClientError};

/// How long a window may take to commit the size it was asked for before
/// the layout moves on without it.
const HOLD: std::time::Duration = std::time::Duration::from_millis(300);

/// A window that waits for its commit: where it was, with the size and the
/// states it was asked for, and the mark it has now, so that the accent
/// follows the focus at once while the box waits (dm-23).
fn held_view(sent: Placement, placement: &Placement) -> Placement {
    Placement {
        size: placement.size,
        states: placement.states,
        mark: placement.mark,
        ..sent
    }
}

impl Tiling {
    /// Takes a surface without an owner. A surface that another client took
    /// first, or whose app id `--ignore` names, stays out of the layout.
    ///
    /// The size of a window that comes with one, as from another window
    /// manager: it floats at that size, centered, and a drag hits it.
    ///
    /// A new window of tiling takes the focus.
    ///
    /// The book proposed it; true when the core took the attach, so that
    /// the window is tiling's.
    pub(super) fn adopt(&mut self, surface: &str) -> Result<bool, ClientError> {
        if self.without_outputs() {
            return self.pass_on_reserved(surface).map(|()| false);
        }
        let nodes = self.query(&format!("id:{surface}"))?;
        let ignored = nodes.iter().any(|node| {
            node["surface"]["app_id"]
                .as_str()
                .is_some_and(|app| self.ignore.iter().any(|i| i == app))
        });
        let size = nodes
            .first()
            .and_then(|n| serde_json::from_value(n["surface"]["size"].clone()).ok());
        if ignored {
            return self.pass_on_reserved(surface).map(|()| false);
        }
        let mut commands = Vec::new();
        if self.leaving.remove(surface).is_some() {
            commands.push(Command::Remove {
                id: group_of(surface),
                to: None,
            });
        }
        if !self.groups.contains(surface) {
            commands.extend(frame_nodes(
                surface,
                self.border.as_deref(),
                self.shadow.as_deref(),
            ));
        }
        commands.push(Command::Attach {
            surface: surface.into(),
            parent: fit_of(surface),
        });
        match self.call_apply(commands) {
            Ok(()) => {
                self.groups.insert(surface.into());
                self.wm.add_window(surface);
                if let Some(size) = size {
                    self.wm.set_size(surface, size);
                }
                self.focus.take();
                self.style(surface).map(|()| true)
            }
            Err(ClientError::Rpc(err)) => {
                crate::log::log_warn!("chora-tiling: {surface}: {err}");
                Ok(false)
            }
            Err(err) => Err(err),
        }
    }

    /// Gives a new window the style of the settings. A shader that fails
    /// only logs, and the window stays.
    pub(super) fn style(&mut self, surface: &str) -> Result<(), ClientError> {
        self.apply(vec![styled(&self.wm.config.style, surface)])
    }

    /// The stacking order of the placements, bottom first: the window that
    /// a person drags goes on top.
    fn stacked(&self, placements: &[Placement]) -> Vec<String> {
        let mut order: Vec<String> = placements.iter().map(|p| p.id.clone()).collect();
        if let Some((held, _)) = &self.dragged {
            order.sort_by_key(|id| id == held);
        }
        order
    }

    /// Sends what changed since the last transaction: sizes and states,
    /// positions, visibility, the stacking order and the focus.
    ///
    /// No outputs: no claim, so `null`.
    ///
    /// A grab of a pointer binding that another window manager holds
    /// succeeds only with a claim, for example with `--output` for an
    /// output that came later (D55).
    pub(super) fn relayout(&mut self) -> Result<(), ClientError> {
        self.relayout_at(chora_kit::clock::now())
    }

    pub(super) fn relayout_at(&mut self, now: std::time::Instant) -> Result<(), ClientError> {
        self.place_windows(now)?;
        self.place_seams()
    }

    fn place_windows(&mut self, now: std::time::Instant) -> Result<(), ClientError> {
        let placements = self.wm.arrange();
        let mut commands = self.cover(&placements, now);
        let settling = self.snapshots.settling(now);
        let held = self.holding(&placements, now, &settling);
        commands.extend(self.uncover(&placements, &held, &settling, now));
        commands.extend(self.window_changes(&placements, &held, &settling));
        let order = self.stacked(&placements);
        if order != self.order {
            commands.extend(order.iter().enumerate().map(|(index, id)| Command::Move {
                id: group_of(id),
                parent: None,
                index: Some(index + self.seams.len()),
            }));
        }
        let focus = self.wm.focused().map(String::from);
        if self.focus.sends(focus.as_deref()) {
            commands.push(self.focus.to(focus));
        }
        let saved = self.meta();
        for (id, meta) in &saved {
            commands.extend(meta_change(self.saved.get(id), id, meta));
        }
        let claim = self.wm.claim();
        if claim != self.claimed {
            commands.push(Command::Update {
                id: NAME.into(),
                props: PropsUpdate {
                    claim: Some(claim),
                    ..PropsUpdate::default()
                },
            });
        }
        commands.append(&mut self.meshes);
        commands.extend(self.leave(now));
        commands.extend(self.snapshots.rest(now));
        if commands.is_empty() {
            return Ok(());
        }
        let gained = self.claimed.is_none() && claim.is_some();
        self.saved = saved;
        self.claimed = claim;
        self.sent = self.sent_after(placements, &held, &settling);
        self.last_tag = self.wm.current_tag_index();
        self.order = order;
        self.apply(commands)?;
        if gained && self.claimed.is_some() {
            self.rt.start_grabs();
            self.grab_all()?;
            self.rt.end_grabs()?;
        }
        Ok(())
    }

    /// The snapshots of the tiles that are about to be asked for a new size: a tile that shows, has not committed what it is asked
    /// for and is not held already (dj2-4). The old picture covers the surface before the client is asked.
    fn cover(&mut self, placements: &[Placement], now: std::time::Instant) -> Vec<Command> {
        if !self.wm.config.animates() || self.still {
            return Vec::new();
        }
        let mut commands = Vec::new();
        for p in placements {
            let Some(sent) = self.sent.get(&p.id).filter(|s| s.at.is_some()) else {
                continue;
            };
            let resized = p.at.is_some()
                && p.size.is_some()
                && sent.size != p.size
                && self.wm.committed(&p.id).is_some_and(|c| Some(c) != p.size);
            if resized && !self.snapshots.has(&p.id) && !self.held.contains_key(&p.id) {
                commands.extend(self.snapshots.take(&p.id, sent.frame, now));
            }
        }
        commands
    }

    /// Notes the windows whose client is asked now, and fades the snapshot of a tile that is released out over its new picture.
    fn uncover(
        &mut self,
        placements: &[Placement],
        held: &[String],
        settling: &[String],
        now: std::time::Instant,
    ) -> Vec<Command> {
        let mut commands = Vec::new();
        for p in placements {
            if !self.snapshots.has(&p.id) || settling.contains(&p.id) {
                continue;
            }
            if held.contains(&p.id) {
                self.snapshots.asked(&p.id);
            } else {
                commands.extend(self.snapshots.release(p, now));
            }
        }
        commands
    }

    /// The commands for the groups of windows that left: with animations a group fades out while the tiles take its place
    /// (`dress::MOVE`) and goes after it (dj1-4), else it goes at once. The surface is gone and the glow and the shadow would fill the frame with grey, so they go
    /// at once with the clip, and the ring of the border fades.
    fn leave(&mut self, now: std::time::Instant) -> Vec<Command> {
        let fade = self.wm.config.animates() && !self.still;
        let mut commands = Vec::new();
        for id in self.stale.drain(..) {
            if fade {
                commands.extend(
                    [
                        crate::dress::shadow_of(&id),
                        crate::dress::glow_of(&id),
                        clip_of(&id),
                    ]
                    .map(|node| Command::Update {
                        id: node,
                        props: PropsUpdate {
                            visible: Some(false),
                            ..PropsUpdate::default()
                        },
                    }),
                );
                commands.push(Command::Animate {
                    id: group_of(&id),
                    props: PropsUpdate {
                        opacity: Some(0.0),
                        ..PropsUpdate::default()
                    },
                    duration: dress::MOVE,
                    easing: chora_scene::Easing::EaseIn,
                });
                self.leaving.insert(
                    id,
                    now + std::time::Duration::from_secs_f64(dress::MOVE / 1000.0),
                );
            } else {
                commands.push(Command::Remove {
                    id: group_of(&id),
                    to: None,
                });
            }
        }
        let gone: Vec<String> = self
            .leaving
            .iter()
            .filter(|(_, until)| **until <= now)
            .map(|(id, _)| id.clone())
            .collect();
        for id in gone {
            self.leaving.remove(&id);
            commands.push(Command::Remove {
                id: group_of(&id),
                to: None,
            });
        }
        commands
    }

    /// Lets go of the windows that waited for a commit past their time, and of the groups that faded out.
    pub(super) fn release(&mut self, now: std::time::Instant) -> Result<(), ClientError> {
        if self
            .held
            .values()
            .chain(self.leaving.values())
            .any(|until| *until <= now)
            || self.snapshots.due(now)
        {
            self.relayout_at(now)
        } else {
            Ok(())
        }
    }

    /// What the transaction set: the placements, but a window in `held` is
    /// where it was, with the size and the states it was asked for; a
    /// window that is new and held is not set yet.
    fn sent_after(
        &mut self,
        placements: Vec<Placement>,
        held: &[String],
        settling: &[String],
    ) -> HashMap<String, Placement> {
        let mut before = std::mem::take(&mut self.sent);
        let mut sent = HashMap::new();
        for p in placements {
            if settling.contains(&p.id) {
                if let Some(s) = before.remove(&p.id) {
                    sent.insert(p.id.clone(), s);
                }
            } else if !held.contains(&p.id) {
                sent.insert(p.id.clone(), p);
            } else if let Some(s) = before.remove(&p.id) {
                sent.insert(p.id.clone(), held_view(s, &p));
            }
        }
        sent
    }

    /// The windows that are asked for a new size and show it only when they
    /// have committed it (dm-23): the clients redraw in real time, the scene
    /// does not wait for them, so a box that moved to the new size would show
    /// the old buffer in it, or none. A window that does not commit within
    /// `HOLD` is let go. A window that tiles in, and has committed, waits as
    /// long as another one is held, so that it does not cover a tile that
    /// still makes room for it (dj1-5).
    fn holding(
        &mut self,
        placements: &[Placement],
        now: std::time::Instant,
        settling: &[String],
    ) -> Vec<String> {
        let waiting: Vec<&Placement> = placements
            .iter()
            .filter(|p| {
                let sent = self.sent.get(&p.id);
                if settling.contains(&p.id) {
                    return false;
                }
                let committed = self.wm.committed(&p.id);
                p.at.is_some()
                    && p.size.is_some()
                    && committed.is_some_and(|c| Some(c) != p.size)
                    && sent.is_none_or(|s| s.size != p.size || self.held.contains_key(&p.id))
            })
            .collect();
        let until = now + HOLD;
        let mut held = HashMap::new();
        for p in waiting {
            let at = *self.held.get(&p.id).unwrap_or(&until);
            if at > now {
                held.insert(p.id.clone(), at);
            }
        }
        let settled = (!settling.is_empty()).then(|| now + HOLD);
        if let Some(latest) = held.values().copied().chain(settled).max() {
            let ready = placements
                .iter()
                .filter(|p| p.at.is_some() && !self.sent.contains_key(&p.id));
            for p in ready {
                held.entry(p.id.clone()).or_insert(latest);
            }
        }
        let ids = held.keys().cloned().collect();
        self.held = held;
        ids
    }

    /// The commands that bring the windows from what was sent to their
    /// placements; a window in `held` is only asked for its size.
    pub(super) fn window_changes(
        &self,
        placements: &[Placement],
        held: &[String],
        settling: &[String],
    ) -> Vec<Command> {
        let c = &self.colors;
        let colors = [&c.accent, &c.accent_2, &c.line, &c.urgent].map(|h| theme::channels(h));
        let before = self
            .recolor_from
            .as_ref()
            .map(|c| [&c.accent, &c.accent_2, &c.line, &c.urgent].map(|h| theme::channels(h)));
        let look = &self.wm.config.look;
        let button = self.close_look();
        let width = self.wm.current_output().map_or(0.0, |(_, size)| size[0]);
        let tag = self.wm.current_tag_index();
        let dress = Dress {
            colors: self.border.is_some().then_some(&colors),
            fade_from: before.as_ref().filter(|_| self.wm.config.animates()),
            button: Some(&button),
            shadows: look.shadows,
            animate: self.wm.config.animates() && !self.still,
            slide: match tag.cmp(&self.last_tag) {
                std::cmp::Ordering::Greater => width,
                std::cmp::Ordering::Less => -width,
                std::cmp::Ordering::Equal => 0.0,
            },
        };
        placements
            .iter()
            .flat_map(|p| {
                if settling.contains(&p.id) {
                    Vec::new()
                } else if held.contains(&p.id) {
                    match self.sent.get(&p.id) {
                        Some(s) if s.at.is_some() => {
                            changes(Some(s), &held_view(s.clone(), p), &dress)
                        }
                        Some(s) if (s.size, s.states) == (p.size, p.states) => Vec::new(),
                        _ => vec![configure(&p.id, p.size, p.states)],
                    }
                } else {
                    changes(self.sent.get(&p.id), p, &dress)
                }
            })
            .collect()
    }

    /// The colours of the close button in the palette of the theme.
    pub(super) fn close_look(&self) -> closer::Look {
        let c = &self.colors;
        let [fill, line, cross, hot] =
            [&c.surface, &c.line, &c.muted, &c.urgent].map(|h| theme::channels(h));
        closer::Look {
            fill,
            line,
            cross,
            hot,
        }
    }

    /// The events of the close button: a click of the left button closes
    /// the window, and the pointer over it turns its cross to the urgent
    /// colour. `None` for any other event.
    ///
    /// injected: hears drops an injected press unless tiling accepts them
    pub(super) fn button_event(&mut self, event: &Event) -> Option<Result<(), ClientError>> {
        if let Some(done) = self.grip_event(event) {
            return Some(done);
        }
        let (node, over) = match event {
            Event::PointerPressed {
                node, button: 272, .. // injected: hears drops an injected press unless tiling accepts them
            } => (node, None),
            Event::PointerEntered { node, .. } => (node, Some(true)), // injected: hears drops an injected entry unless tiling accepts them
            Event::PointerLeft { node } => (node, Some(false)),
            _ => return None,
        };
        let surface = closer::window_of(node).filter(|id| self.wm.has(id))?;
        let commands = match over {
            None => vec![Command::Close {
                surface: surface.into(),
            }],
            Some(over) => closer::hover(surface, &self.close_look(), over),
        };
        Some(self.apply(commands))
    }

    /// The events of the grip beside the close button: a press of the left
    /// button on it holds the window, and where the button goes up over
    /// another tile the two swap places (ti-60). A window that does not tile
    /// follows the pointer instead, as with the binding of `drag`. `None`
    /// for any other event.
    ///
    /// injected: hears drops an injected press unless tiling accepts them
    fn grip_event(&mut self, event: &Event) -> Option<Result<(), ClientError>> {
        match event {
            Event::PointerPressed {
                node,
                button: 272,
                position,
                .. // injected: hears drops an injected press unless tiling accepts them
            } => {
                let surface = closer::grip_window_of(node).filter(|id| self.wm.has(id))?;
                if self.wm.free_area(surface).is_some() {
                    self.hold(surface.into(), *position);
                    return Some(self.relayout());
                }
                self.gripped = Some(surface.into());
                Some(Ok(()))
            }
            Event::PointerMoved {
                node, position, .. // injected: hears drops an injected move unless tiling accepts them
            } if closer::grip_window_of(node).is_some() => {
                let moved = self.pull(*position);
                Some(if moved { self.relayout() } else { Ok(()) })
            }
            Event::PointerReleased {
                node,
                button: 272,
                position,
                .. // injected: hears drops an injected release unless tiling accepts them
            } if closer::grip_window_of(node).is_some() => {
                if self.dragged.is_some() {
                    self.let_go(*position);
                    return Some(self.relayout());
                }
                let held = self.gripped.take()?;
                let under = self.window_at(*position).filter(|id| *id != held)?;
                if !self.wm.swap_windows(&held, &under) {
                    return Some(Ok(()));
                }
                Some(self.relayout())
            }
            _ => None,
        }
    }

    /// The meta of the group and of each window, by node, under the
    /// versioned key of [`crate::kept`]; the keys of before go.
    pub(super) fn meta(&self) -> HashMap<String, BTreeMap<String, String>> {
        let window_keys = [WINDOW_KEY.to_owned()];
        let windows = self.wm.window_meta().into_iter().map(|(id, text)| {
            let sub = BTreeMap::from([(WINDOW_KEY.to_owned(), text)]);
            (id, kept::write(&sub, &window_keys))
        });
        let group = self.wm.group_meta();
        let group_keys: Vec<String> = group.keys().cloned().collect();
        windows
            .chain([(NAME.to_owned(), kept::write(&group, &group_keys))])
            .collect()
    }

    /// Forgets a window that went for `why`: its place in the model, and
    /// what the core shows of it. If it had the keyboard, the window focused
    /// before it on the current output gets it, by the history of the focus.
    pub(super) fn forget_window(&mut self, id: &str, why: &Why) {
        self.book.forget(id);
        self.wm.remove_window(id);
        let next = self.wm.focused().filter(|f| *f != id);
        let next = self.focus.after(id, why, next.map(String::from));
        if next.is_some() || self.focus.surface.as_deref() == Some(id) {
            self.focus.surface = next.flatten();
            self.focus.sent = false;
        }
        self.sent.remove(id);
        self.snapshots.forget(id);
        self.saved.remove(id);
        if self.groups.remove(id) {
            self.stale.push(id.into());
        }
        self.effects.cancel_wobble(id);
        self.bent.remove(id);
        self.resize.take_if(|r| r.surface == id);
    }

    /// Forgets what the core shows, so that the next transaction sends all.
    pub(super) fn forget(&mut self) {
        self.sent.clear();
        self.saved.clear();
        self.claimed = None;
        self.order.clear();
        self.seams.forget();
        self.focus.sent = false;
    }

    /// Has the core compile the shaders of the style, on a node that the
    /// same transaction removes again, so that `settings.set` refuses a
    /// shader that does not compile instead of each new window.
    pub(super) fn check_shaders(&mut self) -> Result<(), ClientError> {
        let effects = self.settings.value.style.effects.clone();
        if effects.is_empty() {
            return Ok(());
        }
        let id = "tiling-shader-check";
        self.call_apply(vec![
            Command::Create {
                id: id.into(),
                kind: NodeKind::Rect,
                parent: NAME.into(),
                props: PropsUpdate {
                    effects: Some(effects),
                    ..PropsUpdate::default()
                },
            },
            Command::Remove {
                id: id.into(),
                to: None,
            },
        ])
    }

    /// Gives the borders and the shadows the shaders back that the watchdog
    /// of the core took; until then they show their plain form.
    pub(super) fn restore_shaders(&mut self) -> Result<(), ClientError> {
        if !std::mem::take(&mut self.dropped) {
            return Ok(());
        }
        let commands = (self.groups.iter())
            .flat_map(|w| {
                [
                    (border_of(w), &self.border),
                    (dress::focus_of(w), &self.border),
                    (dress::shadow_of(w), &self.shadow),
                    (dress::glow_of(w), &self.shadow),
                ]
            })
            .filter_map(|(id, shader)| {
                let props = PropsUpdate {
                    shader: Some(shader.clone()?),
                    ..PropsUpdate::default()
                };
                Some(update(id, props))
            })
            .collect();
        self.apply(commands)
    }

    pub(super) fn call_apply(&mut self, commands: Vec<Command>) -> Result<(), ClientError> {
        match self.rt.conn.try_apply(commands)? {
            None => Ok(()),
            Some(err) => Err(ClientError::Rpc(err)),
        }
    }

    /// Applies a transaction. A rejected transaction only logs, and the next
    /// one sends everything again: a surface can disappear between an event
    /// and the answer to it, and the event that follows corrects the layout.
    pub(super) fn apply(&mut self, commands: Vec<Command>) -> Result<(), ClientError> {
        self.apply_report(commands).map(|_| ())
    }

    /// Like `apply`, but `Ok(false)` when the core rejected the transaction.
    pub(super) fn apply_report(&mut self, commands: Vec<Command>) -> Result<bool, ClientError> {
        match self.call_apply(commands) {
            Err(ClientError::Rpc(err)) => {
                if !err.is_gone_surface() {
                    crate::log::log_warn!("chora-tiling: {err}");
                }
                self.forget();
                Ok(false)
            }
            Ok(()) => Ok(true),
            Err(err) => Err(err),
        }
    }
}
