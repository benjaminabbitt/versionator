use versionator_stamp::{Condition, Target};

use super::*;
use crate::schema::{ConfigV1, DirtyV1, RuleV1};

fn empty() -> ConfigV1 {
    ConfigV1::default()
}

fn settings(config: ConfigV1) -> Result<Settings, Error> {
    settings_of(config, "/p/.versionator.yaml")
}

#[test]
fn test_an_empty_file_is_every_default() {
    assert_eq!(settings(ConfigV1::default()).unwrap(), Settings::default());
}

#[test]
fn test_the_prefix_and_the_custom_variables_are_the_files() {
    let mut config = empty();
    config.prefix = Some("rel-".to_string());
    config.custom.insert("B".to_string(), "2".to_string());
    config.custom.insert("A".to_string(), "1".to_string());
    let got = settings(config).unwrap();
    assert_eq!(got.prefix.as_deref(), Some("rel-"));
    assert_eq!(
        got.custom,
        [
            ("A".to_string(), "1".to_string()),
            ("B".to_string(), "2".to_string())
        ]
    );
}

#[test]
fn test_dirty_counts_is_all_or_tracked() {
    for (word, counts) in [("all", DirtyCounts::All), ("tracked", DirtyCounts::Tracked)] {
        let config = ConfigV1 {
            dirty: DirtyV1 {
                counts: Some(word.to_string()),
            },
            ..ConfigV1::default()
        };
        assert_eq!(settings(config).unwrap().dirty, counts);
    }
}

#[test]
fn test_an_unknown_dirty_counts_is_refused_naming_the_key_and_the_choices() {
    let config = ConfigV1 {
        dirty: DirtyV1 {
            counts: Some("none".to_string()),
        },
        ..ConfigV1::default()
    };
    assert_eq!(
        settings(config).unwrap_err(),
        Error::InvalidValue {
            path: "/p/.versionator.yaml".to_string(),
            key: "dirty.counts",
            value: "none".to_string(),
            allowed: "all, tracked",
        }
    );
}

#[test]
fn test_pre_1_0_is_unstable_or_strict_and_anything_else_is_refused() {
    let mut config = empty();
    config.bump.pre_1_0 = Some("strict".to_string());
    assert_eq!(settings(config.clone()).unwrap().pre_1_0, Pre1_0::Strict);
    config.bump.pre_1_0 = Some("loose".to_string());
    assert!(matches!(
        settings(config).unwrap_err(),
        Error::InvalidValue {
            key: "bump.pre_1_0",
            ..
        }
    ));
}

#[test]
fn test_the_hash_lengths_are_read_and_default_separately() {
    let mut config = empty();
    config.git.hash.short_length = Some("10".to_string());
    let got = settings(config.clone()).unwrap().hash_lengths;
    assert_eq!((got.short(), got.medium()), (10, 12));
    config.git.hash.medium_length = Some("20".to_string());
    let got = settings(config).unwrap().hash_lengths;
    assert_eq!((got.short(), got.medium()), (10, 20));
}

#[test]
fn test_a_hash_length_that_is_not_a_number_is_refused() {
    let mut config = empty();
    config.git.hash.short_length = Some("long".to_string());
    assert!(matches!(
        settings(config).unwrap_err(),
        Error::InvalidNumber {
            key: "git.hash.short_length",
            ..
        }
    ));
}

#[test]
fn test_hash_lengths_out_of_range_are_the_stamps_refusal() {
    let mut config = empty();
    config.git.hash.short_length = Some("80".to_string());
    assert!(matches!(
        settings(config).unwrap_err(),
        Error::Settings { .. }
    ));
}

#[test]
fn test_an_empty_metadata_list_drops_the_default_rules() {
    let mut config = empty();
    config.stamp.metadata = Some(vec![]);
    assert!(settings(config).unwrap().template.rules().is_empty());
}

#[test]
fn test_given_rules_replace_only_their_own_target_s_defaults() {
    let mut config = empty();
    config.stamp.prerelease = Some(vec![RuleV1 {
        when: vec!["branch:feature/*".to_string()],
        value: "{branch}".to_string(),
    }]);
    let rules = settings(config).unwrap().template;
    let rules = rules.rules();
    assert_eq!(rules[0].target(), Target::Prerelease);
    assert_eq!(
        rules[0].when(),
        [Condition::Branch("feature/*".to_string())]
    );
    assert_eq!(rules.len(), 1 + Template::default().rules().len());
}

#[test]
fn test_a_condition_that_is_not_one_is_the_stamps_refusal() {
    let mut config = empty();
    config.stamp.metadata = Some(vec![RuleV1 {
        when: vec!["sometimes".to_string()],
        value: "x".to_string(),
    }]);
    assert!(matches!(
        settings(config).unwrap_err(),
        Error::Settings { .. }
    ));
}

#[test]
fn test_a_placeholder_that_names_nothing_is_the_stamps_refusal() {
    let mut config = empty();
    config.stamp.metadata = Some(vec![RuleV1 {
        when: vec![],
        value: "{nope}".to_string(),
    }]);
    assert!(matches!(
        settings(config).unwrap_err(),
        Error::Settings { .. }
    ));
}

#[test]
fn test_release_branch_is_create_or_none_and_the_templates_default_to_the_gos() {
    let mut config = empty();
    config.release.branch = Some("none".to_string());
    config.release.tag_template = Some("t-{{MajorMinorPatch}}".to_string());
    let release = settings(config).unwrap().release;
    assert!(!release.branch);
    assert_eq!(release.tag_template, "t-{{MajorMinorPatch}}");
    assert_eq!(release.branch_prefix, "release/");
    assert_eq!(release.branch_template, "{{branch_prefix}}{{tag}}");
    assert!(settings(empty()).unwrap().release.branch);
}

#[test]
fn test_a_release_branch_that_is_neither_create_nor_none_is_refused() {
    let mut config = empty();
    config.release.branch = Some("always".to_string());
    assert!(matches!(
        settings(config).unwrap_err(),
        Error::InvalidValue {
            key: "release.branch",
            ..
        }
    ));
}

#[test]
fn test_updates_are_carried_into_the_settings_in_order() {
    let mut config = empty();
    config.updates = vec![
        crate::schema::UpdateV1 {
            file: "a.json".to_string(),
            path: "version".to_string(),
            template: "{{Major}}".to_string(),
            format: Some("json".to_string()),
        },
        crate::schema::UpdateV1 {
            file: "b.toml".to_string(),
            path: "package.version".to_string(),
            template: "{{Minor}}".to_string(),
            format: None,
        },
    ];
    let updates = settings(config).unwrap().updates;
    assert_eq!(updates.len(), 2);
    assert_eq!(updates[0].file, "a.json");
    assert_eq!(updates[0].format.as_deref(), Some("json"));
    assert_eq!(updates[1].path, "package.version");
}
