//! The raw GL calls of layers: the program of meshes, the programs of
//! effects, and drawing a texture through triangles with one of them.
//!
//! GL calls are `unsafe`; this module is the one place with them. The other
//! `unsafe` code writes into shm buffers, in `shm`. The state that changes
//! here goes back to what Smithay sets before its own draws: its draw calls
//! bind their program, texture and arrays each time.
#![allow(unsafe_code)]

use std::{
    collections::{BTreeMap, HashMap},
    ffi::CString,
    sync::{Arc, Mutex, OnceLock, PoisonError},
    time::{Duration, Instant, SystemTime},
};

use chora_scene::Uniform;

pub mod backdrop;
use smithay::{
    backend::{
        egl::{
            EGLContext, EGLDisplay, context::ContextPriority, display::EGLDisplayHandle, ffi::egl,
            get_proc_address,
        },
        renderer::{
            Color32F, Frame,
            gles::{Capability, GlesError, GlesFrame, GlesRenderer, ffi},
            multigpu::gbm::Error as GbmError,
        },
    },
    utils::{Physical, Rectangle},
};

/// A renderer whose GL context tells of a reset of the GPU: with a plain
/// context, Mesa ends the process at the first draw after a reset took it.
/// A plain context where EGL has none that tells.
pub fn renderer(display: &EGLDisplay, priority: ContextPriority) -> Result<GlesRenderer, GbmError> {
    let context = if let Some(context) = telling_context(display, priority) {
        context
    } else {
        tracing::warn!("a reset of the GPU ends the session: no GL context that tells of one");
        EGLContext::new_with_priority(display, priority)?
    };
    // SAFETY: the renderer alone uses the context, on one thread.
    Ok(unsafe { GlesRenderer::new(context) }?)
}

/// A context of [`telling_context`], which smithay does not destroy: it
/// goes with the user data of its [`EGLContext`], when nothing uses it any
/// more, and before the display closes.
struct Owned(Arc<EGLDisplayHandle>, egl::types::EGLContext);

impl Drop for Owned {
    fn drop(&mut self) {
        let (none, display) = (egl::NO_SURFACE, self.0.handle);
        // SAFETY: the display is open, and nothing uses the context.
        unsafe {
            if egl::GetCurrentContext() == self.1 {
                egl::MakeCurrent(display, none, none, egl::NO_CONTEXT);
            }
            egl::DestroyContext(display, self.1);
        }
    }
}

/// A GLES context that is lost on a reset of the GPU and tells it.
/// `None` where EGL cannot make one. The config only describes the
/// context for smithay, which makes no EGL surface with it.
fn telling_context(display: &EGLDisplay, priority: ContextPriority) -> Option<EGLContext> {
    let attributes = telling_attributes(display, priority)?;
    let handle = display.get_display_handle();
    let (open, any, unshared) = (handle.handle, egl::NO_CONFIG_KHR, egl::NO_CONTEXT);
    let (mut config, mut count) = (std::ptr::null(), 0);
    // SAFETY: the display is open, and `config` takes one config.
    unsafe { egl::GetConfigs(open, &raw mut config, 1, &raw mut count) };
    // SAFETY: the display is open, and NONE ends the attributes.
    let raw = unsafe { egl::CreateContext(open, any, unshared, attributes.as_ptr()) };
    if raw == egl::NO_CONTEXT {
        return None;
    }
    let owned = Owned(handle.clone(), raw);
    if count < 1 {
        return None;
    }
    // SAFETY: the display, its config and its context are valid.
    let context = unsafe { EGLContext::from_raw(open, config, raw) }.ok()?;
    context.user_data().insert_if_missing(|| owned);
    Some(context)
}

/// The attributes of [`telling_context`]; `None` where EGL lacks one that
/// it needs.
#[expect(
    clippy::cast_possible_wrap,
    reason = "EGL names its attributes with an unsigned type and takes them as signed ones"
)]
fn telling_attributes(display: &EGLDisplay, priority: ContextPriority) -> Option<Vec<i32>> {
    let has = |name: &str| display.extensions().iter().any(|e| e == name);
    if !has("EGL_EXT_create_context_robustness") || !has("EGL_KHR_no_config_context") {
        return None;
    }
    let mut attributes = vec![
        egl::CONTEXT_CLIENT_VERSION,
        2,
        egl::CONTEXT_OPENGL_RESET_NOTIFICATION_STRATEGY_EXT,
        egl::LOSE_CONTEXT_ON_RESET_EXT,
    ];
    if has("EGL_IMG_context_priority") {
        attributes.extend([egl::CONTEXT_PRIORITY_LEVEL_IMG, priority.into()]);
    }
    attributes.push(egl::NONE);
    Some(attributes.into_iter().map(|a| a as i32).collect())
}

/// Whether a reset of the GPU took the context of a renderer: nothing
/// that it draws shows any more.
pub fn is_lost(gles: &mut GlesRenderer) -> bool {
    type Status = unsafe extern "system" fn() -> ffi::types::GLenum;
    static STATUS: OnceLock<Option<Status>> = OnceLock::new();
    let status = *STATUS.get_or_init(|| {
        let named = ["glGetGraphicsResetStatusEXT", "glGetGraphicsResetStatusKHR"].map(|name| {
            // SAFETY: EGL is loaded, since a renderer lives.
            unsafe { get_proc_address(name) }
        });
        let found = named.into_iter().find(|address| !address.is_null())?;
        // SAFETY: the address is that of a function of this type.
        Some(unsafe { std::mem::transmute::<*const std::ffi::c_void, Status>(found) })
    });
    status.is_some_and(|status| {
        // SAFETY: the renderer made its context current for this call.
        let told = gles.with_context(|_| unsafe { status() });
        told.is_ok_and(|told| told != ffi::NO_ERROR)
    })
}

/// The largest side of a texture that the GL of a renderer takes.
pub fn max_texture_size(gles: &mut GlesRenderer) -> Option<i32> {
    integer(gles, ffi::MAX_TEXTURE_SIZE).filter(|side| *side > 0)
}

/// A value of the GL of a renderer that is one integer.
pub fn integer(gles: &mut GlesRenderer, name: ffi::types::GLenum) -> Option<i32> {
    let value = gles.with_context(|gl| {
        let mut value = 0;
        // SAFETY: the callers name values of one integer.
        unsafe { gl.GetIntegerv(name, &raw mut value) };
        value
    });
    value.ok()
}

/// Whether the GL of a renderer runs in software, as llvmpipe, softpipe,
/// swrast or `SwiftShader` do, by its renderer string.
pub fn is_software(gles: &mut GlesRenderer) -> bool {
    let name = gles.with_context(|gl| {
        // SAFETY: RENDERER gives a static string of the context or null.
        let text = unsafe { gl.GetString(ffi::RENDERER) };
        if text.is_null() {
            return String::new();
        }
        // SAFETY: a non-null RENDERER string ends with a nul.
        let name = unsafe { std::ffi::CStr::from_ptr(text.cast()) };
        name.to_string_lossy().to_lowercase()
    });
    name.is_ok_and(|n| {
        ["llvmpipe", "softpipe", "swrast", "swiftshader"]
            .iter()
            .any(|soft| n.contains(soft))
    })
}

/// The largest shader file.
const MAX_SOURCE: u64 = 64 << 10;

/// A linked program with the locations of its inputs.
#[derive(Clone, Copy, Debug)]
pub struct Program {
    id: ffi::types::GLuint,
    position: ffi::types::GLint,
    uv: ffi::types::GLint,
    tex: ffi::types::GLint,
    alpha: ffi::types::GLint,
    size: ffi::types::GLint,
    time: ffi::types::GLint,
}

impl Program {
    /// The GL name of the program.
    pub fn id(&self) -> ffi::types::GLuint {
        self.id
    }

    /// Whether the shader reads the clock, so that its picture changes
    /// without any input changing.
    pub fn reads_time(&self) -> bool {
        self.time >= 0
    }
}

/// The vertex shader of all programs. The z of a position is no depth: it
/// says how far the vertex is faded, from 0 to 1.
const VERTEX: &str = "
attribute vec4 position;
attribute vec2 uv;
varying vec2 v_uv;
varying float v_fade;
void main() {
    gl_Position = vec4(position.xy, 0.0, position.w);
    v_uv = uv;
    v_fade = position.z;
}
";

/// The fragment shader of a plain mesh. Where a pixel covers clearly more
/// than one pixel of the texture, as on a slanted plane, it shows the mean
/// of four places in it. `beyond` is the part of a step of one pixel that
/// the linear filter leaves out. All other pixels take one sample, which
/// keeps them sharp and cheap on a software renderer.
const PLAIN: &str = "
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
uniform sampler2D tex;
uniform float alpha;
uniform vec2 size;
varying vec2 v_uv;
varying float v_fade;
vec2 beyond(vec2 step, float texels) {
    return step * (1.0 - 1.0 / max(texels, 1.0));
}
void main() {
    vec2 across = dFdx(v_uv);
    vec2 down = dFdy(v_uv);
    vec2 texels = vec2(length(across * size), length(down * size));
    vec4 color;
    if (max(texels.x, texels.y) < 1.2) {
        color = texture2D(tex, v_uv);
    } else {
        across = beyond(across, texels.x);
        down = beyond(down, texels.y);
        color = 0.25 * (texture2D(tex, v_uv + 0.125 * across + 0.375 * down)
            + texture2D(tex, v_uv - 0.375 * across + 0.125 * down)
            + texture2D(tex, v_uv + 0.375 * across - 0.125 * down)
            + texture2D(tex, v_uv - 0.125 * across - 0.375 * down));
    }
    gl_FragColor = color * alpha * (1.0 - v_fade);
}
";

/// The built-in pass of rounded corners, borders and clips: it keeps the
/// texture inside a rounded box of the size of the texture, and draws a
/// border along the inner edge of the box. `radius` and `border_width` are
/// in pixels of the texture, `border_color` is premultiplied.
const SHAPE: &str = "
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
uniform sampler2D tex;
uniform float alpha;
uniform vec2 size;
uniform float radius;
uniform float border_width;
uniform vec4 border_color;
varying vec2 v_uv;
float box(vec2 p, vec2 half_size, float r) {
    vec2 q = abs(p) - half_size + vec2(r);
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}
void main() {
    vec2 half_size = size * 0.5;
    float r = min(radius, min(half_size.x, half_size.y));
    float d = box(v_uv * size - half_size, half_size, r);
    vec4 color = texture2D(tex, v_uv);
    if (border_width > 0.0) {
        color = mix(border_color, color, clamp(0.5 - (d + border_width), 0.0, 1.0));
    }
    gl_FragColor = color * clamp(0.5 - d, 0.0, 1.0) * alpha;
}
";

/// The built-in pass of a shader node without its shader that reads one
/// node texture: the texture over the color of the node.
const PICTURE: &str = "
precision mediump float;
uniform sampler2D tex;
uniform sampler2D picture;
uniform float alpha;
varying vec2 v_uv;
void main() {
    vec4 over = texture2D(picture, v_uv);
    gl_FragColor = (over + texture2D(tex, v_uv) * (1.0 - over.a)) * alpha;
}
";

/// What a draw call draws: triangles with clip positions and texture
/// coordinates, a texture, and the inputs of the program.
pub struct Draw<'a> {
    /// Four numbers per vertex: x, y, the fade and w.
    pub clip: &'a [f32],
    /// Two numbers per vertex.
    pub uv: &'a [f32],
    pub indices: &'a [u16],
    pub texture: ffi::types::GLuint,
    pub alpha: f32,
    /// The size of the texture in pixels.
    pub size: [f32; 2],
    /// The uniforms of an effect.
    pub uniforms: Option<&'a BTreeMap<String, Uniform>>,
    /// More textures by the names of their samplers, for the node
    /// textures of a shader node.
    pub textures: &'a [(String, ffi::types::GLuint)],
    /// The `time` of the shader: of a recording that steps it, or the
    /// time since the start for `None`.
    pub seconds: Option<f32>,
}

/// Draws triangles with a program into the target of a frame.
///
/// Smithay's instanced draws leave divisors on attribute indices.
///
/// Samples past an edge take the edge, not the opposite side.
pub fn draw(
    frame: &mut GlesFrame<'_, '_>,
    program: &Program,
    call: &Draw<'_>,
) -> Result<(), GlesError> {
    let instancing = frame.capabilities().contains(&Capability::Instancing);
    let count = i32::try_from(call.indices.len()).unwrap_or(0);
    let seconds =
        (call.seconds).unwrap_or_else(|| shader_seconds(START.get_or_init(Instant::now).elapsed()));
    frame.with_context(|gl| unsafe {
        // SAFETY: the arrays outlive the draw call; see the module notes.
        gl.UseProgram(program.id);
        gl.ActiveTexture(ffi::TEXTURE0);
        gl.BindTexture(ffi::TEXTURE_2D, call.texture);
        for parameter in [ffi::TEXTURE_MIN_FILTER, ffi::TEXTURE_MAG_FILTER] {
            gl.TexParameteri(ffi::TEXTURE_2D, parameter, ffi::LINEAR.cast_signed());
        }
        for parameter in [ffi::TEXTURE_WRAP_S, ffi::TEXTURE_WRAP_T] {
            gl.TexParameteri(ffi::TEXTURE_2D, parameter, ffi::CLAMP_TO_EDGE.cast_signed());
        }
        gl.Uniform1i(program.tex, 0);
        gl.Uniform1f(program.alpha, call.alpha);
        gl.Uniform2f(program.size, call.size[0], call.size[1]);
        gl.Uniform1f(program.time, seconds);
        for (name, value) in call.uniforms.into_iter().flatten() {
            set_uniform(gl, program.id, name, value);
        }
        bind_textures(gl, program.id, call.textures);
        gl.BindBuffer(ffi::ARRAY_BUFFER, 0);
        let attributes = [(program.position, 4, call.clip), (program.uv, 2, call.uv)];
        for (attribute, size, data) in attributes {
            let Ok(index) = u32::try_from(attribute) else {
                continue;
            };
            gl.EnableVertexAttribArray(index);
            if instancing {
                gl.VertexAttribDivisor(index, 0);
            }
            gl.VertexAttribPointer(index, size, ffi::FLOAT, ffi::FALSE, 0, data.as_ptr().cast());
        }
        gl.DrawElements(
            ffi::TRIANGLES,
            count,
            ffi::UNSIGNED_SHORT,
            call.indices.as_ptr().cast(),
        );
        for attribute in [program.position, program.uv] {
            if let Ok(index) = u32::try_from(attribute) {
                gl.DisableVertexAttribArray(index);
            }
        }
        for unit in 1..=u32::try_from(call.textures.len()).unwrap_or(0) {
            gl.ActiveTexture(ffi::TEXTURE0 + unit);
            gl.BindTexture(ffi::TEXTURE_2D, 0);
        }
        gl.ActiveTexture(ffi::TEXTURE0);
        gl.BindTexture(ffi::TEXTURE_2D, 0);
    })
}

/// Draws as [`draw`], once into each window of the target, so that the
/// pixels outside of them stay as they were, and gives the scissor of the
/// frame back. The damage tracker of Smithay clears its damage and nothing
/// else; a translucent draw past it blends over the frame before.
pub fn draw_within(
    frame: &mut GlesFrame<'_, '_>,
    program: &Program,
    call: &Draw<'_>,
    windows: &[backdrop::Window],
) -> Result<(), GlesError> {
    let viewport = backdrop::viewport(frame)?;
    let mut result = Ok(());
    for [x, y, w, h] in windows {
        // SAFETY: a plain state change on the current context.
        frame.with_context(|gl| unsafe { gl.Scissor(*x, *y, *w, *h) })?;
        result = result.and(draw(frame, program, call));
    }
    let [x, y, w, h] = viewport;
    // SAFETY: as above.
    frame.with_context(|gl| unsafe { gl.Scissor(x, y, w, h) })?;
    result
}

/// Sets alpha 1 in rectangles of the target of a frame and keeps their
/// colors.
pub fn make_opaque(
    frame: &mut GlesFrame<'_, '_>,
    at: &[Rectangle<i32, Physical>],
) -> Result<(), GlesError> {
    // SAFETY: plain GL calls on the current context.
    frame.with_context(|gl| unsafe {
        gl.ColorMask(ffi::FALSE, ffi::FALSE, ffi::FALSE, ffi::TRUE);
    })?;
    let cleared = frame.clear(Color32F::new(0.0, 0.0, 0.0, 1.0), at);
    // SAFETY: as above.
    frame.with_context(|gl| unsafe {
        gl.ColorMask(ffi::TRUE, ffi::TRUE, ffi::TRUE, ffi::TRUE);
    })?;
    cleared
}

/// Binds more textures to the units after 0 and points their samplers at
/// them; a name that the shader lacks does nothing.
unsafe fn bind_textures(
    gl: &ffi::Gles2,
    program: ffi::types::GLuint,
    textures: &[(String, ffi::types::GLuint)],
) {
    for ((name, texture), unit) in textures.iter().zip(1u32..) {
        let Ok(cname) = CString::new(name.as_str()) else {
            continue;
        };
        // SAFETY: plain GL calls on the current context.
        unsafe {
            gl.ActiveTexture(ffi::TEXTURE0 + unit);
            gl.BindTexture(ffi::TEXTURE_2D, *texture);
            for parameter in [ffi::TEXTURE_MIN_FILTER, ffi::TEXTURE_MAG_FILTER] {
                gl.TexParameteri(ffi::TEXTURE_2D, parameter, ffi::LINEAR.cast_signed());
            }
            for parameter in [ffi::TEXTURE_WRAP_S, ffi::TEXTURE_WRAP_T] {
                gl.TexParameteri(ffi::TEXTURE_2D, parameter, ffi::CLAMP_TO_EDGE.cast_signed());
            }
            let location = gl.GetUniformLocation(program, cname.as_ptr());
            gl.Uniform1i(location, unit.cast_signed());
        }
    }
    // SAFETY: as above.
    unsafe { gl.ActiveTexture(ffi::TEXTURE0) };
}

/// The time of the `time` uniform starts with the first draw.
static START: OnceLock<Instant> = OnceLock::new();

/// The value of the `time` uniform: it starts at 0 again each hour, since
/// a float that counts days moves in steps longer than a frame.
#[expect(
    clippy::cast_possible_truncation,
    reason = "GL takes 32-bit floats, which hold an hour in steps under a millisecond"
)]
fn shader_seconds(elapsed: Duration) -> f32 {
    (elapsed.as_secs_f64() % 3600.0) as f32
}

/// Sets a uniform of an effect by name; a name that the shader lacks does
/// nothing.
unsafe fn set_uniform(gl: &ffi::Gles2, program: ffi::types::GLuint, name: &str, value: &Uniform) {
    let Ok(cname) = CString::new(name) else {
        return;
    };
    #[allow(clippy::cast_possible_truncation, reason = "GL takes 32-bit floats")]
    let values: Vec<f32> = value.values().iter().map(|v| *v as f32).collect();
    // SAFETY: plain GL calls on the current context.
    unsafe {
        let location = gl.GetUniformLocation(program, cname.as_ptr());
        match values[..] {
            [x] => gl.Uniform1f(location, x),
            [x, y] => gl.Uniform2f(location, x, y),
            [x, y, z] => gl.Uniform3f(location, x, y, z),
            [x, y, z, w] => gl.Uniform4f(location, x, y, z, w),
            _ => {}
        }
    }
}

/// The program of plain meshes of the EGL context of a frame, compiled on
/// first use.
pub fn plain_program(frame: &mut GlesFrame<'_, '_>) -> Result<Program, GlesError> {
    if let Some(program) = frame.egl_context().user_data().get::<Program>() {
        return Ok(*program);
    }
    let program = frame
        .with_context(|gl| unsafe { compile(gl, &with_derivatives(PLAIN.to_owned())) })?
        .map_err(|_| GlesError::ShaderCompileError)?;
    frame
        .egl_context()
        .user_data()
        .insert_if_missing_threadsafe(|| program);
    Ok(program)
}

/// The built-in programs of passes of an EGL context, by their source.
type BuiltIn = Mutex<HashMap<&'static str, Program>>;

/// The program of the built-in shader `source`, compiled on first use.
fn built_in(gles: &mut GlesRenderer, source: &'static str) -> Result<Program, String> {
    let known = |gles: &GlesRenderer, new: Option<Program>| {
        let context = gles.egl_context().user_data();
        let programs = context.get_or_insert_threadsafe(BuiltIn::default);
        let mut programs = programs.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(program) = new {
            programs.insert(source, program);
        }
        programs.get(source).copied()
    };
    if let Some(program) = known(gles, None) {
        return Ok(program);
    }
    let built = gles.with_context(|gl| {
        // SAFETY: the renderer made its context current for this call.
        unsafe { compile(gl, source) }
    });
    let program = built.map_err(|e| e.to_string())??;
    known(gles, Some(program));
    Ok(program)
}

/// The built-in program of rounded corners, borders and clips.
pub fn shape_program(gles: &mut GlesRenderer) -> Result<Program, String> {
    built_in(gles, SHAPE)
}

/// The built-in program of the picture of a shader node without its
/// shader.
pub fn picture_program(gles: &mut GlesRenderer) -> Result<Program, String> {
    built_in(gles, PICTURE)
}

/// The programs of effects of an EGL context by path, with the time of
/// the file that they came from.
type EffectPrograms = Mutex<HashMap<String, (Option<SystemTime>, Option<Program>)>>;

/// The program of an effect, compiled again when its file changed. A file
/// that fails keeps the last program that worked, and returns the error
/// once as well.
pub fn effect_program(gles: &mut GlesRenderer, path: &str) -> (Option<Program>, Option<String>) {
    let modified = std::fs::metadata(path).and_then(|m| m.modified()).ok();
    let programs = gles
        .egl_context()
        .user_data()
        .get_or_insert_threadsafe(EffectPrograms::default);
    let cached = programs.lock().ok().and_then(|p| p.get(path).copied());
    if let Some((time, program)) = cached
        && time == modified
    {
        return (program, None);
    }
    let compiled = read_source(path).and_then(|source| {
        gles.with_context(|gl| unsafe { compile(gl, &source) })
            .map_err(|e| e.to_string())?
    });
    let old = cached.and_then(|(_, p)| p);
    let (program, error) = match compiled {
        Ok(program) => {
            if let Some(old) = old {
                let _ = gles.with_context(|gl| unsafe { gl.DeleteProgram(old.id) });
            }
            (Some(program), None)
        }
        Err(error) => (old, Some(format!("{path}: {error}"))),
    };
    let programs = gles
        .egl_context()
        .user_data()
        .get_or_insert_threadsafe(EffectPrograms::default);
    if let Ok(mut programs) = programs.lock() {
        programs.insert(path.into(), (modified, program));
    }
    (program, error)
}

/// Compiles the shader of an effect and drops it again, to check it.
pub fn check_effect(gles: &mut GlesRenderer, path: &str) -> Result<(), String> {
    let source = read_source(path)?;
    let program = gles
        .with_context(|gl| unsafe { compile(gl, &source) })
        .map_err(|e| e.to_string())?
        .map_err(|log| format!("{path}: {log}"))?;
    gles.with_context(|gl| unsafe { gl.DeleteProgram(program.id) })
        .map_err(|e| e.to_string())
}

/// Reads a shader file. A file of `/proc` claims 0 bytes, so the read
/// stops after the limit itself.
fn read_source(path: &str) -> Result<String, String> {
    let (file, _) = crate::images::open_file(path, MAX_SOURCE)?;
    let mut source = String::new();
    std::io::Read::read_to_string(&mut std::io::Read::take(file, MAX_SOURCE + 1), &mut source)
        .map_err(|e| format!("{path}: {e}"))?;
    if source.len() as u64 > MAX_SOURCE {
        return Err(format!("{path}: larger than {MAX_SOURCE} bytes"));
    }
    Ok(with_derivatives(source))
}

/// Enables `GL_OES_standard_derivatives` for a shader that uses `fwidth`,
/// `dFdx` or `dFdy` and does not enable it itself. On a driver
/// without the extension, `enable` gives a warning, not an error. The line
/// goes after the `#version` line, which must come first, also after
/// comments; GLSL ES 3.00 has the functions without the extension.
///
/// The version is the token after `#version`, also after a tab.
fn with_derivatives(source: String) -> String {
    let uses = ["fwidth", "dFdx", "dFdy"]
        .iter()
        .any(|f| source.contains(f));
    if !uses || source.contains("GL_OES_standard_derivatives") {
        return source;
    }
    let line = "#extension GL_OES_standard_derivatives : enable\n";
    let version = source
        .match_indices("#version")
        .map(|(i, _)| i)
        .find(|&i| i == 0 || source[..i].trim_end_matches([' ', '\t']).ends_with('\n'));
    let Some(start) = version else {
        return format!("{line}{source}");
    };
    let end = source[start..]
        .find('\n')
        .map_or(source.len(), |n| start + n + 1);
    let token = source[start + "#version".len()..end]
        .split_whitespace()
        .next();
    if token != Some("100") {
        return source;
    }
    let (head, rest) = source.split_at(end);
    let newline = if head.ends_with('\n') { "" } else { "\n" };
    format!("{head}{newline}{line}{rest}")
}

/// Compiles and links a fragment shader with the vertex shader of meshes.
/// Returns the log of the compiler on an error.
///
/// -1 is the location of an unknown name.
unsafe fn compile(gl: &ffi::Gles2, fragment: &str) -> Result<Program, String> {
    // SAFETY: plain GL calls on the current context with valid strings.
    unsafe {
        let vertex = shader(gl, ffi::VERTEX_SHADER, VERTEX)?;
        let fragment = match shader(gl, ffi::FRAGMENT_SHADER, fragment) {
            Ok(fragment) => fragment,
            Err(log) => {
                gl.DeleteShader(vertex);
                return Err(log);
            }
        };
        let program = gl.CreateProgram();
        gl.AttachShader(program, vertex);
        gl.AttachShader(program, fragment);
        gl.LinkProgram(program);
        gl.DeleteShader(vertex);
        gl.DeleteShader(fragment);
        let mut ok = 0;
        gl.GetProgramiv(program, ffi::LINK_STATUS, &raw mut ok);
        if ok == 0 {
            let log = info_log(gl, program, false);
            gl.DeleteProgram(program);
            return Err(log);
        }
        let location = |name: &str, uniform: bool| {
            let Ok(name) = CString::new(name) else {
                return -1;
            };
            if uniform {
                gl.GetUniformLocation(program, name.as_ptr())
            } else {
                gl.GetAttribLocation(program, name.as_ptr())
            }
        };
        Ok(Program {
            id: program,
            position: location("position", false),
            uv: location("uv", false),
            tex: location("tex", true),
            alpha: location("alpha", true),
            size: location("size", true),
            time: location("time", true),
        })
    }
}

/// Compiles one shader, or returns the log of the compiler.
unsafe fn shader(gl: &ffi::Gles2, kind: ffi::types::GLenum, source: &str) -> Result<u32, String> {
    let source = CString::new(source).map_err(|_| "a nul in the shader".to_string())?;
    // SAFETY: plain GL calls on the current context with a valid string.
    unsafe {
        let shader = gl.CreateShader(kind);
        gl.ShaderSource(shader, 1, &source.as_ptr(), std::ptr::null());
        gl.CompileShader(shader);
        let mut ok = 0;
        gl.GetShaderiv(shader, ffi::COMPILE_STATUS, &raw mut ok);
        if ok == 0 {
            let log = info_log(gl, shader, true);
            gl.DeleteShader(shader);
            return Err(log);
        }
        Ok(shader)
    }
}

/// The info log of a shader or a program.
unsafe fn info_log(gl: &ffi::Gles2, object: u32, shader: bool) -> String {
    let mut buffer = vec![0u8; 4096];
    let mut length = 0;
    // SAFETY: the buffer holds as many bytes as GL may write.
    unsafe {
        let size = i32::try_from(buffer.len()).unwrap_or(0);
        if shader {
            gl.GetShaderInfoLog(object, size, &raw mut length, buffer.as_mut_ptr().cast());
        } else {
            gl.GetProgramInfoLog(object, size, &raw mut length, buffer.as_mut_ptr().cast());
        }
    }
    buffer.truncate(usize::try_from(length).unwrap_or(0));
    String::from_utf8_lossy(&buffer).trim().to_string()
}

/// A name that GL has free for a framebuffer, given back at once: it grows
/// with the framebuffers that exist.
#[cfg(test)]
pub fn free_framebuffer(gles: &mut smithay::backend::renderer::gles::GlesRenderer) -> u32 {
    let mut name = 0;
    let done = gles.with_context(|gl| {
        // SAFETY: GL writes one name to a u32 and reads it back.
        unsafe {
            gl.GenFramebuffers(1, &raw mut name);
            gl.DeleteFramebuffers(1, &raw const name);
        }
    });
    done.expect("a context");
    name
}

#[cfg(test)]
mod tests {
    use super::{MAX_SOURCE, read_source, shader_seconds, with_derivatives};

    use std::time::Duration;

    #[test]
    fn the_time_of_a_shader_moves_with_each_frame_after_days() {
        let days = Duration::from_secs(300_000);
        let step = shader_seconds(days + Duration::from_millis(16)) - shader_seconds(days);
        assert!((step - 0.016).abs() < 0.001, "a frame is {step} s");
    }

    /// The periods of the rings and bars of the looks, in seconds.
    #[test]
    fn a_ring_does_not_jump_when_the_time_of_a_shader_starts_again() {
        for period in [1.2, 2.0, 2.4] {
            let phase = |millis| shader_seconds(Duration::from_millis(millis)) / period;
            let turn = phase(3_600_008).fract() - phase(3_599_992).fract();
            let whole = turn - turn.round();
            assert!((whole - 0.016 / period).abs() < 0.001, "{period} s: {turn}");
        }
    }

    /// A file of `/proc` claims 0 bytes and passes the size check; the
    /// read stops after the limit all the same (#31).
    /// Not `unwrap_err`: on a failure it would print the whole file.
    #[test]
    fn a_proc_file_reads_no_more_than_the_limit() {
        let path = "/proc/self/smaps";
        assert!(std::fs::read(path).unwrap().len() as u64 > MAX_SOURCE);
        let Err(err) = read_source(path) else {
            panic!("the read must stop at the limit");
        };
        assert!(err.contains("larger than"), "{err}");
    }

    #[test]
    fn derivatives_come_after_the_version() {
        let plain = "void main() {}".to_string();
        assert_eq!(with_derivatives(plain.clone()), plain);
        let edge = "float e = fwidth(x);".to_string();
        assert!(with_derivatives(edge).starts_with("#extension GL_OES_standard_derivatives"));
        let versioned = "#version 100\nfloat e = dFdx(x);".to_string();
        assert_eq!(
            with_derivatives(versioned),
            "#version 100\n#extension GL_OES_standard_derivatives : enable\nfloat e = dFdx(x);"
        );
        let enabled = "#extension GL_OES_standard_derivatives : enable\nfwidth".to_string();
        assert_eq!(with_derivatives(enabled.clone()), enabled);
        let commented = "// MIT\n#version 100\nfwidth".to_string();
        assert_eq!(
            with_derivatives(commented),
            "// MIT\n#version 100\n#extension GL_OES_standard_derivatives : enable\nfwidth"
        );
        let es3 = "// MIT\n#version 300 es // was 100\nfwidth".to_string();
        assert_eq!(with_derivatives(es3.clone()), es3);
        let tab = "#version\t100\nfwidth".to_string();
        assert_eq!(
            with_derivatives(tab),
            "#version\t100\n#extension GL_OES_standard_derivatives : enable\nfwidth"
        );
    }
}
