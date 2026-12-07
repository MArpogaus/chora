//! Unit tests of the click on the pane of a slot of the cylinder
//! (sh-79), on the fake core of `tests_construct`.

use crate::cube::{face_of, slots::pane_id};

/// sh-79: the pane of a slot is a group node over the fill of the slot;
/// a click on it lands on the group, which names its slot as the fill
/// does, so that the click turns the cylinder to the slot. The text
/// nodes in it let the pointer through.
#[test]
fn a_click_on_the_pane_of_a_slot_names_the_slot() {
    assert_eq!(face_of(&pane_id(4)), Some(4), "the pane group of slot 4");
    assert_eq!(face_of(&pane_id(11)), Some(11), "two digits");
    assert_eq!(face_of("construct-cube-fill-4"), Some(4), "the fill");
    assert_eq!(face_of(&format!("{}-title", pane_id(4))), None, "the title");
}
