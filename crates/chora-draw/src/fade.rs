//! The desktop and the windows fade to gray behind a dialog that asks for
//! an answer, as in XP: each program fades the root groups that it owns.

use std::{
    io,
    time::{Duration, Instant},
};

use chora_scene::{Command, PropsUpdate, ShaderEffect, Uniform};

use crate::theme::{Rect, Theme};

/// How long the desktop takes to turn gray, as in XP.
pub const TIME: Duration = Duration::from_millis(1500);

/// Mixes the picture with its gray and darkens it a little.
const SHADER: &str = "precision mediump float;
uniform sampler2D tex;
uniform float alpha;
uniform float amount;
varying vec2 v_uv;

void main() {
    vec4 color = texture2D(tex, v_uv);
    float gray = dot(color.rgb, vec3(0.299, 0.587, 0.114));
    vec3 rgb = mix(color.rgb, vec3(gray), amount) * (1.0 - 0.15 * amount);
    gl_FragColor = vec4(rgb, color.a) * alpha;
}
";

/// The fade of some root groups.
#[derive(Default)]
pub struct Fade {
    /// The shader in the cache of the theme.
    shader: Option<String>,
    /// When it began, while the groups are gray.
    start: Option<Instant>,
}

impl Fade {
    /// Starts the fade.
    ///
    /// # Errors
    ///
    /// The shader cannot be written into the cache: nothing turns gray.
    pub fn start(&mut self, theme: &mut Theme, now: Instant) -> io::Result<()> {
        if self.shader.is_none() {
            let path = theme.cache_file("fade.frag", SHADER)?;
            self.shader = Some(path.to_string_lossy().into_owned());
        }
        self.start = Some(now);
        Ok(())
    }

    /// Turns the groups gray from now on, or gives them their colors back.
    /// Without the shader they stay in color.
    pub fn set(&mut self, theme: &mut Theme, gray: bool, groups: &[&str]) -> Vec<Command> {
        if gray == self.on() {
            return Vec::new();
        }
        if !gray {
            return self.end(groups);
        }
        if let Err(err) = self.start(theme, chora_kit::clock::now()) {
            chora_kit::runtime::report("draw", &format!("the shader of the fade: {err}"));
        }
        Vec::new()
    }

    /// Whether the groups are gray or turn so.
    #[must_use]
    pub fn on(&self) -> bool {
        self.start.is_some()
    }

    /// Whether the groups still fade.
    #[must_use]
    pub fn runs(&self, now: Instant) -> bool {
        (self.start).is_some_and(|start| now.saturating_duration_since(start) < TIME)
    }

    /// The groups at a time of the fade. The gray starts at the origin of
    /// the scene; areas left of or above it stay in color.
    #[must_use]
    pub fn frame(&self, groups: &[&str], areas: &[Rect], now: Instant) -> Vec<Command> {
        let (Some(shader), Some(start)) = (&self.shader, self.start) else {
            return Vec::new();
        };
        let time = now.saturating_duration_since(start).as_secs_f64() / TIME.as_secs_f64();
        let size = areas.iter().fold([1.0_f64; 2], |[w, h], [x, y, aw, ah]| {
            [w.max(f64::from(x + aw)), h.max(f64::from(y + ah))]
        });
        let gray = ShaderEffect {
            shader: shader.clone(),
            uniforms: [("amount".into(), Uniform::Float(time.min(1.0)))].into(),
        };
        let gray = |id: &&str| look(id, Some(size), vec![gray.clone()]);
        groups.iter().map(gray).collect()
    }

    /// The colors come back.
    pub fn end(&mut self, groups: &[&str]) -> Vec<Command> {
        if self.start.take().is_none() {
            return Vec::new();
        }
        groups.iter().map(|id| look(id, None, Vec::new())).collect()
    }
}

fn look(id: &str, size: Option<[f64; 2]>, effects: Vec<ShaderEffect>) -> Command {
    Command::Update {
        id: id.into(),
        props: PropsUpdate {
            size,
            effects: Some(effects),
            ..PropsUpdate::default()
        },
    }
}
