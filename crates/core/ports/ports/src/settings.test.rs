use super::*;

#[test]
fn test_dirty_counts_are_words() {
    assert_eq!("all".parse(), Ok(DirtyCounts::All));
    assert_eq!("tracked".parse(), Ok(DirtyCounts::Tracked));
    assert_eq!("untracked".parse::<DirtyCounts>(), Err(()));
    assert_eq!(DirtyCounts::default(), DirtyCounts::All);
}

#[test]
fn test_the_defaults_are_the_documented_ones() {
    let settings = Settings::default();
    assert_eq!(settings.prefix, None);
    assert_eq!(settings.dirty, DirtyCounts::All);
    assert_eq!(settings.hash_lengths, HashLengths::default());
    assert_eq!(settings.template, Template::default());
    assert!(settings.custom.is_empty());
    assert_eq!(settings.pre_1_0, Pre1_0::Unstable);
}
