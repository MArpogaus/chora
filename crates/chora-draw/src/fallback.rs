//! The font of a character that the font of the look lacks, such as an
//! arrow in the caps of the key list, which Tahoma has not. `usvg` takes the
//! first font of the system that holds it, whatever its shape: with TeX
//! Gyre installed that was a maths font with serifs.

use resvg::usvg::{
    FallbackSelectionFn, FontResolver,
    fontdb::{Database, Family, ID, Query},
};
use skrifa::{FontRef, MetadataProvider};

/// The plain fonts that are asked first, in this order.
const PLAIN: [&str; 5] = [
    "DejaVu Sans",
    "Noto Sans",
    "Liberation Sans",
    "Noto Sans Symbols",
    "Noto Sans Symbols 2",
];

/// Picks a plain font for a character, else any font that has it.
pub(crate) fn plain_first() -> FontResolver<'static> {
    let any = FontResolver::default_fallback_selector();
    let select: FallbackSelectionFn<'static> = Box::new(move |character, used, db| {
        plain(character, used, db).or_else(|| any(character, used, db))
    });
    FontResolver {
        select_fallback: select,
        ..FontResolver::default()
    }
}

/// The first font of [`PLAIN`] with `character`, in the weight and the
/// style of the font that lacks it, the first of `used`.
fn plain(character: char, used: &[ID], db: &Database) -> Option<ID> {
    let base = db.face(*used.first()?)?;
    PLAIN.iter().find_map(|name| {
        let query = Query {
            families: &[Family::Name(name)],
            weight: base.weight,
            style: base.style,
            ..Query::default()
        };
        db.query(&query)
            .filter(|id| !used.contains(id) && has(db, *id, character))
    })
}

/// Whether the face holds a glyph for `character`.
fn has(db: &Database, face: ID, character: char) -> bool {
    db.with_face_data(face, |data, index| {
        FontRef::from_index(data, index).is_ok_and(|font| font.charmap().map(character).is_some())
    })
    .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use resvg::usvg::fontdb::Source;
    use std::sync::Arc;

    /// Tahoma has no arrow; a font with serifs that has one stands before
    /// the plain one, as TeX Gyre does on a Fedora with the fonts of mc.
    #[test]
    fn an_arrow_that_the_font_lacks_comes_from_a_plain_font() {
        let mut host = Database::new();
        host.load_system_fonts();
        let mut db = Database::new();
        db.load_font_file(crate::testing::xp_theme().join("fonts/tahoma.ttf"))
            .unwrap();
        for name in ["DejaVu Serif", "DejaVu Sans"] {
            let families = &[Family::Name(name)];
            let face = host.query(&Query {
                families,
                ..Query::default()
            });
            let face = face.and_then(|id| host.face(id)).expect(name);
            match &face.source {
                Source::File(path) | Source::SharedFile(path, _) => {
                    db.load_font_file(path).unwrap();
                }
                Source::Binary(_) => panic!("{name} is a file of the system"),
            }
        }
        let tahoma = db.faces().next().unwrap().id;
        assert!(!has(&db, tahoma, '\u{2190}'));
        let mut db = Arc::new(db);
        let taken = (plain_first().select_fallback)('\u{2190}', &[tahoma], &mut db);
        let taken = db.face(taken.unwrap()).unwrap();
        assert_eq!(taken.families[0].0, "DejaVu Sans");
    }
}
