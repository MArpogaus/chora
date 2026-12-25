//! The icon themes of XP, for the start menu, the title bars and the task
//! buttons.

/// The themes to search, in order, by the start of their directory name.
/// XP's own icons come from `WinXPSVG` or `WindowsXP`, when one is
/// installed; they come with suffixes such as
/// `WinXPSVG-plasma5up-scalable-icontheme-blackysgate.de`.
pub const THEMES: [&str; 7] = [
    "WinXPSVG",
    "WindowsXP",
    "Adwaita",
    "breeze",
    "Papirus",
    "Humanity",
    "hicolor",
];

/// The icons of a look that draws some of its own: those of an installed
/// icon theme of XP first, then the ones of the folder `drawn`, then any
/// other installed.
#[must_use]
pub fn with_drawn(drawn: &std::path::Path) -> chora_kit::icons::Icons {
    let drawn = std::path::absolute(drawn).unwrap_or_else(|_| drawn.into());
    let mut order = THEMES.map(String::from).to_vec();
    order.insert(2, drawn.display().to_string());
    chora_kit::icons::Icons::new(order)
}
