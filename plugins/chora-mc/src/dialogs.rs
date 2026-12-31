//! The dialogs: a window whose parent is a window of mc has a page of its
//! own, and stands in the middle of it in the size that its client chose. A
//! dialog that is larger than the page fills it, as every program does.

use chora_scene::{Command, PropsUpdate, ToplevelState, ipc::ClientError};

use crate::{Mc, translate};

impl Mc {
    /// Notes a new window whose parent is one of mc.
    pub(crate) fn note_dialog(&mut self, surface: &str, parent: Option<String>) {
        if let Some(parent) = parent.filter(|parent| self.holds(parent)) {
            self.dialogs.insert(surface.into(), parent);
        }
    }

    /// The core tells the parent of a window with each change. The desktop
    /// portal names the window that asks before the first picture of its
    /// dialog: it is a dialog from then on. A program that shows already
    /// stays one, and a dialog whose parent went becomes one.
    pub(crate) fn parent_told(
        &mut self,
        surface: &str,
        size: Option<[i32; 2]>,
        parent: Option<String>,
    ) -> Result<(), ClientError> {
        let known = self.dialogs.contains_key(surface);
        let shows = size.is_some_and(|[w, h]| w > 0 && h > 0);
        if parent.is_none() {
            self.dialogs.remove(surface);
        } else if known || !shows {
            self.note_dialog(surface, parent);
        }
        let page = self.windows.iter().find(|(_, s)| *s == surface);
        let Some(name) = page
            .filter(|_| known != self.dialogs.contains_key(surface))
            .map(|(name, _)| name.clone())
        else {
            return Ok(());
        };
        if let Some(title) = self.dialog_title(surface)
            && self.transient.contains(&name)
            && let Some(scene) = self.scenes.get_mut(&name)
        {
            scene.chapter.title = Some(title);
        }
        let mut commands = vec![self.app_meta(&name)];
        if let Some(at) = self.window_box(&name) {
            commands.extend(self.window_at(surface, at));
        }
        self.apply(commands)?;
        self.render()
    }

    /// The title of the page of a dialog: that of the page of its parent.
    pub(crate) fn dialog_title(&self, surface: &str) -> Option<String> {
        let parent = self.dialogs.get(surface)?;
        let (page, _) = self.windows.iter().find(|(_, s)| *s == parent)?;
        let title = self.scenes.get(page)?.chapter.title.clone();
        title.or_else(|| Some(crate::title_of(page)))
    }

    /// A dialog in the middle of the box of its page, in its own size.
    pub(crate) fn in_the_middle(
        &self,
        surface: &str,
        [x, y, w, h]: [f64; 4],
    ) -> Option<[Command; 2]> {
        if !self.dialogs.contains_key(surface) || self.full.contains(surface) {
            return None;
        }
        let size = self.sizes.get(surface).copied().unwrap_or_default();
        let [left, top] = [
            x + (w - f64::from(size[0])) / 2.0,
            y + (h - f64::from(size[1])) / 2.0,
        ];
        let mut states = self.states(surface);
        states.retain(|state| *state != ToplevelState::Tiled);
        Some([
            Command::Update {
                id: surface.into(),
                props: PropsUpdate {
                    transform: Some(translate(left.round(), top.round())),
                    ..PropsUpdate::default()
                },
            },
            Command::Configure {
                surface: surface.into(),
                size: None,
                states,
            },
        ])
    }

    /// A dialog took a size: it goes to the middle of its page, or fills it
    /// from now on when it is larger.
    pub(crate) fn dialog_sized(&mut self, surface: &str, name: &str) -> Result<(), ClientError> {
        let size = self.sizes.get(surface).copied().unwrap_or_default();
        let Some(at) = self
            .window_box(name)
            .filter(|_| self.dialogs.contains_key(surface))
        else {
            return Ok(());
        };
        if f64::from(size[0]) > at[2] || f64::from(size[1]) > at[3] {
            self.dialogs.remove(surface);
        }
        let commands = self.window_at(surface, at);
        self.apply(commands.into())
    }
}

#[cfg(test)]
mod tests;
