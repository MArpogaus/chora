//! XP's track bar: the sunken channel, the ticks below it and the thumb
//! that points down at its place. The thumb follows the pointer while the
//! button holds it, orange as on XP; a press beside it brings it there.

use std::fmt::Write as _;

use super::{Control, Kind};
use crate::theme::{Picture, Rect};

/// The room of half a thumb at each end of the channel.
const PAD: i32 = 8;
/// How far beside its middle a press still takes the thumb.
const GRIP: i32 = 5;

/// The x of the thumb of a slider of a width at a part of its way, 0 to 1.
#[expect(clippy::cast_possible_truncation, reason = "a place in the slider")]
fn thumb_x(width: i32, at: f64) -> i32 {
    PAD + (f64::from(width - 2 * PAD) * at.clamp(0.0, 1.0)).round() as i32
}

/// The part of the way of a slider of a width, 0 to 1, at an x in it.
pub fn along(x: i32, width: i32) -> f64 {
    (f64::from(x - PAD) / f64::from((width - 2 * PAD).max(1))).clamp(0.0, 1.0)
}

/// What the pointer holds: a control, and how far beside the middle of its
/// thumb it took a slider.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Held {
    pub name: String,
    /// The point in the control where the button went down.
    pub at: [i32; 2],
    beside: i32,
}

impl Held {
    /// The press on a control at a point in it.
    pub fn new(control: &Control, at: [i32; 2]) -> Self {
        let [x, _] = at;
        let beside = match control.kind {
            Kind::Slider { thumb, .. } if (x - thumb).abs() <= GRIP => x - thumb,
            _ => 0,
        };
        Self {
            name: control.name.clone(),
            at,
            beside,
        }
    }

    /// The x where the thumb goes with the pointer.
    pub const fn thumb(&self, x: i32) -> i32 {
        x - self.beside
    }
}

impl Control {
    /// A slider with a number of ticks, its thumb at a part of the way, 0
    /// to 1. A press and each move of the pointer report the place of the
    /// thumb; [`along`] tells the part of the way.
    pub fn slider(name: &str, rect: Rect, ticks: i32, at: f64) -> Self {
        let thumb = thumb_x(rect[2], at);
        Self::new(name, Kind::Slider { thumb, ticks }, "", rect)
    }
}

/// The slider of a size with its thumb at an x.
pub(super) fn picture([w, h]: [i32; 2], thumb: i32, ticks: i32, colors: Thumb) -> Picture {
    let mut svg = format!(
        r##"<rect x="{}.5" y="7.5" width="{}" height="3" fill="#F4F3EE" stroke="#9D9C99"/><path d="M{} 10.5H{}" stroke="#fff"/>"##,
        PAD,
        w - 2 * PAD - 1,
        PAD + 1,
        w - PAD
    );
    for tick in 0..ticks {
        let x = thumb_x(w, f64::from(tick) / f64::from((ticks - 1).max(1)));
        let _ = write!(
            svg,
            r##"<rect x="{x}" y="21" width="1" height="4" fill="#000"/>"##
        );
    }
    let (edge, point) = match colors {
        Thumb::Normal => ("#778892", "#21A121"),
        Thumb::Hot => ("#778892", "#E68B2C"),
        Thumb::Gray => ("#C9C7BA", "#C9C7BA"),
    };
    let _ = write!(
        svg,
        r##"<defs><linearGradient id="th" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff"/><stop offset="1" stop-color="#E4E3DB"/></linearGradient></defs><path d="M{l} 0.5H{r}V13.5L{thumb} 18.5L{l} 13.5Z" fill="url(#th)" stroke="{edge}"/><path d="M{} 13L{thumb} 17L{} 13" fill="none" stroke="{point}" stroke-width="1.2"/>"##,
        thumb - 4,
        thumb + 5,
        l = thumb - 5,
        r = thumb + 6,
    );
    Picture::new(w, h).svg(svg)
}

/// The look of a thumb.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Thumb {
    Normal,
    /// Under the pointer, or down.
    Hot,
    /// Of a disabled slider.
    Gray,
}

#[cfg(test)]
mod tests {
    use super::super::{Content, Hit, Page, tests::theme};
    use super::*;

    fn page(at: f64) -> Page {
        Page {
            body: None,
            controls: vec![Control::slider("s", [20, 30, 116, 26], 5, at)],
        }
    }

    /// The thumb stays under the finger that took it beside its middle, goes
    /// on outside the slider, and lets go at the release.
    #[test]
    fn the_thumb_follows_the_pointer_while_it_is_down() {
        let (mut theme, cache) = theme("slider");
        let mut content = Content::new("p", "root", [0, 0]);
        content.create(&mut theme, page(0.5));
        let at = |x| Some(Hit::Control("s".into(), [x, 10]));
        assert_eq!(content.slide([100, 40]), None, "nothing is down");
        content.press(&mut theme, "p-c-s", [20 + 58 + 3, 40]);
        assert_eq!(content.slide([20 + 58 + 3, 40]), at(58), "it does not jump");
        assert_eq!(content.slide([20 + 78 + 3, 40]), at(78));
        assert_eq!(content.slide([500, 40]), at(477));
        assert_eq!(
            along(477, 116).to_bits(),
            1.0_f64.to_bits(),
            "the end holds it"
        );
        let (_, hit) = content.release(&mut theme, [20 + 78, 40]);
        assert_eq!(hit, None, "the move told its place already");
        assert_eq!(content.slide([100, 40]), None);
        let _ = std::fs::remove_dir_all(cache);
    }

    /// A press beside the thumb brings its middle to the pointer.
    #[test]
    fn a_press_beside_the_thumb_brings_it() {
        let (mut theme, cache) = theme("slider-jump");
        let mut content = Content::new("p", "root", [0, 0]);
        content.create(&mut theme, page(0.0));
        content.press(&mut theme, "p-c-s", [20 + 58, 40]);
        let hit = content.slide([20 + 58, 40]);
        assert_eq!(hit, Some(Hit::Control("s".into(), [58, 10])));
        assert!((along(58, 116) - 0.5).abs() < 0.001);
        let _ = std::fs::remove_dir_all(cache);
    }
}
