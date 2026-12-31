//! What a key of the keyboard means to the field.

use crate::session::Key;

use xkbcommon::xkb::{
    Context,
    compose::{self, FeedResult, Status, Table},
    keysyms::{
        KEY_BackSpace as BACKSPACE, KEY_Delete as DELETE, KEY_End as END, KEY_Escape as ESCAPE,
        KEY_Home as HOME, KEY_Insert as INSERT, KEY_KP_Enter as KP_ENTER, KEY_Left as LEFT,
        KEY_Return as RETURN, KEY_Right as RIGHT, KEY_period as PERIOD,
    },
};

/// The modifiers that count.
#[derive(Clone, Copy, Debug, Default)]
pub struct Mods {
    /// Ctrl.
    pub ctrl: bool,
    /// Shift.
    pub shift: bool,
    /// Alt.
    pub alt: bool,
}

/// What a key press asks for.
#[derive(Debug, PartialEq, Eq)]
pub enum Decoded {
    /// A key of the draft.
    Key(Key),
    /// Ctrl+V or Shift+Insert: the clipboard.
    Paste,
    /// Ctrl+.: stop the helper.
    Stop,
    /// Nothing for the field.
    Ignore,
}

/// The meaning of a keysym with its modifiers and the text that the
/// keymap gives it. A key with Ctrl or Alt is never text: Alt+Y of a
/// question is a key of the window manager, and the field never takes it.
#[must_use]
pub fn decode(sym: u32, mods: Mods, utf8: &str) -> Decoded {
    match sym {
        RETURN | KP_ENTER if mods.shift => Decoded::Key(Key::Newline),
        RETURN | KP_ENTER => Decoded::Key(Key::Enter),
        ESCAPE => Decoded::Key(Key::Escape),
        BACKSPACE => Decoded::Key(Key::Backspace),
        DELETE => Decoded::Key(Key::Delete),
        LEFT => Decoded::Key(Key::Left),
        RIGHT => Decoded::Key(Key::Right),
        HOME => Decoded::Key(Key::Home),
        END => Decoded::Key(Key::End),
        INSERT if mods.shift => Decoded::Paste,
        0x76 | 0x56 if mods.ctrl => Decoded::Paste,
        PERIOD if mods.ctrl => Decoded::Stop,
        _ if mods.ctrl || mods.alt => Decoded::Ignore,
        _ if utf8.is_empty() || utf8.chars().any(char::is_control) => Decoded::Ignore,
        _ => Decoded::Key(Key::Text(utf8.to_owned())),
    }
}

/// The dead keys and the Compose key, by the Compose file of the locale.
#[derive(Default)]
pub struct Compose(Option<compose::State>);

impl Compose {
    /// The compose table of the locale of the session; without one a dead
    /// key does nothing.
    #[must_use]
    pub fn of_session(context: &Context) -> Self {
        let locale = ["LC_ALL", "LC_CTYPE", "LANG"]
            .into_iter()
            .filter_map(std::env::var_os)
            .find(|name| !name.is_empty())
            .unwrap_or_else(|| "C".into());
        let table = Table::new_from_locale(context, &locale, compose::COMPILE_NO_FLAGS);
        Self(
            table
                .ok()
                .map(|t| compose::State::new(&t, compose::STATE_NO_FLAGS)),
        )
    }

    /// The meaning of a key, as [`decode`], after the keys of a sequence:
    /// they do nothing until the last one, which is the text of all.
    pub fn decode(&mut self, sym: u32, mods: Mods, utf8: &str) -> Decoded {
        let chord = mods.ctrl || mods.alt;
        let Some(state) = self.0.as_mut().filter(|_| !chord) else {
            return decode(sym, mods, utf8);
        };
        if state.feed(sym.into()) == FeedResult::Ignored {
            return decode(sym, mods, utf8);
        }
        match state.status() {
            Status::Nothing => decode(sym, mods, utf8),
            Status::Composed => match state.utf8() {
                Some(text) => Decoded::Key(Key::Text(text)),
                None => Decoded::Ignore,
            },
            Status::Composing | Status::Cancelled => Decoded::Ignore,
        }
    }

    /// Forgets a sequence that has no end, as when the focus leaves.
    pub fn reset(&mut self) {
        if let Some(state) = &mut self.0 {
            state.reset();
        }
    }
}

/// Whether a held key repeats: text and editing do, Enter and Esc do not.
#[must_use]
pub fn repeats(key: &Key) -> bool {
    !matches!(key, Key::Enter | Key::Newline | Key::Escape)
}

#[cfg(test)]
mod tests {
    use super::*;
    use xkbcommon::xkb;

    const NONE: Mods = Mods {
        ctrl: false,
        shift: false,
        alt: false,
    };

    #[test]
    fn enter_sends_and_shift_enter_breaks_the_line() {
        assert_eq!(decode(RETURN, NONE, "\r"), Decoded::Key(Key::Enter));
        let shift = Mods {
            shift: true,
            ..NONE
        };
        assert_eq!(decode(RETURN, shift, "\r"), Decoded::Key(Key::Newline));
    }

    #[test]
    fn ctrl_v_pastes_and_a_chord_is_no_text() {
        let ctrl = Mods { ctrl: true, ..NONE };
        assert_eq!(decode(0x76, ctrl, "\u{16}"), Decoded::Paste);
        assert_eq!(decode(0x79, ctrl, "\u{19}"), Decoded::Ignore);
        let alt = Mods { alt: true, ..NONE };
        assert_eq!(decode(0x79, alt, "y"), Decoded::Ignore);
    }

    #[test]
    fn ctrl_period_stops_the_helper() {
        let ctrl = Mods { ctrl: true, ..NONE };
        assert_eq!(decode(PERIOD, ctrl, "."), Decoded::Stop);
        assert_eq!(
            decode(PERIOD, NONE, "."),
            Decoded::Key(Key::Text(".".into()))
        );
    }

    /// The dead key of a German keyboard makes a letter with the next one,
    /// and with the space bar its own sign. Shift between them ends nothing.
    #[test]
    fn a_dead_key_makes_a_letter_with_the_next_one() {
        const ACUTE: u32 = 0xfe51;
        const CIRCUMFLEX: u32 = 0xfe52;
        let text = |text: &str| Decoded::Key(Key::Text(text.into()));
        let table = Table::new_from_buffer(
            &Context::new(xkb::CONTEXT_NO_FLAGS),
            "<dead_acute> <e> : \"é\"\n<dead_circumflex> <space> : \"^\"\n",
            "de_DE.UTF-8",
            compose::FORMAT_TEXT_V1,
            compose::COMPILE_NO_FLAGS,
        );
        let state = compose::State::new(&table.expect("a table"), compose::STATE_NO_FLAGS);
        let mut compose = Compose(Some(state));
        let mut key = |sym, utf8| compose.decode(sym, NONE, utf8);
        assert_eq!(key(ACUTE, ""), Decoded::Ignore);
        assert_eq!(key(0x65, "e"), text("é"));
        assert_eq!(key(0x65, "e"), text("e"));
        assert_eq!(key(CIRCUMFLEX, ""), Decoded::Ignore);
        assert_eq!(key(0xffe1, ""), Decoded::Ignore, "Shift");
        assert_eq!(key(0x20, " "), text("^"));
        assert_eq!(key(0xe4, "ä"), text("ä"));
    }

    #[test]
    fn a_character_is_text() {
        assert_eq!(decode(0xe4, NONE, "ä"), Decoded::Key(Key::Text("ä".into())));
        assert_eq!(decode(0xffe1, NONE, ""), Decoded::Ignore);
    }
}
