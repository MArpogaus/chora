//! The lock of the session: behind it the agent is deaf and idle.

use crate::client::SETTINGS;

use super::{Call, Core, Effect, Input, Key};

impl Call {
    /// What a call does behind the lock: none makes the agent listen or
    /// answers for the person.
    pub(super) fn locked(self) -> Self {
        match self {
            Self::Confirm(_) | Self::Wake | Self::Talk(_) => Self::State,
            Self::Mute {
                mic: Some(false),
                speaker,
            } => Self::Mute { mic: None, speaker },
            other => other,
        }
    }
}

impl Core {
    /// At the lock the reply ends, a question of the agent is a no, and the
    /// sound and the words so far are gone. A question of a helper stays
    /// open for the person who comes back. The mode, the mute and the sleep
    /// of before hold after the unlock.
    pub(super) fn lock(&mut self, locked: bool) -> Vec<Effect> {
        if locked == self.locked {
            return Vec::new();
        }
        self.locked = locked;
        self.seq += 1;
        self.gate.reset();
        self.gate.forget();
        self.barge.reset();
        self.key = Key::default();
        if !locked {
            crate::log::info("the session is unlocked: the agent listens as before");
            self.sub_until = self.permission_until();
            return Vec::new();
        }
        crate::log::info("the session is locked: the agent hears nothing");
        self.pending.clear();
        self.dropped = Some(self.turn);
        if self.confirm.is_some() {
            self.answer(Some(false));
        }
        if (self.sub_confirm.as_ref()).is_some_and(|(name, _)| name == SETTINGS) {
            self.answer(Some(false));
        }
        self.stop(None)
    }

    /// Whether an input needs the person, who is not there behind the lock:
    /// sound, words, keys and answers.
    pub(super) const fn wants_person(input: &Input) -> bool {
        matches!(
            input,
            Input::Frame(_)
                | Input::MicDown
                | Input::PttDown
                | Input::PttUp
                | Input::ConfirmKey(_)
                | Input::ConfirmButton { .. }
                | Input::Transcript { .. }
        )
    }
}
