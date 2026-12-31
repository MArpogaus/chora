//! The headless backend: a GLES renderer on the software EGL device of
//! Mesa, with virtual outputs and no screen, seat or input devices. `chora
//! --headless` runs a whole session on it, for tests and agents; the unit
//! tests render captures with it in the test process.
//!
//! A frame clock renders every output into a texture at 60 Hz, with damage,
//! so that frame callbacks, presentation feedback, transactions and the
//! watchdog work as on a screen. Input comes only through `input.inject`.

use std::sync::Mutex;

use super::Backend;
use crate::{
    ipc::params_of,
    offscreen::{OutputTexture, render_and_present},
    render,
    rest::{Pace, Round, Screen},
    state::State,
};
use chora_scene::ipc::RpcError;

use serde::Deserialize;
use serde_json::Value;
use smithay::{
    backend::{
        allocator::dmabuf::Dmabuf,
        egl::{EGLDevice, EGLDisplay, context::ContextPriority},
        renderer::{ImportDma, gles::GlesRenderer},
    },
    output::{Mode, Output, PhysicalProperties, Scale, Subpixel},
    reexports::{
        calloop::LoopHandle,
        wayland_server::{DisplayHandle, backend::GlobalId},
    },
};

/// The refresh rate of the virtual outputs, in mHz.
const REFRESH: i32 = 60_000;
/// The answer of other backends to `output.add` and `output.remove`.
const ONLY_HEADLESS: &str = "only the headless backend adds and removes outputs";
/// The most virtual outputs at once; every one renders into a buffer of
/// its side squared times four bytes, so a client must not raise this.
const MAX_OUTPUTS: usize = 16;

/// The renderer and the virtual outputs of the headless backend.
pub struct Headless {
    renderer: GlesRenderer,
    outputs: Vec<Virtual>,
    /// The number of the last output, for the next name.
    last: u32,
    /// The rounds of all outputs, once the frame clock runs.
    pace: Option<Pace>,
}

/// A virtual output: its global and the texture that its frames go to.
struct Virtual {
    /// None while the output is off.
    global: Option<GlobalId>,
    texture: OutputTexture,
    /// For the global of an output that turns off or on.
    display: DisplayHandle,
    loop_handle: LoopHandle<'static, State>,
}

impl Virtual {
    /// Hides the output from the clients.
    fn retire(&mut self) {
        if let Some(global) = self.global.take() {
            super::tty::retire_global(&self.display, &self.loop_handle, global);
        }
    }
}

/// A virtual output of the command line or of `output.add`.
#[derive(Debug, PartialEq)]
pub struct Spec {
    pub size: (i32, i32),
    pub scale: f64,
    pub position: Option<(i32, i32)>,
    /// The serial number of the monitor, empty for none.
    pub serial: String,
}

/// Parses `WxH[@SCALE][+X+Y][#SERIAL]`, comma separated, for example
/// `1280x800@1.5,1920x1080+1280+0#desk`.
pub fn parse_specs(text: &str) -> Result<Vec<Spec>, String> {
    text.split(',').map(parse_spec).collect()
}

fn parse_spec(text: &str) -> Result<Spec, String> {
    let bad = || format!("{text:?} is no output WxH[@SCALE][+X+Y][#SERIAL]");
    let (place, serial) = text.split_once('#').unwrap_or((text, ""));
    let (rest, position) = match place.split_once('+') {
        Some((rest, pos)) => {
            let (x, y) = pos.split_once('+').ok_or_else(bad)?;
            let pos = (x.parse().map_err(|_| bad())?, y.parse().map_err(|_| bad())?);
            (rest, Some(pos))
        }
        None => (place, None),
    };
    let (size, scale) = match rest.split_once('@') {
        Some((size, scale)) => (size, scale.parse::<f64>().map_err(|_| bad())?),
        None => (rest, 1.0),
    };
    let (w, h) = size.split_once('x').ok_or_else(bad)?;
    let size: (i32, i32) = (w.parse().map_err(|_| bad())?, h.parse().map_err(|_| bad())?);
    if size.0 < 1 || size.1 < 1 || size.0 > 16384 || size.1 > 16384 {
        return Err(format!("{text:?}: a side has 1 to 16384 pixels"));
    }
    if !(0.1..=10.0).contains(&scale) {
        return Err(format!("{text:?}: the scale is outside of 0.1 to 10"));
    }
    crate::output::logical_ok(size, scale).map_err(|e| format!("{text:?}: {e}"))?;
    Ok(Spec {
        size,
        scale,
        position,
        serial: serial.into(),
    })
}

/// The display of the software device, made once for the process and kept
/// open. Smithay keeps the displays of a process in a global list behind a
/// lock, and panics inside that lock when a thread finds a display whose
/// last user just went; that would poison the lock for every renderer
/// after it. With one display that never closes, no thread finds it gone.
/// A poisoned lock of this function (`DISPLAY`, not the one of smithay) is
/// recovered, and logged as a warning.
fn shared_display() -> Result<EGLDisplay, String> {
    static DISPLAY: Mutex<Option<EGLDisplay>> = Mutex::new(None);
    let mut shared = DISPLAY.lock().unwrap_or_else(|poisoned| {
        tracing::warn!("the lock of the shared EGL display was poisoned");
        poisoned.into_inner()
    });
    if let Some(display) = shared.as_ref() {
        return Ok(display.clone());
    }
    let device = EGLDevice::enumerate()
        .map_err(|e| format!("no EGL devices: {e}"))?
        .find(EGLDevice::is_software)
        .ok_or("no software EGL device; the headless backend needs the Mesa drivers")?;
    // SAFETY: the display stays open for the rest of the process.
    #[expect(
        unsafe_code,
        reason = "smithay's EGLDisplay::new is unsafe; the display is kept in `shared` for reuse"
    )]
    let display = unsafe { EGLDisplay::new(device) }.map_err(|e| e.to_string())?;
    Ok(shared.insert(display).clone())
}

impl Headless {
    /// A renderer on the software device of Mesa, so that the pixels do
    /// not depend on a GPU.
    pub fn new() -> Result<Self, String> {
        let display = shared_display()?;
        let renderer =
            crate::gl::renderer(&display, ContextPriority::Medium).map_err(|e| e.to_string())?;
        Ok(Self {
            renderer,
            outputs: Vec::new(),
            last: 0,
            pace: None,
        })
    }

    /// Another renderer in the place of this one, whose context is gone, as
    /// after a reset of a GPU.
    #[cfg(test)]
    pub fn renew(&mut self) {
        let fresh = Self::new().expect("a software renderer");
        self.renderer = fresh.renderer;
        for output in &mut self.outputs {
            output.texture = OutputTexture::new(output.texture.output().clone());
        }
    }

    /// The rounds of the outputs, if the frame clock runs.
    pub fn pace(&mut self) -> Option<&mut Pace> {
        self.pace.as_mut()
    }

    /// Whether the frame clock runs.
    pub fn runs(&self) -> bool {
        self.pace.is_some()
    }

    /// The renderer.
    pub fn gles(&mut self) -> &mut GlesRenderer {
        &mut self.renderer
    }

    /// Turns an output off or on: its global goes, and a new one comes, as
    /// on a screen.
    pub fn turn_output(&mut self, output: &Output, on: bool) {
        let mut virtuals = self.outputs.iter_mut();
        let Some(entry) = virtuals.find(|v| v.texture.output() == output) else {
            return;
        };
        if !on {
            entry.retire();
        } else if entry.global.is_none() {
            entry.global = Some(output.create_global::<State>(&entry.display));
        }
    }

    /// Whether the renderer can use a buffer of a client.
    pub fn import_dmabuf(&mut self, dmabuf: &Dmabuf) -> bool {
        self.renderer.import_dmabuf(dmabuf, None).is_ok()
    }
}

/// Starts the headless backend with its outputs and its frame clock.
pub fn init(state: &mut State, specs: &[Spec]) -> Result<(), Box<dyn std::error::Error>> {
    state.backend = Some(Backend::Headless(Box::new(Headless::new()?)));
    for spec in specs {
        add(state, spec)?;
    }
    run_clock(state);
    Ok(())
}

/// Starts the frame clock.
pub(crate) fn run_clock(state: &mut State) {
    if let Some(Backend::Headless(headless)) = &mut state.backend {
        headless.pace = Some(Pace::default());
    }
    state.wake_screens();
}

/// One round of the frame clock.
pub(crate) fn round(state: &mut State) {
    let round = render_all(state);
    let first = output_at(state, 0);
    if let Some(output) = first {
        state.round_ended(Screen::Headless, &output, round);
    }
}

/// Adds a virtual output; it renders from the next tick of the clock.
fn add(state: &mut State, spec: &Spec) -> Result<Output, String> {
    let Some(Backend::Headless(headless)) = &mut state.backend else {
        return Err(ONLY_HEADLESS.into());
    };
    headless.last += 1;
    let output = Output::new(
        format!("HEADLESS-{}", headless.last),
        PhysicalProperties {
            size: (0, 0).into(),
            subpixel: Subpixel::Unknown,
            make: "chora".into(),
            model: "headless".into(),
            serial_number: spec.serial.clone(),
        },
    );
    let global = output.create_global::<State>(&state.display_handle);
    let mode = Mode {
        size: spec.size.into(),
        refresh: REFRESH,
    };
    output.change_current_state(Some(mode), None, Some(Scale::Fractional(spec.scale)), None);
    output.set_preferred(mode);
    headless.outputs.push(Virtual {
        global: Some(global),
        texture: OutputTexture::new(output.clone()),
        display: state.display_handle.clone(),
        loop_handle: state.loop_handle.clone(),
    });
    state.add_output(output.clone());
    if let Some(position) = spec.position {
        output.change_current_state(None, None, None, Some(position.into()));
    }
    state.outputs_configured();
    Ok(output)
}

/// The parameters of `output.add`.
#[derive(Deserialize)]
struct OutputAdd {
    spec: String,
}

/// The parameters of `output.remove`.
#[derive(Deserialize)]
struct OutputRemove {
    output: String,
}

impl State {
    /// `output.add` and `output.remove`: virtual outputs come and go, as
    /// monitors do, for tests of hotplug. Only the headless backend has
    /// them; one output stays.
    pub fn ipc_headless_output(
        &mut self,
        conn: u64,
        method: &str,
        params: Value,
    ) -> Result<Value, RpcError> {
        if self.ipc.name(conn).is_none() {
            return Err(RpcError::rejected("send hello first"));
        }
        if self.ipc.confined(conn) {
            return Err(RpcError::new(
                RpcError::CLIENT_SOCKET_RULE,
                "a client socket or a confined connection adds and removes no output",
            ));
        }
        if !matches!(self.backend, Some(Backend::Headless(_))) {
            return Err(RpcError::rejected(ONLY_HEADLESS));
        }
        if method == "output.add" {
            let OutputAdd { spec } = params_of(params)?;
            if matches!(&self.backend, Some(Backend::Headless(h)) if h.outputs.len() >= MAX_OUTPUTS)
            {
                return Err(RpcError::rejected(format!(
                    "at most {MAX_OUTPUTS} virtual outputs live"
                )));
            }
            let [spec] = <[Spec; 1]>::try_from(parse_specs(&spec).map_err(RpcError::rejected)?)
                .map_err(|_| RpcError::rejected("output.add takes one output"))?;
            let output = add(self, &spec).map_err(RpcError::rejected)?;
            let info = self
                .output_info()
                .into_iter()
                .find(|i| i.name == output.name());
            return Ok(serde_json::json!(info));
        }
        let OutputRemove { output: name } = params_of(params)?;
        let Some(Backend::Headless(headless)) = &mut self.backend else {
            return Err(RpcError::rejected(ONLY_HEADLESS));
        };
        let index = headless
            .outputs
            .iter()
            .position(|v| v.texture.output().name() == name)
            .ok_or_else(|| RpcError::rejected(format!("no virtual output {name:?}")))?;
        if headless.outputs.len() == 1 {
            return Err(RpcError::rejected("the last output stays"));
        }
        let mut gone = headless.outputs.remove(index);
        gone.retire();
        self.remove_output(gone.texture.output());
        self.forget_output(&name);
        self.outputs_configured();
        Ok(Value::Null)
    }
}

/// One tick of the frame clock: renders the damage of every output that
/// is on, and sends the frame callbacks. Returns how it ended: the first
/// of a failure, a frame and no damage that an output had.
pub(crate) fn render_all(state: &mut State) -> Round {
    let (mut index, mut drew, mut failed) = (0, false, false);
    while let Some(output) = output_at(state, index) {
        if state.outputs.contains(&output) {
            match render_and_present(state, &output, |state| render_frame(state, &output, index)) {
                Some(damaged) => drew |= damaged,
                None => failed = true,
            }
        }
        index += 1;
    }
    match (failed, drew) {
        (true, _) => Round::Failed,
        (_, true) => Round::Drew,
        _ => Round::Quiet,
    }
}

/// The output at an index of the list of the headless backend.
fn output_at(state: &State, index: usize) -> Option<Output> {
    let Some(Backend::Headless(headless)) = &state.backend else {
        return None;
    };
    Some(headless.outputs.get(index)?.texture.output().clone())
}

/// Renders the damaged parts of the output at an index into its texture.
/// Returns whether the frame had damage.
fn render_frame(state: &mut State, output: &Output, index: usize) -> Result<bool, String> {
    let view = render::View::of(state, output);
    let State {
        backend,
        scene,
        windows,
        assets,
        lock,
        ..
    } = state;
    let Some(Backend::Headless(headless)) = backend else {
        return Ok(false);
    };
    let Some(target) = headless.outputs.get_mut(index) else {
        return Ok(false);
    };
    let mut parts = render::Parts {
        scene,
        windows,
        assets,
        lock: lock.as_ref(),
        depth: 0,
    };
    target
        .texture
        .render(&mut headless.renderer, &mut parts, &view)
}

/// The pixels of a row of the screen texture of the output at an index,
/// as the last frame left them, from `x` on.
#[cfg(test)]
pub(crate) fn screen_row(
    state: &mut State,
    index: usize,
    y: i32,
    (x, width): (i32, i32),
) -> Vec<[u8; 4]> {
    use smithay::{backend::renderer::ExportMem, utils::Rectangle};
    let Some(Backend::Headless(headless)) = &mut state.backend else {
        panic!("a headless backend");
    };
    let output = &headless.outputs[index];
    let texture = output.texture.texture().expect("a frame").clone();
    let at = Rectangle::new((x, y).into(), (width, 1).into());
    let gles = &mut headless.renderer;
    let mapping = gles
        .copy_texture(&texture, at, smithay::backend::allocator::Fourcc::Abgr8888)
        .expect("a copy");
    let rgba = gles.map_texture(&mapping).expect("a mapping");
    rgba.as_chunks::<4>().0.to_vec()
}

#[cfg(test)]
mod guard;
#[cfg(test)]
mod off_and_on;

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::testing::Core;

    #[test]
    fn output_specs_parse() {
        assert_eq!(
            parse_specs("1280x800@1.5,1920x1080+1280+0#desk").unwrap(),
            vec![
                Spec {
                    size: (1280, 800),
                    scale: 1.5,
                    position: None,
                    serial: String::new()
                },
                Spec {
                    size: (1920, 1080),
                    scale: 1.0,
                    position: Some((1280, 0)),
                    serial: "desk".into()
                },
            ]
        );
        assert_eq!(
            parse_spec("640x480@2+-640+10").unwrap().position,
            Some((-640, 10))
        );
        assert!(parse_spec("1638x1638@0.1").is_ok(), "16380 logical");
        for bad in [
            "",
            "1280",
            "1280x",
            "0x800",
            "1280x800@0",
            "1280x800+5",
            "axb",
            "16384x16384@0.1",
            "1700x1700@0.1",
        ] {
            assert!(parse_spec(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn other_backends_refuse_virtual_outputs() {
        let mut core = Core::new();
        core.add_output("test-1", (64, 48));
        let mut wm = core.named("wm");
        for (method, params) in [
            ("output.add", json!({"spec": "64x48"})),
            ("output.remove", json!({"output": "test-1"})),
        ] {
            let (_, error) = wm.fails(&mut core, method, params);
            assert!(error.contains(ONLY_HEADLESS), "{method}: {error}");
        }
    }

    #[test]
    fn virtual_outputs_come_go_and_change() {
        let mut core = Core::with_renderer();
        let mut wm = core.named("wm");
        let first = wm.ok(&mut core, "output.add", json!({"spec": "64x48"}));
        assert_eq!(first["name"], "HEADLESS-1");
        let second = wm.ok(&mut core, "output.add", json!({"spec": "32x32@2+0+48"}));
        assert_eq!(
            (second["position"].clone(), second["size"].clone()),
            (json!([0, 48]), json!([16, 16]))
        );
        let scaled = json!({"output": "HEADLESS-1", "scale": 2.0, "transform": "90"});
        let info = wm.ok(&mut core, "output.configure", scaled);
        assert_eq!(info["size"], json!([24, 32]));
        wm.ok(&mut core, "output.remove", json!({"output": "HEADLESS-2"}));
        let (_, error) = wm.fails(&mut core, "output.remove", json!({"output": "HEADLESS-1"}));
        assert!(error.contains("last output"), "{error}");
        render_all(&mut core.state);
    }

    /// rmsr2-2: a virtual output of the headless backend gets a name that
    /// never comes back (`HEADLESS-n` counts up). Its removal leaves no
    /// default camera, and no overlay root once the client removed its
    /// node there, which stays its own until then: the scene holds what
    /// it held before, after any number of them.
    #[test]
    fn a_removed_output_whose_name_never_returns_leaves_nothing_held() {
        let mut core = Core::with_renderer();
        let mut wm = core.named("wm");
        wm.ok(&mut core, "output.add", json!({"spec": "64x48"}));
        let start = core.state.scene.held();
        for _ in 0..5 {
            let added = wm.ok(&mut core, "output.add", json!({"spec": "32x32+64+0"}));
            let name = added["name"].as_str().unwrap().to_owned();
            let badge = json!({"id": format!("badge-{name}"), "kind": "rect",
                "parent": format!("screen:{name}"), "props": {"size": [8.0, 8.0]}});
            let commands = json!({"commands": [{"create": badge}]});
            wm.ok(&mut core, "scene.apply", commands);
            wm.ok(&mut core, "output.remove", json!({"output": name}));
            let id = format!("badge-{name}");
            let moved = json!({"commands": [{"move": {"id": id, "index": 0}}]});
            wm.ok(&mut core, "scene.apply", moved);
            let gone = json!({"commands": [{"remove": {"id": id}}]});
            wm.ok(&mut core, "scene.apply", gone);
        }
        assert_eq!(core.state.scene.held(), start);
    }

    /// D43: an output whose name can come back (a replug of a connector)
    /// keeps its overlay root, the nodes of the clients on it and its
    /// default camera when it goes.
    #[test]
    fn a_removed_output_whose_name_can_return_keeps_its_overlay() {
        let mut core = Core::new();
        core.add_output("test-1", (64, 48));
        let output = core.add_output("DP-1", (64, 48));
        let mut wm = core.named("wm");
        let badge = json!({"id": "badge", "kind": "rect", "parent": "screen:DP-1",
            "props": {"size": [8.0, 8.0]}});
        wm.ok(
            &mut core,
            "scene.apply",
            json!({"commands": [{"create": badge}]}),
        );
        let start = core.state.scene.held();
        core.state.remove_output(&output);
        assert_eq!(core.state.scene.held(), start);
        let found = wm.ok(&mut core, "scene.query", json!({"selector": "id:badge"}));
        assert_eq!(found[0]["parent"], "screen:DP-1", "{found}");
    }

    /// The display of smithay panics while it holds its global lock, and
    /// poisons it for every later renderer, when a thread finds a display
    /// whose last user just went. The display stays for the process.
    #[test]
    fn the_display_outlives_the_renderers_that_use_it() {
        let renderer = Headless::new().expect("a software renderer");
        let shared = super::shared_display().expect("the display of the renderer");
        let display = std::sync::Arc::downgrade(&shared.get_display_handle());
        drop((renderer, shared));
        assert!(
            display.upgrade().is_some(),
            "the last renderer closed the display"
        );
    }
}
