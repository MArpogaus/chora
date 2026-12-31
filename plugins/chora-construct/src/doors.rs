//! The doors of the construct: one glass capsule in the top left corner
//! with the clock and the plain words Programs, Keys, Lock, Power,
//! Screenshot, the volume word and the word of the helper with its state,
//! last, as it is the one that changes while a helper works. It shows in the walk and stood back
//! from a cube, and hides in a pane and in a face of a cube, whose
//! window or look has the whole screen. A click on a word does what its key does (the keys of every
//! look, `System::in_every_look`); the clock stands still and is re-drawn each
//! minute. The words carry no button chrome (docs/construct-style.md,
//! rule 20): the pointer over a word shows the hover fill.

use std::time::{Duration, Instant};

use crate::{
    BTN_LEFT, ClientError, Construct, NAME,
    config::{Action, Own},
    glass::{Surface, face, group, rect, surface, text},
    hud::{self, Look},
};
use chora_kit::{
    actions::System,
    glass::{CAPSULE, Material, Type, margin},
    rows::Row,
    system::Clock,
    volume::{Mixer, Reading},
    words::{Language, Word},
    zoom,
};
use chora_scene::{Command, Event, InputMode, PropsUpdate};
use serde_json::{Value, json};

/// The HUD host, and its event with the word of the helper door.
const HOST: &str = "assistant";
pub const HOST_DOOR: &str = "assistant.door";

/// The group of the doors, and the group of the nodes that take clicks,
/// which sits at the origin of the output.
pub const DOORS: &str = "construct-doors";
pub const HITS: &str = "construct-doors-hit";
/// How long the capsule fades in, in milliseconds: most of a step back, so
/// that it stands once the pane has left its corner.
const COMES: f64 = 480.0;
/// The prefix of the ids of the doors, and the id of the clock.
pub const DOOR: &str = "construct-door-";
pub const CLOCK: &str = "construct-door-clock";

const PAD: f64 = 8.0;
const ITEM: f64 = 32.0;
const INSET: f64 = 12.0;
const SEPARATOR: f64 = 9.0;
/// How often the answer of the mixer is asked for, and how many times.
const READING: Duration = Duration::from_millis(100);
const READINGS: u8 = 50;
/// The most characters of the helper word.
const HELPER_CHARS: usize = 32;
/// How long the start waits for the helper word of the HUD host.
const HOST_WAIT: Duration = Duration::from_millis(500);

/// A word of the capsule that takes a click.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Door {
    Programs,
    Windows,
    Keys,
    Lock,
    Power,
    Screenshot,
    Volume,
    Helper,
}

const ALL: [Door; 8] = [
    Door::Programs,
    Door::Windows,
    Door::Keys,
    Door::Lock,
    Door::Power,
    Door::Screenshot,
    Door::Volume,
    Door::Helper,
];

/// The words that leave the capsule beside an open chat for want of room:
/// that of the helper, which the chat says itself, and two that have a key
/// of every look.
const BESIDE: [Door; 3] = [Door::Helper, Door::Screenshot, Door::Lock];

impl Door {
    fn name(self) -> &'static str {
        match self {
            Self::Programs => "programs",
            Self::Windows => "windows",
            Self::Helper => "helper",
            Self::Keys => "keys",
            Self::Lock => "lock",
            Self::Power => "power",
            Self::Screenshot => "screenshot",
            Self::Volume => "volume",
        }
    }

    /// The id of its click node.
    #[must_use]
    pub fn id(self) -> String {
        format!("{DOOR}{}", self.name())
    }

    /// The door that a node is.
    #[must_use]
    pub fn of(node: &str) -> Option<Self> {
        ALL.into_iter().find(|d| node == d.id())
    }

    /// The key that does what the door does; the volume opens the settings
    /// with the row of the sound marked.
    #[must_use]
    pub const fn action(self) -> Action {
        Action::System(match self {
            Self::Windows => return Action::Look(Own::Overview),
            Self::Programs => System::Launcher,
            Self::Helper => System::Chat,
            Self::Keys => System::Keys,
            Self::Lock => System::Lock,
            Self::Power => System::Power,
            Self::Screenshot => System::Screenshot,
            Self::Volume => System::Settings,
        })
    }

    /// Its word, the volume word with the reading.
    #[must_use]
    pub fn word(self, language: Language, volume: Option<Reading>) -> String {
        let (en, de) = match self {
            Self::Programs => ("Programs", "Programme"),
            Self::Windows => ("All windows", "Alle Fenster"),
            Self::Helper => ("Helper", "Helfer"),
            Self::Keys => ("Keys", "Tasten"),
            Self::Lock => ("Lock", "Sperren"),
            Self::Power => ("Power", "Ausschalten"),
            Self::Screenshot => ("Screenshot", "Bildschirmfoto"),
            Self::Volume => return volume_word(language, volume),
        };
        match language {
            Language::En => en,
            Language::De => de,
        }
        .to_owned()
    }
}

/// `Volume 40%`, or the words of a reading without a level.
#[must_use]
pub fn volume_word(language: Language, volume: Option<Reading>) -> String {
    let title = Word::Volume.text(language);
    match volume {
        None => title.to_owned(),
        Some(reading @ Reading::Level(_)) => format!("{title} {}", reading.words(language)),
        Some(reading) => reading.words(language),
    }
}

/// The helper word in what the host tells or answers.
fn helper_word(told: &Value) -> Option<String> {
    let door = told["door"].as_str().filter(|door| !door.is_empty())?;
    Some(chora_kit::words::cut(door, HELPER_CHARS))
}

/// What the capsule shows and how: the draw is repeated when it changes.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    /// How many times its own size the capsule shows, where it fits.
    pub zoom: f64,
    /// The width that an open chat leaves it.
    pub free: f64,
    pub out: [f64; 2],
    pub dark: bool,
    pub plain: bool,
    pub clock: String,
    /// The word of each door; an empty one does not show.
    pub words: Vec<String>,
    pub hover: Option<Door>,
}

impl Shown {
    /// What shows beside an open chat in a large text size: while the
    /// capsule would shrink, the words of [`BESIDE`] go one after the other.
    fn beside_the_chat(&self, look: &Look) -> Self {
        let mut shown = self.clone();
        if self.zoom <= 1.0 || self.free >= self.out[0] {
            return shown;
        }
        for gone in BESIDE {
            let wide = capsule_width(look, &shown.clock, &shown.words) + 2.0 * margin(self.out[0]);
            if wide * self.zoom <= self.free {
                break;
            }
            let words = ALL.iter().zip(&mut shown.words);
            let gone = words.filter(|(door, _)| **door == gone);
            gone.for_each(|(_, word)| word.clear());
        }
        shown
    }
}

/// The state of the doors: the time, the volume reading and what is
/// drawn.
pub struct State {
    volume: Option<Reading>,
    /// What the HUD host says of the helper, `atlas · idle` or `No helper`;
    /// none while no host runs.
    helper: Option<String>,
    pub clock: String,
    clock_due: Option<Instant>,
    reading_due: Option<Instant>,
    readings: u8,
    pub hover: Option<Door>,
    pub shown: Option<Shown>,
    pub stale: bool,
    /// When the capsule that fades out is gone, on the clock of the
    /// animations.
    goes: Option<Instant>,
    /// When it came: made anew on the way, it fades in from where it is.
    came: Option<Instant>,
}

impl State {
    #[must_use]
    pub fn new() -> Self {
        Self {
            volume: None,
            helper: None,
            clock: String::new(),
            clock_due: None,
            reading_due: None,
            readings: 0,
            hover: None,
            shown: None,
            stale: false,
            goes: None,
            came: None,
        }
    }

    /// The rest of the fade of the capsule that came, none once it is over.
    fn fade_in(&self, now: Instant) -> Vec<Command> {
        let Some(came) = self.came else {
            return Vec::new();
        };
        let past = now.saturating_duration_since(came).as_secs_f64() * 1000.0;
        if past >= COMES {
            return Vec::new();
        }
        let so_far = PropsUpdate {
            opacity: Some(past / COMES),
            ..PropsUpdate::default()
        };
        vec![
            crate::update(DOORS, so_far),
            hud::fade(DOORS, 1.0, COMES - past),
        ]
    }

    /// The clock is read again at the next look, as its format changed.
    pub(crate) fn reads_the_clock(&mut self) {
        self.clock_due = None;
    }

    /// The next time that the doors need a look.
    #[must_use]
    pub fn deadline(&self) -> Option<Instant> {
        let goes = self.goes.map(chora_kit::clock::real);
        [self.clock_due, self.reading_due, goes]
            .into_iter()
            .flatten()
            .min()
    }

    /// What the mixer said last.
    pub const fn reading(&self) -> Option<Reading> {
        self.volume
    }

    /// The mixer changes the volume: the word says the new level at once,
    /// and what the mixer reads after it.
    pub fn changed(&mut self, mixer: &Mixer, now: Instant) {
        self.volume = mixer.take().or(self.volume);
        self.ask_for_reading(now);
    }

    fn ask_for_reading(&mut self, now: Instant) {
        self.reading_due = Some(now + READING);
        self.readings = 0;
    }

    /// The clock of the minute and the newest reading of the mixer.
    fn refresh(&mut self, now: Instant, mixer: &Mixer, clock: &Clock) {
        if self.clock_due.is_none_or(|due| due <= now) {
            self.clock = chora_kit::clock::wall(&clock.format("%H:%M"));
            self.clock_due = Some(now + to_next_minute());
            mixer.refresh();
            self.ask_for_reading(now);
        }
        if self.reading_due.is_some_and(|due| due <= now) {
            if let Some(reading) = mixer.take() {
                self.volume = Some(reading);
                self.reading_due = None;
            } else {
                self.readings += 1;
                self.reading_due = (self.readings < READINGS).then_some(now + READING);
            }
        }
    }
}

impl Default for State {
    fn default() -> Self {
        Self::new()
    }
}

/// The time to the next full minute, and a little more.
fn to_next_minute() -> Duration {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let ms = 60_000 - u64::try_from(now % 60_000).unwrap_or(0);
    Duration::from_millis(ms + 50)
}

/// The width that the clock keeps: of the widest time, so that a tick
/// moves neither the capsule nor its words. The digits of the font differ
/// in width.
fn clock_width(look: &Look, clock: &str) -> f64 {
    let wide = |text: &str| look.size(face(Type::Small, 500), text, None)[0].ceil();
    let half = clock.split_once(' ').map_or("", |(_, half)| half);
    (0..10)
        .map(|digit| wide(format!("{digit}{digit}:{digit}{digit} {half}").trim_end()))
        .fold(wide(clock), f64::max)
}

/// The width of the capsule with `clock` and the `words`: a whole unit
/// of the guide.
#[must_use]
pub fn capsule_width(look: &Look, clock: &str, words: &[String]) -> f64 {
    let small = |role, line: &str| look.size(role, line, None)[0].ceil();
    let clock_w = clock_width(look, clock);
    let doors: f64 = (words.iter().filter(|word| !word.is_empty()))
        .map(|w| small(face(Type::Small, 400), w) + 2.0 * INSET)
        .sum();
    let w = PAD + INSET + clock_w + INSET + SEPARATOR + doors + PAD;
    (w / 8.0).round() * 8.0
}

/// The capsule in the top left corner of an output of `out`, made anew.
#[must_use]
pub fn draw(look: &Look, shown: &Shown, out: [f64; 2]) -> Vec<Command> {
    let m: &Material = &look.glass;
    let w = capsule_width(look, &shown.clock, &shown.words);
    let [x, y] = [margin(out[0]); 2];
    let top = (CAPSULE - ITEM) / 2.0;
    let line = top + (ITEM - 20.0) / 2.0;
    let mut commands = surface(
        look,
        m,
        &Surface {
            id: DOORS,
            parent: NAME,
            rect: [x, y, w, CAPSULE],
            radius: CAPSULE / 2.0,
            strong: false,
            name: "doors",
            input: InputMode::Pass,
        },
    );
    commands.push(group(HITS, NAME, [0.0, 0.0], InputMode::Accept));
    let clock_w = clock_width(look, &shown.clock);
    let mut left = PAD + INSET;
    commands.push(rect(
        CLOCK,
        DOORS,
        [left, top, clock_w, ITEM],
        0.0,
        [0.0; 4],
    ));
    commands.push(text(
        look,
        &format!("{CLOCK}-text"),
        DOORS,
        (face(Type::Small, 500), &shown.clock),
        [left, line],
        m.text,
    ));
    left += clock_w + INSET;
    commands.push(rect(
        &format!("{DOORS}-separator"),
        DOORS,
        [left + 4.0, (CAPSULE - 16.0) / 2.0, 1.0, 16.0],
        0.0,
        m.separator,
    ));
    left += SEPARATOR;
    commands.extend(words(look, shown, [x, y], left));
    commands
}

/// The words from `left` on: a click node and a text each.
fn words(look: &Look, shown: &Shown, [x, y]: [f64; 2], mut left: f64) -> Vec<Command> {
    let m: &Material = &look.glass;
    let top = (CAPSULE - ITEM) / 2.0;
    let line = top + (ITEM - 20.0) / 2.0;
    let mut commands = Vec::new();
    let doors = ALL.into_iter().zip(&shown.words);
    for (door, word) in doors.filter(|(_, word)| !word.is_empty()) {
        let item_w = look.size(face(Type::Small, 400), word, None)[0].ceil() + 2.0 * INSET;
        let fill = if shown.hover == Some(door) {
            m.hover
        } else {
            [0.0; 4]
        };
        let mut hit = rect(
            &door.id(),
            HITS,
            [x + left, y + top, item_w, ITEM],
            ITEM / 2.0,
            fill,
        );
        if let Command::Create { props, .. } = &mut hit {
            props.input = Some(InputMode::Accept);
        }
        commands.push(hit);
        commands.push(text(
            look,
            &format!("{}-text", door.id()),
            DOORS,
            (face(Type::Small, 400), word),
            [left + INSET, line],
            m.text,
        ));
        left += item_w;
    }
    commands
}

/// The command that removes the node `id` of the capsule.
fn remove(id: &str) -> Command {
    Command::Remove {
        id: id.into(),
        to: None,
    }
}

impl Construct {
    /// Whether the capsule shows: with the HUD, not under the help or
    /// the window list, which stand over the space, not in a face of a
    /// cube, which shows a look with doors of its own, and not in a
    /// pane, whose window owns every point of the screen. Stood back
    /// from a cube it shows as in the walk.
    fn shows_doors(&self) -> bool {
        let free = !self.help && self.list.is_none() && !self.cube_in_use();
        self.shows_hud() && free && !self.in_pane()
    }

    /// Asks the HUD host for its helper word, for a construct that starts
    /// after it; the host tells every later one.
    pub(crate) fn ask_helper_word(&mut self) {
        let call = json!({"client": HOST, "method": "state.get", "params": {}});
        let answer: Result<Value, _> = (self.rt.conn).call_within("methods.call", call, HOST_WAIT);
        self.doors.helper = answer.ok().and_then(|now| helper_word(&now));
    }

    /// What voice and the host say of the helper: the open settings show
    /// its microphone, and the door its word.
    pub(crate) fn hear_helper(&mut self, event: &Event) -> Result<(), ClientError> {
        if self.helper.hear_asking(event, &mut self.rt.conn) {
            self.card_follows()?;
        }
        self.hear_helper_word(event)
    }

    /// The helper word of the host changed, or the host went, or the voice
    /// agent went with its question.
    fn hear_helper_word(&mut self, event: &Event) -> Result<(), ClientError> {
        match event {
            Event::Emitted {
                event,
                client,
                data,
            } if client == HOST && event == HOST_DOOR => self.doors.helper = helper_word(data),
            Event::ClientDisconnected { name } if name == HOST => self.doors.helper = None,
            Event::ClientDisconnected { name } if name == crate::VOICE && self.asked => {
                return self.question_ends();
            }
            _ => return Ok(()),
        }
        self.draw_doors()
    }

    /// The capsule anew when what it shows changed. It fades in when the
    /// person steps back and out when they step into a pane or a face, as
    /// the pane fills the screen then and has a bar of its own in the same
    /// corner; its words take no click from the start.
    pub(crate) fn draw_doors(&mut self) -> Result<(), ClientError> {
        let clock = &self.settings.value.common.system.clock;
        let before = self.doors.volume;
        self.doors.refresh(Instant::now(), &self.mixer, clock);
        if before != self.doors.volume {
            self.paint_card()?;
        }
        let wanted = self.shows_doors().then(|| self.doors_shown());
        let now = chora_kit::clock::now();
        let mut commands = Vec::new();
        if self.doors.goes.take_if(|goes| now >= *goes).is_some() {
            commands.push(remove(DOORS));
        }
        if wanted == self.doors.shown && !std::mem::take(&mut self.doors.stale) {
            return if commands.is_empty() {
                Ok(())
            } else {
                self.rt.conn.apply(commands)
            };
        }
        let shows = self.doors.shown.is_some();
        if shows {
            commands.push(remove(HITS));
        }
        if let Some(shown) = &wanted {
            if shows || self.doors.goes.take().is_some() {
                commands.push(remove(DOORS));
            }
            if !shows {
                self.doors.came = Some(now);
            }
            let capsule = self.fitted(|s| {
                let look = s.styled();
                let short = shown.beside_the_chat(&look);
                let wide = capsule_width(&look, &short.clock, &short.words);
                let need = [wide + 2.0 * margin(shown.out[0]), CAPSULE];
                let zoom = zoom::fitting(shown.zoom, need, [shown.free, shown.out[1]]);
                let mut capsule = draw(&look, &short, shown.out.map(|side| side / zoom));
                for root in [DOORS, HITS] {
                    zoom::enlarge(&mut capsule, root, zoom);
                }
                capsule
            })?;
            commands.extend(capsule);
            commands.extend(self.doors.fade_in(now));
        } else if shows {
            commands.push(hud::fade(DOORS, 0.0, hud::FADE_OUT));
            self.doors.goes = Some(now + Duration::from_secs_f64(hud::FADE_OUT / 1000.0));
        }
        self.doors.shown = wanted;
        self.rt.conn.apply(commands)
    }

    pub(crate) fn doors_shown(&self) -> Shown {
        let language = Language::of_session();
        Shown {
            zoom: self.zoom(),
            free: self.chat.unwrap_or(self.lens.w),
            out: self.room(1.0),
            dark: self.settings.value.theme() == crate::config::Theme::Dark,
            plain: self.glass.plain,
            clock: self.doors.clock.clone(),
            words: (ALL.into_iter())
                .map(|d| match (d, &self.doors.helper) {
                    (Door::Helper, Some(said)) => said.clone(),
                    _ => d.word(language, self.doors.volume),
                })
                .collect(),
            hover: self.doors.hover,
        }
    }

    /// A click on a word, and the pointer over one; whether a word took
    /// the event.
    pub(crate) fn door_input(&mut self, event: &Event) -> Result<bool, ClientError> {
        match event {
            Event::PointerPressed {
                node,
                button,
                injected,
                ..
            } if *button == BTN_LEFT => {
                let Some(door) = Door::of(node) else {
                    return Ok(false);
                };
                if !*injected || self.rt.accepts_injected() {
                    match door.action() {
                        Action::System(system) => self.grabbed_key(&system)?,
                        Action::Look(_) => self.toggle_overview()?,
                    }
                    if let Some(list) = self.rows.as_mut().filter(|_| door == Door::Volume) {
                        list.point(Row::Sound);
                        self.paint_card()?;
                    }
                }
                Ok(true)
            }
            Event::PointerEntered { node, .. } => {
                // injected: Construct::event drops an injected pointer event first
                self.doors.hover = Door::of(node).or(self.doors.hover);
                Ok(false)
            }
            Event::PointerLeft { node } => {
                if Door::of(node) == self.doors.hover {
                    self.doors.hover = None;
                }
                Ok(false)
            }
            _ => Ok(false),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_door_has_its_node_and_a_key_of_every_look() {
        for door in ALL {
            assert_eq!(Door::of(&door.id()), Some(door));
            let shared = |action| matches!(action, Action::System(s) if s.in_every_look());
            assert_ne!(shared(door.action()), door == Door::Windows);
        }
        assert_eq!(Door::of("construct-door-clock"), None);
        assert_eq!(Door::of("construct-door-volume-text"), None);
    }

    #[test]
    fn the_volume_word_names_the_level_or_the_reason() {
        use chora_kit::volume::Volume;
        let level = Reading::Level(Volume {
            percent: 50,
            muted: false,
        });
        assert_eq!(volume_word(Language::En, Some(level)), "Volume 50%");
        assert_eq!(volume_word(Language::De, Some(level)), "Lautstärke 50%");
        assert_eq!(volume_word(Language::En, None), "Volume");
        assert_eq!(
            volume_word(Language::En, Some(Reading::NoWpctl)),
            "Sound unavailable"
        );
    }

    #[test]
    fn the_words_come_in_english_and_german() {
        assert_eq!(Door::Programs.word(Language::En, None), "Programs");
        assert_eq!(Door::Lock.word(Language::De, None), "Sperren");
        assert_eq!(Door::Helper.word(Language::En, None), "Helper");
        assert_eq!(Door::Helper.word(Language::De, None), "Helfer");
        assert_eq!(Door::Helper.action(), Action::System(System::Chat));
    }

    #[test]
    fn the_time_to_the_next_minute_is_within_a_minute() {
        let wait = to_next_minute();
        assert!(wait > Duration::from_millis(50) && wait <= Duration::from_millis(60_050));
    }

    /// The capsule shrank beside an open chat in a large text size.
    #[test]
    fn words_go_beside_an_open_chat_until_the_capsule_is_large() {
        let config: crate::config::Config = serde_saphyr::from_str(crate::config::DEFAULT).unwrap();
        let metrics = crate::Metrics::default();
        let look = Look {
            style: &config.style,
            colors: &config.style.themes.light,
            plain: false,
            shader: "/glass.frag",
            shadow: "/shadow.frag",
            glass: chora_kit::glass::Material::of(false),
            metrics: &metrics,
        };
        let words = |zoom: f64, free: f64| {
            let shown = Shown {
                zoom,
                free,
                out: [1366.0, 768.0],
                dark: false,
                plain: false,
                clock: "12:00".into(),
                words: ALL.map(|door| door.word(Language::En, None)).into(),
                hover: None,
            };
            let short = shown.beside_the_chat(&look);
            (short.words.iter()).filter(|word| !word.is_empty()).count()
        };
        assert_eq!(words(1.5, 1300.0), ALL.len(), "there is room");
        assert_eq!(words(1.5, 1100.0), ALL.len() - 1, "the helper goes");
        assert_eq!(words(1.5, 717.0), ALL.len() - 3);
        assert_eq!(words(1.0, 400.0), ALL.len(), "the own size stays");
        assert_eq!(words(1.5, 1366.0), ALL.len(), "no chat is open");
    }

    /// The gate of 12-23: the clock ticked in a held act, from 7:19 to 7:20,
    /// and the capsule and all its words moved by a unit.
    #[test]
    fn a_tick_of_the_clock_moves_nothing_of_the_capsule() {
        let config: crate::config::Config = serde_saphyr::from_str(crate::config::DEFAULT).unwrap();
        let metrics = crate::hud::Metrics::default();
        let look = Look {
            style: &config.style,
            colors: &config.style.themes.light,
            plain: false,
            shader: "/glass.frag",
            shadow: "/shadow.frag",
            glass: Material::of(false),
            metrics: &metrics,
        };
        let wide = |text: &str| -> f64 {
            let digit = |c| if matches!(c, '1' | ':') { 4.0 } else { 9.0 };
            text.chars().map(digit).sum()
        };
        let boxes = |clock: &str| {
            let shown = Shown {
                zoom: 1.0,
                free: 1280.0,
                out: [1280.0, 800.0],
                dark: false,
                plain: false,
                clock: clock.into(),
                words: vec!["Programs".into(), "Keys".into()],
                hover: None,
            };
            let mut commands = draw(&look, &shown, shown.out);
            for probe in metrics.take_misses() {
                let size = [wide(&probe.text), 20.0];
                metrics.insert(probe, size);
                commands = draw(&look, &shown, shown.out);
            }
            let placed = commands.into_iter().filter_map(|c| match c {
                Command::Create { id, props, .. } => Some((id, props.size, props.transform)),
                _ => None,
            });
            placed.collect::<Vec<_>>()
        };
        assert_eq!(boxes("11:11"), boxes("20:08"));
    }
}
