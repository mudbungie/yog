//! The judgment vocabulary: two rulings, and the word each is spelled by.

use super::*;

#[test]
fn a_ruling_spells_itself_the_same_way_both_directions() {
    for ruling in [Ruling::Pass, Ruling::Refuse] {
        assert_eq!(Ruling::of(ruling.word()), Some(ruling));
    }
    assert_eq!(Ruling::of("maybe"), None);
}

/// bl-42c7: the verdict is gone, so its word names nothing — a
/// `capability.yaml` row that still spells it is not a row.
#[test]
fn hold_is_not_a_ruling() {
    assert_eq!(Ruling::of("hold"), None);
}
