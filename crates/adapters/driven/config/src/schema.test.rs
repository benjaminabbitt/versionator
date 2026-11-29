use super::*;

fn empty() -> ConfigV0 {
    ConfigV0::default()
}

fn migrated(old: ConfigV0) -> ConfigV1 {
    ConfigV1::from(old)
}

#[test]
fn test_the_migrated_file_is_at_schema_version_1() {
    assert_eq!(migrated(ConfigV0::default()).schema_version, 1);
}

#[test]
fn test_the_prefix_and_custom_variables_carry_over() {
    let old = ConfigV0 {
        prefix: Some("v".to_string()),
        custom: BTreeMap::from([("Env".to_string(), "dev".to_string())]),
        ..ConfigV0::default()
    };
    let new = migrated(old);
    assert_eq!(new.prefix.as_deref(), Some("v"));
    assert_eq!(new.custom["Env"], "dev");
}

#[test]
fn test_the_old_hash_length_becomes_the_short_length() {
    let mut old = empty();
    old.metadata.git.hash_length = Some(9);
    let new = migrated(old);
    assert_eq!(new.git.hash.short_length.as_deref(), Some("9"));
    assert_eq!(new.git.hash.medium_length, None);
}

#[test]
fn test_ignore_untracked_becomes_the_word_valued_counts() {
    for (ignore, counts) in [(true, "tracked"), (false, "all")] {
        let mut old = empty();
        old.dirty.ignore_untracked = Some(ignore);
        assert_eq!(migrated(old).dirty.counts.as_deref(), Some(counts));
    }
    assert_eq!(migrated(ConfigV0::default()).dirty.counts, None);
}
