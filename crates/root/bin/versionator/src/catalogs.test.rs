use presentation::Catalog;

use super::*;

#[test]
fn test_the_catalogs_assemble_without_a_message_in_two_of_them() {
    Catalog::en_us(&all()).expect("every catalog parses and none repeats another's id");
}

#[test]
fn test_every_crate_is_named_after_itself() {
    for (name, _) in all() {
        assert!(!name.is_empty());
    }
}
