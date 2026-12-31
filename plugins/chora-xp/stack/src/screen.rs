//! The screens that a window manager lays its windows out on: the outputs
//! as it knows them, with the edge that a bar keeps free of windows.

use chora_draw::theme::Rect;
use chora_scene::OutputInfo;

/// One output of the window manager.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screen {
    /// The output name.
    pub output: String,
    /// All of the output, for a window on the full screen.
    whole: Rect,
    /// The area of the output for windows and the bar.
    area: Rect,
    /// The height at the bottom of the area that a bar takes.
    bottom: i32,
    /// What shows the output.
    kind: Kind,
}

/// What shows an output: a screen, or the client that added a virtual
/// output.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Kind {
    Real,
    Virtual { owner: Option<String> },
}

impl Kind {
    fn of(output: &OutputInfo) -> Self {
        if output.is_virtual == Some(true) {
            Self::Virtual {
                owner: output.owner.clone(),
            }
        } else {
            Self::Real
        }
    }
}

/// All of an output in scene coordinates.
fn whole(output: &OutputInfo) -> Rect {
    let ([x, y], [w, h]) = (output.position, output.size);
    [x, y, w, h]
}

/// The area of a screen, with the bar; 1280 by 800 before the first output
/// is known.
#[must_use]
pub fn area(screen: Option<&Screen>) -> Rect {
    screen.map_or([0, 0, 1280, 800], Screen::area)
}

/// The part of [`area`] that the bar leaves to the windows.
#[must_use]
pub fn usable(screen: Option<&Screen>) -> Rect {
    screen.map_or([0, 0, 1280, 800], Screen::usable)
}

impl Screen {
    /// The screen of an output, with a bar of a height at its bottom.
    #[must_use]
    pub fn new(output: &OutputInfo, bottom: i32) -> Self {
        Self {
            output: output.name.clone(),
            whole: whole(output),
            area: output.layout_area(),
            bottom,
            kind: Kind::of(output),
        }
    }

    /// The area of the output, with the bar.
    #[must_use]
    pub fn area(&self) -> Rect {
        self.area
    }

    /// All of the output.
    #[must_use]
    pub fn whole(&self) -> Rect {
        self.whole
    }

    /// The part of the area above the bar.
    #[must_use]
    pub fn usable(&self) -> Rect {
        let [x, y, w, h] = self.area;
        [x, y, w, (h - self.bottom).max(1)]
    }

    /// Takes the new area of the output.
    pub fn resize(&mut self, output: &OutputInfo) {
        self.whole = whole(output);
        self.area = output.layout_area();
    }

    /// Takes the height of the bar.
    pub fn set_bottom(&mut self, bottom: i32) {
        self.bottom = bottom;
    }

    /// Whether the output has another area than the screen knows, for
    /// example after a change that came before the events were wanted.
    #[must_use]
    pub fn is_stale(&self, output: &OutputInfo) -> bool {
        self.output == output.name && self.area != output.layout_area()
    }

    /// Whether the output is a virtual one, which a client shows.
    #[must_use]
    pub fn is_virtual(&self) -> bool {
        matches!(self.kind, Kind::Virtual { .. })
    }

    /// The client that added the virtual output.
    #[must_use]
    pub fn owner(&self) -> Option<&str> {
        match &self.kind {
            Kind::Virtual { owner } => owner.as_deref(),
            Kind::Real => None,
        }
    }

    /// Whether a point lies in the area.
    #[must_use]
    pub fn contains(&self, [px, py]: [i32; 2]) -> bool {
        let [x, y, w, h] = self.area;
        (x..x + w).contains(&px) && (y..y + h).contains(&py)
    }

    /// Whether a place of the pointer lies in the area.
    fn is_under(&self, [px, py]: [f64; 2]) -> bool {
        let [x, y, w, h] = self.area;
        (f64::from(x)..f64::from(x + w)).contains(&px)
            && (f64::from(y)..f64::from(y + h)).contains(&py)
    }

    /// How many pixels of a rectangle lie on the screen.
    #[must_use]
    pub fn shows(&self, [rx, ry, rw, rh]: Rect) -> i64 {
        let [x, y, w, h] = self.area;
        let side = |at: i32, long: i32, to: i32, end: i32| {
            i64::from(((at + long).min(to + end) - at.max(to)).max(0))
        };
        side(x, w, rx, rw) * side(y, h, ry, rh)
    }
}

/// The screens of the window manager, in the order of the outputs.
#[derive(Debug, Default)]
pub struct Screens(Vec<Screen>);

impl From<Vec<Screen>> for Screens {
    fn from(screens: Vec<Screen>) -> Self {
        Self(screens)
    }
}

impl<'a> IntoIterator for &'a Screens {
    type Item = &'a Screen;
    type IntoIter = std::slice::Iter<'a, Screen>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl Screens {
    /// Adds the screen of a new output.
    pub fn push(&mut self, screen: Screen) {
        self.0.push(screen);
    }

    /// Takes the screen of an output that went.
    pub fn remove(&mut self, output: &str) -> Option<Screen> {
        let at = self.index(output)?;
        Some(self.0.remove(at))
    }

    /// The screens in their order.
    pub fn iter(&self) -> std::slice::Iter<'_, Screen> {
        self.0.iter()
    }

    /// Whether the window manager has no output.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The first screen.
    #[must_use]
    pub fn first(&self) -> Option<&Screen> {
        self.0.first()
    }

    /// The names of the outputs.
    #[must_use]
    pub fn names(&self) -> Vec<String> {
        self.iter().map(|s| s.output.clone()).collect()
    }

    /// The place of an output in the order.
    #[must_use]
    pub fn index(&self, output: &str) -> Option<usize> {
        self.iter().position(|s| s.output == output)
    }

    /// The screen of an output.
    #[must_use]
    pub fn named(&self, output: &str) -> Option<&Screen> {
        self.iter().find(|s| s.output == output)
    }

    /// The screen of an output, to change it.
    pub fn named_mut(&mut self, output: &str) -> Option<&mut Screen> {
        self.0.iter_mut().find(|s| s.output == output)
    }

    /// The screen of an output, else the first.
    #[must_use]
    pub fn on(&self, output: Option<&str>) -> Option<&Screen> {
        output.and_then(|o| self.named(o)).or(self.first())
    }

    /// The screen at a point, else the first.
    #[must_use]
    pub fn near(&self, point: [i32; 2]) -> Option<&Screen> {
        self.iter().find(|s| s.contains(point)).or(self.first())
    }

    /// The screen under the pointer.
    #[must_use]
    pub fn under(&self, position: [f64; 2]) -> Option<&Screen> {
        self.iter().find(|s| s.is_under(position))
    }

    /// The place in the order of the screen that shows most of a
    /// rectangle; the first where none shows any of it.
    #[must_use]
    pub fn most_of(&self, rect: Rect) -> usize {
        let shown = |i: &usize| self.0[*i].shows(rect);
        (0..self.0.len()).rev().max_by_key(shown).unwrap_or(0)
    }

    /// The screen that shows most of a rectangle.
    #[must_use]
    pub fn at(&self, rect: Rect) -> Option<&Screen> {
        self.0.get(self.most_of(rect))
    }

    /// The screen for a new window: the output that the pointer entered
    /// last, else the first one.
    #[must_use]
    pub fn home(&self, entered: Option<&str>) -> Option<&Screen> {
        let under_the_pointer = |s: &&Screen| Some(s.output.as_str()) == entered;
        self.iter().find(under_the_pointer).or(self.first())
    }

    /// The box around all areas.
    #[must_use]
    pub fn bounds(&self) -> Option<Rect> {
        let edges = self.iter().map(|s| {
            let [x, y, w, h] = s.area;
            [x, y, x + w, y + h]
        });
        let [x0, y0, x1, y1] = edges.reduce(|a, b| {
            [
                a[0].min(b[0]),
                a[1].min(b[1]),
                a[2].max(b[2]),
                a[3].max(b[3]),
            ]
        })?;
        Some([x0, y0, x1 - x0, y1 - y0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn output(name: &str, x: i32, is_virtual: bool) -> OutputInfo {
        OutputInfo {
            name: name.into(),
            position: [x, 0],
            size: [1280, 800],
            scale: 1.0,
            camera: chora_scene::Transform::default(),
            work_area: [x, 0, 1280, 800],
            default_work_area: [x, 0, 1280, 800],
            is_virtual: is_virtual.then_some(true),
            owner: is_virtual.then(|| "construct".into()),
        }
    }

    fn screens(outputs: &[OutputInfo]) -> Screens {
        let all: Vec<Screen> = outputs.iter().map(|o| Screen::new(o, 30)).collect();
        all.into()
    }

    #[test]
    fn a_new_window_opens_on_the_screen_under_the_pointer() {
        let home = |all: &Screens, entered| all.home(Some(entered)).map(|s| s.output.clone());
        let faces = screens(&[output("V-1", 0, true), output("V-2", 1280, true)]);
        assert_eq!(home(&faces, "V-2").as_deref(), Some("V-2"));
        let real = screens(&[output("DP-1", 0, false), output("DP-2", 1280, false)]);
        assert_eq!(home(&real, "DP-2").as_deref(), Some("DP-2"));
        assert_eq!(home(&faces, "gone").as_deref(), Some("V-1"));
    }

    #[test]
    fn a_screen_is_stale_when_its_output_has_another_area() {
        let mut changed = output("X", 0, false);
        let mut screen = Screen::new(&changed, 0);
        assert!(!screen.is_stale(&changed));
        changed.default_work_area = [0, 0, 640, 400];
        assert!(screen.is_stale(&changed));
        let other = OutputInfo {
            name: "Y".into(),
            ..changed.clone()
        };
        assert!(!screen.is_stale(&other));
        screen.resize(&changed);
        assert_eq!(screen.area(), [0, 0, 640, 400]);
    }

    #[test]
    fn a_rectangle_lies_on_the_screen_that_shows_most_of_it() {
        let two = screens(&[output("X", 0, false), output("Y", 1280, false)]);
        let at = |rect| two.at(rect).map(|s| s.output.as_str());
        assert_eq!(at([1000, 100, 400, 300]), Some("X"));
        assert_eq!(at([1200, 100, 400, 300]), Some("Y"));
        assert_eq!(at([5000, 100, 400, 300]), Some("X"), "none shows it");
        assert_eq!(two.bounds(), Some([0, 0, 2560, 800]));
        assert_eq!(Screens::default().bounds(), None);
    }

    #[test]
    fn the_bar_takes_its_height_from_the_windows() {
        let mut screen = Screen::new(&output("X", 0, false), 30);
        assert_eq!(screen.usable(), [0, 0, 1280, 770]);
        screen.set_bottom(2);
        assert_eq!(screen.usable(), [0, 0, 1280, 798]);
        assert_eq!(screen.area(), [0, 0, 1280, 800]);
    }
}
