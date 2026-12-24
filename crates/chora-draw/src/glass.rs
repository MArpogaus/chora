//! The glass of the construct as SVG for the pictures of the blocks: the
//! surface, its shadow and hairline, and the rect with the blur behind it,
//! from the tokens of `chora_kit::glass`.
#![allow(
    clippy::many_single_char_names,
    reason = "x, y, w, h and r of shapes, as SVG names them"
)]

use std::fmt::Write as _;

use chora_kit::glass::Material;

use crate::theme::{Picture, Theme};

/// How far the shadow and the hairline reach out of a surface; the
/// picture of the shadow is this much larger on each side.
pub const REACH: i32 = 120;

/// An SVG paint of a colour: `fill="rgb(..)" fill-opacity=".."`.
#[must_use]
pub fn paint(attr: &str, [r, g, b, a]: [f64; 4]) -> String {
    let byte = |v: f64| (v * 255.0).round().clamp(0.0, 255.0);
    format!(
        r#"{attr}="rgb({},{},{})" {attr}-opacity="{a:.3}""#,
        byte(r),
        byte(g),
        byte(b)
    )
}

/// The path of a rounded rect.
#[must_use]
pub fn rounded(x: f64, y: f64, w: f64, h: f64, r: f64) -> String {
    let r = r.min(w / 2.0).min(h / 2.0);
    format!(
        "M{l} {y}H{rr}A{r} {r} 0 0 1 {xr} {t}V{bb}A{r} {r} 0 0 1 {rr} {yb}H{l}A{r} {r} 0 0 1 {x} {bb}V{t}A{r} {r} 0 0 1 {l} {y}Z",
        l = x + r,
        rr = x + w - r,
        xr = x + w,
        t = y + r,
        bb = y + h - r,
        yb = y + h,
    )
}

/// A rounded rect in a paint.
#[must_use]
pub fn rect([x, y, w, h]: [f64; 4], r: f64, fill: [f64; 4]) -> String {
    format!(
        r#"<path d="{}" {}/>"#,
        rounded(x, y, w, h, r),
        paint("fill", fill)
    )
}

/// The glass of a surface of `size` with corners of `radius`: the tint,
/// the inner ring and the highlight along the top edge inside.
#[must_use]
pub fn surface([w, h]: [f64; 2], radius: f64, m: &Material, strong: bool) -> String {
    let shape = rounded(0.0, 0.0, w, h, radius);
    let lower = rounded(0.0, 1.0, w, h, radius);
    let ring = rounded(0.5, 0.5, w - 1.0, h - 1.0, (radius - 0.5).max(0.0));
    let tint = if chora_kit::glass::BACKDROP {
        [0.0; 4]
    } else {
        m.fill(strong)
    };
    format!(
        r#"<defs><clipPath id="g"><path d="{shape}"/></clipPath></defs><path d="{shape}" {}/><path d="{ring}" fill="none" stroke-width="1" {}/><path d="{shape}{lower}" fill-rule="evenodd" clip-path="url(#g)" {}/>"#,
        paint("fill", tint),
        paint("stroke", m.edge_in),
        paint("fill", m.highlight),
    )
}

/// The rect under the picture of a surface that holds its tint and asks
/// the core to blur what lies behind it; none without the blur, when the
/// picture holds the tint itself. `fresh` creates it, else it moves.
#[must_use]
pub fn backdrop(
    (id, parent): (&str, &str),
    [x, y, w, h]: [f64; 4],
    (radius, strong): (f64, bool),
    (m, fresh): (&Material, bool),
) -> Option<chora_scene::Command> {
    let blur = m.backdrop()?;
    let props = chora_scene::PropsUpdate {
        transform: Some(chora_scene::Transform::translate(x, y, 0.0)),
        size: Some([w, h]),
        radius: Some(radius),
        color: Some(m.fill(strong)),
        backdrop: Some(Some(chora_scene::Backdrop {
            blur: blur.blur,
            saturation: blur.saturation,
        })),
        input: Some(chora_scene::InputMode::Pass),
        ..chora_scene::PropsUpdate::default()
    };
    Some(if fresh {
        chora_scene::Command::Create {
            id: id.into(),
            kind: chora_scene::NodeKind::Rect,
            parent: parent.into(),
            props,
        }
    } else {
        chora_scene::Command::Update {
            id: id.into(),
            props,
        }
    })
}

/// The shadow and the outer hairline of a surface of `size`, drawn
/// outside it only, in a picture [`REACH`] larger on each side. `ask`
/// adds the accent hairline and glow of a waiting question.
#[must_use]
pub fn shadow(theme: &mut Theme, [w, h]: [f64; 2], radius: f64, m: &Material, ask: bool) -> String {
    let reach = f64::from(REACH);
    let shadows = m.shadows_of(h);
    let (pw, ph) = (w + 2.0 * reach, h + 2.0 * reach);
    let shape = rounded(reach, reach, w, h, radius);
    let mut body = format!(
        r#"<defs><mask id="out" maskUnits="userSpaceOnUse" x="0" y="0" width="{pw}" height="{ph}"><rect width="{pw}" height="{ph}" fill="white"/><path d="{shape}" fill="black"/></mask>"#
    );
    for (k, layer) in shadows.iter().enumerate() {
        let _ = write!(
            body,
            r#"<filter id="s{k}" filterUnits="userSpaceOnUse" x="0" y="0" width="{pw}" height="{ph}"><feGaussianBlur stdDeviation="{}"/></filter>"#,
            layer.blur / 2.0
        );
    }
    let _ = write!(
        body,
        r#"<filter id="glow" filterUnits="userSpaceOnUse" x="0" y="0" width="{pw}" height="{ph}"><feGaussianBlur stdDeviation="12"/></filter></defs><g mask="url(#out)">"#
    );
    let [r, g, b] = m.shadow_rgb;
    for (k, layer) in shadows.iter().enumerate() {
        let moved = rounded(reach, reach + layer.y, w, h, radius);
        let _ = write!(
            body,
            r#"<path d="{moved}" filter="url(#s{k})" {}/>"#,
            paint("fill", [r, g, b, layer.alpha])
        );
    }
    if ask {
        let [ar, ag, ab, _] = m.accent;
        let _ = write!(
            body,
            r#"<path d="{shape}" filter="url(#glow)" {}/>"#,
            paint("fill", [ar, ag, ab, 0.18])
        );
    }
    let edge = if ask {
        let [ar, ag, ab, _] = m.accent;
        [ar, ag, ab, 0.55]
    } else {
        m.edge_out
    };
    let hairline = rounded(reach - 0.5, reach - 0.5, w + 1.0, h + 1.0, radius + 0.5);
    let _ = write!(
        body,
        r#"<path d="{hairline}" fill="none" stroke-width="1" {}/></g>"#,
        paint("stroke", edge)
    );
    #[allow(
        clippy::cast_possible_truncation,
        reason = "a surface is smaller than a screen"
    )]
    let picture = Picture::new(pw.ceil() as i32, ph.ceil() as i32).svg(body);
    theme.render(&picture)
}
