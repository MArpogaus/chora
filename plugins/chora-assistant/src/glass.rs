//! The parts on the glass of the construct HUD as SVG for the pictures of
//! the host: keycaps and text in the four sizes, on the surfaces of
//! `chora_draw::glass`. A folder with a glass chat draws its island, card
//! and chat with it.
#![allow(
    clippy::many_single_char_names,
    reason = "x, y, w, h and r of shapes, as SVG names them"
)]

use std::fmt::Write as _;

pub use chora_draw::glass::{REACH, backdrop, paint, rect, rounded, shadow, surface};
use chora_draw::{text::escape, theme::Theme};
use chora_kit::glass::{KEY_GAP, KEY_HEIGHT, KEY_PAD, KEY_RADIUS, MONO, Material, SANS, Type};

/// The share of the size of Inter and of `DejaVu Sans Mono` above the
/// baseline and in the whole line box, for the baseline of a line.
const SANS_METRICS: (f64, f64) = (0.968_75, 1.210_937_5);
const MONO_METRICS: (f64, f64) = (0.928_222_7, 1.164_062_5);

/// A line of text in a role, its box at `[x, top]`, the line height of the
/// role; `weight` overrides the weight of the role, `end` puts the right
/// edge of the text at `x`.
#[derive(Clone, Copy)]
pub struct Line<'a> {
    pub text: &'a str,
    pub role: Type,
    pub weight: Option<u16>,
    pub color: [f64; 4],
}

impl<'a> Line<'a> {
    /// A line of `text` in `role`.
    #[must_use]
    pub fn new(text: &'a str, role: Type, color: [f64; 4]) -> Self {
        Self {
            text,
            role,
            weight: None,
            color,
        }
    }

    /// The same line in another weight.
    #[must_use]
    pub fn weight(mut self, weight: u16) -> Self {
        self.weight = Some(weight);
        self
    }

    fn shown(&self) -> String {
        if self.role.face().caps {
            self.text.to_uppercase()
        } else {
            self.text.to_owned()
        }
    }

    /// The `<text>` element with its line box at `[x, top]`; `anchor_end`
    /// sets its right edge at `x`.
    #[must_use]
    pub fn at(&self, [x, top]: [f64; 2], anchor_end: bool) -> String {
        let face = self.role.face();
        let (family, (ascent, content)) = if face.mono {
            (MONO, MONO_METRICS)
        } else {
            (SANS, SANS_METRICS)
        };
        let baseline = top + (face.line - content * face.size) / 2.0 + ascent * face.size;
        let weight = self.weight.unwrap_or(face.weight);
        let spacing = face.spacing * face.size;
        let anchor = if anchor_end {
            r#" text-anchor="end""#
        } else {
            ""
        };
        format!(
            r#"<text x="{x:.2}" y="{baseline:.2}" font-family="{family}" font-size="{}" font-weight="{weight}" letter-spacing="{spacing:.3}"{anchor} {} xml:space="preserve">{}</text>"#,
            face.size,
            paint("fill", self.color),
            escape(&self.shown())
        )
    }

    /// The width of the line.
    #[must_use]
    pub fn width(&self, theme: &Theme) -> f64 {
        theme.svg_width(&self.at([0.0, 0.0], false))
    }
}

/// Keycaps of the keys of a chord, side by side from `[x, top]`, each 24
/// high: the SVG and the width they take.
#[must_use]
pub fn keycaps(theme: &Theme, keys: &[String], [x, top]: [f64; 2], m: &Material) -> (String, f64) {
    let mut body = String::new();
    let mut at = x;
    for (k, key) in keys.iter().enumerate() {
        if k > 0 {
            at += KEY_GAP;
        }
        let line = Line::new(key, Type::Small, m.text).weight(500);
        let ink = line.width(theme);
        let w = (ink + 2.0 * KEY_PAD).round().max(KEY_HEIGHT);
        body += &rect([at, top, w, KEY_HEIGHT], KEY_RADIUS, m.cap);
        let _ = write!(
            body,
            r#"<path d="{}" fill="none" stroke-width="1" {}/>"#,
            rounded(
                at + 0.5,
                top + 0.5,
                w - 1.0,
                KEY_HEIGHT - 1.0,
                KEY_RADIUS - 0.5
            ),
            paint("stroke", m.cap_edge)
        );
        let _ = write!(
            body,
            r#"<path d="M{} {}H{}" stroke-width="1" {}/>"#,
            at + KEY_RADIUS,
            top + KEY_HEIGHT - 0.5,
            at + w - KEY_RADIUS,
            paint("stroke", m.cap_low)
        );
        body += &line.at([at + (w - ink) / 2.0, top + 2.0], false);
        at += w;
    }
    (body, at - x)
}

/// The width of the keycaps of a chord.
#[must_use]
pub fn keycaps_width(theme: &Theme, keys: &[String], m: &Material) -> f64 {
    keycaps(theme, keys, [0.0, 0.0], m).1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_paint_is_an_rgb_and_an_opacity() {
        assert_eq!(
            paint("fill", [20.0 / 255.0, 24.0 / 255.0, 30.0 / 255.0, 0.05]),
            r#"fill="rgb(20,24,30)" fill-opacity="0.050""#
        );
    }

    #[test]
    fn a_label_is_in_capitals_and_its_baseline_sits_in_its_line() {
        let m = Material::of(false);
        let label = Line::new("Question from Atlas", Type::Label, m.text).at([16.0, 16.0], false);
        assert!(label.contains(">QUESTION FROM ATLAS<"), "{label}");
        assert!(label.contains(r#"font-size="11""#), "{label}");
        assert!(label.contains(r#"y="28.00""#), "{label}");
        let data = Line::new("~/notes", Type::Data, m.text).at([0.0, 0.0], false);
        assert!(data.contains("DejaVu Sans Mono"), "{data}");
    }
}
