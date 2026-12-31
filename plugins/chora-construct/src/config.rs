//! The settings of the plugin (D62). The file `construct.yaml` next to
//! the crate is the default and the reference.

use chora_kit::actions::{Level, System};
use chora_kit::settings::{Common, Settings};
use chora_kit::volume::Change;
use chora_kit::wcag::contrast;
use chora_scene::Binding;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The default settings.
pub const DEFAULT: &str = include_str!("../construct.yaml");

/// What a key in the space does and no other look has: walking, looking
/// and the windows list. The rest, the actions that every look has, is
/// [`System`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Own {
    Forward,
    Back,
    Left,
    Right,
    TurnLeft,
    TurnRight,
    LookUp,
    LookDown,
    Home,
    FlyIn,
    /// Opens or closes the window list (F29).
    Windows,
    /// Goes to the window used before this one, and with the modifier held
    /// one further for each press.
    NextWindow,
    /// The same the other way round.
    PreviousWindow,
    /// Opens the cube of the setting `cube_manager`.
    Cube,
    /// Puts a new cylinder into the space, two steps ahead.
    Cylinder,
    /// Hides the names of the panes, or shows them again.
    Labels,
    /// Makes the next screen the one in use.
    NextScreen,
    /// Makes the screen before this one the one in use.
    PreviousScreen,
    /// Takes the window in use to the next screen and flies into it there.
    ToNextScreen,
    /// Steps back until all windows are in view, or goes back again.
    Overview,
}

impl Own {
    /// Whether the action needs a second screen.
    #[must_use]
    pub const fn is_of_screens(self) -> bool {
        matches!(
            self,
            Self::NextScreen | Self::PreviousScreen | Self::ToNextScreen
        )
    }

    /// What the action does, in words.
    #[must_use]
    pub const fn words(self) -> &'static str {
        match self {
            Self::Forward => "Walk forward",
            Self::Back => "Walk back",
            Self::Left => "Step left",
            Self::Right => "Step right",
            Self::TurnLeft => "Turn left",
            Self::TurnRight => "Turn right",
            Self::LookUp => "Look up",
            Self::LookDown => "Look down",
            Self::Home => "Back to the start",
            Self::FlyIn => "Fly into the marked pane",
            Self::Windows => "Show the windows",
            Self::NextWindow => "Back to the last window",
            Self::PreviousWindow => "The same, the other way round",
            Self::Cube => "Open the cube",
            Self::Cylinder => "Add a cylinder",
            Self::Labels => "Hide or show the names",
            Self::NextScreen => "Next or previous screen",
            Self::PreviousScreen => "Previous screen",
            Self::ToNextScreen => "Window to next screen",
            Self::Overview => "See all windows at once",
        }
    }
}

/// The click target of the row of the key list that hides the names.
pub const LABELS_ROW: &str = "names";

/// The action of a key: one of every look, or one of the construct.
pub type Action = chora_kit::actions::Action<Own>;

impl From<Own> for Action {
    fn from(own: Own) -> Self {
        Self::Look(own)
    }
}

/// Whether the construct does the system action. A turn of the cube and a
/// step through the desks have no meaning here, a drag is a binding of the
/// flavor, and a run or a give is no feature of the construct (yet).
#[must_use]
pub const fn acts_in_construct(system: &System) -> bool {
    !matches!(
        system,
        System::Desk(_) | System::Cube(_) | System::Drag | System::Run(_) | System::Give(_)
    )
}

/// Light or dark.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    Light,
    Dark,
}

/// The colours of a theme, RGB.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    /// The sky overhead.
    pub sky: [f64; 3],
    /// The band at the horizon, into which far panes fade.
    pub horizon: [f64; 3],
    pub ground: [f64; 3],
    /// The light that glints in the glossy floor.
    pub sheen: [f64; 3],
    /// The marble of the floor: the strength of its veins, its micro
    /// bumps and its scratches, from 0 to 1, and the size of the pattern
    /// of the veins in logical pixels (fog.frag).
    pub marble: [f64; 4],
}

/// What the key list depends on beside the settings.
#[derive(Clone, Debug, Default)]
pub struct Now {
    /// A cube is open.
    pub cube: bool,
    /// The person looks at a cylinder: the keys of a cube wait.
    pub cylinder: bool,
    /// A window of a pane has the keyboard.
    pub window: bool,
    /// On how many screens the construct shows its room.
    pub screens: usize,
    /// The window managers that do not run, by their client names: no
    /// window can go to them.
    pub gone: Vec<&'static str>,
}

impl Now {
    /// The window managers of the give keys that are not in `clients`, and
    /// the construct too when no other one runs.
    #[must_use]
    pub fn gone(clients: &std::collections::BTreeSet<String>) -> Vec<&'static str> {
        let managers = chora_kit::give::KEYS.map(|(_, to)| to);
        let runs = |to: &str| clients.contains(to);
        let alone = !(managers.iter()).any(|to| *to != crate::NAME && runs(to));
        (managers.into_iter())
            .filter(|to| alone || !runs(to))
            .collect()
    }
}

impl Config {
    /// The effects of a window that show: none without motion.
    #[must_use]
    pub fn kinds(&self) -> &[chora_kit::effects::Kind] {
        self.common.system.effects.kinds(&self.effects)
    }

    /// The command of the terminal: the one that the person chose for every
    /// look, else that of the construct.
    #[must_use]
    pub fn terminal(&self) -> String {
        self.common.system.programs.terminal(&self.terminal)
    }

    /// The theme that the look shows: dark when the one setting of the
    /// system, `appearance.dark`, says so, else light.
    #[must_use]
    pub const fn theme(&self) -> Theme {
        match self.common.system.appearance.dark {
            Some(true) => Theme::Dark,
            _ => Theme::Light,
        }
    }
}

impl Palette {
    /// The colours `k` of the way from `self` to `to`, `k` from 0 to 1.
    #[must_use]
    pub fn mix(&self, to: &Self, k: f64) -> Self {
        let rgb = |a: [f64; 3], b: [f64; 3]| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k);
        Self {
            sky: rgb(self.sky, to.sky),
            horizon: rgb(self.horizon, to.horizon),
            ground: rgb(self.ground, to.ground),
            sheen: rgb(self.sheen, to.sheen),
            marble: std::array::from_fn(|i| self.marble[i] + (to.marble[i] - self.marble[i]) * k),
        }
    }
}

impl Theme {
    /// The strength of the mirror images in the glossy floor.
    #[must_use]
    pub fn gloss(self) -> f64 {
        match self {
            Self::Light => 0.4,
            Self::Dark => 0.55,
        }
    }

    #[must_use]
    pub fn palette(self) -> Palette {
        match self {
            Self::Light => Palette {
                sky: [0.915, 0.93, 0.95],
                horizon: [1.0, 1.0, 1.0],
                ground: [0.93, 0.93, 0.925],
                sheen: [1.0, 1.0, 1.0],
                marble: [0.8, 1.0, 1.0, 900.0],
            },
            Self::Dark => Palette {
                sky: [0.0, 0.0, 0.0],
                horizon: [0.15, 0.15, 0.16],
                ground: [0.012, 0.012, 0.014],
                sheen: [0.35, 0.35, 0.37],
                marble: [0.6, 1.0, 1.0, 900.0],
            },
        }
    }
}

/// The four colour roles of a theme and its glow (docs/construct-style.md,
/// rule 3).
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Colors {
    /// The fill of a panel, RGBA.
    pub glass: [f64; 4],
    /// The hairline of a panel, RGBA.
    pub edge: [f64; 4],
    /// Content and the selected row, RGB.
    pub text: [f64; 3],
    /// Labels, notes and the rows that are not selected, RGB.
    pub muted: [f64; 3],
    /// The alpha of the accent in the glow around a panel.
    pub glow: f64,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Themes {
    pub light: Colors,
    pub dark: Colors,
}

/// The elements over the space: the notices, the window list, the pane
/// labels and the help (docs/construct-style.md).
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Style {
    /// The spacing unit in logical pixels.
    pub unit: f64,
    /// The corner radius of a panel.
    pub radius: f64,
    /// How far the glow reaches out of a panel.
    pub glow: f64,
    /// The family of labels and text.
    pub font: String,
    /// The family of data.
    pub mono: String,
    /// The one accent of both themes, RGB.
    pub accent: [f64; 3],
    pub themes: Themes,
}

impl Style {
    #[must_use]
    pub fn colors(&self, theme: Theme) -> &Colors {
        match theme {
            Theme::Light => &self.themes.light,
            Theme::Dark => &self.themes.dark,
        }
    }

    /// Rule 5 of the guide: on the glass over a black and over a white
    /// pane, `text` keeps a contrast of 7, `muted` of 4.5 and `accent` of
    /// 3 (WCAG).
    fn contrast(&self) -> Result<(), String> {
        let themes = [("light", &self.themes.light), ("dark", &self.themes.dark)];
        let cases = themes.into_iter().flat_map(|(name, c)| {
            [("black", 0.0), ("white", 1.0)].map(|(pane, under)| {
                let g = c.glass;
                let bg: [f64; 3] = std::array::from_fn(|i| g[i] * g[3] + under * (1.0 - g[3]));
                (name, c, pane, bg)
            })
        });
        for (name, c, pane, bg) in cases {
            let roles = [
                ("text", c.text, 7.0),
                ("muted", c.muted, 4.5),
                ("accent", self.accent, 3.0),
            ];
            if let Some((role, ratio, least)) = (roles.into_iter())
                .map(|(role, color, least)| (role, contrast(color, bg), least))
                .find(|(_, ratio, least)| ratio < least)
            {
                return Err(format!(
                    "style: {role} of {name} has a contrast of {ratio:.1} on the glass \
                     over a {pane} pane, below {least}"
                ));
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// The construct of the flavor's start; empty for an empty space.
    pub start: String,
    /// The leash radius R in logical pixels.
    pub radius: f64,
    /// The distance of a new pane in logical pixels.
    pub pane_distance: f64,
    /// Keysym name to action in `bindings`; a key that starts or closes something names its
    /// modifier, as in `Super+t`. The test key too.
    #[serde(flatten)]
    pub common: Common<Own>,
    /// The shell command of the action `terminal`.
    pub terminal: String,
    /// The shell command of the action `launcher`.
    pub launcher: String,
    /// The grabbed binding that flies out of a pane.
    pub fly_out: String,
    /// The modifier of a drag that moves a pane and of the wheel that
    /// resizes it.
    pub modifier: String,
    /// Who draws the voice HUD (F28) and the questions: only the HUD
    /// host, with the folder `hud`.
    pub voice_hud: VoiceHud,
    /// The effects of the panes of own windows: `wobbly` bends a pane in
    /// 3D while the modifier drags it.
    #[serde(default)]
    pub effects: Vec<chora_kit::effects::Kind>,
    /// Whether the names of the panes and of the cube show. Hidden, a name
    /// shows only under the pointer and while a question is open.
    #[serde(default = "yes")]
    pub labels: bool,
    /// The command of the window manager of the cube; `cube.open` adds
    /// `--output NAME` for each face. It runs as the client of its
    /// program without the prefix `chora-`, such as `xp`.
    #[serde(default = "cube_manager")]
    pub cube_manager: String,
    /// The window managers of `pane.manager`: the client name of each,
    /// and its command, which gets `--output NAME`.
    #[serde(default = "managers")]
    pub managers: std::collections::BTreeMap<String, String>,
    pub style: Style,
}

/// Who draws the voice HUD and the questions of the voice agent: the HUD
/// host, the only presenter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum VoiceHud {
    /// The HUD host draws them; the construct claims
    /// nothing.
    #[default]
    Host,
}

const fn yes() -> bool {
    true
}

pub(crate) fn cube_manager() -> String {
    "chora-xp".into()
}

fn managers() -> std::collections::BTreeMap<String, String> {
    [
        ("xp", "chora-xp"),
        ("tiling", "chora-tiling"),
        ("mc", "chora-mc --manage-windows"),
    ]
    .map(|(name, command)| (name.to_owned(), command.to_owned()))
    .into()
}

impl Settings for Config {
    fn system_mut(&mut self) -> Option<&mut chora_kit::system::System> {
        Some(&mut self.common.system)
    }

    /// Drops the bindings that do nothing here, and takes `Esc`, as every
    /// key list writes it, for the key `Escape`.
    fn refuse(&mut self) -> Vec<String> {
        if let Some(held) =
            (self.fly_out.strip_suffix("Esc")).filter(|held| held.is_empty() || held.ends_with('+'))
        {
            self.fly_out = format!("{held}Escape");
        }
        self.common.drop_unfit("chora-construct", |_, action| {
            matches!(action, Action::System(s) if !acts_in_construct(s))
                .then(|| format!("the construct has no action for {action:?}"))
        })
    }

    fn check(&self) -> Result<(), String> {
        if !(self.radius.is_finite() && self.radius >= 100.0) {
            return Err(format!("radius: {} is below 100", self.radius));
        }
        if !(self.pane_distance.is_finite() && self.pane_distance > 0.0) {
            return Err(format!(
                "pane_distance: {} is not above 0",
                self.pane_distance
            ));
        }
        if !["Ctrl", "Alt", "Shift", "Super"].contains(&self.modifier.as_str()) {
            return Err(format!(
                "modifier: {} is not Ctrl, Alt, Shift or Super",
                self.modifier
            ));
        }
        if self.effects.contains(&chora_kit::effects::Kind::Lamp) {
            return Err("effects: the construct has no task button, so only wobbly".into());
        }
        self.check_style()?;
        self.check_managers()?;
        if !self.start.is_empty() {
            crate::file::check_name(&self.start).map_err(|e| format!("start: {e}"))?;
        }
        self.fly_out
            .parse::<Binding>()
            .map(drop)
            .map_err(|e| format!("fly_out: {}: {e}", self.fly_out))
    }
}

impl Config {
    /// The action of a key that the space got: the key with its Ctrl,
    /// Alt and Super in that order, as in `Super+t`. With Shift held, the
    /// name `Super+Shift+e` is tried first, then the key as the keymap
    /// shifts it, as in `Super+E`. Caps Lock without Shift changes no key.
    #[must_use]
    pub fn action(&self, key: &str, modifiers: &[String]) -> Option<&Action> {
        let held = |name: &str| modifiers.iter().any(|m| m == name);
        let small = if key.chars().count() == 1 {
            key.to_lowercase()
        } else {
            key.to_owned()
        };
        let mut name: Vec<&str> = ["Ctrl", "Alt", "Super"]
            .into_iter()
            .filter(|m| held(m))
            .collect();
        let bound = |name: &[&str], key: &str| {
            let chord = [name, &[key]].concat().join("+");
            self.common.bindings.get(&chord)
        };
        let plain = bound(&name, key);
        if !held("Shift") {
            return plain.or_else(|| bound(&name, &small));
        }
        name.push("Shift");
        bound(&name, &small).or(plain)
    }

    /// The warnings of a configuration that works but surprises: a key
    /// that starts or closes something without a modifier, which typed
    /// text presses.
    #[must_use]
    pub fn warnings(&self) -> Vec<String> {
        let opens = [System::Terminal, System::Launcher, System::Close];
        (self.common.bindings.iter())
            .filter(|(key, action)| {
                matches!(action, Action::System(s) if opens.contains(s)) && !key.contains('+')
            })
            .map(|(key, _)| {
                format!(
                    "the key {key} starts or closes something without a modifier: \
                     text typed into the space presses it; name Super, as in Super+{key}"
                )
            })
            .collect()
    }

    /// The groups of keys of the help: the keys of the construct that work
    /// now from its settings, then the keys that every look shares. The
    /// rows are those of `kit::keysheet` for the bindings; the construct
    /// names its own actions, groups them and adds the keys that no
    /// binding holds. With `Now::window`, a window of a pane has the keyboard,
    /// and only the keys that work there are listed (`works_in_window`).
    /// With a cube, `Return` and `Escape` are keys of the cube alone. Before
    /// a cylinder its keys stand in the place of those of the cube.
    #[must_use]
    #[allow(clippy::too_many_lines, reason = "one row per key")]
    pub fn help_groups(&self, now: &Now) -> Vec<crate::command::KeyGroup> {
        use crate::command::{KeyGroup, KeyRow, chord};
        use chora_kit::keysheet;
        let settings = self;
        let Now {
            cube,
            cylinder,
            window,
            ..
        } = *now;
        let mut held: Vec<(String, &Action)> = (settings.common.bindings.iter())
            .filter(|(key, _)| !window || works_in_window(key))
            .map(|(key, action)| (key.clone(), action))
            .collect();
        held.sort_by_key(|(key, _)| (key.chars().count(), key.clone()));
        let gives = chora_kit::give::KEYS
            .map(|(key, to)| (key, System::Give(crate::names::manager_name(to))));
        let give_actions = gives.clone().map(|(key, give)| (key, Action::System(give)));
        let give_keys = (give_actions.iter()).map(|(key, action)| ((*key).to_owned(), action));
        let all: Vec<(String, &Action)> = held.iter().cloned().chain(give_keys).collect();
        let sheet = keysheet::rows(
            all.iter().cloned(),
            chora_kit::words::Language::En,
            |_, action| match action {
                Action::Look(own) => Some(own.words().to_owned()),
                Action::System(_) => None,
            },
        );
        let bound = |action: Action| -> Vec<Vec<String>> {
            let Some(row) = sheet.iter().find(|r| r.action == action) else {
                return Vec::new();
            };
            (row.chords.iter())
                .filter_map(|c| all.iter().find(|(b, _)| keysheet::chord(b) == *c))
                .map(|(b, _)| chord(b))
                .collect()
        };
        let row = |what: &str, keys: Vec<String>, alt: Vec<String>| KeyRow {
            what: what.into(),
            keys,
            alt,
            gesture: None,
            click: None,
        };
        let say = |system: &System| {
            keysheet::words(system, chora_kit::words::Language::En).unwrap_or_default()
        };
        let one = |action: Action| bound(action).into_iter().next().unwrap_or_default();
        let letters = |actions: &[Action]| -> Vec<String> {
            actions.iter().flat_map(|a| one(a.clone())).collect()
        };
        let second = |action: Action| bound(action).into_iter().nth(1).unwrap_or_default();
        let keys_of_help = bound(Action::System(System::Keys));
        let shared_help = (keys_of_help
            .iter()
            .find(|k| k.first().is_some_and(|m| m == "Super")))
        .or_else(|| keys_of_help.first())
        .cloned()
        .unwrap_or_default();
        let walk = KeyGroup {
            head: "Walk".into(),
            shared: false,
            rows: vec![
                row(
                    "Walk forward, back, sideways",
                    letters(&[
                        Action::Look(Own::Forward),
                        Action::Look(Own::Left),
                        Action::Look(Own::Back),
                        Action::Look(Own::Right),
                    ]),
                    Vec::new(),
                ),
                row(
                    "Turn left or right",
                    letters(&[Action::Look(Own::TurnLeft), Action::Look(Own::TurnRight)]),
                    [
                        second(Action::Look(Own::TurnLeft)),
                        second(Action::Look(Own::TurnRight)),
                    ]
                    .concat(),
                ),
                row(
                    "Look up or down",
                    letters(&[Action::Look(Own::LookUp), Action::Look(Own::LookDown)]),
                    Vec::new(),
                ),
                row(Own::Home.words(), one(Action::Look(Own::Home)), Vec::new()),
                row(
                    Own::FlyIn.words(),
                    if cube && !cylinder {
                        Vec::new()
                    } else {
                        one(Action::Look(Own::FlyIn))
                    },
                    Vec::new(),
                ),
                row(
                    Own::Windows.words(),
                    one(Action::Look(Own::Windows)),
                    Vec::new(),
                ),
                row(
                    Own::Overview.words(),
                    one(Action::Look(Own::Overview)),
                    Vec::new(),
                ),
                row(
                    Own::NextWindow.words(),
                    one(Action::Look(Own::NextWindow)),
                    Vec::new(),
                ),
                row(
                    Own::Cube.words(),
                    if cube {
                        Vec::new()
                    } else {
                        one(Action::Look(Own::Cube))
                    },
                    Vec::new(),
                ),
                row(
                    Own::Cylinder.words(),
                    one(Action::Look(Own::Cylinder)),
                    Vec::new(),
                ),
            ],
        };
        let system = |action: System| row(&say(&action), one(Action::System(action)), Vec::new());
        let on_a_seat = cylinder && !window;
        let terminal = one(Action::System(System::Terminal));
        let panes = KeyGroup {
            head: "Panes".into(),
            shared: false,
            rows: vec![
                row(
                    &say(&System::Terminal),
                    if on_a_seat {
                        Vec::new()
                    } else {
                        terminal.clone()
                    },
                    Vec::new(),
                ),
                system(System::Close),
                KeyRow {
                    what: "Move or resize a pane".into(),
                    keys: chord(&settings.modifier),
                    alt: Vec::new(),
                    gesture: Some("drag".into()),
                    click: None,
                },
                KeyRow {
                    click: Some(LABELS_ROW),
                    ..row(
                        if settings.labels {
                            "Hide the names"
                        } else {
                            "Show the names"
                        },
                        one(Action::Look(Own::Labels)),
                        Vec::new(),
                    )
                },
                row(
                    "Step back out of a pane",
                    chord(&settings.fly_out),
                    Vec::new(),
                ),
            ],
        };
        let mut groups = vec![walk, panes];
        if now.screens > 1 {
            let own = |own: Own| one(Action::Look(own));
            groups.push(KeyGroup {
                head: "Screens".into(),
                shared: false,
                rows: vec![
                    row(
                        Own::NextScreen.words(),
                        own(Own::NextScreen),
                        own(Own::PreviousScreen),
                    ),
                    row(
                        Own::ToNextScreen.words(),
                        own(Own::ToNextScreen),
                        Vec::new(),
                    ),
                ],
            });
        }
        let turn = |what: &str| row(what, chord("Ctrl+Alt+Left"), chord("Ctrl+Alt+Right"));
        if on_a_seat {
            groups.push(KeyGroup {
                head: "Cylinder".into(),
                shared: false,
                rows: vec![
                    turn("Turn the cylinder"),
                    row("Open a terminal on it", terminal, Vec::new()),
                    row("Close the cylinder", chord("Escape"), Vec::new()),
                ],
            });
        } else if cube && !window {
            groups.push(KeyGroup {
                head: "Cube".into(),
                shared: false,
                rows: vec![
                    turn("Turn the cube"),
                    row("Step into the face", chord("Return"), Vec::new()),
                    row("Close the cube, stood back", chord("Escape"), Vec::new()),
                    row("Show these keys, stood back", chord("F1"), Vec::new()),
                ],
            });
        }
        groups.extend([
            KeyGroup {
                head: "Helper and chat".into(),
                shared: true,
                rows: vec![
                    system(System::Chat),
                    row("Answer a question", chord("Alt+y"), chord("Alt+n")),
                    row("Stop the helper", chord("Ctrl+period"), Vec::new()),
                ],
            },
            KeyGroup {
                head: "Give a window".into(),
                shared: true,
                rows: (gives.into_iter().zip(chora_kit::give::KEYS))
                    .filter(|(_, (_, to))| !now.gone.contains(to))
                    .map(|((_, give), _)| system(give))
                    .collect(),
            },
            KeyGroup {
                head: "Everywhere".into(),
                shared: true,
                rows: vec![
                    row(
                        "Back out one step",
                        if window || cube || cylinder {
                            Vec::new()
                        } else {
                            chord("Escape")
                        },
                        Vec::new(),
                    ),
                    system(System::Launcher),
                    row(&say(&System::Keys), shared_help, Vec::new()),
                    system(System::Settings),
                    system(System::Lock),
                    system(System::Power),
                    system(System::Screenshot),
                    system(System::Screencast),
                    system(System::Volume(Change::Up)),
                    system(System::Volume(Change::Down)),
                    system(System::Volume(Change::Mute)),
                    system(System::Microphone),
                    system(System::Brightness(Level::Up)),
                    system(System::Brightness(Level::Down)),
                ]
                .into_iter()
                .chain(sheet.iter().filter_map(|r| match r.action {
                    Action::System(System::Volume(Change::Set(_))) => {
                        Some(row(&r.words, chord(&r.binding), Vec::new()))
                    }
                    _ => None,
                }))
                .collect(),
            },
        ]);
        for group in &mut groups {
            group.rows.retain(|r| !r.keys.is_empty());
        }
        groups.retain(|group| !group.rows.is_empty());
        groups
    }

    /// Each window manager has a command.
    fn check_managers(&self) -> Result<(), String> {
        if self.cube_manager.trim().is_empty() {
            return Err("cube_manager: the command is empty".into());
        }
        match self.managers.iter().find(|(_, c)| c.trim().is_empty()) {
            Some((name, _)) => Err(format!("managers.{name}: the command is empty")),
            None => Ok(()),
        }
    }

    fn check_style(&self) -> Result<(), String> {
        let style = &self.style;
        let colors = [&style.themes.light, &style.themes.dark];
        let unit = |v: &f64| (0.0..=1.0).contains(v);
        let components = (colors.iter())
            .flat_map(|c| c.glass.iter().chain(&c.edge).chain(&c.text).chain(&c.muted))
            .chain(colors.iter().map(|c| &c.glow))
            .chain(&style.accent);
        if !components.into_iter().all(unit) {
            return Err("style: a colour component is outside 0 to 1".into());
        }
        if !(4.0..=16.0).contains(&style.unit) {
            return Err(format!("style.unit: {} is not from 4 to 16", style.unit));
        }
        for (name, v) in [("radius", style.radius), ("glow", style.glow)] {
            if !(0.0..=32.0).contains(&v) {
                return Err(format!("style.{name}: {v} is not from 0 to 32"));
            }
        }
        style.contrast()
    }
}

/// Whether a key works while a window has the keyboard, which is the one
/// rule of the key sheet and of the grabs: a chord with a modifier, a
/// media key, `Print` and `F1`, which the construct grabs for the window; a
/// bare key types into it.
#[must_use]
pub fn works_in_window(key: &str) -> bool {
    key.contains('+') || key.starts_with("XF86") || matches!(key, "F1" | "Print")
}

/// Logs the [`Config::warnings`] of a configuration, one line each.
pub fn log_warnings(config: &Config) {
    for warning in config.warnings() {
        crate::log::log_warn!("chora-construct: {warning}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chora_kit::testing::look;

    /// The theme is the one setting of the system, light without it, and
    /// the file never holds it (backlog N2).
    #[test]
    fn the_theme_is_dark_mode_of_the_system_and_stays_out_of_the_file() {
        let mut config = chora_kit::settings::parse::<Config>(DEFAULT).unwrap();
        assert_eq!(config.theme(), Theme::Light);
        config.common.system.appearance.dark = Some(true);
        assert_eq!(config.theme(), Theme::Dark);
        config.common.system.appearance.dark = Some(false);
        assert_eq!(config.theme(), Theme::Light);
        let saved = serde_json::to_value(&config).unwrap();
        assert!(saved.get("dark").is_none(), "{saved}");
        assert!(saved.get("theme").is_none(), "{saved}");
    }

    /// An action as the head 29e2cd77 spelled it.
    fn old_spelling(action: &Action) -> String {
        match action {
            Action::System(System::Keys) => "help".to_owned(),
            Action::System(System::Volume(Change::Up)) => "volume_up".to_owned(),
            Action::System(System::Volume(Change::Down)) => "volume_down".to_owned(),
            Action::System(System::Volume(Change::Mute)) => "mute".to_owned(),
            other => serde_json::to_string(other)
                .unwrap()
                .trim_matches('"')
                .to_owned(),
        }
    }

    /// The shipped config of head 29e2cd77 loads to the same table of keys
    /// as before kit took the shared actions: the table
    /// `testdata/29e2cd77/construct.table` was recorded on that
    /// head, one key and its action as it spelled it then.
    #[test]
    fn the_config_of_29e2cd77_loads_to_the_same_table() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/29e2cd77");
        let file =
            chora_kit::settings::File::<Config>::load(dir.join("construct.yaml"), DEFAULT).unwrap();
        assert_eq!(file.broken(), None, "the old file loads");
        let bindings = file.value.common.bindings.iter();
        let table = look::table(bindings.map(|(k, a)| (k, format!("\"{}\"", old_spelling(a)))));
        look::matches_golden(&table, &dir.join("construct.table"));
    }

    /// A person who updates from 0.9.0-rc.3 keeps the settings of its file.
    #[test]
    fn the_settings_file_of_0_9_0_rc_3_loads() {
        let config: Config = chora_kit::testing::release_settings("chora-construct.yaml", DEFAULT);
        assert_eq!(config.terminal, "foot", "as the file says");
    }

    #[test]
    fn one_binding_gives_the_same_system_action_in_every_look() {
        look::one_binding_gives_the_same_system_action::<Own>();
    }

    /// A binding that the construct has no action for is dropped with one
    /// warning that names the key, and the rest of the file loads: a step
    /// through the desks, a turn of the cube, a drag, a run and a give.
    #[test]
    fn a_system_action_without_meaning_in_the_construct_is_dropped_with_a_warning() {
        for unfit in [
            "{desk: next}",
            "{cube: left}",
            "drag",
            "{run: foot}",
            "{give: xp}",
        ] {
            let text = DEFAULT.replace("  Super+c: cube\n", &format!("  Super+c: {unfit}\n"));
            let mut config: Config = serde_saphyr::from_str(&text).unwrap();
            let warnings = config.refuse();
            assert_eq!(warnings.len(), 1, "{unfit}: {warnings:?}");
            assert!(warnings[0].contains("Super+c"), "{unfit}: {warnings:?}");
            assert_eq!(config.common.bindings.get("Super+c"), None, "{unfit}");
            assert!(
                config.common.bindings.contains_key("Super+x"),
                "the rest stays"
            );
            config.check().unwrap();
        }
    }

    /// The old spellings load and `keys` and `theme` do not, and a save writes
    /// the new ones.
    #[test]
    fn a_config_with_the_old_names_loads_and_saves_the_new_ones() {
        use chora_kit::settings::{File, Store};
        let dir = chora_kit::testing::TempDir::new("chora-construct-common");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("construct.yaml");
        let old = DEFAULT
            .replace("Super+F1: keys", "Super+F1: help")
            .replace("XF86AudioMute: {volume: mute}", "XF86AudioMute: mute");
        std::fs::write(&path, old).unwrap();
        let mut file = File::<Config>::load(path.clone(), DEFAULT).unwrap();
        assert_eq!(
            file.value.common.bindings["XF86AudioMute"],
            Action::System(System::Volume(Change::Mute))
        );
        file.set(serde_json::json!({"bindings": {"Super+r": "lock"}}))
            .unwrap();
        file.save().unwrap();
        let saved = std::fs::read_to_string(&path).unwrap();
        assert!(
            saved.contains("bindings:") && !saved.contains("help"),
            "{saved}"
        );
        let again = File::<Config>::load(path, DEFAULT).unwrap();
        assert_eq!(
            again.value.common.bindings["Super+r"],
            Action::System(System::Lock)
        );
        let keys = DEFAULT.replace("\nbindings:\n", "\nkeys:\n");
        assert!(
            serde_saphyr::from_str::<Config>(&keys).is_err(),
            "no old `keys`"
        );
        let themed = format!("{DEFAULT}theme: dark\n");
        assert!(
            serde_saphyr::from_str::<Config>(&themed).is_err(),
            "no `theme`"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_default_file_is_valid() {
        let config: Config = serde_saphyr::from_str(DEFAULT).unwrap();
        config.check().unwrap();
        assert_eq!(config.common.bindings["Return"], Action::Look(Own::FlyIn));
        assert_eq!(
            config.common.bindings["Super+space"],
            Action::System(System::Launcher)
        );
        assert_eq!(config.common.bindings["Tab"], Action::Look(Own::Windows));
        assert_eq!(config.voice_hud, VoiceHud::Host, "one voice indicator");
        assert_eq!(config.style.font, "Inter");
    }

    #[test]
    fn the_terminal_of_the_default_file_pads_its_text_12_by_12() {
        let config: Config = serde_saphyr::from_str(DEFAULT).unwrap();
        let words: Vec<&str> = config.terminal.split_whitespace().collect();
        assert_eq!(words.first(), Some(&"foot"));
        assert!(words.contains(&"pad=12x12"), "{:?}", config.terminal);
    }

    /// A key that starts or closes something takes the modifier, so
    /// that text typed into the space starts nothing; the walk keys
    /// take none, and Shift is part of the key.
    #[test]
    fn keys_that_start_or_close_need_super() {
        let config: Config = serde_saphyr::from_str(DEFAULT).unwrap();
        let super_ = ["Super".to_owned()];
        for key in ["t", "space", "x"] {
            assert_eq!(config.action(key, &[]), None, "{key} alone");
        }
        assert_eq!(
            config.action("t", &super_),
            Some(&Action::System(System::Terminal))
        );
        assert_eq!(
            config.action("space", &super_),
            Some(&Action::System(System::Launcher))
        );
        assert_eq!(
            config.action("x", &super_),
            Some(&Action::System(System::Close))
        );
        assert_eq!(config.action("w", &[]), Some(&Action::Look(Own::Forward)));
        assert_eq!(config.action("d", &super_), None);
        assert_eq!(
            config.action("w", &super_),
            Some(&Action::Look(Own::Overview))
        );
        let shift = ["Shift".to_owned()];
        assert_eq!(
            config.action("Return", &shift),
            Some(&Action::Look(Own::FlyIn))
        );
    }

    /// With Caps Lock on, the key of `w` says `W` without Shift: it walks
    /// all the same. A binding of the letter with Shift is not meant.
    #[test]
    fn the_walk_keys_walk_with_caps_lock_on() {
        let config: Config = serde_saphyr::from_str(DEFAULT).unwrap();
        for (key, own) in [("W", Own::Forward), ("Q", Own::TurnLeft), ("H", Own::Home)] {
            assert_eq!(config.action(key, &[]), Some(&Action::Look(own)), "{key}");
        }
        let super_ = ["Super".to_owned()];
        let terminal = Some(&Action::System(System::Terminal));
        assert_eq!(config.action("T", &super_), terminal);
        let shift = ["Shift".to_owned()];
        assert_eq!(config.action("W", &shift), None, "Shift is part of the key");
    }

    /// A start or close key without a modifier still works, but the load
    /// warns: typed text would start or close something.
    #[test]
    fn a_start_or_close_key_without_a_modifier_warns() {
        let config: Config = serde_saphyr::from_str(DEFAULT).unwrap();
        assert_eq!(config.warnings(), Vec::<String>::new());
        let plain = DEFAULT.replace("Super+t: terminal", "t: terminal");
        let config: Config = serde_saphyr::from_str(&plain).unwrap();
        assert_eq!(
            config.warnings(),
            ["the key t starts or closes something without a modifier: \
              text typed into the space presses it; name Super, as in Super+t"]
        );
    }

    /// The defaults reach the ratios of rule 5, and a muted that is too
    /// pale, or a colour out of range, fails.
    /// Over a black pane the light glass stays a clean white, not grey.
    #[test]
    fn the_style_keeps_its_contrast() {
        let config: Config = serde_saphyr::from_str(DEFAULT).unwrap();
        config.check().unwrap();
        let light = &config.style.themes.light;
        let over_white = |c| {
            let g = light.glass;
            contrast(c, std::array::from_fn(|i| g[i] * g[3] + (1.0 - g[3])))
        };
        assert!(over_white(light.text) > 12.0, "{}", over_white(light.text));
        let over_black: [f64; 3] = std::array::from_fn(|i| light.glass[i] * light.glass[3]);
        assert!(over_black.iter().all(|c| *c > 0.9), "{over_black:?}");
        assert!(contrast(light.text, over_black) > 15.0);
        let mut pale = config.clone();
        pale.style.themes.light.muted = [0.6, 0.6, 0.6];
        assert!(pale.check().unwrap_err().contains("muted of light"));
        let mut dim = config.clone();
        dim.style.themes.dark.text = [0.5, 0.5, 0.5];
        assert!(dim.check().unwrap_err().contains("text of dark"));
        let mut out = config;
        out.style.accent = [1.2, 0.5, 0.5];
        assert!(out.check().is_err());
    }

    /// The key lists write `Esc`, but `Alt+Esc` was no key of the core: the
    /// file loaded, and nothing left a window any more.
    #[test]
    fn the_fly_out_key_takes_the_short_name_of_escape() {
        for (written, held) in [
            ("Alt+Esc", "Alt+Escape"),
            ("Esc", "Escape"),
            ("Super+q", "Super+q"),
        ] {
            let mut config: Config = serde_saphyr::from_str(DEFAULT).unwrap();
            config.fly_out = written.into();
            assert_eq!(config.refuse(), Vec::<String>::new());
            assert_eq!(config.fly_out, held);
        }
    }

    /// `host` is the only value; `own`, `true` and `false`, the values of
    /// earlier versions, fail.
    #[test]
    fn host_is_the_only_voice_hud() {
        let with = |value: &str| {
            let text = DEFAULT.replace("voice_hud: host", &format!("voice_hud: {value}"));
            serde_saphyr::from_str::<Config>(&text)
                .ok()
                .map(|config| config.voice_hud)
        };
        assert_eq!(with("host"), Some(VoiceHud::Host));
        for value in ["own", "true", "false", "maybe"] {
            assert_eq!(with(value), None, "{value}");
        }
        let written = serde_json::to_value(VoiceHud::Host).unwrap();
        assert_eq!(written, serde_json::json!("host"));
    }

    /// Rule 5 holds for the block `chat:` of the folder `hud`: `text` 7:1
    /// and the names 4.5:1 on the fill; the chat is the glass panel at
    /// the right, 480 wide, in the colours of the light theme.
    #[test]
    fn the_chat_of_the_folder_keeps_the_contrast_of_rule_5() {
        use chora_kit::hud::{self, Anchor, ChatStyle};
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("hud");
        let folder = hud::load(&dir).unwrap_or_else(|errors| panic!("{errors:?}"));
        let chat = folder.chat;
        assert_eq!(chat.style, ChatStyle::Glass);
        assert_eq!(chat.place(), (Anchor::Right, 480));
        let rgb = |c: Option<[u8; 3]>| c.expect("a colour").map(|v| f64::from(v) / 255.0);
        let fill: [f64; 3] = rgb(chat.fill).map(|side| side * hud::GLASS_ALPHA);
        assert!(contrast(rgb(chat.text), fill) >= 7.0);
        assert!(contrast(rgb(chat.name), fill) >= 4.5);
        let light = chora_kit::glass::Material::of(false);
        let near = |a: [f64; 3], b: [f64; 4]| (0..3).all(|i| (a[i] - b[i]).abs() < 1.0 / 255.0);
        assert!(near(rgb(chat.text), light.text));
        assert!(near(rgb(chat.name), light.muted));
    }

    /// The glass of the chat of the folder `hud` is the glass of the
    /// light theme: its fill and opacity, its edge and the accent as the
    /// glow (rule 6).
    #[test]
    fn the_chat_of_the_folder_is_the_glass_of_the_light_theme() {
        use chora_kit::{glass::Material, hud};
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("hud");
        let chat = hud::load(&dir).unwrap().chat;
        let config: Config = serde_saphyr::from_str(DEFAULT).unwrap();
        let light = Material::of(false);
        let rgb = |c: Option<[u8; 3]>| c.expect("a colour").map(|v| f64::from(v) / 255.0);
        let near = |a: [f64; 3], b: &[f64]| (0..3).all(|i| (a[i] - b[i]).abs() < 1.0 / 255.0);
        assert!(near(rgb(chat.fill), &light.tint));
        assert!(near(rgb(chat.text), &light.text));
        assert!(near(rgb(chat.name), &light.muted));
        assert!(near(rgb(chat.glow), &config.style.accent));
    }

    /// A window manager needs a command: an empty one fails the check.
    #[test]
    fn a_manager_without_a_command_fails() {
        let config: Config = serde_saphyr::from_str(DEFAULT).unwrap();
        let mut empty = config.clone();
        empty.managers.insert("tiling".into(), "  ".into());
        assert!(empty.check().unwrap_err().contains("managers.tiling"));
        let mut cube = config;
        cube.cube_manager = String::new();
        assert!(cube.check().unwrap_err().contains("cube_manager"));
    }

    /// Super+Shift+Y adds a cylinder: a key of the list.
    #[test]
    fn super_shift_y_adds_a_cylinder() {
        let config: Config = serde_saphyr::from_str(DEFAULT).unwrap();
        assert_eq!(
            config.common.bindings.get("Super+Shift+y"),
            Some(&Action::Look(Own::Cylinder))
        );
        let shows = (config.help_groups(&Now::default()).into_iter())
            .flat_map(|g| g.rows)
            .find(|r| r.what == "Add a cylinder")
            .map(|r| r.keys);
        assert_eq!(shows.unwrap(), ["Super", "Shift", "Y"]);
    }

    /// Super+C opens the cube: a key, not a button.
    #[test]
    fn super_c_opens_the_cube() {
        let config: Config = serde_saphyr::from_str(DEFAULT).unwrap();
        assert_eq!(
            config.common.bindings.get("Super+c"),
            Some(&Action::Look(Own::Cube))
        );
        let opens = (config.help_groups(&Now::default()).into_iter())
            .flat_map(|g| g.rows)
            .find(|r| r.what == "Open the cube")
            .map(|r| r.keys);
        assert_eq!(opens.unwrap(), ["Super", "C"]);
    }

    /// The help lists the keys of the cube only while a cube is open, and
    /// the bindings of the settings, also changed ones.
    #[test]
    fn the_help_follows_the_settings_and_the_cube() {
        let mut config: Config = serde_saphyr::from_str(DEFAULT).unwrap();
        let heads = |cube| -> Vec<String> {
            config
                .help_groups(&Now {
                    cube,
                    ..Now::default()
                })
                .into_iter()
                .map(|g| g.head)
                .collect()
        };
        assert!(!heads(false).contains(&"Cube".to_owned()));
        assert!(heads(true).contains(&"Cube".to_owned()));
        let keys = |config: &Config, what: &str| {
            (config.help_groups(&Now::default()).into_iter())
                .flat_map(|g| g.rows)
                .find(|r| r.what == what)
                .map(|r| r.keys)
        };
        assert_eq!(
            keys(&config, "Walk forward, back, sideways").unwrap(),
            ["W", "A", "S", "D"]
        );
        assert_eq!(keys(&config, "All keys").unwrap(), ["Super", "?"]);
        assert_eq!(keys(&config, "Move or resize a pane").unwrap(), ["Super"]);
        config.modifier = "Alt".into();
        config.common.bindings.remove("h");
        assert_eq!(keys(&config, "Move or resize a pane").unwrap(), ["Alt"]);
        assert_eq!(keys(&config, "Back to the start"), None);
    }

    /// A simulated user on 12-25 stood before a cylinder and found only the
    /// keys of the cube, and none that puts a program on it.
    #[test]
    fn the_help_before_a_cylinder_has_the_keys_of_the_cylinder() {
        let config: Config = serde_saphyr::from_str(DEFAULT).unwrap();
        let rows = |cube| -> Vec<(String, String)> {
            let now = Now {
                cube,
                cylinder: true,
                ..Now::default()
            };
            let groups = config.help_groups(&now).into_iter();
            (groups.flat_map(|g| g.rows.into_iter().map(move |r| (g.head.clone(), r.what))))
                .collect()
        };
        for cube in [false, true] {
            let rows = rows(cube);
            let has = |head: &str, what: &str| rows.contains(&(head.into(), what.into()));
            assert!(has("Cylinder", "Turn the cylinder"));
            assert!(has("Cylinder", "Open a terminal on it"));
            assert!(has("Cylinder", "Close the cylinder"));
            assert!(has("Walk", Own::FlyIn.words()));
            assert!(!rows.iter().any(|(head, _)| head == "Cube"), "{rows:?}");
        }
    }

    /// With a cube, `Return` said both `Step into the face` and `Fly into
    /// the pane ahead`, and `Esc` had two rows too: no key has two (12-24).
    #[test]
    fn no_key_of_the_help_has_two_meanings() {
        let config: Config = serde_saphyr::from_str(DEFAULT).unwrap();
        for n in 0..8 {
            let rows: Vec<_> = (config
                .help_groups(&Now {
                    cube: n & 1 > 0,
                    window: n & 2 > 0,
                    cylinder: n & 4 > 0,
                    ..Now::default()
                })
                .into_iter())
            .flat_map(|g| g.rows)
            .filter(|r| r.gesture.is_none())
            .collect();
            for (i, row) in rows.iter().enumerate() {
                let twin = rows[..i].iter().find(|r| r.keys == row.keys);
                let twin = twin.map(|r| &r.what);
                assert_eq!(twin, None, "{:?} says {} too", row.keys, row.what);
            }
        }
    }

    /// The row of the help stands in the group Everywhere under `Super+?`;
    /// `F1`, `Super+F1` and `Super+/` show it too and are silent aliases,
    /// and no row stands twice.
    #[test]
    fn f1_and_super_f1_show_the_help() {
        let config: Config = serde_saphyr::from_str(DEFAULT).unwrap();
        assert_eq!(
            config.common.bindings.get("Super+F1"),
            Some(&Action::System(System::Keys))
        );
        assert_eq!(
            config.common.bindings.get("Super+slash"),
            Some(&Action::System(System::Keys))
        );
        assert_eq!(
            config.common.bindings.get("F1"),
            Some(&Action::System(System::Keys))
        );
        assert_eq!(
            config.common.bindings.get("Super+question"),
            Some(&Action::System(System::Keys))
        );
        let groups = config.help_groups(&Now::default());
        let keys_of = |head: &str| -> Vec<Vec<String>> {
            (groups.iter().filter(|g| g.head == head))
                .flat_map(|g| g.rows.iter().map(|r| r.keys.clone()))
                .collect()
        };
        assert!(keys_of("Everywhere").contains(&vec!["Super".to_owned(), "?".to_owned()]));
        assert!(!keys_of("Walk").iter().any(|k| k.contains(&"F1".to_owned())));
        let mut whats: Vec<&str> = (groups.iter())
            .flat_map(|g| g.rows.iter().map(|r| r.what.as_str()))
            .collect();
        let rows = whats.len();
        whats.sort_unstable();
        whats.dedup();
        assert_eq!(whats.len(), rows, "a row stands twice");
    }

    /// The keys of every look are bound, Shift names itself where the key
    /// has no shifted form, and every one is in a shared group of the help.
    #[test]
    fn the_keys_of_every_look_are_bound_and_named_in_the_help() {
        let config: Config = serde_saphyr::from_str(DEFAULT).unwrap();
        let held =
            |names: &[&str]| -> Vec<String> { names.iter().map(|n| (*n).to_owned()).collect() };
        let super_shift = held(&["Shift", "Super"]);
        assert_eq!(
            config.action("Escape", &super_shift),
            Some(&Action::System(System::Lock))
        );
        assert_eq!(
            config.action("E", &super_shift),
            Some(&Action::System(System::Power))
        );
        assert_eq!(config.action("Escape", &held(&["Super"])), None);
        assert_eq!(
            config.action("a", &held(&["Super"])),
            Some(&Action::System(System::Chat))
        );
        assert_eq!(config.action("a", &[]), Some(&Action::Look(Own::Left)));
        assert_eq!(
            config.action("Print", &held(&["Super"])),
            Some(&Action::System(System::Screenshot))
        );
        assert_eq!(
            config.action("XF86AudioMute", &[]),
            Some(&Action::System(System::Volume(Change::Mute)))
        );
        let groups = config.help_groups(&Now::default());
        let shared: Vec<String> = (groups.iter().filter(|g| g.shared))
            .flat_map(|g| g.rows.iter().map(|r| r.keys.join("+")))
            .collect();
        for chord in [
            "Super+?",
            "Super+Space",
            "Super+A",
            "Super+Shift+Esc",
            "Super+Shift+E",
            "Print",
            "Vol+",
            "Vol-",
            "Mute",
        ] {
            assert!(shared.contains(&chord.to_owned()), "{chord} in {shared:?}");
        }
    }

    /// While a window has the keyboard, the keys that type nothing still work,
    /// and the letters of the walk type into it.
    #[test]
    fn a_screenshot_and_the_sound_work_over_a_window_and_the_walk_does_not() {
        let config: Config = serde_saphyr::from_str(DEFAULT).unwrap();
        let works = |key: &str| config.common.bindings.contains_key(key) && works_in_window(key);
        for key in ["Print", "Super+Print", "XF86AudioMute", "F1"] {
            assert!(works(key), "{key}");
        }
        for key in ["w", "h", "Tab"] {
            assert!(!works(key), "{key}");
        }
    }

    /// KIT3: the rows of the help are the rows of `kit::keysheet` for the
    /// bindings: any action of the system that the construct acts on has
    /// a row with the words of kit, also one the shipped file does not
    /// bind.
    #[test]
    fn every_action_of_the_system_has_a_row_with_the_words_of_the_keysheet() {
        let mut config: Config = serde_saphyr::from_str(DEFAULT).unwrap();
        config.common.bindings.insert(
            "Super+v".into(),
            Action::System(System::Volume(Change::Set(30))),
        );
        (config.common.bindings).insert("Super+m".into(), Action::System(System::Microphone));
        let rows: Vec<_> = (config.help_groups(&Now::default()).into_iter())
            .flat_map(|g| g.rows)
            .collect();
        for (binding, action) in &config.common.bindings {
            let Action::System(system) = action else {
                continue;
            };
            if chora_kit::keysheet::is_pictured(binding, action) {
                continue;
            }
            let words =
                chora_kit::keysheet::words(system, chora_kit::words::Language::En).expect("words");
            let keys: Vec<Vec<String>> = (config.common.bindings.iter())
                .filter(|(_, a)| *a == action)
                .map(|(b, _)| chora_kit::keysheet::caps(b))
                .collect();
            assert!(
                rows.iter()
                    .any(|r| r.what == words && keys.contains(&r.keys)),
                "{binding}: no row says {words:?} with one of its keys"
            );
        }
    }

    /// Polish 14: the help names the window managers as people read them.
    #[test]
    fn the_help_gives_a_window_to_managers_by_their_display_names() {
        let config: Config = serde_saphyr::from_str(DEFAULT).unwrap();
        let gives: Vec<String> = (config.help_groups(&Now::default()).into_iter())
            .filter(|g| g.head == "Give a window")
            .flat_map(|g| g.rows.into_iter().map(|r| r.what))
            .collect();
        assert_eq!(
            gives,
            [
                "Give window to Tiling",
                "Give window to XP",
                "Give window to Media center",
                "Give window to Construct"
            ]
        );
    }

    /// Kim, 12-25: the list said that only the keys that work now are
    /// listed, and `Give window to Tiling` had no tiling to give to.
    #[test]
    fn the_help_gives_only_to_window_managers_that_run() {
        let config: Config = serde_saphyr::from_str(DEFAULT).unwrap();
        let gives = |clients: &[&str]| -> Vec<String> {
            let clients = clients.iter().map(ToString::to_string).collect();
            let now = Now {
                gone: Now::gone(&clients),
                ..Now::default()
            };
            (config.help_groups(&now).into_iter())
                .filter(|g| g.head == "Give a window")
                .flat_map(|g| g.rows.into_iter().map(|r| r.what))
                .collect()
        };
        assert_eq!(
            gives(&["construct", "xp", "assistant"]),
            ["Give window to XP", "Give window to Construct"]
        );
        assert_eq!(gives(&["construct", "assistant"]), [""; 0]);
    }
}
