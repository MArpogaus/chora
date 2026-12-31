//! The command surfaces of the construct HUD (spec, sections 5 and 7):
//! the window list and the help, each a strong glass panel in the centre
//! over a scrim, with a search line in `display` that filters as the
//! person types, a divider, the rows and a footer of keys. A chosen row
//! has the selection fill; the row under the pointer the hover fill.
#![allow(
    clippy::many_single_char_names,
    clippy::too_many_lines,
    clippy::single_match_else,
    reason = "builders of nodes: x, y, w, h of shapes, one node after the other"
)]

use chora_kit::glass::{INNER_RADIUS, PANEL_RADIUS, ROW, Type, UNIT};
use chora_scene::{Command, InputMode, NodeKind, PropsUpdate, Transform, Uniform};

use crate::{
    glass::{Surface, face, group, keycaps, keycaps_width, rect, surface, text},
    hud::Look,
};

/// The body of the window list in its group, made anew on each change.
pub const LIST_BODY: &str = "construct-list-body";
/// The prefix of a row of the list; a click chooses it.
pub const LIST_ROW: &str = "construct-list-row-";
/// The scrim behind the window list.
pub const SCRIM: &str = "construct-list-scrim";
/// The width of the list, its top, and of the help with and without a
/// search, and its top.
pub const LIST_WIDTH: f64 = 560.0;
const LIST_TOP: f64 = 104.0;
const HELP_WIDE: f64 = 880.0;
const HELP_NARROW: f64 = 560.0;
const HELP_TOP: f64 = 64.0;
/// The margin that the key sheet keeps from the top and the bottom of
/// the output.
const HELP_MARGIN: f64 = 32.0;
/// The pad of the key sheet and the gap of its columns: two or three.
const SHEET_PAD: f64 = 2.0 * UNIT;
const GAP_TWO: f64 = 24.0;
const GAP_THREE: f64 = 16.0;
/// What a row keeps free between its text and its first keycap.
const TEXT_GAP: f64 = UNIT;
/// The search line, the footer and a row of the help.
const SEARCH: f64 = 56.0;
const FOOTER: f64 = 48.0;
pub const KEY_ROW: f64 = 32.0;
/// The least height of a row, which leaves its keycaps 2 on each side: for
/// a large text size on a low output.
pub const KEY_ROW_LEAST: f64 = 26.0;
/// The thumbnail of a window in a row.
const THUMB: [f64; 2] = [64.0, 40.0];

/// A window in the list: its name, its note, and its surface with its
/// size for a thumbnail when it has a pane.
pub struct WindowRow {
    pub name: String,
    pub note: String,
    pub thumb: Option<(String, [f64; 2])>,
}

/// What the list shows.
pub struct ListModel<'a> {
    pub rows: &'a [WindowRow],
    pub sel: usize,
    pub hovered: Option<usize>,
    pub query: &'a str,
    pub count: String,
    pub placeholder: String,
    /// The words in place of the rows when there are none.
    pub empty: &'a str,
    pub footer: &'a [(Vec<String>, String)],
    pub thumb_shader: Option<&'a str>,
}

/// The tint of a command surface: nothing of the space reads through.
const COMMAND_TINT: f64 = 0.92;
/// The alpha of the scrim behind a command surface, light and dark.
const SCRIM_LIGHT: f64 = 0.48;
const SCRIM_DARK: f64 = 0.56;

/// The glass of a command surface (polish 4): the strong tint at 0.92
/// over a scrim of 0.48 light or 0.56 dark.
pub(crate) fn command_glass(look: &Look) -> chora_kit::glass::Material {
    let mut m = look.glass;
    let dark = m.tint[0] < 0.5;
    m.strong[3] = COMMAND_TINT;
    m.scrim[3] = if dark { SCRIM_DARK } else { SCRIM_LIGHT };
    m
}

/// The scrim over the whole output, which lets a click through to the
/// space behind it, where it closes the surface.
#[must_use]
pub fn scrim(look: &Look, (id, parent): (&str, &str), out: [f64; 2]) -> Command {
    let mut scrim = rect(
        id,
        parent,
        [0.0, 0.0, out[0], out[1]],
        0.0,
        command_glass(look).scrim,
    );
    if let Command::Create { props, .. } = &mut scrim {
        props.meta = Some([("surface".into(), "backdrop".into())].into());
    }
    scrim
}

/// The search line at `y` of a panel `w` wide: the glass, the text or
/// its placeholder with the caret, and the count or the scope at the
/// right.
fn search(
    look: &Look,
    parent: &str,
    (query, placeholder, scope): (&str, &str, &str),
    w: f64,
) -> Vec<Command> {
    let m = &look.glass;
    let display = face(Type::Display, 300);
    let (shown, color) = if query.is_empty() {
        (placeholder, m.muted)
    } else {
        (query, m.text)
    };
    let x = UNIT + 16.0;
    let mut commands = icon(
        look,
        &format!("{parent}-icon"),
        parent,
        [x, UNIT + (SEARCH - 20.0) / 2.0],
    );
    commands.push(text(
        look,
        &format!("{parent}-query"),
        parent,
        (display, shown),
        [x + 32.0, UNIT + 12.0],
        color,
    ));
    if !query.is_empty() {
        let end = look.size(display, query, None)[0];
        commands.push(rect(
            &format!("{parent}-caret"),
            parent,
            [x + 32.0 + end + 2.0, UNIT + 16.0, 2.0, 24.0],
            1.0,
            m.accent,
        ));
    }
    let label = face(Type::Small, 500);
    let scope = scope.to_uppercase();
    let scope = scope.as_str();
    let scope_w = look.size(label, scope, None)[0];
    commands.push(text(
        look,
        &format!("{parent}-scope"),
        parent,
        (label, scope),
        [(w - UNIT - 16.0 - scope_w).round(), UNIT + 20.0],
        m.muted,
    ));
    commands.push(rect(
        &format!("{parent}-divider"),
        parent,
        [2.0 * UNIT, UNIT + SEARCH, w - 4.0 * UNIT, 1.0],
        0.0,
        m.separator,
    ));
    commands
}

/// The magnifier of a search line, 20 square at `[x, y]`: a ring of 11
/// and a handle at 45 degrees, as in the mockups.
fn icon(look: &Look, id: &str, parent: &str, [x, y]: [f64; 2]) -> Vec<Command> {
    let m = &look.glass;
    let mut ring = rect(
        &format!("{id}-ring"),
        parent,
        [x + 3.0, y + 3.0, 11.0, 11.0],
        5.5,
        [0.0; 4],
    );
    if let Command::Create { props, .. } = &mut ring {
        props.border = Some(Some(chora_scene::Border {
            width: 1.6,
            color: m.muted,
        }));
    }
    let mut handle = rect(
        &format!("{id}-handle"),
        parent,
        [0.0, 0.0, 6.4, 1.6],
        0.8,
        m.muted,
    );
    if let Command::Create { props, .. } = &mut handle {
        let turn = Transform::translate(x + 13.0, y + 12.4, 0.0).then(&Transform::rotate_z(45.0));
        props.transform = Some(turn);
    }
    vec![ring, handle]
}

/// The footer at `y` of a panel `w` wide: hints of keys at the left, one
/// at the right; with `button` the one at the right is a hit that a press
/// takes, as the Close of the key sheet.
fn footer(
    look: &Look,
    parent: &str,
    items: &[(Vec<String>, String)],
    y: f64,
    (w, button): (f64, bool),
) -> Vec<Command> {
    let m = &look.glass;
    let small = face(Type::Small, 400);
    let mut commands = Vec::new();
    let top = y + (FOOTER - 24.0) / 2.0;
    let mut x = UNIT + 16.0;
    let last = items.len().saturating_sub(1);
    for (k, (keys, word)) in items.iter().enumerate() {
        let word_w = look.size(small, word, None)[0];
        let caps_w = keycaps_width(look, keys);
        let gap = if keys.is_empty() { 0.0 } else { 6.0 };
        if k == last {
            x = (w - UNIT - 16.0 - caps_w - gap - word_w).round();
        }
        let (caps, used) = keycaps(
            look,
            m,
            (&format!("{parent}-foot-{k}"), parent),
            keys,
            [x, top],
        );
        commands.extend(caps);
        commands.push(text(
            look,
            &format!("{parent}-foot-{k}-word"),
            parent,
            (small, word),
            [x + used + gap, top + 2.0],
            m.muted,
        ));
        if k == last && button {
            let [left, width] = [x - 8.0, used + gap + word_w.ceil() + 16.0];
            commands.push(click_target(
                &format!("{parent}-foot-{k}-hit"),
                parent,
                ([left, top - 4.0, width, 32.0], 8.0),
                [0.0; 4],
            ));
        }
        x += used + gap + word_w.ceil() + 16.0;
    }
    commands
}

/// The window list over the scrim, made anew: the group of its body in
/// the group `parent` of the list.
#[must_use]
pub fn list(look: &Look, model: &ListModel<'_>, parent: &str, out: [f64; 2]) -> Vec<Command> {
    let m = &command_glass(look);
    let rows_h = rows_height(model.rows.len());
    let h = UNIT + SEARCH + 1.0 + UNIT + rows_h + FOOTER;
    let x = ((out[0] - LIST_WIDTH) / 2.0).round();
    let y = LIST_TOP.min((out[1] - h) / 2.0).max(UNIT).round();
    let mut commands = vec![scrim(look, (SCRIM, parent), out)];
    commands.extend(surface(
        look,
        m,
        &Surface {
            id: LIST_BODY,
            parent,
            rect: [x, y, LIST_WIDTH, h],
            radius: PANEL_RADIUS,
            strong: true,
            name: "window-list",
            input: InputMode::Accept,
        },
    ));
    commands.extend(search(
        look,
        LIST_BODY,
        (model.query, &model.placeholder, &model.count),
        LIST_WIDTH,
    ));
    let top = UNIT + SEARCH + 1.0 + UNIT;
    for (k, row) in model.rows.iter().enumerate() {
        #[allow(clippy::cast_precision_loss, reason = "a dozen rows")]
        let ry = top + k as f64 * (ROW + 2.0);
        commands.extend(window_row(look, model, (k, row), ry));
    }
    if model.rows.is_empty() {
        commands.push(text(
            look,
            &format!("{LIST_BODY}-empty"),
            LIST_BODY,
            (face(Type::Text, 400), model.empty),
            [2.0 * UNIT, top + 16.0],
            m.muted,
        ));
    }
    commands.extend(footer(
        look,
        LIST_BODY,
        model.footer,
        top + rows_h,
        (LIST_WIDTH, false),
    ));
    commands
}

/// The height of the rows of the list; an empty one has room for a line.
#[allow(clippy::cast_precision_loss, reason = "a dozen rows")]
fn rows_height(rows: usize) -> f64 {
    let rows = rows.max(1);
    rows as f64 * ROW + (rows - 1) as f64 * 2.0
}

/// The least output that has room for a list of `rows` windows.
#[must_use]
pub fn list_needs(rows: usize) -> [f64; 2] {
    let fixed = UNIT + SEARCH + 1.0 + UNIT + FOOTER;
    [LIST_WIDTH, fixed + rows_height(rows)].map(|side| side + 2.0 * UNIT)
}

/// One row of the list at `y` in the body.
fn window_row(
    look: &Look,
    model: &ListModel<'_>,
    (k, row): (usize, &WindowRow),
    y: f64,
) -> Vec<Command> {
    let m = &look.glass;
    let fill = if k == model.sel {
        m.select
    } else if model.hovered == Some(k) {
        m.hover
    } else {
        [0.0; 4]
    };
    let id = format!("{LIST_ROW}{k}");
    let w = LIST_WIDTH - 2.0 * UNIT;
    let mut hit = rect(&id, LIST_BODY, [UNIT, y, w, ROW], INNER_RADIUS, fill);
    if let Command::Create { props, .. } = &mut hit {
        props.input = Some(InputMode::Accept);
    }
    let mut commands = vec![hit];
    let thumb = [2.0 * UNIT, y + (ROW - THUMB[1]) / 2.0];
    commands.extend(thumbnail(look, &id, row, thumb, model.thumb_shader));
    let data = face(Type::Data, 400);
    let note_w = look.size(data, &row.note, None)[0];
    let name_x = thumb[0] + THUMB[0] + 12.0;
    let room = w - (name_x - UNIT) - 12.0 - note_w - 16.0;
    let name = look.one_line(face(Type::Text, 400), &row.name, room);
    commands.push(text(
        look,
        &format!("{id}-name"),
        LIST_BODY,
        (face(Type::Text, 400), &name),
        [name_x, y + 16.0],
        m.text,
    ));
    if !row.note.is_empty() {
        commands.push(text(
            look,
            &format!("{id}-note"),
            LIST_BODY,
            (data, &row.note),
            [(UNIT + w - 12.0 - note_w).round(), y + 18.0],
            m.muted,
        ));
    }
    commands
}

/// The thumbnail of a window: its picture, cut to 64 by 40 with corners of
/// 8, when it has a pane; else a well with its first letter.
fn thumbnail(
    look: &Look,
    id: &str,
    row: &WindowRow,
    [x, y]: [f64; 2],
    shader: Option<&str>,
) -> Vec<Command> {
    let m = &look.glass;
    let well = rect(
        &format!("{id}-thumb"),
        LIST_BODY,
        [x, y, THUMB[0], THUMB[1]],
        8.0,
        m.well,
    );
    match (shader.filter(|_| !look.plain), &row.thumb) {
        (Some(shader), Some((surface, size))) => {
            let (sa, ta) = (size[0] / size[1].max(1.0), THUMB[0] / THUMB[1]);
            let crop = if sa > ta {
                [ta / sa, 1.0]
            } else {
                [1.0, sa / ta]
            };
            let uniforms = [
                (
                    "win".to_owned(),
                    Uniform::Texture(chora_scene::NodeTexture {
                        node: surface.clone(),
                    }),
                ),
                (
                    "box".to_owned(),
                    Uniform::Vector(vec![THUMB[0], THUMB[1], 8.0, 0.0]),
                ),
                ("crop".to_owned(), Uniform::Vector(crop.to_vec())),
            ];
            let mut edge = rect(
                &format!("{id}-thumb-edge"),
                LIST_BODY,
                [x, y, THUMB[0], THUMB[1]],
                8.0,
                [0.0; 4],
            );
            if let Command::Create { props, .. } = &mut edge {
                props.border = Some(Some(chora_scene::Border {
                    width: 1.0,
                    color: m.cap_edge,
                }));
            }
            vec![
                well,
                Command::Create {
                    id: format!("{id}-thumb-picture"),
                    kind: NodeKind::Shader,
                    parent: LIST_BODY.into(),
                    props: PropsUpdate {
                        shader: Some(shader.into()),
                        transform: Some(Transform::translate(x, y, 0.0)),
                        size: Some(THUMB),
                        uniforms: Some(uniforms.into_iter().collect()),
                        input: Some(InputMode::Pass),
                        ..PropsUpdate::default()
                    },
                },
                edge,
            ]
        }
        _ => {
            let letter: String = row
                .name
                .chars()
                .next()
                .map(|c| c.to_uppercase().collect())
                .unwrap_or_default();
            let small = face(Type::Small, 500);
            let lw = look.size(small, &letter, None)[0];
            vec![
                well,
                text(
                    look,
                    &format!("{id}-letter"),
                    LIST_BODY,
                    (small, &letter),
                    [(x + (THUMB[0] - lw) / 2.0).round(), y + 10.0],
                    m.muted,
                ),
            ]
        }
    }
}

/// A row of the help: what it does, its keys and, after `or`, other keys.
pub struct KeyRow {
    pub what: String,
    pub keys: Vec<String>,
    pub alt: Vec<String>,
    /// A pointer gesture after the keys, such as `drag`.
    pub gesture: Option<String>,
    /// The name of the act of a click on the row; without one it takes no
    /// click.
    pub click: Option<&'static str>,
}

/// A group of rows: its head and whether every look shares it.
pub struct KeyGroup {
    pub head: String,
    pub shared: bool,
    pub rows: Vec<KeyRow>,
}

/// What the help shows.
pub struct HelpModel<'a> {
    pub groups: &'a [KeyGroup],
    pub query: &'a str,
    pub sel: usize,
    pub scope: String,
    pub placeholder: String,
    pub every_look: String,
    pub or: String,
    pub note: String,
    pub footer: Vec<(Vec<String>, String)>,
    /// The height of a row of one line, [`KEY_ROW`] or less.
    pub row: f64,
}

impl HelpModel<'_> {
    /// What the height of a row takes from the sheet.
    fn rows(&self) -> Rows<'_> {
        Rows {
            or: &self.or,
            height: self.row,
        }
    }
}

/// The `or` between the keycaps of a row, and the height of one line.
#[derive(Clone, Copy)]
struct Rows<'a> {
    or: &'a str,
    height: f64,
}

/// Whether a row matches a search: its words or the names of its keys,
/// ignoring case.
#[must_use]
pub fn matches(row: &KeyRow, query: &str) -> bool {
    let query = query.to_lowercase();
    query.is_empty()
        || row.what.to_lowercase().contains(&query)
        || row
            .keys
            .iter()
            .chain(&row.alt)
            .any(|k| k.to_lowercase() == query)
}

/// The groups that a search leaves, with the rows that match.
#[must_use]
pub fn found<'a>(groups: &'a [KeyGroup], query: &str) -> Vec<(&'a KeyGroup, Vec<&'a KeyRow>)> {
    groups
        .iter()
        .map(|g| {
            (
                g,
                g.rows
                    .iter()
                    .filter(|r| matches(r, query))
                    .collect::<Vec<_>>(),
            )
        })
        .filter(|(_, rows)| !rows.is_empty())
        .collect()
}

/// Whether the help stands in an output of `out` with its margin around it
/// and with room for each of its rows.
#[must_use]
pub fn help_fits(look: &Look, model: &HelpModel<'_>, out: [f64; 2]) -> bool {
    let fixed = UNIT + SEARCH + 1.0 + UNIT + UNIT + 1.0 + FOOTER;
    let shown = found(model.groups, model.query);
    let need = (shown.iter().flat_map(|(_, rows)| rows))
        .map(|row| row_need(look, row, &model.or))
        .fold(0.0, f64::max);
    let narrow = !model.query.is_empty();
    let (w, columns) = sheet_columns(look, (model.rows(), shown), narrow, out, fixed);
    let col_w = column_width(w, columns.len());
    let h = fixed + body_height(look, model.rows(), &columns, col_w);
    h <= out[1] - 2.0 * HELP_MARGIN && need <= col_w
}

/// The help over the scrim, in the group `id` made anew: two columns
/// without a search, one with it.
#[must_use]
pub fn help(
    look: &Look,
    model: &HelpModel<'_>,
    (id, parent): (&str, &str),
    out: [f64; 2],
) -> Vec<Command> {
    let m = &command_glass(look);
    let narrow = !model.query.is_empty();
    let top = UNIT + SEARCH + 1.0 + UNIT;
    let fixed = top + UNIT + 1.0 + FOOTER;
    let shown = found(model.groups, model.query);
    let (w, columns) = sheet_columns(look, (model.rows(), shown), narrow, out, fixed);
    let (pad, gap) = spacing(columns.len());
    let col_w = column_width(w, columns.len());
    let body_h = body_height(look, model.rows(), &columns, col_w);
    let h = fixed + body_h;
    let x = ((out[0] - w) / 2.0).round();
    let y = HELP_TOP.min((out[1] - h) / 2.0).max(HELP_MARGIN).round();
    let mut scrim = scrim(look, (&format!("{id}-scrim"), id), out);
    if let Command::Create { props, .. } = &mut scrim {
        props.input = Some(InputMode::Accept);
    }
    let mut commands = vec![group(id, parent, [0.0, 0.0], InputMode::Accept), scrim];
    let body = format!("{id}-body");
    commands.extend(surface(
        look,
        m,
        &Surface {
            id: &body,
            parent: id,
            rect: [x, y, w, h],
            radius: PANEL_RADIUS,
            strong: true,
            name: "help",
            input: InputMode::Accept,
        },
    ));
    let mut panel = rect(
        &format!("{body}-panel"),
        &body,
        [0.0, 0.0, w, h],
        0.0,
        [0.0; 4],
    );
    if let Command::Create { props, .. } = &mut panel {
        props.input = Some(InputMode::Block);
    }
    commands.push(panel);
    commands.extend(search(
        look,
        &body,
        (model.query, &model.placeholder, &model.scope),
        w,
    ));
    let mut index = 0;
    for (c, column) in columns.iter().enumerate() {
        #[allow(clippy::cast_precision_loss, reason = "two columns")]
        let cx = pad + c as f64 * (col_w + gap);
        let mut cy = top;
        for (group, rows) in column {
            cy += UNIT;
            commands.extend(head(
                look,
                &body,
                group,
                (&model.every_look, index),
                [cx, cy],
            ));
            cy += model.row;
            for row in rows {
                let selected = narrow && index == model.sel;
                commands.extend(key_row(
                    look,
                    (&body, index),
                    row,
                    (model, selected),
                    [cx, cy, col_w],
                ));
                cy += row_height(look, row, model.rows(), col_w);
                index += 1;
            }
        }
    }
    let foot = top + body_h + UNIT;
    commands.push(rect(
        &format!("{body}-divider-foot"),
        &body,
        [2.0 * UNIT, foot, w - 4.0 * UNIT, 1.0],
        0.0,
        m.separator,
    ));
    if !narrow {
        commands.push(text(
            look,
            &format!("{body}-note"),
            &body,
            (face(Type::Small, 400), &model.note),
            [UNIT + 16.0, foot + 1.0 + (FOOTER - 20.0) / 2.0],
            m.muted,
        ));
    }
    commands.extend(footer(look, &body, &model.footer, foot + 1.0, (w, true)));
    commands
}

/// The height of the tallest column, its columns `col_w` wide.
fn body_height(look: &Look, lines: Rows<'_>, columns: &[Shown<'_>], col_w: f64) -> f64 {
    let col_h = |col: &Shown<'_>| -> f64 {
        (col.iter())
            .map(|(_, rows)| group_height(look, lines, rows, col_w))
            .sum()
    };
    columns
        .iter()
        .map(col_h)
        .fold(0.0, f64::max)
        .max(lines.height)
}

/// The pad of the sheet and the gap of its `n` columns.
const fn spacing(n: usize) -> (f64, f64) {
    if n > 2 {
        (SHEET_PAD, GAP_THREE)
    } else {
        (SHEET_PAD, GAP_TWO)
    }
}

/// The width of one of `n` columns of a sheet `w` wide.
#[allow(clippy::cast_precision_loss, reason = "three columns at most")]
fn column_width(w: f64, n: usize) -> f64 {
    let (pad, gap) = spacing(n);
    let n = n.max(1) as f64;
    (w - 2.0 * pad - gap * (n - 1.0)) / n
}

/// The height of a group in a column `col_w` wide: its head and its rows.
fn group_height(look: &Look, lines: Rows<'_>, rows: &[&KeyRow], col_w: f64) -> f64 {
    UNIT + lines.height
        + (rows.iter())
            .map(|row| row_height(look, row, lines, col_w))
            .sum::<f64>()
}

/// The height of a row in a column `w` wide: that of one line, and a line more
/// for a text that wraps, or for keycaps that go below their text.
fn row_height(look: &Look, row: &KeyRow, lines: Rows<'_>, w: f64) -> f64 {
    let text = row_what(look, row, lines.or, w);
    lines.height + (text.lines - 1.0 + f64::from(u8::from(text.below))) * LINE
}

/// The line of the text face in a row.
const LINE: f64 = 24.0;

/// The text of a row as it shows: its lines, the width that it wraps at,
/// and whether its keycaps go to a line below it.
struct RowText {
    text: String,
    lines: f64,
    room: f64,
    below: bool,
}

/// The text of a row in a column `w` wide: whole on one line; wrapped
/// to a second line beside its keycaps where no word is cut by that;
/// else the keycaps go below the text, which wraps at the column. A text
/// is cut only past two lines.
fn row_what(look: &Look, row: &KeyRow, or: &str, w: f64) -> RowText {
    let side = w - 20.0 - TEXT_GAP - row_caps(look, row, or)[2];
    if row_need(look, row, or) <= w {
        return RowText {
            text: row.what.clone(),
            lines: 1.0,
            room: side,
            below: false,
        };
    }
    let what = face(Type::Text, 400);
    let lines = |t: &str, room: f64| (look.size(what, t, Some(room))[1] / LINE).round().max(1.0);
    let words = row.what.split(' ');
    let beside = words
        .clone()
        .all(|word| look.size(what, word, None)[0] <= side)
        && lines(&row.what, side) <= 2.0;
    let room = if beside { side } else { w - 20.0 };
    if lines(&row.what, room) <= 2.0 {
        return RowText {
            text: row.what.clone(),
            lines: lines(&row.what, room),
            room,
            below: !beside,
        };
    }
    let ends: Vec<usize> = row.what.char_indices().map(|(i, _)| i).skip(1).collect();
    let cuts: Vec<String> = (ends.into_iter().rev())
        .map(|i| format!("{}\u{2026}", row.what[..i].trim_end()))
        .collect();
    let fits: Vec<bool> = cuts.iter().map(|t| lines(t, room) <= 2.0).collect();
    let text = (cuts.into_iter().zip(fits))
        .find_map(|(t, fits)| fits.then_some(t))
        .unwrap_or_else(|| '\u{2026}'.to_string());
    RowText {
        text,
        lines: 2.0,
        room,
        below: !beside,
    }
}

/// The width of the key sheet and its columns: two without a search, one
/// with it, three when two would not leave 32 at the top and the bottom
/// of the output (rv9kb-3), `fixed` being the height that the body leaves
/// out. The sheet keeps 32 from the sides of the output; three columns
/// are as wide as three of the widest row need, less if the output is
/// narrower: a row text that does not fit wraps to a second line (see
/// `row_what`).
fn sheet_columns<'a>(
    look: &Look,
    (lines, shown): (Rows<'_>, Shown<'a>),
    narrow: bool,
    out: [f64; 2],
    fixed: f64,
) -> (f64, Vec<Shown<'a>>) {
    let room = out[0] - 2.0 * HELP_MARGIN;
    if narrow {
        return (HELP_NARROW.min(room), vec![shown]);
    }
    let wide = HELP_WIDE.min(room);
    let col_w = column_width(wide, 2);
    let two = split(shown.clone(), 2, &|rows| {
        group_height(look, lines, rows, col_w)
    });
    if fixed + body_height(look, lines, &two, col_w) <= out[1] - 2.0 * HELP_MARGIN {
        return (wide, two);
    }
    let widest = (shown.iter().flat_map(|(_, rows)| rows))
        .map(|row| row_need(look, row, lines.or))
        .fold(0.0, f64::max);
    let need = (3.0 * widest + 2.0 * GAP_THREE + 2.0 * SHEET_PAD).min(room);
    let col_w = column_width(need, 3);
    (
        need,
        split(shown, 3, &|rows| group_height(look, lines, rows, col_w)),
    )
}

/// The width of a row for its text, `TEXT_GAP` and the keycaps with the
/// 12 and the 8 that `key_row` keeps at its sides.
fn row_need(look: &Look, row: &KeyRow, or: &str) -> f64 {
    let text = look.size(face(Type::Text, 400), &row.what, None)[0];
    12.0 + text + TEXT_GAP + row_caps(look, row, or)[2] + 8.0
}

/// The widths of the gesture and of the `or` of a row, and of everything
/// that its keycaps take, as `key_row` lays it out.
fn row_caps(look: &Look, row: &KeyRow, or: &str) -> [f64; 3] {
    let small = face(Type::Small, 400);
    let gesture = (row.gesture.as_ref()).map_or(0.0, |g| look.size(small, g, None)[0] + 4.0);
    let or_w = if row.alt.is_empty() {
        0.0
    } else {
        look.size(small, or, None)[0] + 12.0
    };
    let total = keycaps_width(look, &row.keys) + or_w + keycaps_width(look, &row.alt) + gesture;
    [gesture, or_w, total]
}

/// The columns of the help: the first groups at the left and the rest
/// to the right, cut where the tallest column is the least tall.
type Shown<'a> = Vec<(&'a KeyGroup, Vec<&'a KeyRow>)>;

fn split<'a>(
    mut shown: Shown<'a>,
    columns: usize,
    height: &dyn Fn(&[&KeyRow]) -> f64,
) -> Vec<Shown<'a>> {
    let heights: Vec<f64> = (shown.iter()).map(|(_, rows)| height(rows)).collect();
    let len = heights.len();
    let sum = |from: usize, to: usize| heights[from..to].iter().sum::<f64>();
    let mut best = f64::INFINITY;
    let mut cuts = (1, len);
    for first in 1..=len {
        for second in if columns == 3 { first..=len } else { len..=len } {
            let tallest = sum(0, first).max(sum(first, second)).max(sum(second, len));
            if tallest < best {
                best = tallest;
                cuts = (first, second);
            }
        }
    }
    let last = shown.split_off(cuts.1.min(len));
    let right = shown.split_off(cuts.0.min(shown.len()));
    let mut all = vec![shown, right, last];
    all.truncate(columns);
    all
}

fn head(
    look: &Look,
    body: &str,
    group: &KeyGroup,
    (every, index): (&str, usize),
    [x, y]: [f64; 2],
) -> Vec<Command> {
    let m = &look.glass;
    let label = face(Type::Small, 500);
    let id = format!("{body}-head-{index}");
    let heading = group.head.to_uppercase();
    let every_text = format!("· {}", every.to_uppercase());
    let mut commands = vec![text(
        look,
        &id,
        body,
        (label, &heading),
        [x + 12.0, y + 8.0],
        m.muted,
    )];
    if group.shared {
        let w = look.size(label, &heading, None)[0];
        commands.push(text(
            look,
            &format!("{id}-every"),
            body,
            (label, &every_text),
            [x + 12.0 + w + 8.0, y + 8.0],
            m.muted,
        ));
    }
    commands
}

/// A box of a radius that takes a click, filled with `color`.
pub(crate) fn click_target(
    id: &str,
    parent: &str,
    (at, radius): ([f64; 4], f64),
    color: [f64; 4],
) -> Command {
    let mut target = rect(id, parent, at, radius, color);
    if let Command::Create { props, .. } = &mut target {
        props.input = Some(InputMode::Accept);
    }
    target
}

/// One row of the help at `[x, y]` in a column `w` wide.
fn key_row(
    look: &Look,
    (body, index): (&str, usize),
    row: &KeyRow,
    (model, selected): (&HelpModel<'_>, bool),
    [x, y, w]: [f64; 3],
) -> Vec<Command> {
    let m = &look.glass;
    let id = format!("{body}-row-{index}");
    let mut commands = Vec::new();
    if selected {
        commands.push(rect(
            &format!("{id}-sel"),
            body,
            [x, y, w, row_height(look, row, model.rows(), w)],
            12.0,
            m.select,
        ));
    }
    if let Some(act) = row.click {
        commands.push(click_target(
            &format!("{body}-{act}-hit"),
            body,
            ([x, y, w, row_height(look, row, model.rows(), w)], 12.0),
            [0.0; 4],
        ));
    }
    let y = y - (KEY_ROW - model.row) / 2.0;
    let what = face(Type::Text, 400);
    let [_, or_w, total] = row_caps(look, row, &model.or);
    let RowText {
        text: shown,
        lines,
        room,
        below,
    } = row_what(look, row, &model.or, w);
    let cy = if below { y + lines * LINE } else { y };
    let found = find(&row.what, model.query).filter(|&(start, len)| {
        shown.starts_with(&row.what[..start + len])
            && look.size(what, &row.what[..start + len], None)[0] <= room
    });
    if let Some((start, len)) = found {
        let before = look.size(what, &row.what[..start], None)[0];
        let mark = look.size(what, &row.what[start..start + len], None)[0];
        commands.push(rect(
            &format!("{id}-mark"),
            body,
            [x + 12.0 + before - 1.0, y + 4.0, mark + 2.0, 24.0],
            3.0,
            m.mark,
        ));
    }
    let mut line = text(
        look,
        &format!("{id}-what"),
        body,
        (what, &shown),
        [x + 12.0, y + 4.0],
        m.text,
    );
    if let (Command::Create { props, .. }, true) = (&mut line, lines > 1.0) {
        props.max_width = Some(room);
    }
    commands.push(line);
    let small = face(Type::Small, 400);
    let mut kx = (x + w - 8.0 - total).round();
    let (caps, used) = keycaps(
        look,
        m,
        (&format!("{id}-keys"), body),
        &row.keys,
        [kx, cy + 4.0],
    );
    commands.extend(caps);
    kx += used;
    if let Some(gesture) = &row.gesture {
        commands.push(text(
            look,
            &format!("{id}-gesture"),
            body,
            (small, gesture),
            [kx + 4.0, cy + 6.0],
            m.muted,
        ));
    }
    if !row.alt.is_empty() {
        commands.push(text(
            look,
            &format!("{id}-or"),
            body,
            (small, &model.or),
            [kx + 6.0, cy + 6.0],
            m.muted,
        ));
        kx += or_w;
        commands.extend(
            keycaps(
                look,
                m,
                (&format!("{id}-alt"), body),
                &row.alt,
                [kx, cy + 4.0],
            )
            .0,
        );
    }
    commands
}

/// Where a search matches in a text, ignoring case: its start and its
/// length in bytes.
fn find(text: &str, query: &str) -> Option<(usize, usize)> {
    if query.is_empty() {
        return None;
    }
    let lower = text.to_lowercase();
    let start = lower.find(&query.to_lowercase())?;
    (lower.len() == text.len()).then_some((start, query.len()))
}

/// The caps of a binding of the settings.
#[must_use]
pub fn chord(binding: &str) -> Vec<String> {
    chora_kit::keysheet::caps(binding)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(what: &str, keys: &[&str]) -> KeyRow {
        KeyRow {
            what: what.into(),
            keys: keys.iter().map(|k| (*k).to_owned()).collect(),
            alt: Vec::new(),
            gesture: None,
            click: None,
        }
    }

    #[test]
    fn a_search_keeps_the_rows_whose_words_or_keys_match_in_their_groups() {
        let groups = vec![
            KeyGroup {
                head: "Walk".into(),
                shared: false,
                rows: vec![
                    row("Fly into the marked pane", &["Return"]),
                    row("Back to the start", &["H"]),
                ],
            },
            KeyGroup {
                head: "Panes".into(),
                shared: false,
                rows: vec![
                    row("Close the pane ahead", &["Super", "X"]),
                    row("Open a terminal", &["Super", "T"]),
                ],
            },
        ];
        let kept = found(&groups, "PANE");
        let names: Vec<(&str, usize)> = kept
            .iter()
            .map(|(g, r)| (g.head.as_str(), r.len()))
            .collect();
        assert_eq!(names, [("Walk", 1), ("Panes", 1)]);
        assert_eq!(
            found(&groups, "super")
                .iter()
                .map(|(_, r)| r.len())
                .sum::<usize>(),
            2,
            "a key name matches whole"
        );
        assert_eq!(find("Close the pane ahead", "PANE"), Some((10, 4)));
    }

    #[test]
    fn the_help_cuts_its_columns_where_the_taller_one_is_the_least_tall() {
        let group = |rows: usize| KeyGroup {
            head: "Group".into(),
            shared: false,
            rows: (0..rows)
                .map(|k| row(&format!("row {k}"), &["X"]))
                .collect(),
        };
        let groups: Vec<KeyGroup> = [7, 4, 3, 4, 9].into_iter().map(group).collect();
        let tall = |rows: &[&KeyRow]| {
            UNIT + KEY_ROW + f64::from(u8::try_from(rows.len()).unwrap()) * KEY_ROW
        };
        let columns = split(found(&groups, ""), 2, &tall);
        assert_eq!(columns.iter().map(Vec::len).collect::<Vec<_>>(), [3, 2]);
        let one = split(found(&groups[..1], ""), 2, &tall);
        assert_eq!(one.iter().map(Vec::len).collect::<Vec<_>>(), [1, 0]);
    }

    fn alpha_of(commands: &[Command], id: &str) -> f64 {
        commands
            .iter()
            .find_map(|c| match c {
                Command::Create {
                    id: made, props, ..
                } if made == id => props.color,
                _ => None,
            })
            .map_or_else(|| panic!("no node {id}"), |c| c[3])
    }

    fn help_in(dark: bool) -> Vec<Command> {
        let config: crate::config::Config = serde_saphyr::from_str(crate::config::DEFAULT).unwrap();
        let metrics = crate::Metrics::default();
        let look = Look {
            style: &config.style,
            colors: &config.style.themes.light,
            plain: false,
            shader: "/glass.frag",
            shadow: "/shadow.frag",
            glass: chora_kit::glass::Material::of(dark),
            metrics: &metrics,
        };
        let model = HelpModel {
            row: KEY_ROW,
            groups: &[],
            query: "",
            sel: 0,
            scope: String::new(),
            placeholder: String::new(),
            every_look: String::new(),
            or: String::new(),
            note: String::new(),
            footer: Vec::new(),
        };
        help(&look, &model, ("help", "root"), [1280.0, 720.0])
    }

    /// The key sheet of a low output showed little larger than its own size
    /// in the largest text size: its rows come closer first.
    #[test]
    fn close_rows_leave_the_key_sheet_a_larger_size() {
        let settings: crate::config::Config =
            serde_saphyr::from_str(crate::config::DEFAULT).unwrap();
        let metrics = crate::Metrics::default();
        let look = Look {
            style: &settings.style,
            colors: &settings.style.themes.light,
            plain: false,
            shader: "/glass.frag",
            shadow: "/shadow.frag",
            glass: chora_kit::glass::Material::of(false),
            metrics: &metrics,
        };
        let groups = settings.help_groups(&crate::config::Now::default());
        let zoom = |row| {
            let model = HelpModel {
                row,
                groups: &groups,
                query: "",
                sel: 0,
                scope: String::new(),
                placeholder: String::new(),
                every_look: String::new(),
                or: String::new(),
                note: String::new(),
                footer: Vec::new(),
            };
            chora_kit::zoom::largest(1.5, |zoom| {
                help_fits(&look, &model, [2200.0 / zoom, 900.0 / zoom])
            })
        };
        let (own, close) = (zoom(KEY_ROW), zoom(KEY_ROW_LEAST));
        assert!(close > 1.1 * own, "{close} after {own}");
    }

    /// rv9kb-3: the key sheet of the default settings, at 1280x720 (and the
    /// outputs of 800 and 1080), lies inside the output with a margin of
    /// 32 at the top and the bottom, and its foot row (the divider and the
    /// Close) is on the screen. co-drop r4: no row text is cut (no `…`) at
    /// any size; at 1024x768 (the estimates of `Metrics::default`) three
    /// columns of rows that wrap need more than the 704 between the
    /// margins, so the bottom margin is asserted from 1280 wide on.
    #[test]
    fn the_key_sheet_fits_an_output_of_720() {
        let settings: crate::config::Config =
            serde_saphyr::from_str(crate::config::DEFAULT).unwrap();
        let metrics = crate::Metrics::default();
        let look = Look {
            style: &settings.style,
            colors: &settings.style.themes.light,
            plain: false,
            shader: "/glass.frag",
            shadow: "/shadow.frag",
            glass: chora_kit::glass::Material::of(false),
            metrics: &metrics,
        };
        let groups = settings.help_groups(&crate::config::Now {
            cube: true,
            ..crate::config::Now::default()
        });
        let model = HelpModel {
            row: KEY_ROW,
            groups: &groups,
            query: "",
            sel: 0,
            scope: String::new(),
            placeholder: String::new(),
            every_look: String::new(),
            or: String::new(),
            note: String::new(),
            footer: vec![(vec!["Esc".to_owned()], "Close".to_owned())],
        };
        for out in [
            [1024.0, 768.0],
            [1280.0, 720.0],
            [1280.0, 800.0],
            [1920.0, 1080.0],
            [2560.0, 720.0],
        ] {
            let commands = help(&look, &model, ("help", "root"), out);
            let find = |id: &str| {
                commands
                    .iter()
                    .find_map(|c| match c {
                        Command::Create {
                            id: made, props, ..
                        } if made == id => Some(props),
                        _ => None,
                    })
                    .unwrap_or_else(|| panic!("no node {id}"))
            };
            let y = find("help-body")
                .transform
                .as_ref()
                .unwrap()
                .translation_2d()
                .1;
            let x = find("help-body")
                .transform
                .as_ref()
                .unwrap()
                .translation_2d()
                .0;
            let w = find("help-body-glass").size.unwrap()[0];
            assert!(
                x >= 32.0 && x + w <= out[0] - 32.0,
                "{out:?}: the sheet lies at {x}..{}, 32 from the sides (rule 8)",
                x + w
            );
            assert!(
                w <= 1360.0,
                "{out:?}: the sheet is {w} wide, no more than three rows need"
            );
            assert!(
                y >= 32.0,
                "{out:?}: the sheet starts at {y}, 32 from the top"
            );
            let foot = find("help-body-divider-foot");
            let foot_y = y + foot.transform.as_ref().unwrap().translation_2d().1;
            assert!(
                out[0] < 1280.0 || foot_y + 1.0 + FOOTER <= out[1] - 32.0,
                "{out:?}: the sheet foot ends at {}, 32 from the bottom",
                foot_y + 1.0 + FOOTER
            );
            let what = face(Type::Text, 400);
            for i in 0..groups.iter().map(|g| g.rows.len()).sum() {
                let row = format!("help-body-row-{i}");
                let line = find(&format!("{row}-what"));
                let shown = line.text.as_ref().unwrap();
                assert!(
                    !shown.contains('…'),
                    "{out:?}: the text of row {i} is cut: {shown:?} (co-drop r4)"
                );
                let start = line.transform.as_ref().unwrap().translation_2d().0;
                let end = start + look.size(what, shown, line.max_width)[0];
                let cap = find(&format!("{row}-keys-0"));
                let (cap_x, cap_y) = cap.transform.as_ref().unwrap().translation_2d();
                let line_y = line.transform.as_ref().unwrap().translation_2d().1;
                assert!(
                    cap_y > line_y || end <= cap_x,
                    "{out:?}: the text of row {i} ends at {end}, past its first keycap at {cap_x}"
                );
            }
        }
    }

    /// co-drop r4: a row text that does not fit beside its keycaps wraps to
    /// a second line; where its keycaps leave no room for a word, they go
    /// below the whole text; the text is cut only past two lines.
    #[test]
    fn a_row_text_wraps_then_sends_its_keycaps_below_and_is_cut_past_two_lines() {
        let settings: crate::config::Config =
            serde_saphyr::from_str(crate::config::DEFAULT).unwrap();
        let metrics = crate::Metrics::default();
        let look = Look {
            style: &settings.style,
            colors: &settings.style.themes.light,
            plain: false,
            shader: "/glass.frag",
            shadow: "/shadow.frag",
            glass: chora_kit::glass::Material::of(false),
            metrics: &metrics,
        };
        let whole = row("Open", &["X"]);
        let one_line = Rows {
            or: "or",
            height: KEY_ROW,
        };
        let one = row_what(&look, &whole, "or", 300.0);
        assert_eq!(
            (one.text.as_str(), one.lines, one.below),
            ("Open", 1.0, false)
        );
        assert_eq!(row_height(&look, &whole, one_line, 300.0), KEY_ROW);
        let long = row("Walk forward and back and sideways", &["W", "A", "S"]);
        let wrapped = row_what(&look, &long, "or", 300.0);
        assert_eq!(
            (wrapped.text.as_str(), wrapped.lines),
            (long.what.as_str(), 2.0)
        );
        assert!(!wrapped.below);
        assert_eq!(row_height(&look, &long, one_line, 300.0), KEY_ROW + LINE);
        let caps = ["Ctrl", "Alt", "Left", "Ctrl", "Alt", "Right"];
        let crowded = row("Turn the cube", &caps);
        let below = row_what(&look, &crowded, "or", 300.0);
        assert_eq!((below.text.as_str(), below.below), ("Turn the cube", true));
        assert_eq!(row_height(&look, &crowded, one_line, 300.0), KEY_ROW + LINE);
        let endless = row(&"word ".repeat(40), &["X"]);
        let cut = row_what(&look, &endless, "or", 300.0);
        assert!(
            cut.text.ends_with('\u{2026}') && (cut.lines - 2.0).abs() < 1e-9,
            "{}",
            cut.text
        );
    }

    /// Polish 4: nothing of the space reads through a command surface.
    #[test]
    fn the_help_tints_092_over_a_scrim_of_048_light_and_056_dark() {
        for (dark, scrim) in [(false, 0.48), (true, 0.56)] {
            let commands = help_in(dark);
            assert!(
                (alpha_of(&commands, "help-scrim") - scrim).abs() < 1e-9,
                "{dark}"
            );
            assert!(
                (alpha_of(&commands, "help-body-glass") - 0.92).abs() < 1e-9,
                "{dark}"
            );
        }
    }

    /// co-pane r2 (rv-4): only the key sheet has a Close that a press hits;
    /// the footer of the window list has no node that nothing handles.
    #[test]
    fn only_the_key_sheet_makes_the_close_a_hit() {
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
        let close = || (vec!["Esc".to_owned()], "Close".to_owned());
        let hits = |commands: &[Command]| {
            commands
                .iter()
                .filter_map(|c| match c {
                    Command::Create { id, .. } if id.contains("-foot-") && id.ends_with("-hit") => {
                        Some(id.clone())
                    }
                    _ => None,
                })
                .count()
        };
        let sheet = HelpModel {
            row: KEY_ROW,
            groups: &[],
            query: "",
            sel: 0,
            scope: String::new(),
            placeholder: String::new(),
            every_look: String::new(),
            or: String::new(),
            note: String::new(),
            footer: vec![close()],
        };
        let sheet = help(&look, &sheet, ("help", "root"), [1280.0, 720.0]);
        assert_eq!(hits(&sheet), 1, "the key sheet has a Close to press");
        let model = ListModel {
            rows: &[],
            sel: 0,
            hovered: None,
            query: "",
            count: String::new(),
            placeholder: String::new(),
            empty: "",
            footer: &[close(), close(), close()],
            thumb_shader: None,
        };
        let windows = list(&look, &model, "root", [1280.0, 720.0]);
        assert_eq!(
            hits(&windows),
            0,
            "the window list has no hit nothing handles"
        );
    }

    /// co-71: a node under a group with `pass` or `block` takes no press (the
    /// core hands a mode other than `accept` down to the whole subtree), so
    /// no ancestor of the Close may be one, and the scrim takes the press
    /// that closes the sheet from outside.
    #[test]
    fn the_close_and_the_scrim_of_the_key_sheet_can_be_pressed() {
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
        let model = HelpModel {
            row: KEY_ROW,
            groups: &[],
            query: "",
            sel: 0,
            scope: String::new(),
            placeholder: String::new(),
            every_look: String::new(),
            or: String::new(),
            note: String::new(),
            footer: vec![(vec!["Esc".to_owned()], "Close".to_owned())],
        };
        let commands = help(&look, &model, ("help", "root"), [1280.0, 720.0]);
        let made: std::collections::BTreeMap<&str, (&str, Option<InputMode>)> = commands
            .iter()
            .filter_map(|c| match c {
                Command::Create {
                    id, parent, props, ..
                } => Some((id.as_str(), (parent.as_str(), props.input))),
                _ => None,
            })
            .collect();
        let hit = "help-body-foot-0-hit";
        let mut at = hit;
        while let Some((parent, input)) = made.get(at) {
            assert!(
                !matches!(input, Some(InputMode::Pass | InputMode::Block)),
                "{at} would hand pass or block down to the Close"
            );
            at = parent;
        }
        assert_eq!(
            made["help-scrim"].1,
            Some(InputMode::Accept),
            "a press outside the sheet reaches the plugin"
        );
    }
}
