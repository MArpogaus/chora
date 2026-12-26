//! The look of the Control Panel window, measured on XP's: the bars at the
//! top, the blue pane with its boxes, and the views beside it.

use std::fmt::Write as _;

use super::{CATEGORIES, ControlPanel, ICON, SIZE, TITLE, View};
use crate::{
    dialog::{self, BLACK, BLUE, Control, Page, WHITE},
    text::{Font, Text, wrap_most},
    theme::{Picture, Rect, Theme},
};

/// The icons of the bars and of the pane.
pub const ICONS: [&str; 7] = [
    ICON,
    "go-previous",
    "go-next",
    "go-up",
    "go-jump",
    "system-search",
    "help-browser",
];

/// The top of the pane and of the views, below the bars.
const TOP: i32 = 86;
/// The width of the pane.
const PANE: i32 = 210;
/// The height of the title of a box of the pane.
const HEAD: i32 = 25;
/// The left edge and the width of the boxes.
const BOX: [i32; 2] = [13, 185];
/// The left edges of the two columns of the categories and their width.
const COLUMNS: [i32; 2] = [232, 449];
const COLUMN: i32 = 205;
/// The first row of the categories and the height of one.
const ROWS: [i32; 2] = [155, 62];
/// The first cell of the Classic View and the size of one.
const CELLS: [i32; 2] = [212, 90];
const CELL: i32 = 75;
/// How many icons stand side by side in the Classic View.
const ACROSS: usize = 6;
/// The menus with the place and the width of each; those without a row are
/// gray.
const MENUS: [(&str, i32, i32, bool); 6] = [
    ("File", 0, 34, true),
    ("Edit", 34, 34, false),
    ("View", 68, 38, true),
    ("Favorites", 106, 61, false),
    ("Tools", 167, 41, false),
    ("Help", 208, 37, true),
];
/// The gray of the bars for what the window cannot do, `GrayText` of XP.
const GRAY_TEXT: [u8; 4] = [172, 168, 153, 255];
/// The blue of a link, of a link under the pointer and of a heading.
const LINK: [u8; 4] = [33, 93, 198, 255];
const LINK_HOT: [u8; 4] = [66, 142, 255, 255];
const HEADING: &str = "#D6DFF7";
/// The colours of the titles of the two boxes of the pane.
const HEADS: [&str; 2] = [
    r##"<stop offset="0" stop-color="#0049AE"/><stop offset="0.3" stop-color="#0B4EBB"/><stop offset="1" stop-color="#295DCE"/>"##,
    r##"<stop offset="0.45" stop-color="#FFFFFF"/><stop offset="1" stop-color="#C6D3F7"/>"##,
];
/// The ground of the categories.
const GROUND: &str = "#6375D6";

/// The rectangle of a menu of the menu bar, by the name of its control.
pub fn menu_rect(name: &str) -> Rect {
    let title = name.strip_prefix("menu-").unwrap_or(name);
    let menu = MENUS.iter().find(|(t, ..)| *t == title);
    menu.map_or([0; 4], |(_, x, w, _)| [*x, 1, *w, 20])
}

/// The page of the window.
pub fn page(panel: &ControlPanel, theme: &Theme) -> Page {
    let mut canvas = Canvas {
        panel,
        theme,
        body: Picture::new(SIZE[0], SIZE[1]).svg(ground(panel.view)),
        controls: Vec::new(),
    };
    match panel.view {
        View::Categories => canvas.categories(),
        View::Category(i) => canvas.category(i),
        View::Classic => canvas.classic(),
    }
    canvas.pane();
    canvas.toolbar();
    canvas.address();
    canvas.menus();
    Page {
        body: Some(canvas.body),
        controls: canvas.controls,
    }
}

/// The grounds: the bars with their lines, the pane and the view, whose
/// categories have the tablet of the icon behind them.
fn ground(view: View) -> String {
    let [w, h] = SIZE;
    let (side, below) = (w - PANE, h - TOP);
    let mut svg = format!(
        r##"<defs><linearGradient id="bars" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#F3F5F7"/><stop offset="1" stop-color="#EFEBDB"/></linearGradient><linearGradient id="low" x1="0" y1="0" x2="0" y2="1"><stop offset="0.3" stop-color="#ECE9D8" stop-opacity="0"/><stop offset="1" stop-color="#ECE9D8"/></linearGradient><linearGradient id="pane" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#7BA2E7"/><stop offset="1" stop-color="#6375D6"/></linearGradient></defs><rect width="{w}" height="{TOP}" fill="url(#bars)"/><rect width="{w}" height="{TOP}" fill="url(#low)"/><path d="M0 22.5h{w}M0 62.5h{w}M636.5 0v22" stroke="#D8D2BD" fill="none"/><path d="M0 23.5h{w}M0 63.5h{w}" stroke="#FFFFFF" fill="none"/><rect x="637" width="39" height="22" fill="#FFFFFF"/><path d="M164.5 26v34M316.5 26v34" stroke="#CAC6AF"/><rect y="{TOP}" width="{PANE}" height="{below}" fill="url(#pane)"/>"##
    );
    if view == View::Classic {
        let _ = write!(
            svg,
            r##"<rect x="{PANE}" y="{TOP}" width="{side}" height="{below}" fill="#FFFFFF"/>"##
        );
    } else {
        let _ = write!(
            svg,
            r##"<rect x="{PANE}" y="{TOP}" width="{side}" height="{below}" fill="{GROUND}"/><g fill="none" stroke="#5C6DCB" stroke-linejoin="round" stroke-linecap="round"><path d="M398 212l160-30v258l-150 24z" fill="#6071D1" stroke-width="7"/><path d="M444 322l34 52q14-70 50-124" stroke-width="13"/><path d="M516 356l156-62" stroke-width="30"/></g>"##
        );
    }
    let _ = write!(
        svg,
        r##"<path d="M.5 {TOP}V{}M0 {}h{w}" stroke="#FFFFFF" fill="none"/>"##,
        h - 1,
        f64::from(h) - 0.5
    );
    svg
}

/// The page while it is drawn.
struct Canvas<'a> {
    panel: &'a ControlPanel,
    theme: &'a Theme,
    body: Picture,
    controls: Vec<Control>,
}

/// A text of a control, whose words get a line below them when the pointer
/// is on it.
struct Words<'a> {
    text: &'a str,
    font: Font,
    colors: [[u8; 4]; 2],
}

impl Canvas<'_> {
    /// An icon of a size at a place of a picture.
    fn icon(&self, picture: Picture, name: &str, size: i32, [x, y]: [i32; 2]) -> Picture {
        match self.panel.art.get(&(name.into(), size)) {
            Some(file) => picture.file(file, [x, y, size, size]),
            None => picture,
        }
    }

    /// Adds a picture to the body.
    fn draw(&mut self, change: impl FnOnce(&Self, Picture) -> Picture) {
        let body = std::mem::replace(&mut self.body, Picture::new(0, 0));
        self.body = change(self, body);
    }

    fn text(&mut self, line: &str, font: Font, color: [u8; 4], rect: Rect) {
        self.draw(|_, body| said(body, Text::new(line, font, color, rect)));
    }

    /// Lines of words in a rectangle, 13 pixels each and around its middle,
    /// underlined under the pointer.
    fn words(&self, picture: Picture, words: &Words, place: Rect, hot: bool) -> Picture {
        let ([x, y, w, h], color) = (place, words.colors[usize::from(hot)]);
        let lines = wrap_most(words.text, f64::from(w), 2, |line| {
            self.theme.text_width(line, words.font)
        });
        let top = y + (h - 13 * i32::try_from(lines.len()).unwrap_or(1)) / 2;
        let mut picture = picture;
        for (line, at) in lines.iter().zip((top..).step_by(13)) {
            picture = picture.text(Text::new(line, words.font, color, [x, at, w, 13]));
            if hot {
                let ink = &color[..3];
                let long = self.theme.text_pixels(line, words.font);
                picture = picture.svg(format!(
                    r#"<rect x="{x}" y="{}" width="{long}" height="1" fill="rgb({}, {}, {})"/>"#,
                    at + 12,
                    ink[0],
                    ink[1],
                    ink[2]
                ));
            }
        }
        picture
    }

    /// A link: an icon, and words beside it that the pointer underlines.
    fn link(&mut self, name: &str, rect: Rect, (icon, size): (&str, i32), words: &Words) {
        let [_, _, w, h] = rect;
        let left = size + if size > 16 { 5 } else { 6 };
        let looks = [false, true].map(|hot| {
            let picture = self.icon(Picture::new(w, h), icon, size, [0, (h - size) / 2]);
            self.words(picture, words, [left, 1, w - left, h], hot)
        });
        self.controls.push(Control::link(name, rect, looks));
    }

    fn heading(&mut self, words: &str, y: i32, size: i32) {
        self.draw(|_, body| {
            body.svg(format!(
                r#"<text x="235" y="{y}" font-family="Franklin Gothic Medium, Libre Franklin" font-size="{size}" font-weight="bold" fill="{HEADING}">{words}</text>"#
            ))
        });
    }

    /// Pick a category: two columns of large icons.
    fn categories(&mut self) {
        self.heading("Pick a category", 133, 26);
        for (i, category) in CATEGORIES.iter().enumerate() {
            let row = i32::try_from(i / 2).unwrap_or(0);
            let rect = [COLUMNS[i % 2], ROWS[0] + row * ROWS[1], COLUMN, 48];
            let words = white(category.title);
            self.link(&format!("category-{i}"), rect, (category.icon, 48), &words);
        }
    }

    /// The tasks of a category, and the icons of its dialogs.
    fn category(&mut self, i: usize) {
        let category = &CATEGORIES[i];
        self.draw(|canvas, body| {
            let body = canvas.icon(body, category.icon, 32, [235, TOP + 10]);
            body.text(Text::new(
                category.title,
                Font::UiBold,
                WHITE,
                [274, TOP + 10, 390, 32],
            ))
        });
        self.heading("Pick a task...", 158, 22);
        let mut y = 172;
        for (n, task) in category.tasks.iter().enumerate() {
            let words = white(task.words);
            self.link(
                &format!("task-{n}"),
                [240, y, 420, 20],
                ("go-next", 16),
                &words,
            );
            y += 24;
        }
        self.heading("or pick a Control Panel icon", y + 36, 22);
        for (n, setting) in category.settings.iter().enumerate() {
            let Some(item) = self.panel.items.iter().find(|i| i.setting == *setting) else {
                continue;
            };
            let words = white(&item.title);
            let rect = [COLUMNS[n % 2], y + 52, COLUMN, 32];
            self.link(&format!("item-{n}"), rect, (&item.icon, 32), &words);
        }
    }

    /// An icon for each dialog, with its name below.
    fn classic(&mut self) {
        for (i, item) in self.panel.items.iter().enumerate() {
            let place = |n: usize| i32::try_from(n).unwrap_or(0) * CELL;
            let rect = [
                CELLS[0] + place(i % ACROSS),
                CELLS[1] + place(i / ACROSS),
                CELL,
                CELL - 3,
            ];
            let chosen = self.panel.chosen.is_some_and(|(at, _)| at == i);
            let mut picture = self.icon(Picture::new(CELL, CELL - 3), &item.icon, 32, [21, 2]);
            let lines = wrap_most(&item.title, f64::from(CELL - 4), 3, |line| {
                self.theme.text_width(line, Font::Ui)
            });
            for (line, y) in lines.iter().zip((38..).step_by(13)).take(2) {
                let cut = y > 38 && lines.len() > 2;
                let line = if cut {
                    format!("{line}...")
                } else {
                    line.clone()
                };
                let wide = self.theme.text_pixels(&line, Font::Ui).min(CELL - 4) + 4;
                if chosen {
                    picture = picture.svg(format!(
                        r#"<rect x="{}" y="{y}" width="{wide}" height="13" fill="{BLUE}"/>"#,
                        (CELL - wide) / 2
                    ));
                }
                let color = if chosen { WHITE } else { BLACK };
                picture =
                    picture.text(Text::new(&line, Font::Ui, color, [0, y, CELL, 13]).centered());
            }
            let looks = [picture.clone(), picture];
            self.controls
                .push(Control::link(&format!("item-{i}"), rect, looks));
        }
    }

    /// The pane: Control Panel with the way to the other view, and See
    /// Also. The round button of a box folds it.
    fn pane(&mut self) {
        let other = if self.panel.view == View::Classic {
            "Switch to Category View"
        } else {
            "Switch to Classic View"
        };
        let first = self.group(105, 0, (TITLE, WHITE));
        if first {
            self.link("switch", [26, 138, 165, 18], (ICON, 16), &blue(other));
        }
        self.draw(|canvas, body| canvas.icon(body, ICON, 32, [13, 98]));
        let top = if first { 182 } else { 145 };
        if self.group(top, 1, ("See Also", LINK)) {
            let words = blue("Help and Support");
            self.link(
                "help",
                [26, top + 33, 165, 18],
                ("help-browser", 16),
                &words,
            );
        }
    }

    /// A box of the pane at a height; whether it is open.
    fn group(&mut self, y: i32, i: usize, (title, color): (&str, [u8; 4])) -> bool {
        let open = !self.panel.folded[i];
        let [x, w] = BOX;
        let mut svg = format!(
            r#"<defs><linearGradient id="head" x1="0" y1="0" x2="1" y2="0">{}</linearGradient></defs><path d="M{x} {}V{}l2-2H{}l2 2V{}z" fill="url(#head)"/>"#,
            HEADS[i],
            y + HEAD,
            y + 2,
            x + w - 2,
            y + HEAD
        );
        if open {
            let fill = if i == 0 { "#EFF3FF" } else { "#D6DFF7" };
            let _ = write!(
                svg,
                r##"<rect x="{}.5" y="{}" width="{}" height="36.5" fill="{fill}" stroke="#FFFFFF"/><rect x="{}" y="{}" width="{}" height="1" fill="{fill}"/>"##,
                x,
                y + HEAD,
                w - 1,
                x + 1,
                y + HEAD,
                w - 2
            );
        }
        self.draw(|_, body| body.svg(svg));
        let left = if i == 0 { 45 } else { 25 };
        self.text(title, Font::UiBold, color, [left, y + 2, 130, HEAD]);
        let looks = [false, true].map(|hot| Picture::new(19, 19).svg(chevron(i == 0, open, hot)));
        self.controls.push(Control::link(
            &format!("fold-{i}"),
            [x + w - 23, y + 2, 19, 19],
            looks,
        ));
        open
    }

    /// The toolbar: Back, Forward, Up, Search, Folders and Views.
    fn toolbar(&mut self) {
        let back = matches!(self.panel.view, View::Category(_));
        let forward = self.panel.ahead.is_some();
        self.tool("back", [6, 74], ("go-previous", "Back"), back);
        self.tool("forward", [84, 30], ("go-next", ""), forward);
        self.tool("up", [132, 30], ("go-up", ""), true);
        self.tool("search", [167, 72], ("system-search", "Search"), true);
        self.draw(|_, body| {
            body.svg(
                r##"<path d="M71 41h5l-2.5 3zM122 41h5l-2.5 3zM352 42h5l-2.5 3z" fill="#ACA899"/><path d="M245 34.500h7l2 2h8v4h4l-3 12h-18z" fill="#E4E2D8" stroke="#ACA899"/><path d="M245 52l3.5-11.500h17" fill="none" stroke="#ACA899"/><rect x="323.5" y="35.5" width="22" height="17" fill="#F4F3EE" stroke="#ACA899"/><path d="M324 38.500h21" stroke="#ACA899" stroke-width="3"/><path d="M327 43.500h4M333 43.500h4M339 43.500h4M327 48.500h4M333 48.500h4M339 48.500h4" stroke="#ACA899" stroke-width="3"/>"##,
            )
            .text(Text::new("Folders", Font::Ui, GRAY_TEXT, [270, 35, 44, 17]))
        });
    }

    /// A button of the toolbar with an icon of 24 pixels; a gray one is
    /// drawn into the body and takes no click.
    fn tool(&mut self, name: &str, [x, w]: [i32; 2], (icon, label): (&str, &str), on: bool) {
        let rect = [x, 27, w, 32];
        if !on {
            self.draw(|_, body| {
                body.svg(format!(
                    r##"<circle cx="{0}" cy="43" r="11" fill="#C3C2BA" stroke="#AEADA4"/><path transform="translate({0} 43) scale({1} 1)" d="M6 0H-5M0-5.500L-5.5 0 0 5.5" fill="none" stroke="#FFFFFF" stroke-width="2.6"/>"##,
                    x + 15,
                    if name == "back" { 1 } else { -1 }
                ))
            });
            self.text(label, Font::Ui, GRAY_TEXT, [x + 30, 35, w - 30, 17]);
            return;
        }
        let looks = [false, true].map(|hot| {
            let mut picture = Picture::new(w, 32);
            if hot {
                picture = picture.svg(format!(
                    r##"<rect x=".5" y=".5" width="{}" height="31" rx="3" fill="#FFFFFF" fill-opacity="0.6" stroke="#CECDC2"/>"##,
                    w - 1
                ));
            }
            let words = Text::new(label, Font::Ui, BLACK, [31, 8, w - 31, 17]);
            said(self.icon(picture, icon, 24, [3, 4]), words)
        });
        self.controls.push(Control::link(name, rect, looks));
    }

    /// The address bar: where the window is, and Go, which stays there.
    fn address(&mut self) {
        let place = match self.panel.view {
            View::Category(i) => CATEGORIES[i].title,
            _ => TITLE,
        };
        self.draw(|canvas, body| {
            let field = [49, 64, 570, 22];
            let body = body
                .svg(dialog::field(field))
                .svg(dialog::arrow_button([602, 66, 16, 18], false));
            canvas.icon(body, ICON, 16, [52, 67])
        });
        self.text("Address", Font::Ui, [127, 124, 115, 255], [5, 67, 44, 17]);
        self.text(place, Font::Ui, BLACK, [72, 67, 520, 17]);
        self.draw(|canvas, body| {
            let veil = r##"<rect x="624" y="66" width="19" height="19" fill="#ECE9D8" fill-opacity="0.6"/>"##;
            canvas.icon(body, "go-jump", 16, [625, 67]).svg(veil)
        });
        self.text("Go", Font::Ui, GRAY_TEXT, [647, 67, 24, 17]);
    }

    /// The menu bar, with the mark of the start button at its end.
    fn menus(&mut self) {
        self.draw(|_, body| {
            body.svg(r##"<g fill="none" stroke="#215DC6"><circle cx="657" cy="11" r="6.5" stroke-width="2"/><circle cx="657" cy="11" r="1.5" stroke-width="3"/></g>"##)
        });
        for (title, x, w, on) in MENUS {
            if !on {
                self.draw(|_, body| {
                    body.text(Text::new(title, Font::Ui, GRAY_TEXT, [x, 2, w, 18]).centered())
                });
                continue;
            }
            let looks = [false, true].map(|hot| {
                let mut picture = Picture::new(w, 20);
                if hot {
                    picture =
                        picture.svg(format!(r#"<rect width="{w}" height="20" fill="{BLUE}"/>"#));
                }
                let color = if hot { WHITE } else { BLACK };
                picture.text(Text::new(title, Font::Ui, color, [0, 1, w, 18]).centered())
            });
            let name = format!("menu-{title}");
            let rect = menu_rect(&name);
            self.controls.push(Control::link(&name, rect, looks));
        }
    }
}

/// A picture with a text, if the text has words.
fn said(picture: Picture, text: Text) -> Picture {
    if text.line.is_empty() {
        picture
    } else {
        picture.text(text)
    }
}

/// White bold words, as on the ground of the categories.
const fn white(text: &str) -> Words<'_> {
    Words {
        text,
        font: Font::UiBold,
        colors: [WHITE; 2],
    }
}

/// The words of a link of the pane.
const fn blue(text: &str) -> Words<'_> {
    Words {
        text,
        font: Font::Ui,
        colors: [LINK, LINK_HOT],
    }
}

/// The round button of a box: arrows up while it is open, down when not.
fn chevron(dark: bool, open: bool, hot: bool) -> String {
    let (fill, rim, ink) = match (dark, hot) {
        (true, false) => ("#3A6DD0", "#7DA9E5", "#FFFFFF"),
        (true, true) => ("#5985D4", "#B5CDF2", "#FFFFFF"),
        (false, false) => ("#FFFFFF", "#AEB6D8", "#215DC6"),
        (false, true) => ("#FFFFFF", "#7C8CC8", "#428EFF"),
    };
    let turn = if open { "" } else { "rotate(180 9.5 9.5)" };
    format!(
        r#"<circle cx="9.5" cy="9.5" r="8" fill="{fill}" stroke="{rim}"/><path transform="{turn}" d="M6.5 8.500l3-3 3 3M6.5 12.500l3-3 3 3" fill="none" stroke="{ink}" stroke-width="1.5"/>"#
    )
}
