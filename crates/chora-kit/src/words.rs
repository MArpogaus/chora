//! The words of the screen: one `match` per language, English and
//! German, chosen by the language setting. A HUD folder or a look never changes a word.

/// The language of the words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    /// English.
    En,
    /// German.
    De,
}

impl Language {
    /// The language of a tag such as `de`, `de_DE.UTF-8` or `en-US`;
    /// every language but German gets English.
    #[must_use]
    pub fn from_tag(tag: &str) -> Self {
        let language = tag.split(['_', '-', '.', '@']).next().unwrap_or_default();
        if language.eq_ignore_ascii_case("de") {
            Self::De
        } else {
            Self::En
        }
    }

    /// The language of the session, from `LC_ALL`, `LC_MESSAGES` and
    /// `LANG`, the first one set. An empty value is unset.
    #[must_use]
    pub fn of_session() -> Self {
        Self::of_env(|name| std::env::var(name).ok())
    }

    /// The language of the variables that `get` reads: `LC_ALL`, then
    /// `LC_MESSAGES`, then `LANG`; an empty value is unset.
    #[must_use]
    pub fn of_env(get: impl Fn(&str) -> Option<String>) -> Self {
        let tag = locale_by("LC_MESSAGES", get);
        tag.map_or(Self::En, |tag| Self::from_tag(&tag))
    }
}

/// The locale of the session for a category, such as `LC_MESSAGES` for its
/// words or `LC_CTYPE` for its characters. None without one.
#[must_use]
pub fn locale(category: &str) -> Option<String> {
    locale_by(category, |name| std::env::var(name).ok())
}

/// The first of `LC_ALL`, the category and `LANG` that `get` answers; an
/// empty value is unset.
fn locale_by(category: &str, get: impl Fn(&str) -> Option<String>) -> Option<String> {
    (["LC_ALL", category, "LANG"].into_iter())
        .find_map(|name| get(name).filter(|value| !value.is_empty()))
}

/// A word of the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    /// The voice is asleep and waits for its name.
    Asleep,
    /// The voice listens.
    Listening,
    /// The voice thinks.
    Thinking,
    /// A turn runs.
    Working,
    /// The voice speaks.
    Speaking,
    /// The title of a question without a helper.
    Question,
    /// A helper that waits for work.
    Idle,
    /// A helper that finished.
    Done,
    /// A helper that cannot go on.
    Blocked,
    /// The voice is switched off.
    VoiceOff,
    /// The badge of a muted microphone.
    Muted,
    /// The state of a helper at rest while the microphone is muted.
    MicOff,
    /// The transcript goes on above what shows.
    OlderMessages,
    /// The transcript goes on below what shows.
    NewerMessages,
    /// The microphone was switched on.
    MicOn,
    /// The microphone did not switch.
    MicError,
    /// A setting is not saved: the disk is full.
    NotSavedFull,
    /// A setting is not saved: the file or its folder is not to be written.
    NotSavedRight,
    /// The row that opens the chat.
    ChatRow,
    /// The name of the chat launcher.
    ChatLauncher,
    /// Several helpers work.
    Helpers,
    /// One helper works.
    HelperOne,
    /// The button that stops a turn.
    Stop,
    /// The button that closes the chat.
    Close,
    /// The name of the person in the chat.
    You,
    /// The title of a question of a helper.
    CardTitle,
    /// The keys that answer a question.
    KeyLine,
    /// A spoken yes does not answer.
    NoVoiceYes,
    /// The left button.
    Yes,
    /// The right button.
    No,
    /// The question was allowed.
    Allowed,
    /// The question was refused.
    Refused,
    /// The question timed out.
    NoAnswer,
    /// A press that a program made.
    Injected,
    /// The detail of a question does not fit on the card.
    TooLong,
    /// Another program has the keys that answer.
    KeysTaken,
    /// Typed text does not answer.
    TypedYes,
    /// Typed text does not answer, beside a card that names the keys.
    TypingNoAnswer,
    /// A question waits.
    Waiting,
    /// The hint of the input field.
    FieldHint,
    /// The hint of the input field in the margin column, which names the
    /// helper: `{to}`.
    WriteTo,
    /// The voice control does not answer.
    Offline,
    /// Closing the chat does not stop a helper.
    CloseNote,
    /// The greeting of the paperclip at the first start.
    Greeting,
    /// The greeting of the paperclip when no helper is set up.
    GreetingNoHelper,
    /// No helper exists.
    NoHelper,
    /// The state word of a helper door while no helper runs.
    NoHelperDoor,
    /// The prompt of the launcher, the same in every look.
    StartAProgram,
    /// Messages of the transcript are missing.
    Dropped,
    /// Typed text waits and was changed after Enter.
    NotSent,
    /// The draft has more lines than show.
    Lines,
    /// Enter again sends a draft of many lines.
    SendLines,
    /// A look with one problem.
    HudNoticeOne,
    /// A look with several problems.
    HudNotice,
    /// The control that steps back from a face of a cube.
    StepBack,
    /// The hint over a title drag that cannot leave its face on one
    /// screen: the helper pulls the window out.
    PullHint,
    /// The control that steps into a face of a cube.
    StepIn,
    /// The control that turns a cube to the left.
    TurnLeft,
    /// The control that turns a cube to the right.
    TurnRight,
    /// The control that opens a cube.
    OpenCube,
    /// The title of the task card of the screencast.
    ScreencastTitle,
    /// The card of the screencast while nothing records.
    ScreencastIdle,
    /// The card of the screencast while the screen is recorded.
    ScreencastOn,
    /// The door that starts the screencast.
    ScreencastStart,
    /// The title of a notice about the screencast.
    ScreencastNotice,
    /// The helper does not answer the request to record.
    ScreencastNoAnswer,
    /// The title of the volume indicator.
    Volume,
    /// The sound output is muted.
    SoundMuted,
    /// The control that mutes the sound output.
    Mute,
    /// The control that unmutes the sound output.
    Unmute,
    /// There is no sound: the words of a person, whatever the reason.
    SoundUnavailable,
    /// The volume program `wpctl` is not installed.
    NoWpctl,
    /// No sound output device is there.
    NoOutputDevice,
    /// The sound server does not answer.
    NoSoundAnswer,
    /// A change of the volume failed.
    ChangeFailed,
    /// A typed key that does nothing in the construct; `{key}` shows the
    /// keys.
    KeysWalk,
    /// On a free seat of a cylinder.
    DropHere,
    /// The names of the panes went; `{key}` brings them back.
    NamesHidden,
    /// The same as [`Self::NamesHidden`] while no key does it.
    NamesHiddenBare,
    /// A window that finds no room in the view of the construct; `{key}`
    /// shows the window list.
    NoRoom,
    /// The same as [`Self::NoRoom`] where no key shows the list.
    NoRoomBare,
    /// A window of the construct that the person is not in asks for them on
    /// its own; `{key}` shows all windows.
    WindowCalls,
    /// The same as [`Self::WindowCalls`] while no key shows them.
    WindowCallsBare,
    /// A chord that tiling swallows because nothing is bound to it: `{chord}`
    /// does nothing, `{key}` shows the keys.
    KeyUnbound,
    /// The same as [`Self::KeyUnbound`] while no key is bound to the key
    /// list.
    KeyUnboundBare,
    /// The prompt of the Looks menu of the tiling bar; the rows follow.
    MoveThisWindowTo,
    /// The one row of the Looks menu while no other look runs.
    NoOtherLook,
    /// The one row of the Looks menu while no window has the focus: there
    /// is nothing to move.
    NoWindowToMove,
    /// The title of the notice for a setting that is not in its file.
    NotSaved,
    /// How long such a setting holds if it applies; the file.
    NotSavedFile,
    /// A line typed before a helper was picked from the list.
    PickFirst,
    /// The entry of the list that starts a helper for a project.
    NewHelper,
    /// A give key with no window to give.
    NoWindowToGive,
    /// The close key where no window is marked.
    NoWindowToClose,
    /// The search of the window list finds nothing.
    NoWindowFound,
    /// A window manager `{manager}` did not take a window.
    GiveRefused,
    /// The step of a task: `{step}` of `{steps}`.
    Step,
    /// The key line of the chat: Return sends.
    Send,
    /// A hint: the keys that walk.
    Walk,
    /// A hint: Return flies into the pane ahead.
    FlyIn,
    /// A hint: Tab shows the windows.
    WindowsHint,
    /// A hint: the key of the help.
    AllKeys,
    /// The footer of the window list: the arrows choose.
    Choose,
    /// The footer of the window list: Return flies to the window.
    FlyTo,
    /// The footer of the help: the arrows move.
    MoveSelection,
    /// The footer of a search: Esc clears it.
    Clear,
    /// The empty search line of the window list.
    FindWindow,
    /// The empty search line of the help.
    SearchKeys,
    /// The count of the window list: `{count}` windows.
    WindowCount,
    /// A hint: the key of the cube.
    Cube,
    /// The count of the window list for one window.
    WindowOne,
    /// The count of the found keys of the help.
    KeysMatch,
    /// The footer of the help.
    OnlyNow,
    /// The tag of a group of keys that every look shares.
    EveryLook,
    /// The cube face label: face `{face}` of `{faces}`.
    Face,
    /// The step of a helper's task, in a header: step `{step}` of `{steps}`.
    StepOf,
}

/// Every word, for the checks of the tests.
pub const ALL: [Word; 116] = [
    Word::Asleep,
    Word::Listening,
    Word::Thinking,
    Word::Working,
    Word::Speaking,
    Word::Question,
    Word::Idle,
    Word::Done,
    Word::Blocked,
    Word::VoiceOff,
    Word::Muted,
    Word::MicOff,
    Word::OlderMessages,
    Word::NewerMessages,
    Word::MicOn,
    Word::MicError,
    Word::NotSavedFull,
    Word::NotSavedRight,
    Word::ChatRow,
    Word::ChatLauncher,
    Word::Helpers,
    Word::HelperOne,
    Word::Stop,
    Word::Close,
    Word::You,
    Word::CardTitle,
    Word::KeyLine,
    Word::NoVoiceYes,
    Word::Yes,
    Word::No,
    Word::Allowed,
    Word::Refused,
    Word::NoAnswer,
    Word::Injected,
    Word::TooLong,
    Word::KeysTaken,
    Word::TypedYes,
    Word::TypingNoAnswer,
    Word::Waiting,
    Word::FieldHint,
    Word::WriteTo,
    Word::Offline,
    Word::CloseNote,
    Word::Greeting,
    Word::GreetingNoHelper,
    Word::NoHelper,
    Word::NoHelperDoor,
    Word::StartAProgram,
    Word::Dropped,
    Word::NotSent,
    Word::Lines,
    Word::SendLines,
    Word::HudNoticeOne,
    Word::HudNotice,
    Word::StepBack,
    Word::PullHint,
    Word::StepIn,
    Word::TurnLeft,
    Word::TurnRight,
    Word::OpenCube,
    Word::ScreencastTitle,
    Word::ScreencastIdle,
    Word::ScreencastOn,
    Word::ScreencastStart,
    Word::ScreencastNotice,
    Word::ScreencastNoAnswer,
    Word::Volume,
    Word::SoundMuted,
    Word::Mute,
    Word::Unmute,
    Word::SoundUnavailable,
    Word::NoWpctl,
    Word::NoOutputDevice,
    Word::NoSoundAnswer,
    Word::ChangeFailed,
    Word::KeysWalk,
    Word::DropHere,
    Word::NamesHidden,
    Word::NamesHiddenBare,
    Word::NoRoom,
    Word::NoRoomBare,
    Word::WindowCalls,
    Word::WindowCallsBare,
    Word::KeyUnbound,
    Word::KeyUnboundBare,
    Word::MoveThisWindowTo,
    Word::NoOtherLook,
    Word::NoWindowToMove,
    Word::NotSaved,
    Word::NotSavedFile,
    Word::PickFirst,
    Word::NewHelper,
    Word::NoWindowToGive,
    Word::NoWindowToClose,
    Word::NoWindowFound,
    Word::GiveRefused,
    Word::Step,
    Word::Send,
    Word::Walk,
    Word::FlyIn,
    Word::WindowsHint,
    Word::AllKeys,
    Word::Choose,
    Word::FlyTo,
    Word::MoveSelection,
    Word::Clear,
    Word::FindWindow,
    Word::SearchKeys,
    Word::WindowCount,
    Word::WindowOne,
    Word::Cube,
    Word::KeysMatch,
    Word::OnlyNow,
    Word::EveryLook,
    Word::Face,
    Word::StepOf,
];

impl Word {
    /// The text in a language, with its `{fields}` unfilled.
    #[must_use]
    pub fn text(self, language: Language) -> &'static str {
        match language {
            Language::En => self.en(),
            Language::De => self.de(),
        }
    }

    #[allow(clippy::too_many_lines, reason = "one line per word")]
    fn en(self) -> &'static str {
        match self {
            Self::Asleep => "Asleep. Say “Hey Chora”.",
            Self::Listening => "Listening",
            Self::Thinking => "Thinking",
            Self::Working => "Working",
            Self::Speaking => "Speaking",
            Self::Question => "Question for you",
            Self::Idle => "Idle",
            Self::Done => "Done",
            Self::Blocked => "Blocked",
            Self::VoiceOff => "Voice off",
            Self::Muted => "Microphone off. Click here to turn it on.",
            Self::MicOff => "mic off",
            Self::OlderMessages => "\u{2191} Older messages",
            Self::NewerMessages => "\u{2193} Newer messages",
            Self::MicOn => "Microphone on.",
            Self::MicError => "I could not switch the microphone.",
            Self::NotSavedFull => "There is no space left on the disk.",
            Self::NotSavedRight => "The settings file is write-protected.",
            Self::ChatRow => "Chat ...",
            Self::ChatLauncher => "Chat with a helper",
            Self::Helpers => "{n} helpers working",
            Self::HelperOne => "1 helper working",
            Self::Stop => "Stop",
            Self::Close => "Close",
            Self::You => "You",
            Self::CardTitle => "Question from {name}",
            Self::KeyLine => "Press {yes} to allow or {no} to refuse.",
            Self::NoVoiceYes => "A spoken “yes” does not count.",
            Self::Yes => "Yes",
            Self::No => "No",
            Self::Allowed => "Allowed.",
            Self::Refused => "Refused.",
            Self::NoAnswer => "No answer in time. Refused.",
            Self::Injected => "Please use your own mouse or keyboard.",
            Self::TooLong => "Too long to show. Refused.",
            Self::KeysTaken => "Click Yes or No. Another program has the keys.",
            Self::TypedYes => "Typing does not answer. Press {yes} or {no}, or click Yes or No.",
            Self::TypingNoAnswer => "Typing does not answer.",
            Self::Greeting => {
                "Hi, I am your helper. Click me to ask for something. Click anywhere else to close this balloon."
            }
            Self::GreetingNoHelper => {
                "Hi, I am your helper, but no helper is set up yet, so you cannot ask anything. Click me to see what to do. Click anywhere else to close this balloon."
            }
            Self::Waiting => "A question is waiting.",
            Self::FieldHint => "Type a message, then Enter.",
            Self::WriteTo => "Write to {to}",
            Self::Offline => "Cannot reach voice control. Trying again every 5 s.",
            Self::CloseNote => "{name} goes on working.",
            Self::NoHelper => "No helper is set up. Ask the person who set up this computer.",
            Self::NoHelperDoor => "No helper",
            Self::StartAProgram => "Start a program",
            Self::Dropped => "Earlier messages were dropped.",
            Self::NotSent => "Not sent. Press Enter to send.",
            Self::Lines => "{n} lines",
            Self::SendLines => "Press Enter again to send {n} lines",
            Self::HudNoticeOne => {
                "The look “{name}” has 1 problem, so the old look stays. Choose another look in the settings, or ask who made it."
            }
            Self::HudNotice => {
                "The look “{name}” has {n} problems, so the old look stays. Choose another look in the settings, or ask who made it."
            }
            Self::StepBack => "Step back",
            Self::PullHint => "Ask the helper to pull this window out",
            Self::StepIn => "Step in",
            Self::TurnLeft => "Turn left",
            Self::TurnRight => "Turn right",
            Self::OpenCube => "Open cube",
            Self::ScreencastTitle => "Record a chora screencast",
            Self::ScreencastIdle => "Not recording",
            Self::ScreencastOn => "Recording the screen",
            Self::ScreencastStart => "Start",
            Self::ScreencastNotice => "Screencast",
            Self::ScreencastNoAnswer => "The helper does not answer.",
            Self::Volume => "Volume",
            Self::SoundMuted => "Muted",
            Self::Mute => "Mute",
            Self::Unmute => "Unmute",
            Self::SoundUnavailable => "Sound unavailable",
            Self::NoWpctl => "wpctl not found",
            Self::NoOutputDevice => "No output device",
            Self::NoSoundAnswer => "No answer",
            Self::ChangeFailed => "Change failed",
            Self::KeysWalk => "The keys walk here. {key} shows them all.",
            Self::DropHere => "Drop a window here",
            Self::NamesHidden => "The names are hidden. {key} shows them.",
            Self::NamesHiddenBare => "The names are hidden.",
            Self::NoRoom => "No room in view. {key} lists the window.",
            Self::NoRoomBare => "No room in view. The window list has the window.",
            Self::WindowCalls => "{window} asks for you. {key} shows all windows.",
            Self::WindowCallsBare => "{window} asks for you.",
            Self::KeyUnbound => "{chord} does nothing here. {key} shows all keys.",
            Self::KeyUnboundBare => "{chord} does nothing here.",
            Self::MoveThisWindowTo => "Move this window to ",
            Self::NoOtherLook => "No other look is running",
            Self::NoWindowToMove => "No window to move",
            Self::NotSaved => "Setting not saved",
            Self::NotSavedFile => "It holds until you log off. {file} stays as it is.",
            Self::PickFirst => "Pick a helper first: type its number and press Enter, or click it.",
            Self::NewHelper => "New helper for {project}",
            Self::NoWindowToGive => "No window to give.",
            Self::NoWindowToClose => "No window is marked to close.",
            Self::NoWindowFound => "No window found",
            Self::GiveRefused => "{manager} did not take the window.",
            Self::Step => "{step} of {steps}",
            Self::Send => "Send",
            Self::Walk => "Walk",
            Self::FlyIn => "Fly in",
            Self::WindowsHint => "Windows",
            Self::AllKeys => "All keys",
            Self::Choose => "Choose",
            Self::FlyTo => "Fly to it",
            Self::MoveSelection => "Move",
            Self::Clear => "Clear",
            Self::FindWindow => "Type to find a window",
            Self::SearchKeys => "Type to search the keys",
            Self::WindowCount => "{count} windows",
            Self::WindowOne => "1 window",
            Self::Cube => "Cube",
            Self::KeysMatch => "{count} keys match",
            Self::OnlyNow => "Only the keys that work now are listed.",
            Self::EveryLook => "every look",
            Self::Face => "face {face} of {faces}",
            Self::StepOf => "step {step} of {steps}",
        }
    }

    #[allow(clippy::too_many_lines, reason = "one line per word")]
    fn de(self) -> &'static str {
        match self {
            Self::Asleep => "Schläft. Sagen Sie „Hallo Chora“.",
            Self::Listening => "Hört zu",
            Self::Thinking => "Denkt nach",
            Self::Working => "Arbeitet",
            Self::Speaking => "Spricht",
            Self::Question => "Frage an Sie",
            Self::Idle => "Bereit",
            Self::Done => "Fertig",
            Self::Blocked => "Blockiert",
            Self::VoiceOff => "Sprache aus",
            Self::Muted => "Mikrofon aus. Zum Einschalten hier klicken.",
            Self::MicOff => "Mikro aus",
            Self::OlderMessages => "\u{2191} Ältere Nachrichten",
            Self::NewerMessages => "\u{2193} Neuere Nachrichten",
            Self::MicOn => "Mikrofon an.",
            Self::MicError => "Ich konnte das Mikrofon nicht schalten.",
            Self::NotSavedFull => "Auf dem Datenträger ist kein Platz mehr.",
            Self::NotSavedRight => "Die Einstellungsdatei ist schreibgeschützt.",
            Self::ChatRow => "Chat ...",
            Self::ChatLauncher => "Mit einem Helfer chatten",
            Self::Helpers => "{n} Helfer arbeiten",
            Self::HelperOne => "1 Helfer arbeitet",
            Self::Stop => "Anhalten",
            Self::Close => "Schließen",
            Self::You => "Sie",
            Self::CardTitle => "Frage von {name}",
            Self::KeyLine => "{yes} zum Erlauben, {no} zum Ablehnen drücken.",
            Self::NoVoiceYes => "Ein gesprochenes „Ja“ zählt hier nicht.",
            Self::Yes => "Ja",
            Self::No => "Nein",
            Self::Allowed => "Erlaubt.",
            Self::Refused => "Abgelehnt.",
            Self::NoAnswer => "Keine Antwort rechtzeitig. Abgelehnt.",
            Self::Injected => "Bitte mit eigener Maus oder Tastatur antworten.",
            Self::TooLong => "Zu lang zum Anzeigen. Abgelehnt.",
            Self::KeysTaken => "Ja oder Nein klicken. Ein anderes Programm hat die Tasten.",
            Self::TypedYes => {
                "Tippen beantwortet die Frage nicht. {yes} oder {no} drücken oder Ja oder Nein klicken."
            }
            Self::TypingNoAnswer => "Tippen beantwortet die Frage nicht.",
            Self::Greeting => {
                "Hallo, ich bin Ihr Helfer. Klicken Sie mich an, um etwas zu fragen. Mit einem Klick irgendwo sonst schließt sich dieser Ballon."
            }
            Self::GreetingNoHelper => {
                "Hallo, ich bin Ihr Helfer, aber es ist noch keiner eingerichtet, Sie können nichts fragen. Klicken Sie mich an, um zu sehen, was zu tun ist. Mit einem Klick irgendwo sonst schließt sich dieser Ballon."
            }
            Self::Waiting => "Eine Frage wartet.",
            Self::FieldHint => "Nachricht eingeben, dann Enter.",
            Self::WriteTo => "An {to} schreiben",
            Self::Offline => "Sprachsteuerung nicht erreichbar. Neuer Versuch alle 5 s.",
            Self::CloseNote => "{name} arbeitet weiter.",
            Self::NoHelper => "Kein Helfer eingerichtet. Fragen Sie, wer den Computer betreut.",
            Self::NoHelperDoor => "Kein Helfer",
            Self::StartAProgram => "Programm starten",
            Self::Dropped => "Frühere Nachrichten wurden verworfen.",
            Self::NotSent => "Nicht gesendet. Zum Senden Enter drücken.",
            Self::Lines => "{n} Zeilen",
            Self::SendLines => "Zum Senden von {n} Zeilen noch einmal Enter drücken",
            Self::HudNoticeOne => {
                "Das Aussehen „{name}“ hat 1 Fehler, das alte bleibt. Wählen Sie in den Einstellungen ein anderes oder fragen Sie, wer es gemacht hat."
            }
            Self::HudNotice => {
                "Das Aussehen „{name}“ hat {n} Fehler, das alte bleibt. Wählen Sie in den Einstellungen ein anderes oder fragen Sie, wer es gemacht hat."
            }
            Self::StepBack => "Zurücktreten",
            Self::PullHint => "Bitten Sie den Helfer, dieses Fenster herauszuziehen",
            Self::StepIn => "Hineingehen",
            Self::TurnLeft => "Nach links drehen",
            Self::TurnRight => "Nach rechts drehen",
            Self::OpenCube => "Würfel öffnen",
            Self::ScreencastTitle => "Chora-Bildschirmaufnahme erstellen",
            Self::ScreencastIdle => "Keine Aufnahme",
            Self::ScreencastOn => "Der Bildschirm wird aufgenommen",
            Self::ScreencastStart => "Starten",
            Self::ScreencastNotice => "Bildschirmaufnahme",
            Self::ScreencastNoAnswer => "Der Helfer antwortet nicht.",
            Self::Volume => "Lautstärke",
            Self::SoundMuted => "Stumm",
            Self::Mute => "Ton aus",
            Self::Unmute => "Ton an",
            Self::SoundUnavailable => "Ton nicht verfügbar",
            Self::NoWpctl => "wpctl nicht gefunden",
            Self::NoOutputDevice => "Kein Ausgabegerät",
            Self::NoSoundAnswer => "Keine Antwort",
            Self::ChangeFailed => "Änderung fehlgeschlagen",
            Self::KeysWalk => "Hier bewegen die Tasten die Ansicht. {key} zeigt alle.",
            Self::DropHere => "Fenster hier ablegen",
            Self::NamesHidden => "Die Namen sind ausgeblendet. {key} zeigt sie.",
            Self::NamesHiddenBare => "Die Namen sind ausgeblendet.",
            Self::NoRoom => "Kein Platz in der Ansicht. {key} zeigt die Liste der Fenster.",
            Self::NoRoomBare => "Kein Platz in der Ansicht. Das Fenster steht in der Fensterliste.",
            Self::WindowCalls => "{window} ruft dich. {key} zeigt alle Fenster.",
            Self::WindowCallsBare => "{window} ruft dich.",
            Self::KeyUnbound => "{chord} ist hier nicht belegt. {key} zeigt alle Tasten.",
            Self::KeyUnboundBare => "{chord} ist hier nicht belegt.",
            Self::MoveThisWindowTo => "Dieses Fenster verschieben nach ",
            Self::NoOtherLook => "Kein anderer Look läuft",
            Self::NoWindowToMove => "Kein Fenster zum Verschieben",
            Self::NotSaved => "Einstellung nicht gespeichert",
            Self::NotSavedFile => "Sie gilt bis zum Abmelden. {file} bleibt, wie sie ist.",
            Self::PickFirst => {
                "Wählen Sie zuerst einen Helfer: Nummer eingeben und Enter drücken, oder anklicken."
            }
            Self::NewHelper => "Neuer Helfer für {project}",
            Self::NoWindowToGive => "Kein Fenster zum Weitergeben.",
            Self::NoWindowToClose => "Kein Fenster ist zum Schließen markiert.",
            Self::NoWindowFound => "Kein Fenster gefunden",
            Self::GiveRefused => "{manager} hat das Fenster nicht genommen.",
            Self::Step => "{step} von {steps}",
            Self::Send => "Senden",
            Self::Walk => "Gehen",
            Self::FlyIn => "Hineinfliegen",
            Self::WindowsHint => "Fenster",
            Self::AllKeys => "Alle Tasten",
            Self::Choose => "Wählen",
            Self::FlyTo => "Hinfliegen",
            Self::MoveSelection => "Bewegen",
            Self::Clear => "Leeren",
            Self::FindWindow => "Tippen Sie, um ein Fenster zu finden",
            Self::SearchKeys => "Tippen Sie, um die Tasten zu durchsuchen",
            Self::WindowCount => "{count} Fenster",
            Self::WindowOne => "1 Fenster",
            Self::Cube => "Würfel",
            Self::KeysMatch => "{count} Tasten passen",
            Self::OnlyNow => "Nur die Tasten, die jetzt gehen, stehen hier.",
            Self::EveryLook => "in jeder Ansicht",
            Self::Face => "Seite {face} von {faces}",
            Self::StepOf => "Schritt {step} von {steps}",
        }
    }
}

/// The word with its `{fields}` filled.
#[must_use]
pub fn say(language: Language, word: Word, fields: &[(&str, &str)]) -> String {
    crate::hud::expand(word.text(language), |name| {
        fields
            .iter()
            .find(|(field, _)| *field == name)
            .map(|(_, value)| (*value).to_owned())
    })
}

/// The word of a state such as `working`, if it is one: the states of
/// `voice.state` and of a helper, and `muted` for a microphone that is off.
#[must_use]
pub fn state(name: &str) -> Option<Word> {
    Some(match name {
        "asleep" => Word::Asleep,
        "listening" => Word::Listening,
        "thinking" => Word::Thinking,
        "working" => Word::Working,
        "question" => Word::Question,
        "speaking" => Word::Speaking,
        "idle" => Word::Idle,
        "done" => Word::Done,
        "blocked" => Word::Blocked,
        "muted" => Word::MicOff,
        _ => return None,
    })
}

/// A row of the agents list: `Atlas · working · Write file (2/2)`; no
/// task, no last part, and no state, no word of it.
#[must_use]
pub fn row(language: Language, name: &str, state_name: &str, task: &str) -> String {
    let state_text = state(state_name).map_or_else(
        || state_name.to_owned(),
        |word| match word {
            Word::MicOff => word.text(language).to_owned(),
            _ => word.text(language).to_lowercase(),
        },
    );
    let parts = [name, &state_text, task].into_iter();
    parts
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

/// The text in at most `most` characters: a longer one ends at a whole
/// word, if it has one, with a `…`.
#[must_use]
pub fn cut(text: &str, most: usize) -> String {
    let Some((end, _)) = text.char_indices().nth(most) else {
        return text.to_owned();
    };
    let start = &text[..end];
    let whole = if text[end..].starts_with(' ') {
        start
    } else {
        start.rsplit_once(' ').map_or(start, |(words, _)| words)
    };
    format!("{}…", whole.trim_end_matches([' ', ',', ':', ';', '.']))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    fn fields(text: &str) -> BTreeSet<&str> {
        text.split('{')
            .skip(1)
            .filter_map(|rest| rest.split_once('}').map(|(name, _)| name))
            .collect()
    }

    /// The word Look is the name of a desktop where the Looks door of the
    /// tiling bar says so; no other word of the screen has it.
    fn avoids_jargon(word: Word, text: &str) -> bool {
        let says_look = matches!(word, Word::NoOtherLook);
        ["chora-", "HUD", "ACP"]
            .iter()
            .all(|jargon| !text.contains(jargon))
            && (says_look || !text.contains("Look"))
            && !text.to_lowercase().contains("agent")
    }

    fn has_command(text: &str) -> bool {
        text.contains("--") || text.contains("chora") && text.contains(':')
    }

    #[test]
    fn a_quoted_word_takes_the_quotes_of_its_language() {
        assert!(
            Word::NoVoiceYes
                .text(Language::En)
                .contains("\u{201c}yes\u{201d}")
        );
        assert!(
            Word::NoVoiceYes
                .text(Language::De)
                .contains("\u{201e}Ja\u{201c}")
        );
        for word in ALL {
            assert!(!word.text(Language::En).contains('"'), "{word:?}");
        }
    }

    #[test]
    fn every_word_has_en_and_de() {
        for word in ALL {
            let (en, de) = (word.text(Language::En), word.text(Language::De));
            assert!(!en.is_empty() && !de.is_empty(), "{word:?}");
            assert_eq!(fields(en), fields(de), "{word:?}: fields differ");
            assert!(
                avoids_jargon(word, en) && avoids_jargon(word, de),
                "{word:?}"
            );
            assert!(!has_command(en) && !has_command(de), "{word:?}: a command");
        }
    }

    #[test]
    fn the_notice_counts_in_the_singular() {
        for language in [Language::En, Language::De] {
            let one = say(language, Word::HudNoticeOne, &[("name", "fancy")]);
            let many = say(language, Word::HudNotice, &[("name", "fancy"), ("n", "3")]);
            assert!(one.contains("fancy") && many.contains("fancy") && many.contains('3'));
            assert!(!one.contains("errors"), "{one}");
            assert!(one.contains("1 "), "{one}");
        }
        let one = say(Language::En, Word::HudNoticeOne, &[("name", "x")]);
        assert!(one.contains("1 problem"), "{one}");
    }

    #[test]
    fn helper_states_have_words() {
        for name in [
            "asleep",
            "listening",
            "thinking",
            "working",
            "question",
            "speaking",
            "idle",
            "done",
            "blocked",
        ] {
            assert!(state(name).is_some(), "{name}");
        }
        assert_eq!(row(Language::En, "Atlas", "idle", "x"), "Atlas · idle · x");
        assert_eq!(
            row(Language::De, "Atlas", "done", "x"),
            "Atlas · fertig · x"
        );
        assert_eq!(
            row(Language::En, "Atlas", "blocked", "x"),
            "Atlas · blocked · x"
        );
    }

    #[test]
    fn a_row_without_a_task_has_no_tail() {
        assert_eq!(row(Language::En, "Atlas", "working", ""), "Atlas · working");
    }
    #[test]
    fn the_language_follows_the_tag() {
        assert_eq!(Language::from_tag("de"), Language::De);
        assert_eq!(Language::from_tag("de_DE.UTF-8"), Language::De);
        assert_eq!(Language::from_tag("de-AT"), Language::De);
        assert_eq!(Language::from_tag("en_US.UTF-8"), Language::En);
        assert_eq!(Language::from_tag("fr"), Language::En);
        assert_eq!(Language::from_tag(""), Language::En);
    }

    fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_owned())
        }
    }

    /// A category has its own variable between `LC_ALL` and `LANG`: German
    /// characters with English words.
    #[test]
    fn the_locale_of_a_category_goes_before_the_language() {
        let get = |name: &str| match name {
            "LC_ALL" => Some(String::new()),
            "LC_CTYPE" => Some("de_CH.UTF-8".to_owned()),
            "LANG" => Some("en_US.UTF-8".to_owned()),
            _ => None,
        };
        let of = |category| locale_by(category, get);
        assert_eq!(of("LC_CTYPE").as_deref(), Some("de_CH.UTF-8"));
        assert_eq!(of("LC_MESSAGES").as_deref(), Some("en_US.UTF-8"));
        assert_eq!(locale_by("LC_CTYPE", |_| None), None);
    }

    #[test]
    fn an_empty_lc_all_does_not_mask_lang() {
        let pairs = [("LC_ALL", ""), ("LANG", "de_DE.UTF-8")];
        assert_eq!(Language::of_env(env(&pairs)), Language::De);
    }

    #[test]
    fn an_empty_lc_messages_does_not_mask_lang() {
        let pairs = [("LC_MESSAGES", ""), ("LANG", "de")];
        assert_eq!(Language::of_env(env(&pairs)), Language::De);
    }

    #[test]
    fn lc_all_wins_over_lc_messages_over_lang() {
        let all = [("LC_ALL", "en_US"), ("LC_MESSAGES", "de"), ("LANG", "de")];
        assert_eq!(Language::of_env(env(&all)), Language::En);
        let messages = [("LC_MESSAGES", "de"), ("LANG", "en")];
        assert_eq!(Language::of_env(env(&messages)), Language::De);
        assert_eq!(Language::of_env(env(&[])), Language::En);
    }

    #[test]
    fn a_long_text_ends_at_a_whole_word() {
        assert_eq!(cut("Write file", 10), "Write file");
        assert_eq!(cut("Write the file", 11), "Write the…");
        assert_eq!(cut("Write the file", 9), "Write the…");
        assert_eq!(cut("Ask first: then", 12), "Ask first…");
        assert_eq!(cut("Übergrößenträger", 4), "Über…");
    }

    #[test]
    fn fields_are_filled_once() {
        let en = say(Language::En, Word::CardTitle, &[("name", "Atlas")]);
        assert_eq!(en, "Question from Atlas");
        let de = say(Language::De, Word::Helpers, &[("n", "2")]);
        assert_eq!(de, "2 Helfer arbeiten");
        let echo = say(Language::En, Word::CardTitle, &[("name", "{name}")]);
        assert_eq!(echo, "Question from {name}");
        assert_eq!(
            row(Language::De, "Atlas", "working", "Datei schreiben (2/2)"),
            "Atlas · arbeitet · Datei schreiben (2/2)"
        );
        assert_eq!(state("question"), Some(Word::Question));
        assert_eq!(state("nonsense"), None);
    }
}
