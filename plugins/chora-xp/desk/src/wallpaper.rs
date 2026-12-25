//! The wallpaper of each output: an image node at the bottom of the
//! scene, with the picture of the desktop in its position on the color of
//! the desktop, as Display Properties > Desktop chooses them.

use std::path::{Path, PathBuf};

use chora_draw::theme::{self, Fit, Picture, Rect, Theme};
use chora_scene::{Command, InputMode, NodeKind, OutputInfo, PropsUpdate, Transform};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The most wallpapers of a directory in the list.
const MAX_WALLPAPERS: usize = 20;
/// XP's blue of the desktop, behind a centered picture or without one.
pub const DESKTOP_BLUE: [u8; 3] = [0x00, 0x4E, 0x98];

/// How the picture fills the screen: XP's Center, Tile and Stretch, and
/// Fill of later Windows, which covers the screen without distortion and
/// cuts the overflow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Position {
    /// At its own size in the middle, on the color of the desktop.
    Center,
    /// At its own size, repeated from the top-left corner.
    Tile,
    /// Over the whole screen, out of its aspect ratio.
    Stretch,
    /// Over the whole screen, keeping its aspect ratio.
    #[default]
    Fill,
}

impl Position {
    /// The positions in the order of the list.
    pub const ALL: [Self; 4] = [Self::Center, Self::Tile, Self::Stretch, Self::Fill];

    /// The name in the list.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Center => "Center",
            Self::Tile => "Tile",
            Self::Stretch => "Stretch",
            Self::Fill => "Fill",
        }
    }
}

/// The picture of the desktop.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Source {
    /// XP's Bliss when it is installed, else Bløff of the theme.
    Default,
    /// The color only.
    None,
    /// A PNG, JPEG or SVG file, by its absolute path.
    File(PathBuf),
}

/// The background of the desktop.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Wallpaper {
    /// Which picture.
    pub picture: Source,
    /// How it fills the screen.
    pub position: Position,
    /// Red, green and blue around a centered picture and without one.
    pub color: [u8; 3],
}

impl Wallpaper {
    /// Checks the picture. A missing file may come back, for example with
    /// a disk; a device or a FIFO never is a picture.
    ///
    /// # Errors
    ///
    /// The path is not absolute, or the file is no plain file.
    pub fn check(&self) -> Result<(), String> {
        if let Source::File(file) = &self.picture
            && !file.is_absolute()
        {
            return Err(format!(
                "wallpaper.picture: {} is no absolute path",
                file.display()
            ));
        }
        if let Source::File(file) = &self.picture
            && file.exists()
        {
            chora_kit::check_file(file).map_err(|e| format!("wallpaper.picture: {e}"))?;
        }
        Ok(())
    }

    /// The file of the picture, with XP's Bliss when it is installed, else
    /// Bløff of the theme, as the default.
    pub fn file(&self, theme: &Theme) -> Option<PathBuf> {
        match &self.picture {
            Source::Default => Some(
                chora_kit::xdg::data_file("wallpapers/WindowsXP/bliss.jpg")
                    .unwrap_or_else(|| theme.path("wallpaper/bloff.png")),
            ),
            Source::None => None,
            Source::File(file) => Some(file.clone()),
        }
    }

    /// The wallpaper with the file of the default, as Display Properties
    /// lists it.
    #[must_use]
    pub fn resolved(&self, theme: &Theme) -> Self {
        Self {
            picture: self.file(theme).map_or(Source::None, Source::File),
            ..self.clone()
        }
    }
}

/// Where a picture of a size goes on a screen of a size: the rectangle of
/// the picture, or of the first tile.
///
/// The larger of the two scales, so that no edge stays empty.
#[must_use]
pub fn place(position: Position, [iw, ih]: [i32; 2], [w, h]: [i32; 2]) -> Rect {
    match position {
        Position::Center => [(w - iw) / 2, (h - ih) / 2, iw, ih],
        Position::Tile => [0, 0, iw, ih],
        Position::Stretch => [0, 0, w, h],
        Position::Fill => {
            let wide = i64::from(iw) * i64::from(h) >= i64::from(ih) * i64::from(w);
            let [fw, fh] = if wide {
                [scale(iw, h, ih), h]
            } else {
                [w, scale(ih, w, iw)]
            };
            [(w - fw) / 2, (h - fh) / 2, fw, fh]
        }
    }
}

/// `n * by / of`, rounded.
fn scale(n: i32, by: i32, of: i32) -> i32 {
    let exact = (i64::from(n) * i64::from(by) * 2 + i64::from(of)) / (2 * i64::from(of.max(1)));
    i32::try_from(exact).unwrap_or(i32::MAX)
}

/// The desktop of a screen of a size, drawn into a picture of another
/// size: the wallpaper itself, or its preview in Display Properties.
///
/// An unknown size: the picture covers the screen.
///
/// From the screen to the picture.
#[allow(clippy::many_single_char_names, reason = "coordinates and colors")]
pub fn picture(theme: &Theme, style: &Wallpaper, screen: [i32; 2], [w, h]: [i32; 2]) -> Picture {
    let [r, g, b] = style.color;
    let picture = Picture::new(w, h).svg(format!(
        r#"<rect width="{w}" height="{h}" fill="rgb({r},{g},{b})"/>"#
    ));
    let Some(file) = &style.file(theme) else {
        return picture;
    };
    let Some(size) = theme.image_size(file) else {
        return picture.fit(file, [0, 0, w, h], Fit::Cover);
    };
    let [x, y, pw, ph] = place(style.position, size, screen);
    let sx = |n: i32| scale(n, w, screen[0]);
    let sy = |n: i32| scale(n, h, screen[1]);
    let rect = [sx(x), sy(y), sx(pw).max(1), sy(ph).max(1)];
    match style.position {
        Position::Tile => picture.fit(file, [0, 0, w, h], Fit::Tile([rect[2], rect[3]])),
        _ => picture.fit(file, rect, Fit::Stretch),
    }
}

/// The id of the wallpaper of an output.
#[must_use]
pub fn id(output: &str) -> String {
    format!("xp-wall-{output}")
}

/// Whether a node is a wallpaper.
#[must_use]
pub fn owns(node: &str) -> bool {
    node.starts_with("xp-wall-")
}

/// Creates the wallpaper of an output.
pub fn create(
    theme: &mut Theme,
    style: &Wallpaper,
    output: &OutputInfo,
    parent: &str,
) -> Vec<Command> {
    vec![
        Command::Create {
            id: id(&output.name),
            kind: NodeKind::Image,
            parent: parent.into(),
            props: PropsUpdate {
                input: Some(InputMode::Accept),
                ..PropsUpdate::default()
            },
        },
        update(theme, style, output),
    ]
}

/// Draws the desktop over the work area of its output.
///
/// Where the default camera shows it, so that a camera move keeps it
/// in place in the scene.
pub fn update(theme: &mut Theme, style: &Wallpaper, output: &OutputInfo) -> Command {
    let [x, y, w, h] = output.layout_area();
    let image = theme.render(&picture(theme, style, [w, h], [w, h]));
    Command::Update {
        id: id(&output.name),
        props: PropsUpdate {
            image: Some(image),
            transform: Some(Transform::translate(f64::from(x), f64::from(y), 0.0)),
            ..PropsUpdate::default()
        },
    }
}

/// The directories of the wallpapers: XP's in the XDG data directories,
/// the theme's and the system's.
pub fn dirs(theme: &Theme) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = chora_kit::xdg::data_dirs()
        .into_iter()
        .map(|d| d.join("wallpapers/WindowsXP"))
        .collect();
    dirs.push(theme.path("wallpaper"));
    dirs.push(Path::new("/usr/share/backgrounds").into());
    dirs
}

/// The PNG, JPEG and SVG files of directories, without their subdirectories:
/// each directory sorted by name, at most 20 of each.
#[must_use]
pub fn files(dirs: &[PathBuf]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for dir in dirs {
        let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.is_file()
                    && (theme::is_jpeg(p)
                        || p.extension().is_some_and(|e| {
                            e.eq_ignore_ascii_case("png") || e.eq_ignore_ascii_case("svg")
                        }))
            })
            .collect();
        files.sort();
        files.truncate(MAX_WALLPAPERS);
        out.extend(files);
    }
    out
}

/// The name of a wallpaper file as XP shows it: "blue-hills" is "Blue
/// hills", and XP's short file names have their long names.
#[must_use]
pub fn name_of(stem: &str) -> String {
    let long = match stem {
        "moon" => "Moon flower",
        "purplef" => "Purple flower",
        "redmoon" => "Red moon desert",
        "stoneh" => "Stonehenge",
        "vortec" => "Vortec space",
        _ => "",
    };
    if !long.is_empty() {
        return long.into();
    }
    let words = stem.replace(['-', '_'], " ");
    let mut chars = words.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Center: its own size in the middle, also when it is larger.
    /// Tile: the first tile at the top-left corner.
    /// Stretch: the whole screen.
    /// Fill: the whole screen at the aspect ratio of the picture; the
    /// overflow hangs out on both sides.
    #[test]
    fn the_positions_place_the_picture_like_xp() {
        let screen = [1280, 800];
        assert_eq!(
            place(Position::Center, [800, 600], screen),
            [240, 100, 800, 600]
        );
        assert_eq!(
            place(Position::Center, [1600, 1000], screen),
            [-160, -100, 1600, 1000]
        );
        assert_eq!(place(Position::Tile, [32, 32], screen), [0, 0, 32, 32]);
        assert_eq!(
            place(Position::Stretch, [800, 600], screen),
            [0, 0, 1280, 800]
        );
        assert_eq!(
            place(Position::Fill, [800, 600], screen),
            [0, -80, 1280, 960]
        );
        assert_eq!(
            place(Position::Fill, [1920, 800], screen),
            [-320, 0, 1920, 800]
        );
    }

    #[test]
    fn a_wallpaper_has_the_name_of_xp() {
        assert_eq!(name_of("blue_hills-2"), "Blue hills 2");
        assert_eq!(name_of("purplef"), "Purple flower");
    }

    #[test]
    fn wallpapers_are_the_pictures_of_the_first_level() {
        let dir = chora_kit::testing::TempDir::unmade("chora-desk-walls");
        std::fs::create_dir_all(dir.join("sub")).expect("a directory");
        for name in ["b.PNG", "a.svg", "c.jpg", "d.txt", "sub/e.png"] {
            std::fs::write(dir.join(name), "").expect("a file");
        }
        for i in 0..25 {
            std::fs::write(dir.join(format!("z{i:02}.png")), "").expect("a file");
        }
        let found = files(&[dir.to_path_buf(), dir.join("missing")]);
        assert_eq!(found.len(), MAX_WALLPAPERS);
        assert_eq!(
            found[..3],
            [dir.join("a.svg"), dir.join("b.PNG"), dir.join("c.jpg")]
        );
        let _ = std::fs::remove_dir_all(dir);
    }
}
