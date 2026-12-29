use super::Recent;

fn open() -> Vec<String> {
    ["one", "two", "three"].map(String::from).to_vec()
}

fn used(order: &[&str]) -> Recent {
    let mut recent = Recent::default();
    for surface in order {
        recent.noted(surface);
    }
    recent
}

/// Alt+Tab, let go, and once more: between the last two windows.
#[test]
fn a_tab_goes_to_the_last_window_and_back() {
    let mut recent = used(&["one", "two", "three"]);
    assert_eq!(recent.step(&open(), Some("three"), 1).unwrap(), "two");
    recent.settle();
    assert_eq!(recent.step(&open(), Some("two"), 1).unwrap(), "three");
}

/// With Alt held each Tab goes one window further, whatever got the
/// keyboard on the way, and round at the end.
#[test]
fn with_alt_held_each_tab_goes_one_further() {
    let mut recent = used(&["one", "two", "three"]);
    for wanted in ["two", "one", "three"] {
        assert_eq!(recent.step(&open(), Some("three"), 1).unwrap(), wanted);
        recent.noted(wanted);
    }
    assert_eq!(recent.step(&open(), None, -1).unwrap(), "one");
    recent.settle();
    assert_eq!(recent.order, ["one", "three", "two"]);
}

/// Stood back, the first Tab goes to the window just left, and a window
/// that never had the keyboard comes last.
#[test]
fn from_the_room_the_first_tab_goes_to_the_latest() {
    let mut recent = used(&["two", "one"]);
    assert_eq!(recent.step(&open(), None, 1).unwrap(), "one");
    recent.settle();
    assert_eq!(recent.step(&open(), None, -1).unwrap(), "three");
}

/// A window that closed is no choice, and no window is none.
#[test]
fn a_closed_window_is_no_choice() {
    let mut recent = used(&["one", "gone", "two"]);
    assert_eq!(recent.step(&open(), Some("two"), 1).unwrap(), "one");
    assert_eq!(used(&["gone"]).step(&[], None, 1), None);
}
