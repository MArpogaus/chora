//! The page of a program stands over the column, the header and the footer
//! while its window keeps to its box, so that the menus of the program show
//! over them and take their clicks. A window that is larger than its box, as
//! one with a minimum size or one that has not taken a new size yet, stays
//! under them: no program hides the doors.

use chora_scene::{Command, InputMode, PropsUpdate, ipc::ClientError};

use crate::{Mc, page_id, region, regions_on_top, scene_id, wheel_id};

impl Mc {
    /// Whether the window of a page has a size, and one that fits its box.
    fn fits_its_box(&self, name: &str) -> bool {
        let size = self.windows.get(name).and_then(|s| self.sizes.get(s));
        let Some((size, [_, _, w, h])) = size.zip(self.window_box(name)) else {
            return false;
        };
        f64::from(size[0]) <= w.round() && f64::from(size[1]) <= h.round()
    }

    /// Puts the page at hand over the regions of its screen, or under them,
    /// when that changes. A page over them passes the pointer beside its
    /// window on to what lies there.
    pub(crate) fn stand(&mut self, name: &str) -> Vec<Command> {
        let over = self.fits_its_box(name);
        if over == self.over.contains(name) {
            return Vec::new();
        }
        let input = if over {
            self.over.insert(name.into());
            InputMode::Pass
        } else {
            self.over.remove(name);
            InputMode::Accept
        };
        let order = if over {
            Command::Move {
                id: scene_id(name),
                parent: None,
                index: None,
            }
        } else {
            regions_on_top(&self.root_of_page(name))
        };
        let wheel = Command::Update {
            id: wheel_id(name),
            props: PropsUpdate {
                input: Some(input),
                ..PropsUpdate::default()
            },
        };
        vec![wheel, order]
    }

    /// The rect under a page that takes the wheel, for a screen of `size`.
    pub(crate) fn wheel_ground(&self, name: &str, [w, h]: [f64; 2]) -> Command {
        let ground = [0.0, 0.0, w, h];
        let mut rect = region::rect(&wheel_id(name), &page_id(name), ground, [0.0; 4]);
        if let Command::Create { props, .. } = &mut rect
            && self.over.contains(name)
        {
            props.input = Some(InputMode::Pass);
        }
        rect
    }

    /// Puts the regions of a root group over all its pages again.
    pub(crate) fn regions_over(&mut self, root: &str) -> Command {
        let mut over = std::mem::take(&mut self.over);
        over.retain(|page| self.root_of_page(page) != root);
        self.over = over;
        regions_on_top(root)
    }

    /// The client of a window took a size: its page goes over the regions
    /// or under them.
    pub(crate) fn sized(&mut self, surface: &str, size: [i32; 2]) -> Result<(), ClientError> {
        if self.fitting.get(surface).is_some_and(|(_, s)| *s == size) {
            return self.fit(surface);
        }
        if self.sizes.insert(surface.into(), size) == Some(size) {
            return Ok(());
        }
        let page = self.windows.iter().find(|(_, s)| *s == surface);
        let Some(name) = page.map(|(name, _)| name.clone()) else {
            return Ok(());
        };
        self.dialog_sized(surface, &name)?;
        if !self.shows(&name) {
            return Ok(());
        }
        let commands = self.stand(&name);
        self.apply(commands)
    }
}

#[cfg(test)]
mod tests;
