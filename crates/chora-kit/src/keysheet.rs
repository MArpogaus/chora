//! The rows of a key list (KIT3): what each of the four looks draws, made
//! once from the bindings. Words come from [`System`] (one wording per
//! action and language), a chord is spelled one way, and the actions of
//! one look are named by the look. A look draws its own costume around
//! the rows: its groups, its caps, its order.

use crate::actions::{Action, Level, Step, System, Turn};
use crate::volume::Change;
use crate::words::Language;

/// A row of a key list: what the bindings of one wording do.
#[derive(Clone, Debug, PartialEq)]
pub struct Row<L> {
    /// The action of the first binding of the row.
    pub action: Action<L>,
    /// What it does, in words.
    pub words: String,
    /// The chords that do it, as people read them, in the order of the
    /// bindings.
    pub chords: Vec<String>,
    /// The first binding, as the file spells it: the one that a click on
    /// the row acts like.
    pub binding: String,
}

/// The thin space that keeps an arrow off the plus before it.
const THIN: char = '\u{2009}';

/// The modifiers in the order that a key list spells them, whatever order
/// a binding names them in: `Alt+Super+x` is `Super+Alt+x`.
const MODIFIERS: [&str; 4] = ["Super", "Ctrl", "Alt", "Shift"];

/// The position of a key among [`MODIFIERS`], none for a key that is none.
fn modifier(key: &str) -> Option<usize> {
    MODIFIERS.iter().position(|m| m.eq_ignore_ascii_case(key))
}

/// The caps of a binding, one per key: the modifiers in the order of
/// [`MODIFIERS`], then the caps of [`crate::glass`], and `drag` or `right drag`
/// for a button of the pointer.
#[must_use]
pub fn caps(binding: &str) -> Vec<String> {
    let keys = || binding.split('+').filter(|key| !key.is_empty());
    let mut mods: Vec<&str> = keys().filter(|key| modifier(key).is_some()).collect();
    mods.sort_by_key(|key| modifier(key));
    mods.into_iter()
        .chain(keys().filter(|key| modifier(key).is_none()))
        .map(|key| match (key, modifier(key)) {
            (_, Some(at)) => MODIFIERS[at].to_owned(),
            ("BTN_LEFT", None) => "drag".to_owned(),
            ("BTN_RIGHT", None) => "right drag".to_owned(),
            (other, None) => crate::glass::cap(other),
        })
        .collect()
}

/// A binding as people read it: its caps joined by a plus, and a thin
/// space between the plus and an arrow, so that the arrow does not touch it.
#[must_use]
pub fn chord(binding: &str) -> String {
    let mut out = String::new();
    for (i, cap) in caps(binding).iter().enumerate() {
        if i > 0 {
            out.push('+');
            if cap.contains(['←', '→', '↑', '↓']) {
                out.push(THIN);
            }
        }
        out.push_str(cap);
    }
    out
}

/// The words of an action of the system, none for a command without a
/// program.
#[must_use]
pub fn words(system: &System, language: Language) -> Option<String> {
    let de = language == Language::De;
    let pick = |en: &str, german: &str| (if de { german } else { en }).to_owned();
    Some(match system {
        System::Run(command) if command.starts_with("fuzzel") => launch(de),
        System::Run(command) => {
            let program = command.split_whitespace().next()?;
            pick(&format!("Run {program}"), &format!("{program} ausführen"))
        }
        System::Terminal => pick("Open a terminal", "Terminal öffnen"),
        System::Launcher => launch(de),
        System::Keys => pick("All keys", "Alle Tasten"),
        System::Settings => pick("Settings", "Einstellungen"),
        System::Chat => pick("Chat with a helper", "Mit einem Helfer chatten"),
        System::Lock => pick("Lock the screen", "Bildschirm sperren"),
        System::Power => pick("Power menu", "Ausschalt-Menü"),
        System::Screenshot => pick("Take a screenshot", "Bildschirmfoto aufnehmen"),
        System::Screencast => pick("Record the screen", "Bildschirm aufnehmen"),
        System::Volume(Change::Up) => pick("Volume up", "Lauter"),
        System::Volume(Change::Down) => pick("Volume down", "Leiser"),
        System::Volume(Change::Mute) => pick("Mute sound", "Ton stumm"),
        System::Volume(Change::Set(percent)) => pick(
            &format!("Set the volume to {percent}%"),
            &format!("Lautstärke auf {percent} %"),
        ),
        System::Microphone => pick("Microphone on or off", "Mikrofon an oder aus"),
        System::Brightness(Level::Up) => pick("Screen brighter", "Bildschirm heller"),
        System::Brightness(Level::Down) => pick("Screen darker", "Bildschirm dunkler"),
        System::Close => pick("Close window", "Fenster schließen"),
        System::Give(to) => pick(
            &format!("Give window to {to}"),
            &format!("Fenster geben an {to}"),
        ),
        System::Drag => pick("Drag window", "Fenster ziehen"),
        System::Desk(Step::Next) => pick("Next desk", "Nächster Desktop"),
        System::Desk(Step::Previous) => pick("Previous desk", "Voriger Desktop"),
        System::Cube(Turn::Left) => pick("Turn the cube to the left", "Würfel nach links drehen"),
        System::Cube(Turn::Right) => {
            pick("Turn the cube to the right", "Würfel nach rechts drehen")
        }
    })
}

/// The words of the launcher.
fn launch(de: bool) -> String {
    if de {
        "Programm oder Befehl starten"
    } else {
        "Start a program or run a command"
    }
    .to_owned()
}

/// The place of an action of the system in a key list: the order of
/// [`System`], the volume keys in the order of the keys.
const fn rank(system: &System) -> u8 {
    match system {
        System::Run(_) => 0,
        System::Terminal => 1,
        System::Launcher => 2,
        System::Keys => 3,
        System::Settings => 4,
        System::Chat => 5,
        System::Lock => 6,
        System::Power => 7,
        System::Screenshot => 8,
        System::Screencast => 9,
        System::Volume(Change::Up) => 10,
        System::Volume(Change::Down) => 11,
        System::Volume(Change::Mute) => 12,
        System::Volume(Change::Set(_)) => 13,
        System::Microphone => 14,
        System::Brightness(Level::Up) => 15,
        System::Brightness(Level::Down) => 16,
        System::Close => 17,
        System::Give(_) => 18,
        System::Drag => 19,
        System::Desk(Step::Next) => 20,
        System::Desk(Step::Previous) => 21,
        System::Cube(Turn::Left) => 22,
        System::Cube(Turn::Right) => 23,
    }
}

/// Whether the keyboard itself shows what a binding does: the keys of the
/// brightness carry their picture, and a key list tells only the other
/// keys that do the same. The key of the microphone has a row: people
/// look for it in the list.
#[must_use]
pub fn is_pictured<L>(binding: &str, action: &Action<L>) -> bool {
    matches!(action, Action::System(System::Brightness(_))) && binding.starts_with("XF86")
}

/// The key of the key list that a person is told, of the `bindings` that
/// open it: the question mark, which is one key with Shift on every
/// layout, else the first of them. The slash is Shift and 7 on a German
/// keyboard, and F1 needs Fn on many a laptop.
#[must_use]
pub fn list_key<'a>(bindings: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let mut bindings = bindings.into_iter().peekable();
    let first = bindings.peek().copied();
    bindings.find(|b| is_question(b)).or(first)
}

/// Whether the key of a binding is the question mark.
fn is_question(binding: &str) -> bool {
    binding.rsplit('+').next() == Some("question")
}

/// The rows of `bindings`, one per wording: the actions of the system
/// first, in the order of [`System`], then the actions of the look in the
/// order of the bindings. `named` answers for a binding and its action
/// the words that the look gives it: for an action of the look they are
/// the only words (none: no row), for an action of the system they
/// replace the words of kit (none: those words). Bindings of one wording
/// share a row; one that [`is_pictured`] has none. The row of the key list
/// names the question mark alone where it is bound ([`list_key`]).
pub fn rows<'a, L: Clone + 'a>(
    bindings: impl IntoIterator<Item = (String, &'a Action<L>)>,
    language: Language,
    named: impl Fn(&str, &Action<L>) -> Option<String>,
) -> Vec<Row<L>> {
    let mut found: Vec<(Option<u8>, Row<L>)> = Vec::new();
    for (binding, action) in bindings {
        if is_pictured(&binding, action) {
            continue;
        }
        let (place, words) = match action {
            Action::System(system) => (
                Some(rank(system)),
                named(&binding, action).or_else(|| words(system, language)),
            ),
            Action::Look(_) => (None, named(&binding, action)),
        };
        let Some(words) = words else {
            continue;
        };
        let chord = chord(&binding);
        if let Some((rank, row)) = found
            .iter_mut()
            .find(|(_, row)| row.words == words && row.action_is_system() == place.is_some())
        {
            *rank = (*rank).min(place);
            let of_the_list = matches!(action, Action::System(System::Keys));
            if of_the_list && is_question(&binding) {
                row.chords = vec![chord];
                row.binding = binding;
            } else if !(of_the_list && is_question(&row.binding)) {
                row.chords.push(chord);
            }
            continue;
        }
        let row = Row {
            action: action.clone(),
            words,
            chords: vec![chord],
            binding,
        };
        found.push((place, row));
    }
    found.sort_by_key(|(place, _)| place.unwrap_or(u8::MAX));
    found.into_iter().map(|(_, row)| row).collect()
}

/// The keys that give a window to a look, as one row: the span of the
/// keys and the words of [`System::Give`] with the look unnamed. No file
/// binds them.
#[must_use]
pub fn give_row(language: Language) -> (String, String) {
    let (keys, _) = crate::give::keys_row("-");
    let any = match language {
        Language::En => "a look",
        Language::De => "einen Fenstermanager",
    };
    let words = words(&System::Give(any.to_owned()), language).unwrap_or_default();
    (keys, words)
}

/// The row of the keys that give a window to a look, but `own` (a window
/// is with its own look already): the span of the keys and "Move window to
/// another look". A look that draws it names the other looks in the
/// title above it, since a key list of 52 lines is the most that 800 px
/// hold and a row for each would not fit. No file binds the keys.
#[must_use]
pub fn move_row(own: &str, language: Language) -> (String, String) {
    let others: Vec<&(&str, &str)> = crate::give::KEYS
        .iter()
        .filter(|(_, to)| *to != own)
        .collect();
    let (Some((first, _)), Some((last, _))) = (others.first(), others.last()) else {
        return (String::new(), String::new());
    };
    let digit = last.rsplit('+').next().unwrap_or_default();
    let words = match language {
        Language::En => "Move window to another look",
        Language::De => "Fenster zu einem anderen Look",
    };
    (format!("{}-{digit}", chord(first)), words.to_owned())
}

impl<L> Row<L> {
    /// Whether the action of the row is one of the system.
    #[must_use]
    pub const fn action_is_system(&self) -> bool {
        matches!(self.action, Action::System(_))
    }
}
