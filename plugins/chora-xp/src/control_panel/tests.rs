use super::*;
use crate::dialog::{
    Stroke,
    tests::{preview, theme},
};

fn open(view: View, theme: &Theme) -> ControlPanel {
    let art = theme.path("icons").to_string_lossy().into_owned();
    ControlPanel::new(view, &mut Icons::new([art]), [0, 0, 1280, 770])
}

fn click(panel: &mut ControlPanel, name: &str) -> Click<Ask> {
    panel.click(&Hit::Control(name.into(), [1, 1]), Instant::now())
}

fn names(panel: &ControlPanel, theme: &Theme) -> Vec<String> {
    let page = panel.page(theme);
    page.controls.into_iter().map(|c| c.name).collect()
}

/// A category opens its tasks, a task its dialog on the tab that it names
/// and an icon its dialog. A category without tasks opens its dialog at
/// once.
#[test]
fn a_category_leads_to_its_dialogs() {
    let (theme, cache) = theme("control-category");
    let mut panel = open(View::Categories, &theme);
    let opens = |setting, tab| Click::Own(Ask::Open(setting, tab));
    for (name, want) in [
        ("category-0", Click::Redraw),
        ("task-0", opens(Setting::Display, Some(1))),
        ("item-1", opens(Setting::Taskbar, None)),
        ("back", Click::Redraw),
        ("category-1", opens(Setting::Defaults, None)),
    ] {
        assert_eq!(click(&mut panel, name), want, "{name}");
    }
    let _ = std::fs::remove_dir_all(cache);
}

/// Back and Forward go between the categories and the last one, and take a
/// click only where they lead somewhere.
#[test]
fn back_and_forward_go_between_the_pages() {
    let (theme, cache) = theme("control-back");
    let mut panel = open(View::Categories, &theme);
    for (name, view, ways) in [
        ("category-0", View::Category(0), vec!["back"]),
        ("back", View::Categories, vec!["forward"]),
        ("forward", View::Category(0), vec!["back"]),
        ("switch", View::Classic, vec![]),
    ] {
        click(&mut panel, name);
        let mut shown = names(&panel, &theme);
        shown.retain(|n| n == "back" || n == "forward");
        assert_eq!(
            (panel.view, shown),
            (view, ways.iter().map(ToString::to_string).collect())
        );
    }
    let _ = std::fs::remove_dir_all(cache);
}

/// In the Classic View a click chooses an icon and a double click opens
/// it, as Enter does.
#[test]
fn a_double_click_opens_an_icon_of_the_classic_view() {
    let (theme, cache) = theme("control-classic");
    let mut panel = open(View::Categories, &theme);
    assert_eq!(click(&mut panel, "switch"), Click::Redraw);
    assert_eq!(panel.view, View::Classic);
    let settings: Vec<Setting> = panel.settings();
    let shown = names(&panel, &theme);
    let items = shown.iter().filter(|name| name.starts_with("item-"));
    assert_eq!(items.count(), settings.len(), "every dialog has an icon");
    let start = Instant::now();
    let hit = |i: usize| Hit::Control(format!("item-{i}"), [1, 1]);
    let after = |ms| start + Duration::from_millis(ms);
    assert_eq!(panel.click(&hit(1), after(0)), Click::Redraw);
    assert_eq!(panel.click(&hit(2), after(100)), Click::Redraw);
    assert_eq!(panel.click(&hit(2), after(900)), Click::Redraw, "too late");
    let opened = Click::Own(Ask::Open(settings[2].clone(), None));
    assert_eq!(panel.click(&hit(2), after(1100)), opened);
    let enter = Hit::Key("item-2".into(), Stroke::Press);
    assert_eq!(panel.click(&enter, after(5000)), opened);
    assert_eq!(panel.kept(), View::Classic);
    let _ = std::fs::remove_dir_all(cache);
}

/// The round button of a box folds it, and what was in it is gone.
#[test]
fn the_boxes_of_the_pane_fold() {
    let (theme, cache) = theme("control-fold");
    let mut panel = open(View::Categories, &theme);
    for (fold, link) in [("fold-0", "switch"), ("fold-1", "help")] {
        assert!(names(&panel, &theme).contains(&link.to_owned()));
        click(&mut panel, fold);
        assert!(!names(&panel, &theme).contains(&link.to_owned()), "{fold}");
    }
    let _ = std::fs::remove_dir_all(cache);
}

/// The menus list what the window can do, with a mark at the view that
/// shows.
#[test]
fn the_menus_name_the_view() {
    let (theme, cache) = theme("control-menus");
    let mut panel = open(View::Classic, &theme);
    let row = |title: &str, row| Entry::item(title, Act::Control(row));
    let Click::List(_, entries) = click(&mut panel, "menu-View") else {
        panic!("View opens no menu");
    };
    let want = [
        row("Category View", Row::Categories),
        row("Classic View", Row::Classic).checked(true),
    ];
    assert_eq!(entries, want);
    for (name, want) in [
        ("menu-File", row("Close", Row::Close)),
        ("menu-Help", row("Help and Support Center", Row::Help)),
    ] {
        let Click::List(_, entries) = click(&mut panel, name) else {
            panic!("{name} opens no menu");
        };
        assert_eq!(entries, [want]);
    }
    assert_eq!(click(&mut panel, "help"), Click::Own(Ask::Help));
    assert_eq!(click(&mut panel, "up"), Click::Own(Ask::Computer));
    assert_eq!(click(&mut panel, "search"), Click::Own(Ask::Search));
    let _ = std::fs::remove_dir_all(cache);
}

/// No text of the window ends in an ellipsis that it did not set itself,
/// and every icon of the look is there.
#[test]
fn the_views_look_like_xp() {
    let (mut theme, cache) = theme("control-look");
    let views = [
        (View::Categories, "control-categories"),
        (View::Category(0), "control-category"),
        (View::Category(3), "control-sounds"),
        (View::Classic, "control-classic"),
    ];
    for (view, name) in views {
        let mut panel = open(view, &theme);
        for icon in draw::ICONS {
            let files = [16, 24, 32].map(|size| panel.art.contains_key(&(icon.into(), size)));
            assert_eq!(files, [true; 3], "{icon}");
        }
        let page = panel.page(&theme);
        let pictures =
            (page.controls.iter()).flat_map(|c| [false, true].map(|hot| c.picture(hot, false)));
        for picture in pictures.chain(page.body.clone()) {
            let cut = crate::sheets::tests::clipped_text_findings(&theme, &picture);
            assert_eq!(cut, [""; 0], "{name}");
        }
        panel.dialog.create(&mut theme, "root", page);
        preview(&mut theme, &panel.dialog, name);
    }
    let _ = std::fs::remove_dir_all(cache);
}
