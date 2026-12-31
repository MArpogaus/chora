//! The hard text of XP: at scale 1 a line is drawn in whole pixels,
//! without smoothing. A glyph comes from the pixel pictures that a font
//! file carries for its small sizes, as the Tahoma of the theme does, or
//! from its outline as the program in the font file fits it to the
//! pixels, as with the fonts of XP itself.

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use resvg::{
    tiny_skia::{FillRule, Mask, PathBuilder, PixmapMut, Transform},
    usvg::fontdb::{Database, ID},
};
use skrifa::{
    FontRef, GlyphId, MetadataProvider as _,
    bitmap::{BitmapData, BitmapGlyph},
    instance::{LocationRef, Size},
    outline::{DrawSettings, Engine, HintingInstance, HintingOptions, OutlinePen, Target},
};

/// The pixels of a character.
#[derive(Debug, PartialEq, Eq)]
struct Glyph {
    /// From the pen to the pen of the next character.
    advance: i32,
    /// The pixels with ink, from the pen on the base line, y down.
    pixels: Vec<[i32; 2]>,
}

impl Glyph {
    /// A glyph from the ink of a picture of a width, row by row, whose
    /// first pixel lies at `corner`.
    fn of_picture(advance: f32, [left, top]: [i32; 2], width: u32, ink: &[u8]) -> Self {
        let columns = i32::try_from(width).unwrap_or(1).max(1);
        let pixels = (0..).zip(ink).filter(|(_, alpha)| **alpha > 127);
        Self {
            advance: whole(advance),
            pixels: pixels
                .map(|(n, _): (i32, _)| [left + n % columns, top + n / columns])
                .collect(),
        }
    }

    fn of_bitmap(bitmap: &BitmapGlyph<'_>) -> Option<Self> {
        let BitmapData::Mask(mask) = &bitmap.data else {
            return None;
        };
        let ink = mask.decode(bitmap.width, bitmap.height).ok()?;
        let corner = [bitmap.inner_bearing_x, -bitmap.inner_bearing_y].map(whole);
        Some(Self::of_picture(
            bitmap.advance?,
            corner,
            bitmap.width,
            &ink,
        ))
    }

    /// The outline of a glyph as the program of its font fits it to the
    /// pixels. A pixel has ink when its middle lies in the outline.
    fn of_outline(font: &FontRef<'_>, id: GlyphId, ppem: u16) -> Option<Self> {
        let outlines = font.outline_glyphs();
        let options = HintingOptions {
            engine: Engine::Interpreter,
            target: Target::Mono,
        };
        let size = Size::new(f32::from(ppem));
        let fitted = HintingInstance::new(&outlines, size, LocationRef::default(), options);
        let fitted = fitted.ok()?;
        let mut outline = Outline(PathBuilder::new());
        let settings = DrawSettings::hinted(&fitted, false);
        let metrics = outlines.get(id)?.draw(settings, &mut outline).ok()?;
        let advance = metrics.advance_width?;
        let field = 4 * u32::from(ppem);
        let (left, base) = (f32::from(ppem), f32::from(2 * ppem));
        let mut mask = Mask::new(field, field)?;
        if let Some(path) = outline.0.finish() {
            let place = Transform::from_row(1.0, 0.0, 0.0, -1.0, left, base);
            mask.fill_path(&path, FillRule::Winding, false, place);
        }
        let corner = [-left, -base].map(whole);
        Some(Self::of_picture(advance, corner, field, mask.data()))
    }

    /// The columns between the first and the last one with ink.
    fn width(&self) -> i32 {
        let columns = || self.pixels.iter().map(|[x, _]| *x);
        match (columns().min(), columns().max()) {
            (Some(first), Some(last)) => last - first + 1,
            _ => 0,
        }
    }
}

/// An outline in the making, y up.
struct Outline(PathBuilder);

impl OutlinePen for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(x, y);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(x, y);
    }

    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        self.0.quad_to(cx0, cy0, x, y);
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        self.0.cubic_to(cx0, cy0, cx1, cy1, x, y);
    }

    fn close(&mut self) {
        self.0.close();
    }
}

/// The boxes around the outlines of some characters of a face, in the units
/// of the font.
pub(crate) fn bounds(data: &[u8], index: u32, text: &str) -> Option<Vec<[f32; 4]>> {
    let font = FontRef::from_index(data, index).ok()?;
    let metrics = font.glyph_metrics(Size::unscaled(), LocationRef::default());
    let of = |c| {
        let b = metrics.bounds(font.charmap().map(c)?)?;
        Some([b.x_min, b.y_min, b.x_max, b.y_max])
    };
    text.chars().map(of).collect()
}

/// The nearest whole number of pixels.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a distance in pixels, far inside the range"
)]
pub(crate) fn whole(pixels: f32) -> i32 {
    pixels.round() as i32
}

/// A line of text as pixels.
#[derive(Debug)]
pub struct Line {
    glyphs: Vec<(i32, Rc<Glyph>)>,
}

impl Line {
    /// The pixels with ink, from the start of the line on the base line.
    fn pixels(&self) -> impl Iterator<Item = [i32; 2]> + '_ {
        (self.glyphs.iter())
            .flat_map(|(pen, glyph)| glyph.pixels.iter().map(move |[x, y]| [pen + x, *y]))
    }

    /// The box of the ink, x, y, width and height, from the start of the
    /// line on the base line. `None` for a line without ink.
    #[must_use]
    pub fn ink(&self) -> Option<[i32; 4]> {
        let [x0, y0, x1, y1] =
            (self.pixels()).fold(None, |edges: Option<[i32; 4]>, [x, y]| match edges {
                None => Some([x, y, x + 1, y + 1]),
                Some([x0, y0, x1, y1]) => {
                    Some([x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1)])
                }
            })?;
        Some([x0, y0, x1 - x0, y1 - y0])
    }

    /// Draws the line with its start on the base line at `at`.
    pub fn draw(&self, at: [i32; 2], color: [u8; 4], pixmap: &mut PixmapMut<'_>) {
        let [width, height] = [pixmap.width(), pixmap.height()].map(|n| n as usize);
        let data = pixmap.data_mut();
        for [x, y] in self.pixels() {
            let place = [at[0] + x, at[1] + y].map(usize::try_from);
            let [Ok(x), Ok(y)] = place else { continue };
            if x < width && y < height {
                let start = (y * width + x) * 4;
                lay_over(&mut data[start..start + 4], color);
            }
        }
    }
}

/// Lays a straight colour over a pixel with premultiplied alpha.
fn lay_over(pixel: &mut [u8], [r, g, b, a]: [u8; 4]) {
    let alpha = u32::from(a);
    for (under, over) in pixel.iter_mut().zip([r, g, b, 255]) {
        let sum = u32::from(over) * alpha + u32::from(*under) * (255 - alpha);
        *under = u8::try_from((sum + 127) / 255).unwrap_or(255);
    }
}

/// Where a face has the pixels of its glyphs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    /// In pictures of the size.
    Pictures,
    /// In outlines with a program that fits them to the pixels.
    Program,
}

/// The pixels of one face at one size, read as they are used.
pub struct Strike {
    face: ID,
    /// The size in pixels per em.
    ppem: u16,
    source: Source,
    glyphs: RefCell<HashMap<char, Option<Rc<Glyph>>>>,
}

impl Strike {
    /// The pixels of a face for a size: its pictures of the size, or of one
    /// pixel less, or its outlines with a program. A bold face takes only
    /// pictures with strokes of two pixels. `None` for a face with neither.
    #[must_use]
    pub fn find(db: &Database, face: ID, size: u32, bold: bool) -> Option<Self> {
        let size = u16::try_from(size).ok()?;
        let ways = [
            (Source::Pictures, size),
            (Source::Pictures, size.saturating_sub(1)),
            (Source::Program, size),
        ];
        ways.into_iter().find_map(|(source, ppem)| {
            let strike = Self {
                face,
                ppem,
                source,
                glyphs: RefCell::default(),
            };
            let stem = strike.glyph(db, 'l')?.width();
            let fits = !bold || source == Source::Program || stem >= 2;
            fits.then_some(strike)
        })
    }

    /// The pixels of a line of text. `None` where a character has none, so
    /// that the whole line is drawn another way.
    #[must_use]
    pub fn line(&self, db: &Database, text: &str) -> Option<Line> {
        let mut pen = 0;
        let mut glyphs = Vec::new();
        for character in text.chars() {
            let glyph = self.glyph(db, character)?;
            let next = pen + glyph.advance;
            glyphs.push((pen, glyph));
            pen = next;
        }
        Some(Line { glyphs })
    }

    fn glyph(&self, db: &Database, character: char) -> Option<Rc<Glyph>> {
        if let Some(known) = self.glyphs.borrow().get(&character) {
            return known.clone();
        }
        let glyph = db
            .with_face_data(self.face, |data, index| self.read(data, index, character))
            .flatten()
            .map(Rc::new);
        self.glyphs.borrow_mut().insert(character, glyph.clone());
        glyph
    }

    /// Reads the pixels of a character from the font file.
    fn read(&self, data: &[u8], index: u32, character: char) -> Option<Glyph> {
        let font = FontRef::from_index(data, index).ok()?;
        let id = (font.charmap().map(character)).filter(|_| stands_alone(character))?;
        match self.source {
            Source::Pictures => self.picture(&font, id, character),
            Source::Program => (font.outline_glyphs().prefer_interpreter())
                .then(|| Glyph::of_outline(&font, id, self.ppem))
                .flatten(),
        }
    }

    /// The picture of a character. A space has none: it takes its width
    /// from the outlines.
    fn picture(&self, font: &FontRef<'_>, id: GlyphId, character: char) -> Option<Glyph> {
        let mut strikes = font.bitmap_strikes().iter();
        let strike = strikes.find(|strike| (strike.ppem() - f32::from(self.ppem)).abs() < 0.1)?;
        if character.is_whitespace() {
            let metrics =
                font.glyph_metrics(Size::new(f32::from(self.ppem)), LocationRef::default());
            let advance = metrics.advance_width(id)?;
            return Some(Glyph::of_picture(advance, [0, 0], 1, &[]));
        }
        Glyph::of_bitmap(&strike.get(id)?)
    }
}

/// Whether a character has one shape wherever it stands: Latin, Greek and
/// Cyrillic letters, digits and signs. Others need the shaper of smooth
/// text.
fn stands_alone(character: char) -> bool {
    matches!(character, '\u{20}'..='\u{2ff}' | '\u{370}'..='\u{482}' | '\u{48a}'..='\u{52f}'
        | '\u{1e00}'..='\u{1fff}' | '\u{2010}'..='\u{2027}' | '\u{2030}'..='\u{23ff}')
}
