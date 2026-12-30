//! XP's Display Properties, 404 by 455 pixels with its five tabs:
//!
//! - Themes: the sample of the theme, the wallpaper with an active window
//!   and the Recycle Bin;
//! - Desktop: the monitor with the chosen background, the list of the
//!   wallpapers, their position and the color of the desktop;
//! - Screen Saver and Appearance: as XP lays them out, Effects... with the
//!   effects of chora-xp;
//! - Settings: the scale of the output as XP's screen resolution, and the
//!   monitor.
//!
//! What chora-xp lacks is gray: other themes, Browse... (a file chooser),
//! Customize Desktop..., screen savers, power settings, color schemes, the
//! color depth and the advanced settings. Apply and OK take the background,
//! the font size and the scale; Cancel closes without them.

use std::{fmt::Write as _, path::PathBuf};

use chora_kit::system::TEXT_SIZES;

use crate::{
    config::Toggles,
    context::{Act, Entry},
    decoration::{self, Button, Frame},
    dialog::{
        self, BLACK, BLUE, Click, Control, Dialog, Hit, Page, SCROLL, Stroke, WHITE, bar_click,
        scroll_bar, thumb,
    },
    text::{Font, Text},
    theme::{Picture, Rect, Theme},
    wallpaper::{self, Position, Source, Wallpaper},
};

/// The client area: XP's dialog is 404 by 455 pixels with its frame.
const SIZE: [i32; 2] = [398, 423];
const PAGE: Rect = [6, 27, 384, 358];
const TABS: [&str; 5] = [
    "Themes",
    "Desktop",
    "Screen Saver",
    "Appearance",
    "Settings",
];
/// The monitor of Desktop, Screen Saver and Settings, and its screen.
const MONITOR: Rect = [111, 47, 177, 160];
const SCREEN: Rect = [122, 62, 152, 112];
/// The list of the backgrounds and the height of its rows.
const LIST: Rect = [21, 235, 272, 114];
const ROW: i32 = 17;
const POSITION: Rect = [303, 286, 75, 21];
const COLOR: Rect = [303, 333, 74, 21];
/// The scales of the outputs, in percent.
const SCALES: [u32; 4] = [100, 125, 150, 200];
/// The font size of Appearance, and the names that XP has for the text
/// sizes of [`TEXT_SIZES`].
const FONT_SIZE: Rect = [21, 351, 197, 21];
const FONT_SIZES: [&str; 3] = ["Normal", "Large Fonts", "Extra Large Fonts"];
/// The slider of the screen resolution.
const SLIDER: Rect = [56, 290, 100, 26];
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    reason = "a handful of scales"
)]
const TICKS: i32 = SCALES.len() as i32;
/// The sample of Themes and Appearance.
const SAMPLE: Rect = [21, 145, 356, 224];
const APPEARANCE: Rect = [24, 40, 351, 189];
/// The colors of the drop-down palette: XP's blue of the desktop, and
/// the colors of XP's basic palette.
const COLORS: [(&str, [u8; 3]); 12] = [
    ("Desktop blue", wallpaper::DESKTOP_BLUE),
    ("Teal blue", [0x3A, 0x6E, 0xA5]),
    ("Black", [0, 0, 0]),
    ("Gray", [0x80, 0x80, 0x80]),
    ("Silver", [0xC0, 0xC0, 0xC0]),
    ("White", [0xFF, 0xFF, 0xFF]),
    ("Navy", [0, 0, 0x80]),
    ("Teal", [0, 0x80, 0x80]),
    ("Green", [0, 0x80, 0]),
    ("Olive", [0x80, 0x80, 0]),
    ("Maroon", [0x80, 0, 0]),
    ("Purple", [0x80, 0, 0x80]),
];

/// The output of the dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screen {
    /// Its name.
    pub output: String,
    /// Its size in pixels of the hardware.
    pub physical: [i32; 2],
    /// Its scale in percent.
    pub scale: u32,
}

/// What a click asks the window manager to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    /// Take the background and the scale of the output, and close the
    /// dialog or not.
    Apply {
        /// The output whose settings the dialog shows.
        output: String,
        /// The background of the desktop.
        style: Wallpaper,
        /// The scale in percent.
        scale: u32,
        /// The text size in percent, when the person chose another one.
        text: Option<u16>,
        /// OK closes the dialog, Apply keeps it.
        close: bool,
    },
    /// Open the effects.
    Effects,
}

/// The files of the pictures that the pages show.
#[derive(Clone, Debug, Default)]
pub struct Art {
    /// The icon of a picture file in the list, 16 pixels.
    pub picture: Option<PathBuf>,
    /// The Recycle Bin on the sample of Themes.
    pub bin: Option<PathBuf>,
    /// The wallpapers of the list.
    pub walls: Vec<PathBuf>,
}

/// The title of the dialog, which its task button shows.
pub const WINDOW_TITLE: &str = "Display Properties";

/// The open dialog.
pub struct DisplayDialog {
    /// The window.
    pub dialog: Dialog,
    /// The tab that shows.
    pub tab: usize,
    walls: Vec<PathBuf>,
    applied: Wallpaper,
    shown: Wallpaper,
    screen: Screen,
    /// The scale that the slider shows.
    scale: u32,
    /// The text size of the session and the one that the dialog shows.
    text: [u16; 2],
    /// The first row of the list that shows.
    top: usize,
    art: Art,
}

/// The file of a resolved wallpaper.
fn file(wallpaper: &Wallpaper) -> Option<&PathBuf> {
    match &wallpaper.picture {
        Source::File(file) => Some(file),
        _ => None,
    }
}

impl DisplayDialog {
    /// The dialog for the background of the session and an output, on a
    /// tab, in the middle of a work area. A wallpaper that is not in the
    /// list joins it. The caller resolves the default picture.
    pub fn new(style: Wallpaper, screen: Screen, tab: usize, area: Rect, mut art: Art) -> Self {
        let mut walls = std::mem::take(&mut art.walls);
        if let Some(file) = file(&style).filter(|f| !walls.contains(f)) {
            walls.push(file.clone());
        }
        let mut panel = Self {
            dialog: Dialog::new("display", WINDOW_TITLE, SIZE, area),
            tab: tab.min(TABS.len() - 1),
            walls,
            applied: style.clone(),
            shown: style,
            scale: screen.scale,
            screen,
            text: [TEXT_SIZES[0]; 2],
            top: 0,
            art,
        };
        panel.reveal();
        panel
    }

    /// Takes the text size of the session.
    pub fn set_text(&mut self, percent: u16) {
        self.text = [percent; 2];
    }

    /// The names of the list: (None) and the wallpapers.
    fn names(&self) -> Vec<String> {
        let mut names = vec!["(None)".to_string()];
        names.extend(
            self.walls
                .iter()
                .map(|w| wallpaper::name_of(&w.file_stem().unwrap_or_default().to_string_lossy())),
        );
        names
    }

    /// The row of the chosen background.
    fn chosen(&self) -> usize {
        file(&self.shown)
            .and_then(|f| self.walls.iter().position(|w| w == f))
            .map_or(0, |i| i + 1)
    }

    /// The rows that the list shows whole.
    fn visible() -> usize {
        usize::try_from((LIST[3] - 2) / ROW).unwrap_or(1)
    }

    fn max_top(&self) -> usize {
        (self.walls.len() + 1).saturating_sub(Self::visible())
    }

    /// Scrolls the list so that the chosen row shows.
    fn reveal(&mut self) {
        let row = self.chosen();
        if row < self.top {
            self.top = row;
        } else if row >= self.top + Self::visible() {
            self.top = row + 1 - Self::visible();
        }
        self.top = self.top.min(self.max_top());
    }

    /// The logical size of the output at a scale.
    fn logical(&self, scale: u32) -> [i32; 2] {
        let scale = i64::from(scale.max(1));
        self.screen
            .physical
            .map(|n| i32::try_from((i64::from(n) * 100 + scale / 2) / scale).unwrap_or(n))
    }

    /// The page of the current tab.
    pub fn page(&self, theme: &mut Theme) -> Page {
        let mut body = dialog::face(SIZE).svg(dialog::tab_page(PAGE));
        let mut controls = dialog::tabs(theme, [PAGE[0], PAGE[1]], &TABS, self.tab);
        match self.tab {
            0 => body = self.themes_tab(theme, body, &mut controls),
            1 => body = self.desktop_tab(theme, body, &mut controls),
            2 => body = screen_saver_tab(theme, body, &mut controls),
            3 => body = self.appearance_tab(theme, body, &mut controls),
            _ => body = self.settings_tab(theme, body, &mut controls),
        }
        let changed = self.shown != self.applied
            || self.scale != self.screen.scale
            || self.text[0] != self.text[1];
        controls.extend(dialog::footer([SIZE[0] - 6, SIZE[1] - 30], Some(changed)));
        Page {
            body: Some(body),
            controls,
        }
    }

    /// The desktop as the monitor shows it.
    fn screen_picture(&self, theme: &Theme) -> Picture {
        let [.., w, h] = SCREEN;
        wallpaper::picture(theme, &self.shown, self.logical(self.screen.scale), [w, h])
    }

    fn themes_tab(&self, theme: &mut Theme, body: Picture, controls: &mut Vec<Control>) -> Picture {
        let text = |p: Picture, line: &str, y: i32| dialog::label(p, line, [21, y, 356, 13], true);
        let mut body = text(
            body,
            "A theme is a background plus a set of sounds, icons, and other elements",
            38,
        );
        body = text(
            body,
            "to help you personalize your computer with one click.",
            51,
        );
        body = text(body, "Theme:", 80);
        body = text(body, "Sample:", 131);
        controls.extend([
            Control::area(
                "theme",
                [21, 97, 192, 21],
                dialog::combo([192, 21], "Luna", false),
            )
            .enabled(false),
            Control::push("save-as", "Save As...", [221, 95]).enabled(false),
            Control::push("delete", "Delete", [302, 95]).enabled(false),
        ]);
        let [x, y, w, h] = SAMPLE;
        let [iw, ih] = [w - 4, h - 4];
        let mut sample = wallpaper::picture(
            theme,
            &self.shown,
            self.logical(self.screen.scale),
            [iw, ih],
        );
        sample = sample.layers_of(window_sample("Active Window", [216, 123], true), [35, 35]);
        if let Some(bin) = &self.art.bin {
            sample = sample.file(bin, [iw - 52, ih - 44, 32, 32]);
        }
        let file = PathBuf::from(theme.render(&sample));
        body.svg(dialog::sunken(SAMPLE))
            .file(&file, [x + 2, y + 2, iw, ih])
    }

    fn desktop_tab(
        &self,
        theme: &mut Theme,
        body: Picture,
        controls: &mut Vec<Control>,
    ) -> Picture {
        let mut body = monitor(theme, body, &self.screen_picture(theme));
        body = dialog::label(body, "Background:", [21, 217, 200, 13], true);
        let has_picture = file(&self.shown).is_some();
        body = dialog::label(body, "Position:", [303, 270, 75, 13], has_picture);
        body = dialog::label(body, "Color:", [303, 317, 75, 13], true);
        let [.., cw, ch] = COLOR;
        controls.extend([
            Control::area("list", LIST, self.list(theme)),
            Control::push("browse", "Browse...", [304, 236]).enabled(false),
            Control::area(
                "position",
                POSITION,
                dialog::combo(
                    [POSITION[2], POSITION[3]],
                    self.shown.position.name(),
                    has_picture,
                ),
            )
            .enabled(has_picture),
            Control::area("color", COLOR, color_button([cw, ch], self.shown.color)),
            Control::push("customize", "Customize Desktop...", [21, 354])
                .wide(134)
                .enabled(false),
        ]);
        body
    }

    /// The list of the backgrounds: an icon and a name in each row, the
    /// chosen name in XP's blue, and the scroll bar.
    fn list(&self, theme: &Theme) -> Picture {
        let [.., w, h] = LIST;
        let mut picture =
            Picture::new(w, h).svg(format!(r##"<rect width="{w}" height="{h}" fill="#fff"/>"##));
        let names = self.names();
        let chosen = self.chosen();
        for (i, name) in names
            .iter()
            .enumerate()
            .skip(self.top)
            .take(Self::visible() + 1)
        {
            let y = 1 + i32::try_from(i - self.top).unwrap_or(0) * ROW;
            if i == 0 {
                picture = picture.svg(format!(
                    r##"<g transform="translate(5 {y})"><circle cx="8" cy="8" r="6" fill="none" stroke="#F52F15" stroke-width="2.2"/><path d="M3.8 3.8L12.2 12.2" stroke="#F52F15" stroke-width="2.2"/></g>"##
                ));
            } else if let Some(icon) = &self.art.picture {
                picture = picture.file(icon, [5, y, 16, 16]);
            }
            let tw = theme.text_pixels(name, Font::Ui);
            let color = if i == chosen {
                picture = picture.svg(format!(
                    r#"<rect x="24" y="{y}" width="{}" height="{}" fill="{BLUE}"/>"#,
                    tw + 4,
                    ROW - 1
                ));
                WHITE
            } else {
                BLACK
            };
            picture = picture.text(Text::new(
                name,
                Font::Ui,
                color,
                [26, y, w - SCROLL - 30, ROW - 1],
            ));
        }
        let rows = i32::try_from(names.len()).unwrap_or(0);
        let top = i32::try_from(self.top).unwrap_or(0);
        let track = h - 2 - 2 * SCROLL;
        let thumb = thumb(track, h - 2, rows * ROW, top * ROW);
        for (rect, part) in scroll_bar([SCROLL, h - 2], thumb) {
            picture = picture.layers_of(part, [w - 1 - SCROLL + rect[0], 1 + rect[1]]);
        }
        picture.svg(format!(
            r##"<rect x="0.5" y="0.5" width="{}" height="{}" fill="none" stroke="#7F9DB9"/>"##,
            w - 1,
            h - 1
        ))
    }

    #[allow(clippy::many_single_char_names, reason = "coordinates and colors")]
    fn appearance_tab(
        &self,
        theme: &mut Theme,
        body: Picture,
        controls: &mut Vec<Control>,
    ) -> Picture {
        let [x, y, w, h] = APPEARANCE;
        let [iw, ih] = [w - 4, h - 4];
        let [r, g, b] = self.shown.color;
        let mut sample = Picture::new(iw, ih).svg(format!(
            r#"<rect width="{iw}" height="{ih}" fill="rgb({r},{g},{b})"/>"#
        ));
        sample = sample
            .layers_of(window_sample("Inactive Window", [314, 137], false), [8, 8])
            .layers_of(window_sample("Active Window", [320, 135], true), [18, 30]);
        let frame = Frame::Dialog;
        let ([left, top], [cw, ch]) = (frame.client(), frame.inner([150, 100]));
        let buttons: &[Button] = &[Button::Close];
        let message = decoration::sample("Message Box", frame, [150, 100], (true, buttons))
            .svg(format!(
                r#"<rect x="{left}" y="{top}" width="{cw}" height="{ch}" fill="{}"/>"#,
                dialog::FACE
            ))
            .layers_of(
                Picture::new(78, 28)
                    .svg(dialog::default_face(78, 28))
                    .text(Text::new("OK", Font::Ui, BLACK, [0, 0, 78, 28]).centered()),
                [36, 49],
            );
        sample = sample.layers_of(message, [98, 58]);
        let file = PathBuf::from(theme.render(&sample));
        let mut body = body
            .svg(dialog::sunken(APPEARANCE))
            .file(&file, [x + 2, y + 2, iw, ih]);
        for (label, value, y, top) in [
            ("Windows and buttons:", "Luna style", 243, 258),
            ("Color scheme:", "Default (blue)", 288, 304),
        ] {
            body = dialog::label(body, label, [21, y, 200, 13], true);
            controls.push(
                Control::area(
                    label,
                    [21, top, 197, 21],
                    dialog::combo([197, 21], value, false),
                )
                .enabled(false),
            );
        }
        body = dialog::label(body, "Font size:", [21, 336, 200, 13], true);
        let [.., w, h] = FONT_SIZE;
        let size = (TEXT_SIZES.iter().zip(FONT_SIZES)).find(|(size, _)| **size == self.text[1]);
        let size = size.map_or(FONT_SIZES[0], |(_, name)| name);
        controls.extend([
            Control::area("font-size", FONT_SIZE, dialog::combo([w, h], size, true)),
            Control::push("effects", "Effects...", [295, 322]).wide(83),
            Control::push("advanced", "Advanced", [295, 351])
                .wide(83)
                .enabled(false),
        ]);
        body
    }

    /// The desktop with a taskbar, as XP's small picture of it.
    fn settings_tab(
        &self,
        theme: &mut Theme,
        body: Picture,
        controls: &mut Vec<Control>,
    ) -> Picture {
        let [.., sw, sh] = SCREEN;
        let screen = self.screen_picture(theme).svg(format!(
            r##"<rect y="{}" width="{sw}" height="6" fill="#245EDB"/><rect y="{}" width="20" height="6" rx="1.5" fill="#3C9A3C"/>"##,
            sh - 6,
            sh - 6
        ));
        let mut body = monitor(theme, body, &screen);
        body = dialog::label(body, "Display:", [21, 230, 356, 13], true);
        body = dialog::label(
            body,
            &format!("{} on chora", self.screen.output),
            [21, 246, 356, 13],
            true,
        );
        body = dialog::group_box(theme, body, [21, 274, 173, 70], "Screen resolution");
        body = dialog::group_box(theme, body, [204, 274, 174, 70], "Color quality");
        body = dialog::label(body, "Less", [31, 294, 30, 13], true);
        body = dialog::label(body, "More", [157, 294, 30, 13], true);
        let [w, h] = self.logical(self.scale);
        body = body.text(
            Text::new(
                &format!("{w} by {h} pixels"),
                Font::Ui,
                BLACK,
                [21, 320, 173, 13],
            )
            .centered(),
        );
        body = body.svg(spectrum([213, 318, 155, 14]));
        controls.extend([
            Control::slider("slider", SLIDER, TICKS, part_of(tick_of(self.scale))),
            Control::area(
                "depth",
                [213, 291, 155, 21],
                dialog::combo([155, 21], "Highest (32 bit)", false),
            )
            .enabled(false),
            Control::push("troubleshoot", "Troubleshoot...", [200, 353])
                .wide(87)
                .enabled(false),
            Control::push("advanced", "Advanced", [295, 353])
                .wide(82)
                .enabled(false),
        ]);
        body
    }

    /// A click on a control.
    pub fn click(&mut self, hit: &Hit) -> Click<Ask> {
        let (name, point) = match hit {
            Hit::Close => return Click::Close,
            Hit::Key(name, key) => return self.key(name, *key),
            Hit::Control(name, point) => (name, point),
        };
        if let Some(tab) = name.strip_prefix("tab-").and_then(|t| t.parse().ok()) {
            self.tab = tab;
            return Click::Redraw;
        }
        match name.as_str() {
            "list" => self.click_list(*point),
            "slider" => {
                let tick = nearest_tick(point[0]);
                self.scale = SCALES[SCALES.len() - 1 - tick];
            }
            "effects" => return Click::Own(Ask::Effects),
            "ok" | "apply" => {
                let close = name == "ok";
                let [old, new] = self.text;
                if !close {
                    self.applied = self.shown.clone();
                    self.screen.scale = self.scale;
                    self.text[0] = new;
                }
                return Click::Own(Ask::Apply {
                    output: self.screen.output.clone(),
                    style: self.shown.clone(),
                    scale: self.scale,
                    text: (old != new).then_some(new),
                    close,
                });
            }
            "cancel" => return Click::Close,
            _ => return self.drop_down(name).unwrap_or(Click::Redraw),
        }
        Click::Redraw
    }

    /// The drop-down list of a control, if it has one.
    fn drop_down(&self, name: &str) -> Option<Click<Ask>> {
        let (below, entries) = match name {
            "position" => (
                POSITION,
                Position::ALL
                    .iter()
                    .enumerate()
                    .map(|(i, p)| {
                        Entry::item(p.name(), Act::Position(i)).checked(*p == self.shown.position)
                    })
                    .collect(),
            ),
            "color" => (
                COLOR,
                COLORS
                    .iter()
                    .map(|(name, c)| {
                        Entry::item(name, Act::Color(*c))
                            .swatch(*c)
                            .checked(*c == self.shown.color)
                    })
                    .collect(),
            ),
            "font-size" => (
                FONT_SIZE,
                (TEXT_SIZES.iter().zip(FONT_SIZES))
                    .enumerate()
                    .map(|(i, (size, name))| {
                        Entry::item(name, Act::FontSize(i)).checked(*size == self.text[1])
                    })
                    .collect(),
            ),
            _ => return None,
        };
        Some(Click::List(below, entries))
    }

    /// A key on the list, on the slider or on one of the drop-down lists.
    fn key(&mut self, name: &str, key: Stroke) -> Click<Ask> {
        match name {
            "position" | "color" | "font-size" => {
                return self.click(&Hit::Control(name.into(), [0, 0]));
            }
            "list" => self.step_list(key.step()),
            "slider" => {
                let last = i64::try_from(SCALES.len() - 1).unwrap_or(0);
                let tick = i64::try_from(tick_of(self.scale)).unwrap_or(0) + key.step();
                let tick = usize::try_from(tick.clamp(0, last)).unwrap_or(0);
                self.scale = SCALES[SCALES.len() - 1 - tick];
            }
            _ => {}
        }
        Click::Redraw
    }

    /// Chooses the background some rows below the one that shows, and scrolls it into view.
    fn step_list(&mut self, step: i64) {
        let row = match &self.shown.picture {
            Source::File(file) => (self.walls.iter().position(|w| w == file)).map_or(0, |i| i + 1),
            _ => 0,
        };
        let last = i64::try_from(self.walls.len()).unwrap_or(0);
        let row = i64::try_from(row).unwrap_or(0) + step;
        let row = usize::try_from(row.clamp(0, last)).unwrap_or(0);
        self.shown.picture = (row.checked_sub(1))
            .and_then(|i| self.walls.get(i))
            .map_or(Source::None, |w| Source::File(w.clone()));
        self.top = self
            .top
            .clamp((row + 1).saturating_sub(Self::visible()), row);
    }

    /// A click in the list: a row chooses its background, the scroll bar
    /// scrolls by a row or by a page.
    fn click_list(&mut self, [x, y]: [i32; 2]) {
        let [.., w, h] = LIST;
        let page = Self::visible();
        if x >= w - 1 - SCROLL {
            let rows = i32::try_from(self.walls.len() + 1).unwrap_or(0);
            let top = i32::try_from(self.top).unwrap_or(0);
            let grip = thumb(h - 2 - 2 * SCROLL, h - 2, rows * ROW, top * ROW);
            let lines = bar_click(
                y - 1,
                h - 2 - 2 * SCROLL,
                grip,
                i64::try_from(page).unwrap_or(1),
            );
            self.top = usize::try_from(i64::try_from(self.top).unwrap_or(0) + lines)
                .unwrap_or(0)
                .min(self.max_top());
            return;
        }
        let row = self.top + usize::try_from((y - 1).max(0) / ROW).unwrap_or(0);
        if row == 0 {
            self.shown.picture = Source::None;
        } else if let Some(wall) = self.walls.get(row - 1) {
            self.shown.picture = Source::File(wall.clone());
        }
    }

    /// A row of the list of Position.
    pub fn set_position(&mut self, index: usize) {
        if let Some(p) = Position::ALL.get(index) {
            self.shown.position = *p;
        }
    }

    /// A row of the list of the font size.
    pub fn set_font_size(&mut self, index: usize) {
        self.text[1] = TEXT_SIZES.get(index).copied().unwrap_or(self.text[1]);
    }

    /// A color of the palette.
    pub fn set_color(&mut self, color: [u8; 3]) {
        self.shown.color = color;
    }
}

/// The ticks of the slider, from Less to More: the scales from the
/// largest to the smallest.
fn tick_of(scale: u32) -> usize {
    SCALES
        .iter()
        .position(|s| *s == scale)
        .map_or(SCALES.len() - 1, |i| SCALES.len() - 1 - i)
}

/// The part of the way of the slider, 0 to 1, at a tick.
fn part_of(tick: usize) -> f64 {
    f64::from(u32::try_from(tick).unwrap_or(0)) / f64::from(TICKS - 1)
}

/// The tick nearest to a point of the slider.
fn nearest_tick(x: i32) -> usize {
    let away = |tick: &usize| (part_of(*tick) - dialog::along(x, SLIDER[2])).abs();
    (0..SCALES.len())
        .min_by(|a, b| away(a).total_cmp(&away(b)))
        .unwrap_or(0)
}

/// The colors of the color depth, three rainbows side by side.
fn spectrum([x, y, w, h]: Rect) -> String {
    let stops = [
        "#FF00BF", "#FF0000", "#FFAC00", "#00FF00", "#00FF93", "#0000FF", "#8000FF",
    ];
    let mut svg = r#"<defs><linearGradient id="spec" x1="0" y1="0" x2="1" y2="0">"#.to_string();
    for (i, s) in stops.iter().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "a stop index, exact in f64")]
        let offset = i as f64 / (stops.len() - 1) as f64;
        let _ = write!(svg, r#"<stop offset="{offset:.3}" stop-color="{s}"/>"#);
    }
    svg += "</linearGradient></defs>";
    let third = w / 3;
    for i in 0..3 {
        let _ = write!(
            svg,
            r#"<rect x="{}" y="{y}" width="{third}" height="{h}" fill="url(#spec)"/>"#,
            x + i * third
        );
    }
    svg + &format!(
        r##"<rect x="{}" y="{}" width="{}" height="{}" fill="none" stroke="#ACA899"/>"##,
        f64::from(x) - 0.5,
        f64::from(y) - 0.5,
        w + 1,
        h + 1
    )
}

/// The color button: the push button with the color in a black frame, a
/// line and the arrow of its palette.
#[allow(clippy::many_single_char_names, reason = "sizes and colors")]
fn color_button([w, h]: [i32; 2], [r, g, b]: [u8; 3]) -> Picture {
    Picture::new(w, h).svg(dialog::push_face(w, h, true) + &format!(
        r##"<rect x="6.5" y="5.5" width="52" height="{}" fill="rgb({r},{g},{b})" stroke="#000"/><rect x="62" y="4" width="1" height="{}" fill="#ACA899"/><rect x="63" y="4" width="1" height="{}" fill="#fff"/><path d="M65 9h5l-2.5 3z" fill="#000"/>"##,
        h - 11,
        h - 8,
        h - 8
    ))
}

/// XP's monitor around a picture of its screen, on a body.
fn monitor(theme: &mut Theme, body: Picture, screen: &Picture) -> Picture {
    let [mx, my, ..] = MONITOR;
    let [sx, sy, sw, sh] = SCREEN;
    let (l, t) = (f64::from(mx) + 0.5, f64::from(my) + 0.5);
    let svg = format!(
        r##"<defs><linearGradient id="bezel" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#FFFFFF"/><stop offset="0.6" stop-color="#F1F0EA"/><stop offset="1" stop-color="#D9D9D2"/></linearGradient><linearGradient id="foot" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#D8D9DB"/><stop offset="0.5" stop-color="#9EA1A8"/><stop offset="1" stop-color="#5E6370"/></linearGradient></defs><path d="M{n1} {t2}h{neck}v6h-{neck}z" fill="#6E717A"/><ellipse cx="{c}" cy="{fy}" rx="52" ry="6" fill="url(#foot)" stroke="#3F4552"/><rect x="{l}" y="{t}" width="176" height="145" rx="6" fill="url(#bezel)" stroke="#9CA2B2"/><path d="M{l2} {b2}V{t3}Q{l2} {t1} {l4} {t1}H{r4}" fill="none" stroke="#fff"/><rect x="{dx}" y="{dy}" width="85" height="12" rx="1" fill="#F2F1EB" stroke="#C5C8CD"/><rect x="{led}" y="{ly}" width="2" height="2" fill="#12CB15"/><circle cx="{bx}" cy="{by}" r="3.5" fill="#E7E7E3" stroke="#64656A"/><rect x="{fx}" y="{fy2}" width="{fw}" height="{fh}" fill="none" stroke="#64656A"/>"##,
        n1 = mx + 58,
        t2 = my + 145,
        neck = 60,
        c = f64::from(mx) + 88.5,
        fy = my + 153,
        l2 = l + 1.0,
        b2 = t + 140.0,
        t3 = t + 6.0,
        t1 = t + 1.0,
        l4 = l + 6.0,
        r4 = l + 170.0,
        dx = f64::from(mx + 45) + 0.5,
        dy = f64::from(my + 130) + 0.5,
        led = mx + 137,
        ly = my + 136,
        bx = f64::from(mx) + 148.5,
        by = f64::from(my) + 135.5,
        fx = f64::from(sx) - 0.5,
        fy2 = f64::from(sy) - 0.5,
        fw = sw + 1,
        fh = sh + 1,
    );
    let file = PathBuf::from(theme.render(screen));
    body.svg(svg).file(&file, SCREEN)
}

/// A window of the theme as XP's samples show it: the frame with its
/// title and buttons, the white client with Window Text and a scroll bar.
fn window_sample(title: &str, [w, h]: [i32; 2], active: bool) -> Picture {
    let frame = Frame::Window;
    let ([left, top], [cw, ch]) = (frame.client(), frame.inner([w, h]));
    let mut picture = decoration::sample(title, frame, [w, h], (active, &Button::ALL)).svg(
        format!(r##"<rect x="{left}" y="{top}" width="{cw}" height="{ch}" fill="#fff"/>"##),
    );
    if active {
        picture = picture.text(Text::new(
            "Window Text",
            Font::Ui,
            BLACK,
            [left + 2, top + 1, cw - SCROLL - 4, 13],
        ));
        for (rect, part) in scroll_bar([SCROLL, ch], (0, (ch - 2 * SCROLL) / 4)) {
            picture = picture.layers_of(part, [left + cw - SCROLL + rect[0], top + rect[1]]);
        }
    }
    picture
}

/// Screen Saver: the monitor without a picture, and the screen saver
/// and the power settings, gray: chora-xp has neither.
fn screen_saver_tab(theme: &mut Theme, body: Picture, controls: &mut Vec<Control>) -> Picture {
    let [.., sw, sh] = SCREEN;
    let black = Picture::new(sw, sh).svg(format!(
        r##"<rect width="{sw}" height="{sh}" fill="#000"/>"##
    ));
    let mut body = monitor(theme, body, &black);
    body = dialog::group_box(theme, body, [21, 213, 357, 78], "Screen saver");
    body = dialog::group_box(theme, body, [21, 294, 357, 85], "Monitor power");
    body = dialog::label(body, "Wait:", [30, 263, 26, 13], false);
    body = dialog::label(body, "minutes", [115, 263, 45, 13], false);
    body = dialog::label(
        body,
        "To adjust monitor power settings and save energy,",
        [117, 311, 255, 13],
        true,
    );
    body = dialog::label(body, "click Power.", [117, 324, 255, 13], true);
    let spin = Picture::new(50, 21)
        .svg(dialog::field([0, 0, 50, 21]))
        .svg(dialog::arrow_button([33, 1, 16, 19], true))
        .svg(r##"<rect x="33" y="1" width="16" height="19" fill="#fff" fill-opacity="0.55"/>"##)
        .text(dialog::field_text("10", dialog::GRAY, [0, 0, 50, 21], 18));
    controls.extend([
        Control::area(
            "saver",
            [30, 231, 170, 21],
            dialog::combo([170, 21], "(None)", false),
        )
        .enabled(false),
        Control::push("saver-settings", "Settings", [208, 230]).enabled(false),
        Control::push("preview", "Preview", [289, 230]).enabled(false),
        Control::area("wait", [58, 259, 50, 21], spin).enabled(false),
        Control::check(
            "password",
            "On resume, password protect",
            [165, 261, 205, 17],
            false,
        )
        .enabled(false),
        Control::push("power", "Power...", [292, 348]).enabled(false),
    ]);
    body
}

/// What the check boxes of Effects say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choices {
    /// The effects of chora-xp.
    pub toggles: Toggles,
    /// Windows move, in every look.
    pub motion: bool,
    /// Dark mode of every look: the helper, the notices and the apps. Luna
    /// stays, XP had no dark theme.
    pub dark: bool,
}

/// XP's Effects of Appearance, with the effects of chora-xp: wobbly
/// windows and the magic lamp, gray while no window of any look moves, and
/// dark mode.
pub struct EffectsDialog {
    /// The window.
    pub dialog: Dialog,
    choices: Choices,
}

const EFFECTS_SIZE: [i32; 2] = [345, 192];

impl EffectsDialog {
    /// The dialog for the choices that hold, above a work area.
    pub fn new(choices: Choices, area: Rect) -> Self {
        Self {
            dialog: Dialog::new("effects", "Effects", EFFECTS_SIZE, area),
            choices,
        }
    }

    /// The check boxes and OK and Cancel.
    pub fn page(&self) -> Page {
        let Choices {
            toggles,
            motion,
            dark,
        } = self.choices;
        let check = |name: &str, words: &str, [left, i]: [i32; 2], on: bool| {
            Control::check(name, words, [left, 14 + i * 24, 333 - left, 17], on)
        };
        let wobble = "Let windows wobble while they move";
        let lamp = "Minimize windows through the magic lamp";
        let night = "Use dark mode for the helper and the apps";
        let mut controls = vec![
            check("motion", "Animate windows", [13, 0], motion),
            check("wobbly", wobble, [32, 1], toggles.wobbly).enabled(motion),
            check("lamp", lamp, [32, 2], toggles.lamp).enabled(motion),
            check("dark", night, [13, 3], dark),
        ];
        let [w, h] = EFFECTS_SIZE;
        controls.extend(dialog::footer([w - 11, h - 34], None));
        Page {
            body: Some(dialog::face(EFFECTS_SIZE)),
            controls,
        }
    }

    /// A click: a check box flips; OK takes the effects, Cancel and the
    /// close button close without them.
    pub fn click(&mut self, hit: &Hit) -> Click<Choices> {
        let Hit::Control(name, _) = hit else {
            return if *hit == Hit::Close {
                Click::Close
            } else {
                Click::Redraw
            };
        };
        let c = &mut self.choices;
        match name.as_str() {
            "motion" => c.motion = !c.motion,
            "wobbly" => c.toggles.wobbly = !c.toggles.wobbly,
            "lamp" => c.toggles.lamp = !c.toggles.lamp,
            "dark" => c.dark = !c.dark,
            "ok" => return Click::Own(*c),
            "cancel" => return Click::Close,
            _ => {}
        }
        Click::Redraw
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialog::tests::{preview, theme};

    fn panel(tab: usize) -> DisplayDialog {
        let walls = (0..9)
            .map(|i| PathBuf::from(format!("/w/wall{i}.png")))
            .collect();
        let screen = Screen {
            output: "WL-1".into(),
            physical: [1600, 1000],
            scale: 125,
        };
        let style = filling("/w/wall3.png".into());
        let art = Art {
            walls,
            ..Art::default()
        };
        DisplayDialog::new(style, screen, tab, [0, 0, 1280, 770], art)
    }

    fn click(p: &mut DisplayDialog, name: &str, at: [i32; 2]) -> Click<Ask> {
        p.click(&Hit::Control(name.into(), at))
    }

    /// A picture filling the screen, on XP's blue.
    fn filling(file: PathBuf) -> Wallpaper {
        Wallpaper {
            picture: Source::File(file),
            position: Position::default(),
            color: wallpaper::DESKTOP_BLUE,
        }
    }

    /// Content of twice the view: the thumb is half the track.
    /// Nothing to scroll: the thumb fills the track.
    #[test]
    fn the_thumb_follows_the_offset() {
        assert_eq!(thumb(400, 200, 400, 0), (0, 200));
        assert_eq!(thumb(400, 200, 400, 200), (200, 200));
        assert_eq!(thumb(400, 200, 400, 100), (100, 200));
        assert_eq!(thumb(400, 500, 400, 0), (0, 400));
    }

    /// (None) is the first row.
    /// The second row is the first wallpaper.
    #[test]
    fn the_list_chooses_the_background_and_apply_takes_it() {
        let mut p = panel(1);
        assert_eq!(p.chosen(), 4);
        assert_eq!(click(&mut p, "list", [40, 3]), Click::Redraw);
        assert_eq!(file(&p.shown), None);
        click(&mut p, "list", [40, 1 + ROW + 3]);
        assert_eq!(file(&p.shown), Some(&"/w/wall0.png".into()));
        p.set_position(0);
        p.set_color([0, 0, 0]);
        let Click::Own(Ask::Apply {
            output,
            style,
            scale,
            text: None,
            close,
        }) = click(&mut p, "apply", [1, 1])
        else {
            panic!("apply");
        };
        assert_eq!(output, "WL-1");
        assert_eq!(style.position, Position::Center);
        assert_eq!((style.color, scale, close), ([0, 0, 0], 125, false));
        assert_eq!(click(&mut p, "cancel", [1, 1]), Click::Close);
    }

    /// Ten rows, six show.
    /// A click on the track below the thumb goes a page down, to the
    /// end at most.
    #[test]
    fn the_scroll_bar_scrolls_the_list() {
        let mut p = panel(1);
        assert_eq!((p.top, p.max_top()), (0, 4));
        let bar = LIST[2] - 1 - SCROLL + 3;
        click(&mut p, "list", [bar, LIST[3] - 5]);
        assert_eq!(p.top, 1);
        click(&mut p, "list", [bar, 3]);
        assert_eq!(p.top, 0);
        click(&mut p, "list", [bar, LIST[3] - SCROLL - 4]);
        assert_eq!(p.top, 4);
    }

    #[test]
    fn the_slider_chooses_the_scale_as_the_resolution() {
        let mut p = panel(4);
        assert_eq!(tick_of(125), 2);
        assert_eq!(p.logical(125), [1280, 800]);
        click(&mut p, "slider", [10, 10]);
        assert_eq!(p.scale, 200);
        assert_eq!(p.logical(p.scale), [800, 500]);
        click(&mut p, "slider", [SLIDER[2], 10]);
        assert_eq!(p.scale, 100);
        let Click::Own(Ask::Apply { scale, close, .. }) = click(&mut p, "ok", [1, 1]) else {
            panic!("ok");
        };
        assert_eq!((scale, close), (100, true));
    }

    /// Effects with everything on but dark mode.
    fn effects() -> EffectsDialog {
        let choices = Choices {
            toggles: crate::config::defaults().effects,
            motion: true,
            dark: false,
        };
        EffectsDialog::new(choices, [0, 0, 800, 600])
    }

    #[test]
    fn the_effects_change_on_ok() {
        let mut e = effects();
        let hit = |n: &str| Hit::Control(n.into(), [1, 1]);
        assert_eq!(e.click(&hit("lamp")), Click::Redraw);
        assert_eq!(e.click(&hit("dark")), Click::Redraw);
        let Click::Own(to) = e.click(&hit("ok")) else {
            panic!("ok");
        };
        assert!(!to.toggles.lamp && to.toggles.wobbly && to.motion && to.dark);
        assert_eq!(e.click(&Hit::Close), Click::Close);
    }

    /// The effects of xp are gray while no window moves, and keep their
    /// marks for the day when windows move again.
    #[test]
    fn without_motion_the_effects_of_xp_are_gray() {
        let mut e = effects();
        let gray = |e: &EffectsDialog| {
            let page = e.page();
            ["motion", "wobbly", "lamp", "dark"]
                .map(|name| page.controls.iter().any(|c| c.name == name && !c.enabled))
        };
        assert_eq!(gray(&e), [false; 4]);
        let _ = e.click(&Hit::Control("motion".into(), [1, 1]));
        assert_eq!(gray(&e), [false, true, true, false]);
        assert!(e.choices.toggles.wobbly && e.choices.toggles.lamp);
    }

    /// The font size was gray: it is the text size of every look.
    #[test]
    fn the_font_size_is_the_text_size() {
        let screen = Screen {
            output: "WL-1".into(),
            physical: [800, 600],
            scale: 100,
        };
        let style = filling(PathBuf::from("/w/a.png"));
        let mut p = DisplayDialog::new(style, screen, 3, [0, 0, 1280, 770], Art::default());
        p.set_text(125);
        let Click::List(FONT_SIZE, rows) = click(&mut p, "font-size", [1, 1]) else {
            panic!("no list");
        };
        assert_eq!(rows.len(), 3);
        let text = |p: &mut DisplayDialog| match click(p, "apply", [1, 1]) {
            Click::Own(Ask::Apply { text, .. }) => text,
            other => panic!("{other:?}"),
        };
        assert_eq!(text(&mut p), None, "nothing chosen");
        p.set_font_size(2);
        assert_eq!(text(&mut p), Some(150));
        assert_eq!(text(&mut p), None, "taken");
    }

    #[test]
    fn the_tabs_look_like_xp() {
        let (mut theme, cache) = theme("display");
        let bliss = chora_kit::xdg::data_file("wallpapers/WindowsXP/bliss.jpg")
            .unwrap_or_else(|| theme.path("wallpaper/bloff.png"));
        let mut walls = vec![bliss.clone()];
        walls.extend((0..8).map(|i| PathBuf::from(format!("/w/wall-{i}.png"))));
        let screen = Screen {
            output: "WL-1".into(),
            physical: [800, 600],
            scale: 100,
        };
        let mut style = filling(bliss);
        style.position = Position::Stretch;
        let art = Art {
            walls,
            ..Art::default()
        };
        let mut p = DisplayDialog::new(style, screen, 0, [0, 0, 1280, 770], art);
        for (tab, name) in TABS.iter().enumerate() {
            p.tab = tab;
            let page = p.page(&mut theme);
            p.dialog.create(&mut theme, "root", page);
            preview(
                &mut theme,
                &p.dialog,
                &format!("display-{}", name.replace(' ', "")),
            );
        }
        let mut e = effects();
        let page = e.page();
        e.dialog.create(&mut theme, "root", page);
        preview(&mut theme, &e.dialog, "effects");
        let _ = std::fs::remove_dir_all(cache);
    }
}
