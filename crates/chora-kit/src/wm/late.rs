//! Which new windows come late to a person who went on with something else
//! ([`Created::late`]): the first one of a slow start, and each further one
//! of that program until the person goes to it. Only the first one brings
//! the activation token of the start, so the process of the program tells
//! the others.

use std::{collections::BTreeMap, time::Duration};

use chora_scene::Event;

use super::{Created, focus};

/// How many late programs are remembered: few wait for the person at once.
const KEPT: usize = 32;

/// The programs whose windows came late, as one look sees them.
#[derive(Debug, Default)]
pub struct Late {
    /// The processes of the windows.
    windows: BTreeMap<String, u32>,
    /// The process of the window with the keyboard.
    in_use: Option<u32>,
    /// The processes that came late and that nobody went to yet.
    programs: Vec<u32>,
}

impl Late {
    /// Takes in every event of the core, before [`Self::comes`]: whose
    /// windows there are, and to which the person goes.
    pub fn hear(&mut self, event: &Event) {
        if let Some(Created {
            surface,
            pid: Some(pid),
            ..
        }) = Created::of(event)
        {
            self.windows.insert(surface, pid);
        }
        if let Some(surface) = focus::changed(event) {
            self.in_use = surface.and_then(|s| self.windows.get(s)).copied();
            self.forget(self.in_use);
        }
        if let Event::SurfaceDestroyed { surface } = event {
            self.windows.remove(surface);
        }
    }

    /// Whether a new window comes late to a person who works in another
    /// one: `took` is the time since its start, `None` for a start that the
    /// look does not know. A start that is not late, or a press of the person
    /// for this window, ends what the program was before.
    pub fn comes(&mut self, new: &Created, took: Option<Duration>) -> bool {
        let Some(took) = took.filter(|_| !new.asked) else {
            if new.asked {
                self.forget(new.pid);
            }
            return new.pid.is_some_and(|pid| self.programs.contains(&pid));
        };
        self.forget(new.pid);
        let late = new.late(took);
        if let Some(pid) = new.pid.filter(|_| late && new.pid != self.in_use) {
            if self.programs.len() == KEPT {
                self.programs.remove(0);
            }
            self.programs.push(pid);
        }
        late
    }

    fn forget(&mut self, program: Option<u32>) {
        self.programs.retain(|pid| Some(*pid) != program);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        testing::{created_by, focus_changed},
        wm::LATE,
    };

    const EDITOR: u32 = 1;
    const SLOW: u32 = 2;

    /// The window `id` of a process comes; whether it is late.
    fn comes(late: &mut Late, id: &str, pid: u32, took: Option<Duration>, press: bool) -> bool {
        let mut event = created_by(id, "app", None, None);
        if let Event::SurfaceCreated { pid: of, asked, .. } = &mut event {
            (*of, *asked) = (Some(pid), press);
        }
        late.hear(&event);
        late.comes(&Created::of(&event).unwrap(), took)
    }

    /// A person types in the editor `e`, and a slow program shows `a`.
    fn typing() -> Late {
        let mut late = Late::default();
        assert!(!comes(&mut late, "e", EDITOR, None, false));
        late.hear(&focus_changed(Some("e")));
        assert!(comes(&mut late, "a", SLOW, Some(LATE), false));
        late
    }

    #[test]
    fn each_window_of_a_late_program_is_late_until_the_person_goes_to_it() {
        let mut late = typing();
        assert!(comes(&mut late, "b", SLOW, None, false));
        let gone = Event::SurfaceDestroyed {
            surface: "a".into(),
        };
        late.hear(&gone);
        assert!(comes(&mut late, "c", SLOW, None, false), "after a splash");
        assert!(!comes(&mut late, "f", EDITOR, None, false), "a dialog");
        assert!(!comes(&mut late, "x", 3, None, false), "not known");
        late.hear(&focus_changed(Some("b")));
        late.hear(&focus_changed(Some("e")));
        assert!(!comes(&mut late, "d", SLOW, None, false), "they were there");
    }

    #[test]
    fn a_start_or_a_press_of_the_person_ends_it() {
        let soon = Some(Duration::from_secs(1));
        for (took, press) in [(soon, false), (None, true), (Some(LATE), true)] {
            let mut late = typing();
            assert!(!comes(&mut late, "b", SLOW, took, press));
            assert!(!comes(&mut late, "c", SLOW, None, false), "{took:?}");
        }
    }

    /// The person works in one window of a program and starts another one,
    /// which comes late: the dialogs of the first go on as before.
    #[test]
    fn a_program_in_use_is_not_late() {
        let mut late = typing();
        late.hear(&focus_changed(Some("a")));
        assert!(comes(&mut late, "b", SLOW, Some(LATE), false));
        assert!(!comes(&mut late, "c", SLOW, None, false));
    }
}
