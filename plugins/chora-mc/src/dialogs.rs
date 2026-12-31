//! The dialogs: a window whose parent is a window of mc has a page of its
//! own, and stands in the middle of it in the size that its client chose. A
//! dialog that is larger than the page fills it, as every program does.

use chora_scene::{
    Command, PropsUpdate, ToplevelState,
    ipc::{ClientError, RpcError},
};

use crate::{Mc, translate};

impl Mc {
    /// Notes a new window whose parent is one of mc.
    pub(crate) fn note_dialog(&mut self, surface: &str, parent: Option<String>) {
        if let Some(parent) = parent.filter(|parent| self.holds(parent)) {
            self.dialogs.insert(surface.into(), parent);
        }
    }

    /// The page of the program of a page: of a dialog, the one of the window
    /// that opened it, also through a dialog in between; else the page
    /// itself.
    pub(crate) fn program_of<'a>(&'a self, page: &'a str) -> &'a str {
        self.openers(page).last().unwrap_or(page)
    }

    /// A page, and for a dialog the page of the window that opened it, and
    /// so on.
    fn openers<'a>(&'a self, page: &'a str) -> impl Iterator<Item = &'a str> {
        let parent = |page: &str| {
            let surface = (self.windows.get(page)).filter(|_| self.transient.contains(page))?;
            let parent = self.dialogs.get(surface)?;
            let found = self.windows.iter().find(|(_, s)| *s == parent)?;
            Some(found.0.as_str())
        };
        let steps = std::iter::successors(Some(page), move |page| parent(page));
        steps.take(self.dialogs.len() + 1)
    }

    /// The person goes to a page. A window with a dialog of its own takes no
    /// words while that blocks it, and the core does not tell which do: who
    /// comes from elsewhere comes to its last dialog, as if they had never
    /// gone. Who turns from the dialog to its window wants the window: it
    /// shows, also when they come back later. A dialog that another screen
    /// shows is in sight and stays there.
    pub(crate) fn go_to(&mut self, page: &str) -> Result<(), RpcError> {
        let from = self.current.clone().unwrap_or_default();
        if from != page && self.openers(&from).any(|opener| opener == page) {
            self.behind.extend(self.windows.get(&from).cloned());
        }
        let dialog = if self.program_of(&from) == self.program_of(page) {
            None
        } else {
            self.order().into_iter().rfind(|dialog| {
                let surface = self.windows.get(dialog);
                dialog != page
                    && self.openers(dialog).any(|opener| opener == page)
                    && surface.is_some_and(|s| !self.behind.contains(s))
                    && self.screen_of(dialog).is_none()
            })
        };
        self.show(dialog.as_deref().unwrap_or(page), true)
    }

    /// Whether a window is a dialog that stands in the middle of its page.
    pub(crate) fn is_small_dialog(&self, surface: &str) -> bool {
        self.dialogs.contains_key(surface) && !self.large.contains(surface)
    }

    /// A dialog that shows ends: the page of its program is next, unless
    /// another page of that program was before it.
    pub(crate) fn back_to_the_program(&mut self, surface: &str) {
        let current = self.current.as_ref();
        let Some(page) = current.filter(|p| self.windows.get(*p).is_some_and(|s| s == surface))
        else {
            return;
        };
        let program = self.program_of(page);
        let before = (self.trail.last()).is_some_and(|last| self.program_of(last) == program);
        if program != page && !before {
            let program = program.to_owned();
            self.trail.push(program);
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
            self.large.remove(surface);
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
        self.renumber()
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
        if !self.is_small_dialog(surface) || self.full.contains(surface) {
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
            .filter(|_| self.is_small_dialog(surface))
        else {
            return Ok(());
        };
        if f64::from(size[0]) > at[2] || f64::from(size[1]) > at[3] {
            self.large.insert(surface.into());
        }
        let commands = self.window_at(surface, at);
        self.apply(commands.into())
    }
}

#[cfg(test)]
mod tests;
