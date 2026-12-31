//! The window list and the give menu: windows without a visible pane, a
//! choice, and giving a window to a manager.

use super::{
    ClientError, Construct, Entry, Filter, Hold, ListState, NAME, PaneFile, Pose, Query, Row,
    RpcError, Value, give, handed_over, hud, json, space, takes_the_camera, unique,
};
use chora_scene::ipc::MethodCall;

impl give::Windows for Construct {
    fn conn(&mut self) -> &mut chora_kit::conn::Conn {
        &mut self.rt.conn
    }

    fn has(&self, surface: &str) -> bool {
        (self.panes.iter()).any(|p| p.window() == Some(surface) && p.attached)
    }

    fn hand(&mut self, surface: &str, to: &str) -> Result<Value, RpcError> {
        self.give(surface, to).map_err(RpcError::rejected)
    }
}

impl Construct {
    /// The surface with the keyboard, as the core has it.
    pub(crate) fn focused_surface(&mut self) -> Result<Option<String>, ClientError> {
        let query = Query {
            selector: "kind:surface".into(),
            filter: Some(Filter {
                focused: true,
                ..Filter::default()
            }),
        };
        let nodes: Vec<Value> = self.rt.conn.call("scene.query", query)?;
        Ok((nodes.first()).and_then(|n| Some(n["id"].as_str()?.to_owned())))
    }

    /// All windows (F29): the panes first, then the windows of any
    /// owner that have no pane, but not the launcher's own window. A pane
    /// behind the resting front face of the cube is `covered`, and one seen
    /// from its back, which is not drawn, is `aside`.
    pub(crate) fn windows(&mut self) -> Result<Vec<Entry>, ClientError> {
        self.windows_from(&self.pose.clone())
    }

    /// The windows as [`Self::windows`] has them, in sight or not from `pose`.
    pub(crate) fn windows_from(&mut self, pose: &Pose) -> Result<Vec<Entry>, ClientError> {
        let nodes = self.rt.conn.query("kind:surface")?;
        let (far, eye) = (self.radius(), [pose.x, pose.z]);
        let back = |p: &super::Pane| self.overview.is_none() && space::shows_back(eye, p.at, p.yaw);
        let mut out: Vec<Entry> = (self.panes.iter())
            .filter_map(|p| {
                let surface = p.window()?;
                let node = nodes.iter().find(|n| n.id == surface);
                Some(Entry {
                    name: p.name.clone(),
                    surface: surface.into(),
                    owner: node.and_then(|n| n.owner.clone()),
                    pane: if self.cube.as_ref().is_some_and(|c| c.covers(pose, p.at)) {
                        "covered"
                    } else {
                        match space::sight(&self.lens, pose, p.spot(), far) {
                            "shown" if back(p) => "aside",
                            sight => sight,
                        }
                    },
                    size: None,
                })
            })
            .collect();
        for node in nodes {
            let paned = out.iter().any(|e| e.surface == node.id);
            if paned || self.launcher_window.as_deref() == Some(&node.id) {
                continue;
            }
            let info = node.surface.unwrap_or_default();
            let base = (info.app_id.or(info.title)).unwrap_or_else(|| node.id.clone());
            out.push(Entry {
                name: unique(&base, |n| out.iter().any(|e| e.name == n)),
                surface: node.id,
                owner: node.owner,
                pane: "none",
                size: info.size.map(|s| s.map(f64::from)),
            });
        }
        Ok(out)
    }

    /// Flies to the pane of a window, or takes the window of another
    /// client as a pane at its own size first (F30). Answers the pane.
    pub(crate) fn show(&mut self, entry: &Entry) -> Result<String, ClientError> {
        let i = self.pane_of(entry)?;
        self.fly_in(i)?;
        Ok(self.panes[i].name.clone())
    }

    /// `cube.pull`: the window manager of the cube gives the window
    /// `surface` of a face, which becomes a pane in the space, where the
    /// camera stays; it goes back when the pane goes ([`Self::put_out`]) or
    /// the construct.
    pub(crate) fn pull(&mut self, surface: &str) -> Result<String, ClientError> {
        let refuse = |m: String| ClientError::Rpc(RpcError::rejected(m));
        let manager = (self.cube.as_ref())
            .map(|host| host.client().to_owned())
            .ok_or_else(crate::modes::no_cube)?;
        let windows = self.windows()?;
        (windows.iter())
            .find(|e| e.surface == surface && e.pane == "none")
            .filter(|e| e.owner.as_deref() == Some(manager.as_str()))
            .ok_or_else(|| refuse(format!("no window {surface:?} on a face of the cube")))?;
        self.way_of(surface, true);
        let call = MethodCall {
            client: manager,
            method: give::METHOD.into(),
            params: json!({"surface": surface, "to": NAME}),
        };
        let _: Value = (self.rt.conn).call_within("methods.call", call, crate::pull::PLACE_WAIT)?;
        self.take_free(surface, false)?;
        self.moved_by_hand(surface, crate::pull::Back::Put);
        let pane = (self.panes.iter()).find(|p| p.window() == Some(surface));
        let name = (pane.map(|p| p.name.clone()))
            .ok_or_else(|| refuse(format!("the window {surface:?} did not become a pane")))?;
        self.pulled.insert(surface.to_owned());
        Ok(name)
    }

    /// The pane of a window that `cube.pull` took off a face goes: the
    /// window goes back there. False for any other pane, and once the cube
    /// is gone.
    pub(crate) fn put_out(&mut self, surface: &str) -> Result<bool, ClientError> {
        let Some(to) = self.cube.as_ref().map(|host| host.client().to_owned()) else {
            return Ok(false);
        };
        if !self.pulled.remove(surface) {
            return Ok(false);
        }
        self.give(surface, &to)?;
        self.placed_back(surface, &to);
        Ok(true)
    }

    /// The pane of the window of `entry`; a window without one becomes a
    /// pane first.
    fn pane_of(&mut self, entry: &Entry) -> Result<usize, ClientError> {
        if entry.pane == "none" {
            let file = PaneFile {
                size: entry.size,
                ..PaneFile::default()
            };
            let hold = match entry.owner.as_deref() {
                None if !self.overlay => Hold::Own,
                Some(NAME) => Hold::Own,
                _ => Hold::Taken,
            };
            let claim = (hold == Hold::Own && entry.owner.is_none())
                .then(|| self.book.claim(&entry.surface, None, None));
            let done = self.adopt(&entry.surface, &entry.name, Some(&file), hold, true);
            self.settle_plain(claim.unwrap_or_default())?;
            done?;
        }
        (self.panes.iter())
            .position(|p| p.window() == Some(&entry.surface))
            .ok_or_else(|| {
                ClientError::Rpc(RpcError::rejected(format!(
                    "the window {} did not become a pane",
                    entry.name
                )))
            })
    }

    pub(crate) fn open_list(&mut self) -> Result<(), ClientError> {
        if self.list.is_some() {
            return self.close_list();
        }
        let _ = chora_kit::menu::dismiss();
        self.close_chat();
        self.close_sheet()?;
        self.list = Some(ListState {
            sel: 0,
            give: None,
            query: String::new(),
            hovered: None,
            opened: std::time::Instant::now(),
        });
        self.mark_the_window_before()?;
        self.draw_list(true)
    }

    /// The list marks the window used before the one that the person is in
    /// or just left, so that `Tab` and `Return` go back to it.
    fn mark_the_window_before(&mut self) -> Result<(), ClientError> {
        let Some(before) = self.recent.before().map(str::to_owned) else {
            return Ok(());
        };
        let row = (self.rows()?.iter()).position(|row| row.target == before);
        if let (Some(row), Some(list)) = (row, self.list.as_mut()) {
            list.sel = row;
        }
        Ok(())
    }

    /// A window came or went: the open list shows it.
    pub(crate) fn list_follows(&mut self) -> Result<(), ClientError> {
        if self.list.is_none() {
            return Ok(());
        }
        self.draw_list(false)
    }

    pub(crate) fn select(&mut self, sel: usize) -> Result<(), ClientError> {
        if let Some(list) = &mut self.list {
            list.sel = sel;
        }
        self.draw_list(false)
    }

    /// The rows of the open list: every window, or the window managers to
    /// give a window to.
    pub(crate) fn rows(&mut self) -> Result<Vec<Row>, ClientError> {
        if self.list.as_ref().is_some_and(|l| l.give.is_some()) {
            return Ok((self.managers()?.into_iter())
                .map(|m| Row {
                    label: crate::names::manager_name(&m),
                    note: String::new(),
                    target: m,
                })
                .collect());
        }
        Ok((self.found()?.into_iter())
            .map(|(entry, label)| Row {
                label,
                ..row_of(entry)
            })
            .collect())
    }

    /// The windows that the search of the list finds, with their names.
    fn found(&mut self) -> Result<Vec<(Entry, String)>, ClientError> {
        let query = (self.list.as_ref()).map_or_else(String::new, |l| l.query.to_lowercase());
        let mut windows = Vec::new();
        for entry in self.windows()? {
            let label = self.list_label(&entry);
            let found = |name: &str| name.to_lowercase().contains(&query);
            if found(&entry.name) || found(&label) {
                windows.push((entry, label));
            }
        }
        Ok(windows)
    }

    /// The name of a window in the list: the one on the label of its pane,
    /// so that a window has one name everywhere.
    fn list_label(&mut self, entry: &Entry) -> String {
        let surface = entry.surface.as_str();
        match (self.panes.iter()).position(|p| p.window() == Some(surface)) {
            Some(pane) => self.pane_title(pane),
            None => self.window_label(surface, &entry.name, None),
        }
    }

    pub(crate) fn close_list(&mut self) -> Result<(), ClientError> {
        if self.list.take().is_some() {
            let mut commands = hud::list_close();
            commands.extend(self.label_commands());
            self.rt.conn.try_apply(commands)?;
        }
        Ok(())
    }

    /// Closes the list and shows the window of row `k`, or gives the
    /// window to the window manager of row `k`. The window has the keyboard
    /// before the list is taken off the screen, so that no key typed right
    /// after the choice is lost.
    pub(crate) fn choose(&mut self, k: usize) -> Result<(), ClientError> {
        let give = self.list.as_ref().and_then(|l| l.give.clone());
        let done = if let Some(surface) = give {
            let manager = self.rows()?.into_iter().nth(k);
            self.close_list()?;
            manager.map_or(Ok(()), |to| self.give(&surface, &to.target).map(drop))
        } else {
            match self.found()?.into_iter().nth(k) {
                Some((entry, _)) => self.show(&entry).map(|_| self.step_back_before_it()),
                None => Ok(()),
            }
        };
        if let Err(err) = done {
            crate::log::log_warn!("chora-construct: window list: {err}");
        }
        self.close_list()
    }

    /// The other window managers: the clients with a claim (D55).
    pub(crate) fn managers(&mut self) -> Result<Vec<String>, ClientError> {
        let mut managers: Vec<String> = (self.rt.conn.query("")?.into_iter())
            .filter(|n| n.props.claim.is_some())
            .filter_map(|n| n.owner)
            .filter(|o| o != NAME)
            .collect();
        managers.sort();
        managers.dedup();
        Ok(managers)
    }

    /// Gives an own window to the client `to`, a window manager or a
    /// plugin such as mc (D55): the core reserves the window for `to`,
    /// with its props back to the defaults, and the pane goes. The core
    /// refuses a `to` without a connection, and the pane and the camera
    /// stay. After a give the keyboard is left to `to`, also when the
    /// camera was in the window, unless the cube stands back: see
    /// `given_from_a_pane`.
    pub(crate) fn give(&mut self, surface: &str, to: &str) -> Result<Value, ClientError> {
        self.give_dragged(surface, to, None)
    }

    /// As [`Self::give`]; with `grab` the drag of the window goes too
    /// (`give_grab`), when the core lets it.
    pub(crate) fn give_dragged(
        &mut self,
        surface: &str,
        to: &str,
        grab: Option<chora_scene::GivenGrab>,
    ) -> Result<Value, ClientError> {
        let refuse = |m: String| Err(ClientError::Rpc(RpcError::rejected(m)));
        let Some(pane) = self.panes.iter().find(|p| p.window() == Some(surface)) else {
            return refuse(format!("{surface} is no pane"));
        };
        if !pane.attached {
            return refuse(format!(
                "the window {} belongs to another client, which gives it",
                pane.name
            ));
        }
        let (answer, given) = (self.book)
            .hand(&mut self.rt.conn, surface, to, grab)
            .map_err(ClientError::Rpc)?;
        self.settle_plain(given)?;
        self.forget_with(surface, false)?;
        Ok(answer)
    }

    /// How a pane holds a window that the construct started.
    pub(crate) fn started(&self) -> Hold {
        if self.overlay { Hold::Shown } else { Hold::Own }
    }

    /// A window that is free again, or that another window manager gives
    /// to the construct (D55). The flavor takes both; an overlay only a
    /// window given to it, so that it never takes a window on its own
    /// (F30). A window given, or left by a cube that closed, always gets
    /// its pane, and the camera flies to one that is given, so that it has
    /// the keyboard, unless the user is in a window already (`fly`; off, the camera stays, for a window that comes with
    /// a drag, which places it, so that it takes no seat of a cylinder on
    /// its own; and for one that comes back as its window manager ended,
    /// `returning`). It owns such a window, and its leave frees it again.
    pub(crate) fn take_detached(&mut self, surface: &str, fly: bool) -> Result<(), ClientError> {
        let node = self.rt.conn.query(&format!("id:{surface}"))?.pop();
        let Some(node) = node else {
            return Ok(());
        };
        let attached = node.parent.is_some()
            && (self.panes.iter()).any(|p| p.window() == Some(surface) && p.attached);
        if attached {
            return Ok(());
        }
        if self.overlay && node.to.as_deref() != Some(NAME) {
            return Ok(());
        }
        let inside = self.inside();
        let handed = node.to.as_deref() == Some(NAME);
        let info = node.surface.unwrap_or_default();
        let mut file = handed.then(|| handed_over(info.size.map(|s| s.map(f64::from)), &self.lens));
        if let Some(file) = file.as_mut() {
            file.placed = !fly;
        }
        let label = info.app_id.or(info.title).unwrap_or_default();
        self.forget(surface)?;
        let returns = self.returning.remove(surface);
        let comes = handed || returns;
        self.adopt(
            surface,
            &label,
            file.as_ref(),
            Hold::Own,
            comes || !self.overlay,
        )?;
        if fly && !returns && handed && takes_the_camera(inside.as_deref()) {
            self.fly_to_window(surface)?;
        }
        Ok(())
    }

    /// Flies in front of the pane of a window, from inside another pane
    /// too; the window takes the keyboard at the end of the flight.
    pub(crate) fn fly_to_window(&mut self, surface: &str) -> Result<(), ClientError> {
        let Some(i) = (self.panes.iter()).position(|p| p.window() == Some(surface)) else {
            return Ok(());
        };
        if self.flown.is_some() {
            self.fly_out()?;
        }
        self.fly_in(i)
    }
}

/// The row of a window in the list: its name, and the note
/// `not in view` for a window that does not show.
pub(crate) fn row_of(e: Entry) -> Row {
    Row {
        note: if e.pane == "shown" { "" } else { "not in view" }.into(),
        label: e.name,
        target: e.surface,
    }
}
