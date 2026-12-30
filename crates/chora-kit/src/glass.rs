//! The glass of the construct HUD (docs/construct-style.md, rules 18 to
//! 25): the tokens of the material, the type and the space that the
//! construct and the host `chora-assistant` share, so that a surface of
//! either looks the same. Colours are RGBA, each from 0 to 1.
//!
//! [`BACKDROP`] is the one switch of the backdrop blur of the core (the
//! rect prop `backdrop`): with it, a surface takes its tint over the blur;
//! without it, and where the core draws no blur, the fallback of the spec,
//! the strong tint raised by [`FALLBACK_LIFT`] ([`Material::plain`]).

/// Whether the surfaces ask the core to blur what lies behind them.
pub const BACKDROP: bool = true;

/// What the tint gains without a blur behind it.
pub const FALLBACK_LIFT: f64 = 0.08;

/// The grid: every gap is a whole number of units.
pub const UNIT: f64 = 8.0;
/// The margin of a screen-fixed surface from the edges of the output.
pub const MARGIN: f64 = 32.0;
/// The margin on an output below 1024 wide.
pub const NARROW_MARGIN: f64 = 24.0;

/// The radius of panels and cards.
pub const PANEL_RADIUS: f64 = 24.0;
/// The radius of rows, fields and segments: concentric with an inset of 8.
pub const INNER_RADIUS: f64 = 16.0;
/// The radius of the detail well.
pub const WELL_RADIUS: f64 = 12.0;
/// The radius of a keycap.
pub const KEY_RADIUS: f64 = 6.0;

/// The height of the island, the hints and a notice.
pub const CAPSULE: f64 = 40.0;
/// The height of the pane label and the cube face label.
pub const LABEL_CAPSULE: f64 = 32.0;
/// The height of a row of the window list.
pub const ROW: f64 = 56.0;

/// The height and the least width of a keycap.
pub const KEY_HEIGHT: f64 = 24.0;
/// The room at the sides of the name in a keycap.
pub const KEY_PAD: f64 = 7.0;
/// The gap between the caps of a chord.
pub const KEY_GAP: f64 = 4.0;

/// The width of the focus ring in the accent, outside the surface.
pub const RING_WIDTH: f64 = 2.0;
/// The width of the halo around the focus ring.
pub const HALO_WIDTH: f64 = 4.0;
/// The opacity of the accent in the halo.
pub const HALO_ALPHA: f64 = 0.22;

/// The fade in of a surface, in milliseconds.
pub const APPEAR_MS: f64 = 160.0;
/// The fade out of a surface, in milliseconds.
pub const DISAPPEAR_MS: f64 = 120.0;
/// The morph of the island into the chat and back, in milliseconds.
pub const MORPH_MS: f64 = 240.0;

/// The family of labels and text.
pub const SANS: &str = "Inter";
/// The family of data.
pub const MONO: &str = "DejaVu Sans Mono";

/// The four sizes and their roles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Type {
    /// 11/16, 500, capitals, +0.08 em: state words, heads, scope.
    Label,
    /// 14/20, 400 or 500: key names, the pane label, notes, key lines.
    Small,
    /// `DejaVu Sans Mono` 14/20: paths, details, tool steps, row notes.
    Data,
    /// 16/24, 400: sentences, messages, prompts, row names.
    Text,
    /// 24/32, 300, -0.01 em: the search line of the list and the help.
    Display,
}

/// The size, the line, the weight and the letter spacing of a role.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    /// The size in logical pixels.
    pub size: f64,
    /// The height of a line.
    pub line: f64,
    /// The weight, 300 to 500.
    pub weight: u16,
    /// The letter spacing in em.
    pub spacing: f64,
    /// In the mono family.
    pub mono: bool,
    /// In capitals.
    pub caps: bool,
}

impl Type {
    /// The face of the role.
    #[must_use]
    pub const fn face(self) -> Face {
        let (size, line, weight, spacing, mono, caps) = match self {
            Self::Label => (11.0, 16.0, 500, 0.08, false, true),
            Self::Small => (14.0, 20.0, 400, 0.0, false, false),
            Self::Data => (14.0, 20.0, 400, 0.0, true, false),
            Self::Text => (16.0, 24.0, 400, 0.0, false, false),
            Self::Display => (24.0, 32.0, 300, -0.01, false, false),
        };
        Face {
            size,
            line,
            weight,
            spacing,
            mono,
            caps,
        }
    }
}

/// A layer of the shadow: its offset down, its blur and its opacity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    /// The offset down.
    pub y: f64,
    /// The blur radius, twice the deviation.
    pub blur: f64,
    /// The opacity of the colour of the shadow.
    pub alpha: f64,
}

/// What the core blurs behind a surface, once it can.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Backdrop {
    /// The blur radius.
    pub blur: f64,
    /// The saturation of what shows through.
    pub saturation: f64,
}

/// The tokens of one theme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    /// The base tint.
    pub tint: [f64; 4],
    /// The strong tint of the text-heavy surfaces.
    pub strong: [f64; 4],
    /// The outer hairline.
    pub edge_out: [f64; 4],
    /// The inner ring.
    pub edge_in: [f64; 4],
    /// The line along the top edge inside.
    pub highlight: [f64; 4],
    /// The colour of the shadow.
    pub shadow_rgb: [f64; 3],
    /// The three layers of the shadow.
    pub shadows: [Shadow; 3],
    /// The text.
    pub text: [f64; 4],
    /// The muted text.
    pub muted: [f64; 4],
    /// The fill under the pointer.
    pub hover: [f64; 4],
    /// The fill of a chosen row.
    pub select: [f64; 4],
    /// The fill of a field, a detail and a segment.
    pub well: [f64; 4],
    /// The fill of a keycap.
    pub cap: [f64; 4],
    /// The ring of a keycap.
    pub cap_edge: [f64; 4],
    /// The line at the bottom of a keycap.
    pub cap_low: [f64; 4],
    /// The scrim behind a command surface.
    pub scrim: [f64; 4],
    /// The dividers and the separators of hints.
    pub separator: [f64; 4],
    /// The mark behind a found word.
    pub mark: [f64; 4],
    /// The bubble of a message of the person.
    pub bubble: [f64; 4],
    /// The accent.
    pub accent: [f64; 4],
    /// The saturation of the blur behind.
    pub saturation: f64,
}

/// The shadow of a capsule, 0 1 2 at 0.06 and 0 4 12 at 0.08, with no
/// third layer: the tall shadow of a panel shows under a label as a grey
/// smudge three times its height.
const CAPSULE_SHADOWS: [Shadow; 3] = [
    Shadow {
        y: 1.0,
        blur: 2.0,
        alpha: 0.06,
    },
    Shadow {
        y: 4.0,
        blur: 12.0,
        alpha: 0.08,
    },
    Shadow {
        y: 0.0,
        blur: 2.0,
        alpha: 0.0,
    },
];

impl Material {
    /// The layers of the shadow of a surface of `height`: up to
    /// [`CAPSULE`] high those of a capsule.
    #[must_use]
    pub fn shadows_of(&self, height: f64) -> [Shadow; 3] {
        if height <= CAPSULE {
            CAPSULE_SHADOWS
        } else {
            self.shadows
        }
    }
}

/// The accent, the one hue: rings, focus, selection, caret, lit edges.
pub const ACCENT: [f64; 3] = [rgb(0x26), rgb(0x80), rgb(0xB4)];

const fn rgb(v: u8) -> f64 {
    v as f64 / 255.0
}

#[allow(
    clippy::cast_possible_truncation,
    reason = "a byte of a colour of six hex digits"
)]
const fn hex(v: u32, alpha: f64) -> [f64; 4] {
    [
        rgb((v >> 16) as u8),
        rgb((v >> 8) as u8),
        rgb(v as u8),
        alpha,
    ]
}

const fn accent(alpha: f64) -> [f64; 4] {
    [ACCENT[0], ACCENT[1], ACCENT[2], alpha]
}

const LIGHT: Material = Material {
    tint: hex(0xF8_F9FB, 0.64),
    strong: hex(0xF8_F9FB, 0.82),
    edge_out: hex(0x10_141C, 0.10),
    edge_in: hex(0xFF_FFFF, 0.55),
    highlight: hex(0xFF_FFFF, 0.90),
    shadow_rgb: [rgb(0x10), rgb(0x14), rgb(0x1C)],
    shadows: [
        Shadow {
            y: 1.0,
            blur: 2.0,
            alpha: 0.06,
        },
        Shadow {
            y: 8.0,
            blur: 24.0,
            alpha: 0.08,
        },
        Shadow {
            y: 24.0,
            blur: 64.0,
            alpha: 0.12,
        },
    ],
    text: hex(0x14_181E, 1.0),
    muted: hex(0x4A_5260, 1.0),
    hover: hex(0x14_181E, 0.05),
    select: accent(0.16),
    well: hex(0x14_181E, 0.05),
    cap: hex(0xFF_FFFF, 0.72),
    cap_edge: hex(0x10_141C, 0.12),
    cap_low: hex(0x10_141C, 0.10),
    scrim: hex(0xEC_EFF4, 0.40),
    separator: hex(0x10_141C, 0.08),
    mark: accent(0.24),
    bubble: accent(0.16),
    accent: accent(1.0),
    saturation: 1.8,
};

const DARK: Material = Material {
    tint: hex(0x18_1A20, 0.56),
    strong: hex(0x18_1A20, 0.84),
    edge_out: hex(0x00_0000, 0.60),
    edge_in: hex(0xFF_FFFF, 0.10),
    highlight: hex(0xFF_FFFF, 0.16),
    shadow_rgb: [0.0, 0.0, 0.0],
    shadows: [
        Shadow {
            y: 1.0,
            blur: 2.0,
            alpha: 0.30,
        },
        Shadow {
            y: 8.0,
            blur: 24.0,
            alpha: 0.30,
        },
        Shadow {
            y: 24.0,
            blur: 64.0,
            alpha: 0.50,
        },
    ],
    text: hex(0xEC_EEF2, 1.0),
    muted: hex(0xA3_AAB5, 1.0),
    hover: hex(0xFF_FFFF, 0.07),
    select: accent(0.30),
    well: hex(0x00_0000, 0.22),
    cap: hex(0xFF_FFFF, 0.10),
    cap_edge: hex(0xFF_FFFF, 0.12),
    cap_low: hex(0x00_0000, 0.40),
    scrim: hex(0x00_0000, 0.36),
    separator: hex(0xFF_FFFF, 0.08),
    mark: accent(0.45),
    bubble: accent(0.34),
    accent: accent(1.0),
    saturation: 1.6,
};

impl Material {
    /// The tokens between two themes: `self` at 0, `other` at 1, each colour and
    /// each layer of the shadow mixed in a line. The glass of the HUD takes
    /// it while the space cross-fades (dj1-11).
    #[must_use]
    pub fn mix(&self, other: &Self, k: f64) -> Self {
        let lerp = |a: f64, b: f64| a * (1.0 - k) + b * k;
        let colour = |a: [f64; 4], b: [f64; 4]| [0, 1, 2, 3].map(|i| lerp(a[i], b[i]));
        let shadows = [0, 1, 2].map(|i| {
            let (a, b) = (self.shadows[i], other.shadows[i]);
            Shadow {
                y: lerp(a.y, b.y),
                blur: lerp(a.blur, b.blur),
                alpha: lerp(a.alpha, b.alpha),
            }
        });
        Self {
            tint: colour(self.tint, other.tint),
            strong: colour(self.strong, other.strong),
            edge_out: colour(self.edge_out, other.edge_out),
            edge_in: colour(self.edge_in, other.edge_in),
            highlight: colour(self.highlight, other.highlight),
            shadow_rgb: [0, 1, 2].map(|i| lerp(self.shadow_rgb[i], other.shadow_rgb[i])),
            shadows,
            text: colour(self.text, other.text),
            muted: colour(self.muted, other.muted),
            hover: colour(self.hover, other.hover),
            select: colour(self.select, other.select),
            well: colour(self.well, other.well),
            cap: colour(self.cap, other.cap),
            cap_edge: colour(self.cap_edge, other.cap_edge),
            cap_low: colour(self.cap_low, other.cap_low),
            scrim: colour(self.scrim, other.scrim),
            separator: colour(self.separator, other.separator),
            mark: colour(self.mark, other.mark),
            bubble: colour(self.bubble, other.bubble),
            accent: colour(self.accent, other.accent),
            saturation: lerp(self.saturation, other.saturation),
        }
    }

    /// The tokens of the light or the dark theme.
    #[must_use]
    pub const fn of(dark: bool) -> Self {
        if dark { DARK } else { LIGHT }
    }

    /// The same material without a see-through tint: the surfaces that
    /// sit over the live wallpaper, where the guide reads the key line
    /// over the hills and a translucent ground moves the ratio with
    /// them.
    #[must_use]
    pub fn opaque(&self) -> Self {
        Self {
            tint: [self.tint[0], self.tint[1], self.tint[2], 1.0],
            strong: [self.strong[0], self.strong[1], self.strong[2], 1.0],
            ..*self
        }
    }

    /// The tint of a surface over its blur: `strong` for the text-heavy
    /// ones (the question, the chat, the window list, the help). Without a
    /// blur, [`Material::plain`].
    #[must_use]
    pub fn fill(&self, strong: bool) -> [f64; 4] {
        if !BACKDROP {
            return self.plain(strong);
        }
        if strong { self.strong } else { self.tint }
    }

    /// The tint of a surface without a blur behind it, after the watchdog
    /// or beyond the backdrops of an output: the strong tint plus
    /// [`FALLBACK_LIFT`].
    #[must_use]
    pub fn plain(&self, _strong: bool) -> [f64; 4] {
        let [r, g, b, a] = self.strong;
        [r, g, b, (a + FALLBACK_LIFT).min(1.0)]
    }

    /// The blur that a surface asks of the core, none while the core has
    /// no backdrop.
    #[must_use]
    pub fn backdrop(&self) -> Option<Backdrop> {
        BACKDROP.then_some(Backdrop {
            blur: 40.0,
            saturation: self.saturation,
        })
    }
}

/// The margin of a screen-fixed surface on an output `width` wide.
#[must_use]
pub fn margin(width: f64) -> f64 {
    if width < 1024.0 {
        NARROW_MARGIN
    } else {
        MARGIN
    }
}

/// A keycap shows a key as a person reads it: a single letter in capitals,
/// the arrows as arrows, `Escape` as `Esc`, the volume keys as `Vol+`,
/// `Vol-` and `Mute`, `Prior` and `Next` as Page Up and Page Down and a
/// punctuation key as the mark on it, in the key list of every look.
#[must_use]
pub fn cap(key: &str) -> String {
    if let Some(mark) = mark(key) {
        return mark.into();
    }
    match key {
        "Escape" => "Esc".into(),
        "Up" => "↑".into(),
        "Down" => "↓".into(),
        "Left" => "←".into(),
        "Right" => "→".into(),
        "Prior" | "Page_Up" => "Page Up".into(),
        "Next" | "Page_Down" => "Page Down".into(),
        "BackSpace" => "Backspace".into(),
        "space" => "Space".into(),
        "Return" | "KP_Enter" => "Enter".into(),
        "XF86AudioRaiseVolume" => "Vol+".into(),
        "XF86AudioLowerVolume" => "Vol-".into(),
        "XF86AudioMute" => "Mute".into(),
        "XF86AudioMicMute" => "Mic".into(),
        "XF86MonBrightnessUp" => "Light+".into(),
        "XF86MonBrightnessDown" => "Light-".into(),
        key if key.chars().count() == 1 => key.to_uppercase(),
        key => {
            let mut chars = key.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().chain(chars).collect()
            })
        }
    }
}

/// The mark on a key that types one, of a US, a German, a Swiss and a
/// French keyboard.
fn mark(key: &str) -> Option<&'static str> {
    Some(match key {
        "period" => ".",
        "slash" => "/",
        "question" => "?",
        "comma" => ",",
        "semicolon" => ";",
        "apostrophe" => "'",
        "grave" => "`",
        "minus" => "-",
        "equal" => "=",
        "backslash" => "\\",
        "bracketleft" => "[",
        "bracketright" => "]",
        "ssharp" => "ß",
        "dead_acute" => "´",
        "udiaeresis" => "Ü",
        "plus" => "+",
        "odiaeresis" => "Ö",
        "adiaeresis" => "Ä",
        "dead_circumflex" => "^",
        "numbersign" => "#",
        "less" => "<",
        "dead_diaeresis" => "¨",
        "section" => "§",
        "dollar" => "$",
        "ampersand" => "&",
        "eacute" => "É",
        "quotedbl" => "\"",
        "parenleft" => "(",
        "egrave" => "È",
        "underscore" => "_",
        "ccedilla" => "Ç",
        "agrave" => "À",
        "parenright" => ")",
        "ugrave" => "Ù",
        "twosuperior" => "²",
        "asterisk" => "*",
        "colon" => ":",
        "exclam" => "!",
        _ => return None,
    })
}

/// The caps of a chord such as `Super+Alt+1`, one cap per key.
#[must_use]
pub fn caps(chord: &str) -> Vec<String> {
    chord
        .split('+')
        .filter(|k| !k.is_empty())
        .map(cap)
        .collect()
}

#[cfg(test)]
mod tests {
    /// The mix of the two themes runs from the light glass to the dark one (dj1-11).
    /// The voice island had the shadow of a panel, a grey smudge 70 px
    /// high on the light ground (12-24).
    #[test]
    fn a_capsule_has_the_short_shadow_in_every_glass() {
        for material in [Material::of(false), Material::of(true)] {
            let low = material.shadows_of(CAPSULE);
            assert!(low.iter().all(|l| l.y + l.blur <= 16.0), "{low:?}");
            assert_eq!(material.shadows_of(CAPSULE + 1.0), material.shadows);
        }
    }

    #[test]
    fn a_mix_of_the_two_materials_runs_from_one_to_the_other() {
        let (light, dark) = (Material::of(false), Material::of(true));
        assert_eq!(light.mix(&dark, 0.0), light);
        assert_eq!(light.mix(&dark, 1.0), dark);
        let half = light.mix(&dark, 0.5);
        assert!((half.tint[0] - f64::midpoint(light.tint[0], dark.tint[0])).abs() < 1e-12);
        assert!(
            (half.shadows[1].blur - f64::midpoint(light.shadows[1].blur, dark.shadows[1].blur))
                .abs()
                < 1e-12
        );
    }

    use super::*;

    #[test]
    fn with_the_blur_of_the_core_a_surface_takes_its_tint_and_asks_for_the_blur() {
        const { assert!(BACKDROP, "the core blurs behind a rect") };
        let light = Material::of(false);
        let dark = Material::of(true);
        assert!((light.fill(false)[3] - 0.64).abs() < 1e-9);
        assert!((light.fill(true)[3] - 0.82).abs() < 1e-9);
        assert!((dark.fill(false)[3] - 0.56).abs() < 1e-9);
        assert!((dark.fill(true)[3] - 0.84).abs() < 1e-9);
        assert_eq!(
            light.backdrop(),
            Some(Backdrop {
                blur: 40.0,
                saturation: 1.8
            })
        );
        assert_eq!(dark.backdrop().map(|b| b.saturation), Some(1.6));
        assert!((light.plain(true)[3] - 0.90).abs() < 1e-9, "the fallback");
    }

    #[test]
    fn the_tokens_are_those_of_the_spec() {
        let light = Material::of(false);
        assert_eq!(light.text, hex(0x14_181E, 1.0));
        assert!((light.text[0] - 20.0 / 255.0).abs() < 1e-9);
        assert_eq!(Material::of(true).muted, hex(0xA3_AAB5, 1.0));
        assert_eq!(light.select, [ACCENT[0], ACCENT[1], ACCENT[2], 0.16]);
        assert_eq!(Material::of(true).select[3], 0.30);
    }

    #[test]
    fn the_four_sizes_are_eleven_fourteen_sixteen_and_twenty_four() {
        let mut sizes: Vec<f64> = [
            Type::Label,
            Type::Small,
            Type::Data,
            Type::Text,
            Type::Display,
        ]
        .iter()
        .map(|t| t.face().size)
        .collect();
        sizes.sort_by(f64::total_cmp);
        sizes.dedup();
        assert_eq!(sizes, [11.0, 14.0, 16.0, 24.0]);
        assert!(Type::Label.face().caps);
        assert!(Type::Data.face().mono);
    }

    #[test]
    fn the_volume_keys_show_as_vol_plus_vol_minus_and_mute() {
        assert_eq!(cap("XF86AudioRaiseVolume"), "Vol+");
        assert_eq!(cap("XF86AudioLowerVolume"), "Vol-");
        assert_eq!(cap("XF86AudioMute"), "Mute");
        assert_eq!(cap("XF86AudioMicMute"), "Mic");
        assert_eq!(cap("XF86MonBrightnessUp"), "Light+");
    }

    #[test]
    fn a_chord_shows_as_caps_side_by_side() {
        assert_eq!(caps("Super+Alt+1"), ["Super", "Alt", "1"]);
        assert_eq!(caps("Alt+y"), ["Alt", "Y"]);
        assert_eq!(caps("Ctrl+period"), ["Ctrl", "."]);
        assert_eq!(caps("Alt+Escape"), ["Alt", "Esc"]);
        assert_eq!(caps("super+slash"), ["Super", "/"]);
        assert_eq!(margin(800.0), 24.0);
        assert_eq!(margin(1280.0), 32.0);
    }
}
