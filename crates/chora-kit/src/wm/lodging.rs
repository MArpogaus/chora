//! Windows whose screen went: they lodge on another one until theirs is
//! back. The look says what a place is and where a window lodges; this part
//! remembers the first home over several moves, and gives it up when the
//! person put the window elsewhere meanwhile. [`Monitors`] knows a monitor
//! again that comes back on another connector.

use std::collections::BTreeMap;

use chora_scene::ListedOutput;
use serde::{Deserialize, Serialize};

/// A window that lodges on another screen.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Lodging<Home, Spot> {
    /// Its place on its own screen.
    pub home: Home,
    /// Where the look put it meanwhile: one that is elsewhere now was moved
    /// by the person, and stays there.
    pub spot: Spot,
}

impl<Home, Spot: PartialEq> Lodging<Home, Spot> {
    /// The screen of a window went: it leaves `home`, where it is at `now`,
    /// and lodges at `spot`. A window that already lodged there keeps its
    /// first home.
    pub fn lodge(lodging: &mut Option<Self>, home: Home, now: &Spot, spot: Spot) {
        let first = lodging.take().filter(|lodging| lodging.spot == *now);
        let home = first.map_or(home, |first| first.home);
        *lodging = Some(Self { home, spot });
    }

    /// The look itself moved a window from `before` to `now`, for example
    /// with the screen where it lodges.
    pub fn follow(lodging: &mut Option<Self>, before: &Spot, now: Spot) {
        if let Some(lodging) = lodging.as_mut().filter(|l| l.spot == *before) {
            lodging.spot = now;
        }
    }

    /// The screen that `is_home` knows is back: the place of a window that
    /// goes home. One that the person moved belongs where it is from now on.
    pub fn go_home(
        lodging: &mut Option<Self>,
        now: &Spot,
        is_home: impl FnOnce(&Home) -> bool,
    ) -> Option<Home> {
        let back = lodging.take_if(|lodging| is_home(&lodging.home))?;
        (back.spot == *now).then_some(back.home)
    }
}

/// The monitors by the output that each was last on. An output that went
/// keeps its name for the return of its monitor.
#[derive(Clone, Debug, Default)]
pub struct Monitors(BTreeMap<String, Option<String>>);

impl Monitors {
    /// Reads the outputs that are there, and answers the new names, in
    /// order, for what the look remembers of outputs that went: the monitor
    /// of an output came back on another connector, or another monitor took
    /// its connector. A monitor without a serial number is known by the
    /// name of its output.
    pub fn meet(&mut self, outputs: &[ListedOutput]) -> Vec<(String, String)> {
        let mut renamed = Vec::new();
        for output in outputs {
            let (name, monitor) = (&output.info.name, &output.monitor);
            let there = |known: &str| outputs.iter().any(|o| o.info.name == known);
            let was = monitor.as_ref().and_then(|_| {
                let same = |(known, m): &(&String, &Option<String>)| m == &monitor && !there(known);
                self.0.iter().find(same).map(|(known, _)| known.clone())
            });
            if let Some(Some(other)) = self.0.get(name)
                && monitor.as_ref().is_some_and(|monitor| monitor != other)
            {
                let parked = format!("{name} {other}");
                renamed.push((name.clone(), parked.clone()));
                let other = self.0.remove(name).flatten();
                self.0.insert(parked, other);
            }
            if let Some(was) = was.filter(|was| was != name) {
                self.0.remove(&was);
                renamed.push((was, name.clone()));
            }
            if monitor.is_some() || !self.0.contains_key(name) {
                self.0.insert(name.clone(), monitor.clone());
            }
        }
        renamed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Window = Option<Lodging<&'static str, u8>>;

    #[test]
    fn a_window_goes_home_over_two_screens() {
        let mut window: Window = None;
        Lodging::lodge(&mut window, "dock", &0, 1);
        Lodging::follow(&mut window, &1, 2);
        Lodging::lodge(&mut window, "laptop", &2, 3);
        assert_eq!(Lodging::go_home(&mut window, &3, |h| *h == "laptop"), None);
        let home = Lodging::go_home(&mut window, &3, |h| *h == "dock");
        assert_eq!((home, window), (Some("dock"), None));
    }

    #[test]
    fn a_window_that_the_person_moved_has_a_new_home() {
        let mut window: Window = None;
        Lodging::lodge(&mut window, "dock", &0, 1);
        Lodging::follow(&mut window, &7, 8);
        assert_eq!(Lodging::go_home(&mut window, &7, |h| *h == "dock"), None);
        assert_eq!(window, None, "the dock does not take it later");
        Lodging::lodge(&mut window, "dock", &0, 1);
        Lodging::lodge(&mut window, "laptop", &7, 3);
        assert_eq!(window.unwrap().home, "laptop");
    }

    fn there(outputs: &[(&str, &str)]) -> Vec<ListedOutput> {
        let listed = |(name, monitor): &(&str, &str)| ListedOutput {
            info: crate::testing::output(name),
            in_use: false,
            monitor: (!monitor.is_empty()).then(|| (*monitor).into()),
        };
        outputs.iter().map(listed).collect()
    }

    const NOTHING: [(&str, &str); 0] = [];

    fn pairs(renamed: &[(String, String)]) -> Vec<(&str, &str)> {
        renamed.iter().map(|(a, b)| (&**a, &**b)).collect()
    }

    /// A dock gives its monitor another connector, and at home another
    /// monitor hangs on the connector of the one at work.
    #[test]
    fn a_monitor_is_known_on_every_connector() {
        let mut monitors = Monitors::default();
        assert_eq!(
            pairs(&monitors.meet(&there(&[("eDP-1", ""), ("DP-1", "Dell 7")]))),
            NOTHING
        );
        assert_eq!(pairs(&monitors.meet(&there(&[("eDP-1", "")]))), NOTHING);
        let docked = monitors.meet(&there(&[("eDP-1", ""), ("DP-3", "Dell 7")]));
        assert_eq!(pairs(&docked), [("DP-1", "DP-3")]);
        let home = monitors.meet(&there(&[("eDP-1", ""), ("DP-3", "LG 1")]));
        assert_eq!(pairs(&home), [("DP-3", "DP-3 Dell 7")]);
        let work = monitors.meet(&there(&[("eDP-1", ""), ("DP-3", "Dell 7")]));
        assert_eq!(
            pairs(&work),
            [("DP-3", "DP-3 LG 1"), ("DP-3 Dell 7", "DP-3")]
        );
    }

    #[test]
    fn a_monitor_without_a_serial_number_goes_by_its_connector() {
        let mut monitors = Monitors::default();
        monitors.meet(&there(&[("eDP-1", ""), ("DP-1", "")]));
        monitors.meet(&there(&[("eDP-1", "")]));
        assert_eq!(
            pairs(&monitors.meet(&there(&[("eDP-1", ""), ("DP-1", "")]))),
            NOTHING
        );
        assert_eq!(
            pairs(&monitors.meet(&there(&[("DP-1", ""), ("DP-2", "")]))),
            NOTHING
        );
    }

    /// Two monitors with one serial number, as cheap ones have.
    #[test]
    fn a_twin_takes_nothing_from_the_monitor_that_is_there() {
        let mut monitors = Monitors::default();
        monitors.meet(&there(&[("DP-1", "Dell 0")]));
        let twins = there(&[("DP-1", "Dell 0"), ("DP-2", "Dell 0")]);
        assert_eq!(pairs(&monitors.meet(&twins)), NOTHING);
    }
}
