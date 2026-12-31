//! Outputs, their layout and their cameras (D20).
//!
//! Outputs sit side by side in a layout of logical coordinates, as in
//! `wlr-output-management`. Each output shows the scene through a camera:
//! a transform from scene coordinates to the logical coordinates of the
//! output. The default camera shows the scene area at the layout position
//! of the output, so the layout and the scene coordinates agree.

use std::{
    collections::{BTreeSet, HashSet},
    ops::RangeInclusive,
    time::Duration,
};

use crate::{backend::Backend, state::State};
use chora_scene::{
    Event, ListedOutput, OutputInfo, Transform,
    ipc::{Capability, Edges, OutputConfigure, OutputTransform, Reserve, RpcError},
};

use serde_json::Value;
use smithay::{
    desktop::{layer_map_for_output, space::SpaceElement},
    output::{Mode, Output, Scale},
    utils::{self, Logical, Physical, Point, Rectangle, Size},
};

mod lit;
pub use lit::Lid;

/// The scales that a client can give an output.
const SCALES: RangeInclusive<f64> = 0.1..=10.0;

/// A side of the logical size has at most this many pixels: clients
/// allocate their buffers in the logical size of an output.
pub(crate) const MAX_LOGICAL: f64 = 16384.;

/// Whether a mode and a scale keep the logical size within the bound.
///
/// # Errors
///
/// The logical size is too large.
pub(crate) fn logical_ok(mode: (i32, i32), scale: f64) -> Result<(), String> {
    let over = |side: i32| f64::from(side) / scale > MAX_LOGICAL;
    if over(mode.0) || over(mode.1) {
        return Err(format!(
            "the scale {scale} makes a logical side more than {MAX_LOGICAL} pixels"
        ));
    }
    Ok(())
}

/// The configuration of one output, as `wlr-output-management` asks for
/// it.
pub enum OutputConfig {
    /// Turn the output off.
    Disabled,
    /// Turn the output on with these changes.
    Enabled(OutputChanges),
}

/// The properties of an output that a client sets. A property without a
/// value stays as it is.
#[derive(Clone, Default)]
pub struct OutputChanges {
    pub mode: Option<ModeChoice>,
    pub position: Option<Point<i32, Logical>>,
    pub transform: Option<utils::Transform>,
    pub scale: Option<f64>,
}

/// A mode that a client asks for.
#[derive(Clone, Copy)]
pub enum ModeChoice {
    /// One of the modes of the output.
    Listed(Mode),
    /// A size, and a refresh rate in mHz or 0 for any rate.
    Custom {
        size: Size<i32, Physical>,
        refresh: i32,
    },
}

/// The state that a configuration gives an output.
struct Target {
    output: Output,
    /// The mode, or `None` for an output that turns off.
    mode: Option<Mode>,
    position: Point<i32, Logical>,
    /// The client asks for another position. wlr-randr sends the position
    /// of every output, also when the person names none.
    named: bool,
    transform: utils::Transform,
    scale: f64,
}

/// A change that the backend makes for a configuration.
enum Change {
    /// Turns an output off.
    Disable(Output),
    /// Gives an output that is on a new mode.
    Mode(Output, Mode),
    /// Turns an output on in a mode.
    Enable(Output, Mode),
}

impl State {
    /// Adds an output right of the others and announces it.
    pub fn add_output(&mut self, output: Output) {
        output.change_current_state(None, None, None, Some((self.right_edge(), 0).into()));
        self.output_management.add_head(&output, true);
        self.outputs.push(output);
        self.output_changed();
    }

    /// Announces an output that is off to the clients of output
    /// configuration, which can turn it on.
    pub fn add_output_off(&mut self, output: &Output) {
        self.output_management.add_head(output, false);
        self.output_management.update(&self.outputs);
    }

    /// The x right of all outputs.
    fn right_edge(&self) -> i32 {
        self.outputs
            .iter()
            .map(|o| output_area(o).loc.x + output_area(o).size.w)
            .max()
            .unwrap_or(0)
    }

    /// Removes an output that went away and announces it.
    pub fn remove_output(&mut self, output: &Output) {
        if self.outputs.contains(output) {
            self.leave_layout(output);
        }
        self.output_management.remove_head(output);
        self.output_management.update(&self.outputs);
    }

    /// Forgets the scene state of an output that went and whose name never
    /// comes back: a virtual output of the headless backend, whose
    /// `HEADLESS-n` counts up (rmsr2-2). Its default camera goes, and its
    /// overlay root once the clients removed their nodes on it
    /// ([`chora_scene::Scene::forget_output`]). An output whose name can
    /// return keeps both (D43): a connector that comes back on a replug,
    /// a `VIRTUAL-n` whose slot is free again.
    pub(crate) fn forget_output(&mut self, name: &str) {
        self.scene.forget_output(name);
    }

    /// Takes an output out of the layout and announces it. A client can
    /// turn it on again through output configuration.
    /// Layer surfaces of the output close; a client can open them again
    /// on another output.
    pub(crate) fn leave_layout(&mut self, output: &Output) {
        self.outputs.retain(|o| o != output);
        let mut map = layer_map_for_output(output);
        for layer in map.layers().cloned().collect::<Vec<_>>() {
            layer.layer_surface().send_close();
            map.unmap_layer(&layer);
        }
        drop(map);
        for window in self.windows.values() {
            window.output_leave(output);
        }
        self.foreign_toplevel_manager_state
            .set_shown(output, &HashSet::new());
        self.assets.left_out.remove(&output.name());
        self.assets.frame_left_out.remove(&output.name());
        self.assets.frame_dark.remove(&output.name());
        self.assets.stats.by_output.remove(&output.name());
        self.assets.backdrops.forget(&output.name());
        self.watchdog.forget(&output.name());
        self.shown_windows.remove(&output.name());
        self.told_outputs.retain(|o| o.name != output.name());
        self.emit(&Event::OutputRemoved {
            name: output.name(),
        });
    }

    /// Tells the plugins of an output that is new or changed.
    pub(crate) fn tell_output(&mut self, output: OutputInfo) {
        self.told_outputs.retain(|o| o.name != output.name);
        self.told_outputs.push(output.clone());
        self.emit(&Event::OutputChanged { output });
    }

    /// Announces new modes, scales or positions of the outputs, to plugins
    /// and to the clients of output configuration. An output that is as the
    /// plugins last heard of it is not announced again.
    /// Every output has an overlay root; it stays when the output goes,
    /// with the nodes of the clients, for its return (D43).
    pub fn output_changed(&mut self) {
        self.sync_virtual_refresh();
        self.sync_default_cameras();
        for output in &self.all_outputs() {
            self.scene.add_overlay(&output.name());
        }
        for output in self.output_info() {
            if !self.told_outputs.contains(&output) {
                self.tell_output(output);
            }
        }
        self.output_management.update(&self.outputs);
        self.resize_lock_surfaces();
    }

    /// Tests a configuration of the outputs, and applies it if `apply`.
    /// The configuration applies as a whole: after an error, nothing
    /// changed. [`Self::outputs_configured`] announces the result. An output
    /// that turns on is a new [`Output`] with the state of the old one. An
    /// output that turns off leaves the layout before the others get their
    /// places: nothing moves it after its global went.
    pub fn configure_outputs(
        &mut self,
        config: Vec<(Output, OutputConfig)>,
        apply: bool,
    ) -> Result<(), String> {
        let mut targets = config
            .into_iter()
            .map(|(output, config)| target(output, config))
            .collect::<Result<Vec<_>, _>>()?;
        let untouched = self
            .outputs
            .iter()
            .any(|o| targets.iter().all(|t| t.output != *o));
        if !untouched && targets.iter().all(|t| t.mode.is_none()) {
            return Err("one output must stay on".into());
        }
        let backend = self.backend.as_mut().ok_or("no backend")?;
        for (change, _) in &changes(&self.outputs, &targets) {
            change.test(backend)?;
        }
        if apply {
            for target in &mut targets {
                if target.mode.is_some() && !self.outputs.contains(&target.output) {
                    let fresh = renewed(&target.output);
                    backend.replace_output(&target.output, &fresh);
                    self.output_management
                        .replace_output(&target.output, &fresh);
                    target.output = fresh;
                }
            }
            run(backend, &changes(&self.outputs, &targets))?;
            targets.sort_by_key(|target| target.mode.is_some());
            let follow = targets.iter().all(|t| !t.named);
            for mut target in targets {
                let old = output_area(&target.output);
                if follow {
                    target.position = old.loc;
                }
                self.place(&target);
                if follow && target.mode.is_some() {
                    self.close_up(&target.output, old);
                }
            }
        }
        Ok(())
    }

    /// Moves the outputs that lie right of an output or below it, beside
    /// its area `old`, by the change of its size: the pointer cannot cross
    /// a gap, and an overlap shows the same twice.
    fn close_up(&self, output: &Output, old: Rectangle<i32, Logical>) {
        let new = output_area(output).size;
        let end = old.loc + old.size.to_point();
        for other in self.outputs.iter().filter(|o| *o != output) {
            let area = output_area(other);
            let far = area.loc + area.size.to_point();
            let mut at = area.loc;
            if at.x >= end.x && at.y < end.y && far.y > old.loc.y {
                at.x = at.x.saturating_add(new.w - old.size.w);
            } else if at.y >= end.y && at.x < end.x && far.x > old.loc.x {
                at.y = at.y.saturating_add(new.h - old.size.h);
            }
            other.change_current_state(None, None, None, Some(at));
        }
    }

    /// Gives an output the mode, position, transform and scale of a
    /// target, and turns it on or off in the layout.
    fn place(&mut self, target: &Target) {
        let output = &target.output;
        let on = self.outputs.contains(output);
        let Some(mode) = target.mode else {
            if on {
                self.leave_layout(output);
            }
            return;
        };
        let scale = output.current_scale().fractional_scale();
        output.change_current_state(
            (output.current_mode() != Some(mode)).then_some(mode),
            (output.current_transform() != target.transform).then_some(target.transform),
            (scale.to_bits() != target.scale.to_bits()).then_some(Scale::Fractional(target.scale)),
            (output.current_location() != target.position).then_some(target.position),
        );
        if !on {
            self.outputs.push(output.clone());
        }
    }

    /// Places the layer surfaces again after a configuration and announces
    /// the outputs. The pointer moves into the nearest output.
    pub fn outputs_configured(&mut self) {
        for output in &self.outputs {
            layer_map_for_output(output).arrange();
        }
        self.update_preferred_scales();
        self.pointer_layout = self.clamp_to_outputs(self.pointer_layout);
        self.refresh_pointer();
        self.output_changed();
        self.update_focus();
    }

    /// The outputs as the API describes them.
    pub fn output_info(&self) -> Vec<OutputInfo> {
        let virtuals = &self.assets.virtuals;
        self.all_outputs()
            .iter()
            .map(|output| {
                let area = output_area(output);
                let camera = self.camera(output);
                let zone = self.free_zone(output);
                let owner = virtuals.iter().find(|v| v.output() == output);
                OutputInfo {
                    is_virtual: owner.map(|_| true),
                    owner: owner.map(|v| v.owner().to_owned()),
                    name: output.name(),
                    position: [area.loc.x, area.loc.y],
                    size: [area.size.w, area.size.h],
                    scale: output.current_scale().fractional_scale(),
                    camera,
                    work_area: scene_area(&camera, zone),
                    default_work_area: default_area(area, zone),
                }
            })
            .collect()
    }

    /// The answer of `output.list`.
    pub fn listed_outputs(&self) -> Vec<ListedOutput> {
        let used = self.output_in_use().map(|output| output.name());
        let all = self.all_outputs();
        let listed = |info: OutputInfo| ListedOutput {
            in_use: Some(&info.name) == used.as_ref(),
            monitor: (all.iter().find(|o| o.name() == info.name)).and_then(monitor),
            info,
        };
        self.output_info().into_iter().map(listed).collect()
    }

    /// `output.configure`: scale and transform of an output, through the
    /// same configuration as `wlr-output-management` (D44). It changes
    /// the whole session, so a client socket needs `methods.privileged`.
    /// Answers with the output.
    pub fn ipc_output_configure(
        &mut self,
        conn: u64,
        configure: &OutputConfigure,
    ) -> Result<Value, RpcError> {
        if self.ipc.name(conn).is_none() {
            return Err(RpcError::rejected("send hello first"));
        }
        self.check_socket_grant(conn, Capability::MethodsPrivileged)?;
        let output = match &configure.output {
            Some(name) => self.outputs.iter().find(|o| o.name() == *name),
            None => self.outputs.first(),
        }
        .cloned()
        .ok_or_else(|| RpcError::rejected(format!("no output {:?}", configure.output)))?;
        let changes = OutputChanges {
            scale: configure.scale,
            transform: configure.transform.map(smithay_transform),
            ..OutputChanges::default()
        };
        self.configure_outputs(vec![(output.clone(), OutputConfig::Enabled(changes))], true)
            .map_err(RpcError::rejected)?;
        self.outputs_configured();
        let info = self
            .output_info()
            .into_iter()
            .find(|i| i.name == output.name());
        Ok(serde_json::json!(info))
    }

    /// `output.reserve`: the work area of an output leaves space at its
    /// edges until the connection closes. It moves the windows of all
    /// clients, so a client socket needs `methods.privileged`. Answers
    /// with the output.
    pub fn ipc_reserve(&mut self, conn: u64, reserve: &Reserve) -> Result<Value, RpcError> {
        if self.ipc.name(conn).is_none() {
            return Err(RpcError::rejected("send hello first"));
        }
        self.check_socket_grant(conn, Capability::MethodsPrivileged)?;
        let all = self.all_outputs();
        let output = match &reserve.output {
            Some(name) => all.iter().find(|o| o.name() == *name),
            None => all.first(),
        }
        .map(Output::name)
        .ok_or_else(|| RpcError::rejected(format!("no output {:?}", reserve.output)))?;
        self.ipc.set_reserve(conn, output.clone(), reserve.edges);
        self.output_changed();
        let info = self.output_info().into_iter().find(|i| i.name == output);
        Ok(serde_json::json!(info))
    }

    /// The camera of an output: the one a client set, or the default.
    pub fn camera(&self, output: &Output) -> Transform {
        self.scene
            .current_camera(&output.name())
            .unwrap_or_else(|| default_camera(output))
    }

    /// Tells the scene the default cameras, where camera moves from and to
    /// the default camera start and end.
    pub fn sync_default_cameras(&mut self) {
        for output in &self.all_outputs() {
            self.scene
                .set_default_camera(&output.name(), default_camera(output));
        }
    }

    /// Where the pointer is for the input: the spot on the screen, or the
    /// spot on a virtual output that a forwarding pane shows there. A
    /// press through a pane has no spot while the pane is gone or shows
    /// the point behind the eye: the screen spot lies far from the
    /// virtual output.
    pub fn spot(&self, layout: Point<f64, Logical>) -> Option<Spot> {
        let screen = self.screen_spot(layout)?;
        let through = match &self.press_via {
            Some(Press {
                pane: Some(pane), ..
            }) => return self.behind_pane(pane, &screen),
            Some(_) => None,
            None => self.through_pane(&screen),
        };
        Some(through.unwrap_or(screen))
    }

    /// Notes a button of a real device that went down; the first one
    /// chooses the pane under the pointer, or the screen.
    pub fn hold_press(&mut self, button: u32) {
        if let Some(press) = &mut self.press_via {
            press.held.insert(button);
            return;
        }
        let pane = self.spot(self.pointer_layout).and_then(|spot| spot.via);
        let held = BTreeSet::from([button]);
        self.press_via = Some(Press { pane, held });
    }

    /// Lets the press go on at the screen for the client `to`, when the
    /// pane that the press came through is a node of `to`: a drag that
    /// the owner of a pane takes out of it (`give_grab`) goes on at the
    /// point under the pointer. A drag that goes to any other client
    /// stays behind the pane.
    pub fn unpin_press(&mut self, to: &str) {
        let owned = |pane: &String| {
            let owner = self.scene.node(pane).and_then(|node| node.owner.as_deref());
            owner == Some(to)
        };
        let Some(press) = &mut self.press_via else {
            return;
        };
        if press.pane.as_ref().is_some_and(owned) {
            press.pane = None;
        }
    }

    /// Notes a held button that went up. The last one ends the press,
    /// before its release is told, so that the release carries the point
    /// under the pointer. Returns whether a press through a pane ended.
    pub fn release_press(&mut self, button: u32) -> bool {
        let Some(press) = &mut self.press_via else {
            return false;
        };
        if !press.held.remove(&button) || !press.held.is_empty() {
            return false;
        }
        self.press_via.take().is_some_and(|p| p.pane.is_some())
    }

    /// The screen at a point of the layout, and the point in output and in
    /// scene coordinates.
    pub fn screen_spot(&self, layout: Point<f64, Logical>) -> Option<Spot> {
        let output = self
            .outputs
            .iter()
            .find(|o| output_area(o).to_f64().contains(layout))?;
        let local = layout - output_area(output).loc.to_f64();
        Some(Spot {
            output: output.clone(),
            local,
            scene: to_scene(&self.camera(output), local),
            via: None,
        })
    }

    /// Moves a layout point into the nearest output.
    pub fn clamp_to_outputs(&self, layout: Point<f64, Logical>) -> Point<f64, Logical> {
        let nearest = self
            .outputs
            .iter()
            .map(output_area)
            .min_by(|a, b| distance(layout, *a).total_cmp(&distance(layout, *b)));
        nearest.map_or(layout, |area| clamp(layout, area))
    }

    /// The area that the first output shows with its default camera: the
    /// area of the reset grid, as x, y, width and height.
    pub fn reset_area(&self) -> [f64; 4] {
        self.outputs.first().map_or([0.0; 4], |output| {
            let area = output_area(output);
            [area.loc.x, area.loc.y, area.size.w, area.size.h].map(f64::from)
        })
    }

    /// The output that shows a scene point, or the first one.
    pub fn output_at(&self, point: Point<f64, Logical>) -> Option<Output> {
        let shows = |o: &&Output| {
            let area = Rectangle::from_size(output_area(o).size);
            self.part_in_scene(o, area).to_f64().contains(point)
        };
        let all = self.all_outputs();
        all.iter().find(shows).or(all.first()).cloned()
    }

    /// The part of an output that no panel and no plugin reserves, in the
    /// logical coordinates of the output.
    pub fn free_zone(&self, output: &Output) -> Rectangle<i32, Logical> {
        let zone = layer_map_for_output(output).non_exclusive_zone();
        shrink(zone, self.ipc.reserved(&output.name()))
    }

    /// A part of an output in scene coordinates.
    pub fn part_in_scene(
        &self,
        output: &Output,
        part: Rectangle<i32, Logical>,
    ) -> Rectangle<i32, Logical> {
        let [x, y, w, h] = scene_area(&self.camera(output), part);
        Rectangle::new((x, y).into(), (w, h).into())
    }
}

/// A point of the layout on an output.
pub struct Spot {
    pub output: Output,
    /// The point in logical output coordinates.
    pub local: Point<f64, Logical>,
    /// The point in scene coordinates.
    pub scene: Point<f64, Logical>,
    /// The pane that forwarded the pointer into a virtual output.
    pub via: Option<String>,
}

/// The buttons of real devices that are down, and the pane that the
/// first of them came through. Until the last one goes up the pointer
/// stays where that press began: behind that pane, also outside of it,
/// or on the screen. Injected buttons neither hold nor end a press.
pub struct Press {
    pub pane: Option<String>,
    pub held: BTreeSet<u32>,
}

/// The make, the model and the serial number of a monitor that tells its
/// serial number.
fn monitor(output: &Output) -> Option<String> {
    let known = output.physical_properties();
    let serial = known.serial_number;
    let told = !serial.trim().is_empty() && serial != "Unknown";
    told.then(|| format!("{} {} {serial}", known.make, known.model))
}

/// An output with the name, the monitor and the state of one that is off,
/// for when it turns on: smithay sends the events of an output to every
/// `wl_output` that a client bound of it and did not release, and a client
/// that dropped its object without a word dies of an event that names it.
fn renewed(output: &Output) -> Output {
    let fresh = Output::new(output.name(), output.physical_properties());
    for mode in output.modes() {
        fresh.add_mode(mode);
    }
    if let Some(mode) = output.preferred_mode() {
        fresh.set_preferred(mode);
    }
    fresh.change_current_state(
        output.current_mode(),
        Some(output.current_transform()),
        Some(output.current_scale()),
        Some(output.current_location()),
    );
    fresh
}

/// The time between two frames of the current mode.
pub fn frame_duration(output: &Output) -> Duration {
    let refresh = output.current_mode().map_or(60_000, |m| m.refresh);
    Duration::from_secs_f64(1000.0 / f64::from(refresh.max(1)))
}

/// The area of an output in the layout, in logical pixels.
pub fn output_area(output: &Output) -> Rectangle<i32, Logical> {
    let size = output.current_mode().map_or((0, 0).into(), |mode| {
        let size = mode
            .size
            .to_f64()
            .to_logical(output.current_scale().fractional_scale())
            .to_i32_round();
        output.current_transform().transform_size(size)
    });
    Rectangle::new(output.current_location(), size)
}

/// The state that a configuration gives an output. A property without a
/// value stays as it is.
fn target(output: Output, config: OutputConfig) -> Result<Target, String> {
    let OutputConfig::Enabled(changes) = config else {
        return Ok(Target {
            mode: None,
            position: output.current_location(),
            named: false,
            transform: output.current_transform(),
            scale: output.current_scale().fractional_scale(),
            output,
        });
    };
    let mode = match changes.mode {
        Some(choice) => pick_mode(&output, choice)?,
        None => output
            .current_mode()
            .or_else(|| output.preferred_mode())
            .ok_or_else(|| format!("{} has no mode", output.name()))?,
    };
    let scale = changes
        .scale
        .unwrap_or_else(|| output.current_scale().fractional_scale());
    if !SCALES.contains(&scale) {
        return Err(format!("the scale {scale} is outside of {SCALES:?}"));
    }
    logical_ok((mode.size.w, mode.size.h), scale)?;
    let target = Target {
        mode: Some(mode),
        named: (changes.position).is_some_and(|p| p != output.current_location()),
        position: changes
            .position
            .unwrap_or_else(|| output.current_location()),
        transform: changes
            .transform
            .unwrap_or_else(|| output.current_transform()),
        scale,
        output,
    };
    target.check_area()?;
    Ok(target)
}

/// The mode of an output that a client asks for. A custom mode matches
/// the mode of the same size with the nearest refresh rate, at most 1 Hz
/// away. A custom refresh rate of 0 matches the highest rate.
fn pick_mode(output: &Output, choice: ModeChoice) -> Result<Mode, String> {
    let modes = output.modes();
    let (size, refresh) = match choice {
        ModeChoice::Listed(mode) => (mode.size, mode.refresh),
        ModeChoice::Custom { size, refresh } => (size, refresh),
    };
    let found = match choice {
        ModeChoice::Listed(mode) => modes.contains(&mode).then_some(mode),
        ModeChoice::Custom { refresh: 0, .. } => modes
            .iter()
            .filter(|m| m.size == size)
            .max_by_key(|m| m.refresh)
            .copied(),
        ModeChoice::Custom { .. } => modes
            .iter()
            .filter(|m| m.size == size && (m.refresh - refresh).abs() <= 1000)
            .min_by_key(|m| (m.refresh - refresh).abs())
            .copied(),
    };
    found.ok_or_else(|| {
        format!(
            "{} has no mode {}x{} at {refresh} mHz",
            output.name(),
            size.w,
            size.h
        )
    })
}

impl Change {
    /// Asks the backend whether it can make the change.
    fn test(&self, backend: &Backend) -> Result<(), String> {
        match self {
            Self::Disable(output) => backend.test_output(output, None),
            Self::Mode(output, mode) | Self::Enable(output, mode) => {
                backend.test_output(output, Some(*mode))
            }
        }
    }

    /// Makes the change in the backend.
    fn run(&self, backend: &mut Backend) -> Result<(), String> {
        match self {
            Self::Disable(output) => backend.disable_output(output),
            Self::Mode(output, mode) => backend.set_mode(output, *mode),
            Self::Enable(output, mode) => backend.enable_output(output, *mode),
        }
    }

    /// The order of the changes. Outputs turn off first, so that the others
    /// find free bandwidth.
    fn rank(&self) -> u8 {
        match self {
            Self::Disable(_) => 0,
            Self::Mode(..) => 1,
            Self::Enable(..) => 2,
        }
    }
}

/// The backend changes of a configuration, each with the change that
/// undoes it. `on` holds the outputs that are on.
fn changes(on: &[Output], targets: &[Target]) -> Vec<(Change, Option<Change>)> {
    let mut changes: Vec<_> = targets
        .iter()
        .filter_map(|t| change(on.contains(&t.output), t))
        .collect();
    changes.sort_by_key(|(change, _)| change.rank());
    changes
}

/// The backend change for one target and the change that undoes it, if
/// the target needs a change.
fn change(on: bool, target: &Target) -> Option<(Change, Option<Change>)> {
    let output = &target.output;
    let old = output.current_mode();
    let undo = |undo: fn(Output, Mode) -> Change| old.map(|m| undo(output.clone(), m));
    match (on, target.mode) {
        (true, None) => Some((Change::Disable(output.clone()), undo(Change::Enable))),
        (true, Some(mode)) if Some(mode) != old => {
            Some((Change::Mode(output.clone(), mode), undo(Change::Mode)))
        }
        (false, Some(mode)) => Some((
            Change::Enable(output.clone(), mode),
            Some(Change::Disable(output.clone())),
        )),
        _ => None,
    }
}

/// Makes the changes in the backend. After a failure, it undoes the
/// changes before it, the last one first.
fn run(backend: &mut Backend, changes: &[(Change, Option<Change>)]) -> Result<(), String> {
    for (i, (change, _)) in changes.iter().enumerate() {
        if let Err(err) = change.run(backend) {
            for undo in changes[..i].iter().rev().filter_map(|(_, u)| u.as_ref()) {
                undo_change(backend, undo);
            }
            return Err(err);
        }
    }
    Ok(())
}

/// Undoes a change. After a failure, the output keeps the new state.
fn undo_change(backend: &mut Backend, undo: &Change) {
    if let Err(err) = undo.run(backend) {
        tracing::warn!(%err, "undoing an output change failed");
    }
}

impl Target {
    /// Fails if the area of the output in the layout does not fit into
    /// 32-bit coordinates.
    fn check_area(&self) -> Result<(), String> {
        let size = self.mode.map_or_else(Size::default, |mode| {
            let size = mode.size.to_f64().to_logical(self.scale).to_i32_round();
            self.transform.transform_size(size)
        });
        let fits = self.position.x.checked_add(size.w).is_some()
            && self.position.y.checked_add(size.h).is_some();
        if fits {
            Ok(())
        } else {
            Err(format!("{} lies outside of the layout", self.output.name()))
        }
    }
}

/// Maps a point of the output to scene coordinates. Cameras are 2D
/// translations with a positive scale, so the inverse is simple.
pub fn to_scene(camera: &Transform, local: Point<f64, Logical>) -> Point<f64, Logical> {
    let (sx, sy) = camera.scale_2d().unwrap_or((1.0, 1.0));
    let (tx, ty) = camera.translation_2d();
    ((local.x - tx) / sx, (local.y - ty) / sy).into()
}

/// The scene rectangle that a camera shows in an area of the output.
pub fn scene_rect(camera: &Transform, local: Rectangle<i32, Logical>) -> Rectangle<f64, Logical> {
    let local = local.to_f64();
    let origin = to_scene(camera, local.loc);
    let end = to_scene(camera, local.loc + local.size.to_point());
    Rectangle::new(origin, (end - origin).to_size())
}

/// [`scene_rect`], rounded, as x, y, width and height.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a rounded output size in pixels, far below i32::MAX"
)]
fn scene_area(camera: &Transform, local: Rectangle<i32, Logical>) -> [i32; 4] {
    let r = scene_rect(camera, local);
    [r.loc.x, r.loc.y, r.size.w, r.size.h].map(|v| v.round() as i32)
}

fn distance(point: Point<f64, Logical>, area: Rectangle<i32, Logical>) -> f64 {
    let nearest = clamp(point, area);
    (nearest.x - point.x).hypot(nearest.y - point.y)
}

/// The nearest point inside an area.
fn clamp(point: Point<f64, Logical>, area: Rectangle<i32, Logical>) -> Point<f64, Logical> {
    let area = area.to_f64();
    let max = area.loc + area.size.to_point() - Point::from((1.0, 1.0));
    (
        point.x.clamp(area.loc.x, max.x.max(area.loc.x)),
        point.y.clamp(area.loc.y, max.y.max(area.loc.y)),
    )
        .into()
}

/// The work zone of an output, local to it, as the default camera shows it
/// in the scene: the default camera translates by the position.
fn default_area(output: Rectangle<i32, Logical>, zone: Rectangle<i32, Logical>) -> [i32; 4] {
    [
        output.loc.x + zone.loc.x,
        output.loc.y + zone.loc.y,
        zone.size.w,
        zone.size.h,
    ]
}

/// The transform of Smithay for one of the API.
fn smithay_transform(transform: OutputTransform) -> utils::Transform {
    match transform {
        OutputTransform::Normal => utils::Transform::Normal,
        OutputTransform::Turn90 => utils::Transform::_90,
        OutputTransform::Turn180 => utils::Transform::_180,
        OutputTransform::Turn270 => utils::Transform::_270,
        OutputTransform::Flipped => utils::Transform::Flipped,
        OutputTransform::Flipped90 => utils::Transform::Flipped90,
        OutputTransform::Flipped180 => utils::Transform::Flipped180,
        OutputTransform::Flipped270 => utils::Transform::Flipped270,
    }
}

/// The camera that shows an output at its place in the layout.
pub(crate) fn default_camera(output: &Output) -> Transform {
    let loc = output_area(output).loc;
    Transform::translate(-f64::from(loc.x), -f64::from(loc.y), 0.0)
}

/// A zone without space at its edges; at least one pixel stays.
///
/// The space of the start edge, then of the end edge, within a side.
fn shrink(zone: Rectangle<i32, Logical>, edges: Edges) -> Rectangle<i32, Logical> {
    let px = |v: u32| i32::try_from(v).unwrap_or(i32::MAX);
    let side = |side: i32, start: u32, end: u32| {
        let start = px(start).min(side - 1).max(0);
        let end = px(end).min(side - 1 - start).max(0);
        (start, side - start - end)
    };
    if zone.size.w < 1 || zone.size.h < 1 {
        return zone;
    }
    let (left, w) = side(zone.size.w, edges.left, edges.right);
    let (top, h) = side(zone.size.h, edges.top, edges.bottom);
    Rectangle::new((zone.loc.x + left, zone.loc.y + top).into(), (w, h).into())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::testing::Core;

    fn places(core: &Core) -> Vec<(i32, i32)> {
        let place = |o: &Output| (o.current_location().x, o.current_location().y);
        core.state.outputs.iter().map(place).collect()
    }

    /// The person scales the panel of the laptop beside a monitor: the
    /// monitor stays at its edge, without a gap and without an overlap.
    #[test]
    fn the_neighbours_follow_the_edges_of_a_scaled_output() {
        let mut core = Core::with_renderer();
        core.add_output("eDP-1", (1920, 1200));
        core.add_output("DP-1", (1920, 1080));
        let below = core.add_output("DP-2", (1920, 1080));
        below.change_current_state(None, None, None, Some((0, 1200).into()));
        let mut wm = core.named("wm");
        for (scale, right, bottom) in [(1.5, 1280, 800), (1.0, 1920, 1200)] {
            let change = json!({"output": "eDP-1", "scale": scale});
            wm.ok(&mut core, "output.configure", change);
            assert_eq!(places(&core), [(0, 0), (right, 0), (0, bottom)]);
        }
        let change = json!({"output": "DP-1", "scale": 2.0});
        wm.ok(&mut core, "output.configure", change);
        assert_eq!(places(&core), [(0, 0), (1920, 0), (0, 1200)]);
    }

    fn configure(core: &mut Core, changes: [(&Output, f64, (i32, i32)); 2]) {
        let config = changes.map(|(output, scale, at)| {
            let changes = OutputChanges {
                scale: Some(scale),
                position: Some(at.into()),
                ..OutputChanges::default()
            };
            (output.clone(), OutputConfig::Enabled(changes))
        });
        core.state.configure_outputs(config.into(), true).unwrap();
    }

    /// wlr-randr sends the places that are; kanshi names new ones, and gets
    /// just these.
    #[test]
    fn a_configuration_moves_the_neighbours_unless_it_names_a_new_place() {
        let mut core = Core::with_renderer();
        let panel = core.add_output("eDP-1", (1920, 1200));
        let monitor = core.add_output("DP-1", (1920, 1080));
        configure(
            &mut core,
            [(&panel, 1.5, (0, 0)), (&monitor, 1.0, (1920, 0))],
        );
        assert_eq!(places(&core), [(0, 0), (1280, 0)]);
        configure(
            &mut core,
            [(&panel, 1.0, (0, 0)), (&monitor, 1.0, (2000, 0))],
        );
        assert_eq!(places(&core), [(0, 0), (2000, 0)]);
        configure(
            &mut core,
            [(&panel, 1.5, (0, 0)), (&monitor, 1.0, (1280, 0))],
        );
        assert_eq!(places(&core), [(0, 0), (1280, 0)]);
    }

    /// A camera changes nothing: the area depends on the layout only.
    #[test]
    fn the_default_work_area_is_the_zone_at_the_place_of_the_output() {
        let output = Rectangle::new((1280, 0).into(), (1920, 1080).into());
        let zone = Rectangle::new((0, 30).into(), (1920, 1050).into());
        assert_eq!(default_area(output, zone), [1280, 30, 1920, 1050]);
        let camera = Transform::scale(2.0, 2.0, 1.0);
        assert_ne!(scene_area(&camera, zone), default_area(output, zone));
    }

    #[test]
    fn reserves_shrink_the_zone_and_keep_a_pixel() {
        let zone = Rectangle::new((0, 30).into(), (1280, 770).into());
        let edges = Edges {
            top: 40,
            left: 100,
            ..Edges::default()
        };
        assert_eq!(
            shrink(zone, edges),
            Rectangle::new((100, 70).into(), (1180, 730).into())
        );
        let all = Edges {
            top: u32::MAX,
            right: 5000,
            bottom: 1,
            left: 2000,
        };
        assert_eq!(
            shrink(zone, all),
            Rectangle::new((1279, 799).into(), (1, 1).into())
        );
    }
}
