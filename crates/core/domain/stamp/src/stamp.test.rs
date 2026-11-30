use std::cmp::Ordering;

use versionator_version::Version;

use super::*;
use crate::{Condition, Error, Rule, Target, Template, UtcDateTime};

const HASH: &str = "abc1234def5678901234567890123456789012ab";

fn state(on_tag: bool, dirty: bool, commits_since: u64) -> RepoState {
    // reprise:accept-drift: a test fixture: the fake world's snapshot and the stamp tests' state are different crates' fixtures
    RepoState {
        on_tag,
        dirty,
        commits_since,
        hash: HASH.to_string(),
        branch: Some("main".to_string()),
        datetime: UtcDateTime::new(2026, 11, 27, 14, 30, 0).unwrap(),
        latest_tag: Some("v1.2.3".to_string()),
        latest_version: Some(Version::parse("1.2.3").unwrap()),
    }
}

fn text(declared: &str, state: &RepoState) -> String {
    let declared = Version::parse(declared).unwrap();
    stamp(&declared, Some("v"), Some(state), &Template::default())
        .unwrap()
        .text()
}

#[test]
fn test_on_a_tag_with_a_clean_tree_the_stamp_is_the_release() {
    assert_eq!(text("1.2.3", &state(true, false, 0)), "v1.2.3");
}

#[test]
fn test_commits_past_the_tag_target_the_next_patch_as_dev_with_the_commit_in_the_metadata() {
    assert_eq!(
        text("1.2.3", &state(false, false, 5)),
        "v1.2.4-dev.5+gabc1234"
    );
}
#[test]
fn test_a_dirty_tree_adds_the_datetime_to_the_metadata() {
    assert_eq!(
        text("1.2.3", &state(false, true, 5)),
        "v1.2.4-dev.5+gabc1234.20261127T143000Z"
    );
}
#[test]
fn test_a_dirty_tree_on_the_tag_counts_as_dev_zero() {
    assert_eq!(
        text("1.2.3", &state(true, true, 0)),
        "v1.2.4-dev.0+gabc1234.20261127T143000Z"
    );
}
#[test]
fn test_every_build_past_the_release_sorts_above_it() {
    let declared = Version::parse("1.2.3").unwrap();
    for state in [
        state(false, false, 5),
        state(false, true, 5),
        state(true, true, 0),
    ] {
        let stamped = stamp(&declared, Some("v"), Some(&state), &Template::default()).unwrap();
        assert_eq!(stamped.version.precedence_cmp(&declared), Ordering::Greater);
    }
}

#[test]
fn test_a_declared_prerelease_ahead_of_the_tag_keeps_its_identifiers_and_dev_follows_them() {
    assert_eq!(text("1.3.0-rc.1", &state(true, false, 0)), "v1.3.0-rc.1");
    assert_eq!(
        text("1.3.0-rc.1", &state(false, false, 3)),
        "v1.3.0-rc.1.dev.3+gabc1234"
    );
    assert_eq!(
        text("1.3.0-rc.1", &state(false, true, 3)),
        "v1.3.0-rc.1.dev.3+gabc1234.20261127T143000Z"
    );
    assert_eq!(
        text("1.3.0-rc.1", &state(true, true, 0)),
        "v1.3.0-rc.1.dev.0+gabc1234.20261127T143000Z"
    );
}
#[test]
fn test_declared_metadata_stays_and_the_commit_and_datetime_follow_it() {
    assert_eq!(
        text("1.2.3+b", &state(false, false, 2)),
        "v1.2.4-dev.2+b.gabc1234"
    );
    assert_eq!(
        text("1.2.3+b", &state(false, true, 2)),
        "v1.2.4-dev.2+b.gabc1234.20261127T143000Z"
    );
    assert_eq!(text("1.2.3+b", &state(true, false, 0)), "v1.2.3+b");
}
#[test]
fn test_a_four_part_version_targets_its_next_patch_with_the_revision_reset() {
    let mut tagged = state(false, false, 1);
    tagged.latest_tag = Some("v1.2.3.4".to_string());
    tagged.latest_version = Some(Version::parse("1.2.3.4").unwrap());
    assert_eq!(text("1.2.3.4", &tagged), "v1.2.4.0-dev.1+gabc1234");
}

#[test]
fn test_without_a_repository_the_stamp_is_the_declared_version() {
    let declared = Version::parse("1.2.3-rc.1+b").unwrap();
    let stamped = stamp(&declared, Some("v"), None, &Template::default()).unwrap();
    assert_eq!(stamped.text(), "v1.2.3-rc.1+b");
    assert_eq!(stamped.parts.core, "1.2.3");
    assert!(!stamped.parts.on_tag && !stamped.parts.dirty);
    assert_eq!(stamped.parts.commits_since, 0);
    assert_eq!(stamped.parts.hash, "");
    assert_eq!(stamped.parts.latest_tag, None);
}

#[test]
fn test_the_prefix_is_the_configured_one_and_never_doubled() {
    let declared = Version::parse("v1.2.3").unwrap();
    let release = state(true, false, 0);
    let configured = stamp(&declared, Some("v"), Some(&release), &Template::default()).unwrap();
    assert_eq!(configured.text(), "v1.2.3");
    assert_eq!(
        configured.warnings,
        vec![Warning::PrefixedVersion {
            found: "v".to_string(),
            bare: "1.2.3".to_string()
        }]
    );
}

#[test]
fn test_a_prefixed_version_with_no_configured_prefix_loses_it_and_warns_with_the_fix() {
    let declared = Version::parse("V1.2.3-rc.1+b").unwrap();
    let stamped = stamp(&declared, None, None, &Template::default()).unwrap();
    assert_eq!(stamped.text(), "1.2.3-rc.1+b");
    assert_eq!(
        stamped.warnings,
        vec![Warning::PrefixedVersion {
            found: "V".to_string(),
            bare: "1.2.3-rc.1+b".to_string()
        }]
    );
}

#[test]
fn test_a_configured_empty_prefix_means_none() {
    let declared = Version::parse("v1.2.3").unwrap();
    assert_eq!(
        stamp(&declared, Some(""), None, &Template::default())
            .unwrap()
            .text(),
        "1.2.3"
    );
    let bare = Version::parse("1.2.3").unwrap();
    let stamped = stamp(&bare, None, None, &Template::default()).unwrap();
    assert_eq!(stamped.text(), "1.2.3");
    assert!(stamped.warnings.is_empty());
    assert_eq!(
        stamp(&bare, Some("rel-"), None, &Template::default())
            .unwrap()
            .text(),
        "rel-1.2.3"
    );
}

#[test]
fn test_the_parts_are_the_facts_behind_the_stamp() {
    let declared = Version::parse("1.3.0-rc.1").unwrap();
    let stamped = stamp(
        &declared,
        Some("v"),
        Some(&state(false, true, 4)),
        &Template::default(),
    )
    .unwrap();
    assert_eq!(stamped.parts.core, "1.3.0");
    assert_eq!(stamped.parts.prerelease, "rc.1");
    assert!(!stamped.parts.on_tag);
    assert!(stamped.parts.dirty);
    assert_eq!(stamped.parts.hash, HASH);
    assert_eq!(stamped.parts.latest_tag.as_deref(), Some("v1.2.3"));
    assert_eq!(stamped.parts.commits_since, 4);
}

#[test]
fn test_a_user_may_remove_a_rule_or_add_one() {
    let default = Template::default();
    let mut rules = default.rules().to_vec();
    rules.retain(|rule| rule.value() != "{datetime}");
    let without_datetime = Template::from_rules(rules).unwrap();
    let declared = Version::parse("1.2.3").unwrap();
    let dirty = state(false, true, 5);
    assert_eq!(
        stamp(&declared, Some("v"), Some(&dirty), &without_datetime)
            .unwrap()
            .text(),
        "v1.2.4-dev.5+gabc1234"
    );
    let mut rules = default.rules().to_vec();
    rules.push(Rule::new(vec![Condition::Dirty], Target::Metadata, "dirty"));
    let with_word = Template::from_rules(rules).unwrap();
    assert_eq!(
        stamp(&declared, Some("v"), Some(&dirty), &with_word)
            .unwrap()
            .text(),
        "v1.2.4-dev.5+gabc1234.20261127T143000Z.dirty"
    );
}
#[test]
fn test_an_empty_template_adds_only_the_dev_target() {
    let template = Template::from_rules(vec![]).unwrap();
    let declared = Version::parse("1.2.3").unwrap();
    let stamped = stamp(
        &declared,
        Some("v"),
        Some(&state(false, true, 5)),
        &template,
    )
    .unwrap();
    assert_eq!(stamped.text(), "v1.2.4-dev.5");
}

#[test]
fn test_rules_run_in_order_and_each_holds_by_its_conditions() {
    let template = Template::from_rules(vec![
        Rule::new(
            vec![Condition::Branch("release/*".to_string())],
            Target::Prerelease,
            "rel",
        ),
        Rule::new(
            vec![
                Condition::NotBranch("release/*".to_string()),
                Condition::OffTag,
            ],
            Target::Prerelease,
            "b{branch}",
        ),
        Rule::new(vec![Condition::Clean], Target::Metadata, "n{commits_since}"),
    ])
    .unwrap();
    let declared = Version::parse("2.0.0-rc.1").unwrap();
    let mut on_feature = state(false, false, 7);
    on_feature.branch = Some("feature/x".to_string());
    assert_eq!(
        stamp(&declared, None, Some(&on_feature), &template)
            .unwrap()
            .text(),
        "2.0.0-rc.1.dev.7.bfeature-x+n7"
    );
    let mut on_release = state(false, false, 7);
    on_release.branch = Some("release/2".to_string());
    assert_eq!(
        stamp(&declared, None, Some(&on_release), &template)
            .unwrap()
            .text(),
        "2.0.0-rc.1.dev.7.rel+n7"
    );
}

#[test]
fn test_the_placeholders_render_the_state() {
    let template = Template::from_rules(vec![
        Rule::new(vec![], Target::Prerelease, "h{hash}"),
        Rule::new(vec![], Target::Prerelease, "s{short_hash}"),
        Rule::new(vec![], Target::Prerelease, "m{medium_hash}"),
        Rule::new(vec![], Target::Prerelease, "d{datetime}"),
        Rule::new(vec![], Target::Prerelease, "c{commits_since}"),
        Rule::new(vec![], Target::Prerelease, "t{latest_tag}"),
    ])
    .unwrap();
    let declared = Version::parse("9.0.0-x").unwrap();
    let stamped = stamp(&declared, None, Some(&state(false, false, 9)), &template).unwrap();
    assert_eq!(
        stamped.text(),
        format!("9.0.0-x.dev.9.h{HASH}.sabc1234.mabc1234def56.d20261127T143000Z.c9.tv1.2.3")
    );
}

#[test]
fn test_a_value_with_dots_is_several_identifiers_and_an_empty_render_adds_none() {
    let template = Template::from_rules(vec![
        Rule::new(vec![], Target::Prerelease, "a.{commits_since}"),
        Rule::new(vec![], Target::Prerelease, "{branch}"),
        Rule::new(vec![], Target::Metadata, "{latest_tag}"),
    ])
    .unwrap();
    let declared = Version::parse("9.0.0-x").unwrap();
    let mut detached = state(false, false, 3);
    detached.branch = None;
    detached.latest_tag = None;
    detached.latest_version = None;
    assert_eq!(
        stamp(&declared, None, Some(&detached), &template)
            .unwrap()
            .text(),
        "9.0.0-x.dev.3.a.3"
    );
}

#[test]
fn test_a_rendered_identifier_is_held_to_semver() {
    let template =
        Template::from_rules(vec![Rule::new(vec![], Target::Prerelease, "a_b")]).unwrap();
    let declared = Version::parse("9.0.0-x").unwrap();
    let result = stamp(&declared, None, Some(&state(false, false, 1)), &template);
    assert!(
        matches!(result, Err(Error::InvalidIdentifier { ref value, .. }) if value == "a_b"),
        "{result:?}"
    );
}

#[test]
fn test_a_numeric_prerelease_identifier_has_no_leading_zero_but_metadata_may() {
    let declared = Version::parse("9.0.0-x").unwrap();
    let mut zero_hash = state(false, false, 1);
    zero_hash.hash = "0123456789abcdef".to_string();
    let pre =
        Template::from_rules(vec![Rule::new(vec![], Target::Prerelease, "{short_hash}")]).unwrap();
    assert!(matches!(
        stamp(&declared, None, Some(&zero_hash), &pre),
        Err(Error::InvalidIdentifier { ref value, .. }) if value == "0123456"
    ));
    let meta =
        Template::from_rules(vec![Rule::new(vec![], Target::Metadata, "{short_hash}")]).unwrap();
    assert_eq!(
        stamp(&declared, None, Some(&zero_hash), &meta)
            .unwrap()
            .text(),
        "9.0.0-x.dev.1+0123456"
    );
}

#[test]
fn test_an_empty_segment_is_an_empty_identifier() {
    let template =
        Template::from_rules(vec![Rule::new(vec![], Target::Prerelease, "a..b")]).unwrap();
    let declared = Version::parse("9.0.0-x").unwrap();
    assert!(matches!(
        stamp(&declared, None, Some(&state(false, false, 1)), &template),
        Err(Error::InvalidIdentifier { .. })
    ));
}

#[test]
fn test_with_no_release_tag_the_count_is_from_the_root_commit() {
    let mut untagged = state(false, false, 42);
    untagged.latest_tag = None;
    untagged.latest_version = None;
    assert_eq!(text("0.1.0", &untagged), "v0.1.0-dev.42+gabc1234");
    untagged.dirty = true;
    assert_eq!(
        text("0.1.0", &untagged),
        "v0.1.0-dev.42+gabc1234.20261127T143000Z"
    );
    let declared = Version::parse("0.1.0").unwrap();
    assert!(
        stamp(&declared, Some("v"), Some(&untagged), &Template::default())
            .unwrap()
            .warnings
            .is_empty()
    );
    assert_eq!(
        text("0.1.0-rc.1", &untagged),
        "v0.1.0-rc.1.dev.42+gabc1234.20261127T143000Z"
    );
}
#[test]
fn test_a_tag_that_is_not_a_version_is_no_release_tag() {
    let mut odd = state(false, false, 3);
    odd.latest_tag = Some("nightly".to_string());
    odd.latest_version = None;
    assert_eq!(text("1.2.3", &odd), "v1.2.3-dev.3+gabc1234");
}
#[test]
fn test_a_version_ahead_of_the_latest_tag_is_its_own_target() {
    assert_eq!(
        text("1.3.0", &state(false, false, 5)),
        "v1.3.0-dev.5+gabc1234"
    );
    assert_eq!(
        text("1.3.0", &state(false, true, 5)),
        "v1.3.0-dev.5+gabc1234.20261127T143000Z"
    );
    let declared = Version::parse("1.3.0").unwrap();
    let stamped = stamp(
        &declared,
        Some("v"),
        Some(&state(false, false, 5)),
        &Template::default(),
    )
    .unwrap();
    assert!(stamped.warnings.is_empty());
    assert_eq!(
        text("1.2.4", &state(false, false, 1)),
        "v1.2.4-dev.1+gabc1234",
        "ahead by a patch"
    );
    assert_eq!(
        text("2.0.0-alpha.1", &state(false, false, 1)),
        "v2.0.0-alpha.1.dev.1+gabc1234"
    );
}

#[test]
fn test_a_version_not_ahead_of_the_tag_targets_the_tags_next_patch_with_a_warning() {
    let declared = Version::parse("1.2.0").unwrap();
    let behind = stamp(
        &declared,
        Some("v"),
        Some(&state(false, false, 5)),
        &Template::default(),
    )
    .unwrap();
    assert_eq!(behind.text(), "v1.2.4-dev.5+gabc1234");
    assert_eq!(
        behind.warnings,
        vec![Warning::BehindTag {
            version: "1.2.0".to_string(),
            tag: "v1.2.3".to_string()
        }]
    );
    let equal = Version::parse("1.2.3").unwrap();
    let same = stamp(
        &equal,
        Some("v"),
        Some(&state(false, false, 5)),
        &Template::default(),
    )
    .unwrap();
    assert_eq!(same.text(), "v1.2.4-dev.5+gabc1234");
    assert!(
        same.warnings.is_empty(),
        "equal is the normal case just after a release: no warning"
    );
    let release = stamp(
        &equal,
        Some("v"),
        Some(&state(true, false, 0)),
        &Template::default(),
    )
    .unwrap();
    assert!(release.warnings.is_empty(), "a release is not a target");
}

#[test]
fn test_a_declared_prerelease_below_the_tag_is_dropped_for_the_tags_next_patch() {
    assert_eq!(
        text("1.2.3-rc.1", &state(false, false, 2)),
        "v1.2.4-dev.2+gabc1234"
    );
}
#[test]
fn test_short_and_medium_hashes_are_the_first_seven_and_twelve_characters() {
    let state = state(false, false, 1);
    let lengths = HashLengths::default();
    assert_eq!(state.short_hash(lengths), "abc1234");
    assert_eq!(state.medium_hash(lengths), "abc1234def56");
    let mut short = state.clone();
    short.hash = "abc".to_string();
    assert_eq!(
        (short.short_hash(lengths), short.medium_hash(lengths)),
        ("abc", "abc")
    );
}

#[test]
fn test_the_escaped_branch_replaces_slashes_with_dashes() {
    let mut s = state(false, false, 1);
    s.branch = Some("feature/a/b".to_string());
    assert_eq!(s.escaped_branch(), "feature-a-b");
    s.branch = None;
    assert_eq!(s.escaped_branch(), "");
}

#[test]
fn test_the_hash_lengths_are_an_input() {
    assert_eq!(HashLengths::default(), HashLengths::new(7, 12).unwrap());
    assert_eq!(
        (
            HashLengths::default().short(),
            HashLengths::default().medium()
        ),
        (7, 12)
    );
    let template = Template::default().with_hash_lengths(HashLengths::new(10, 16).unwrap());
    assert_eq!(template.hash_lengths(), HashLengths::new(10, 16).unwrap());
    let declared = Version::parse("1.2.3").unwrap();
    let stamped = stamp(
        &declared,
        Some("v"),
        Some(&state(false, false, 5)),
        &template,
    )
    .unwrap();
    assert_eq!(stamped.text(), "v1.2.4-dev.5+gabc1234def");
    let medium = Template::from_rules(vec![Rule::new(
        vec![],
        Target::Prerelease,
        "m{medium_hash}",
    )])
    .unwrap()
    .with_hash_lengths(HashLengths::new(3, 9).unwrap());
    assert_eq!(
        stamp(&declared, Some("v"), Some(&state(true, false, 0)), &medium)
            .unwrap()
            .text(),
        "v1.2.3-mabc1234de"
    );
}

#[test]
fn test_hash_lengths_are_between_one_and_sixty_four_and_short_is_not_longer_than_medium() {
    for (short, medium) in [(0, 12), (7, 0), (13, 12), (7, 65), (65, 65)] {
        assert_eq!(
            HashLengths::new(short, medium),
            Err(Error::InvalidHashLength { short, medium }),
            "{short}/{medium}"
        );
    }
    assert!(HashLengths::new(1, 1).is_ok());
    assert!(HashLengths::new(40, 64).is_ok());
    assert!(HashLengths::new(64, 64).is_ok());
}

#[test]
fn test_the_warnings_are_coded_diagnostics_with_a_fix() {
    use coded_diagnostic::Diagnostic;
    let prefixed = Warning::PrefixedVersion {
        found: "v".to_string(),
        bare: "1.2.3".to_string(),
    };
    assert_eq!(prefixed.code(), "versionator-stamp-prefixed-version");
    let not_ahead = Warning::BehindTag {
        version: "1.2.0".to_string(),
        tag: "v1.2.3".to_string(),
    };
    assert_eq!(not_ahead.code(), "versionator-stamp-behind-tag");
}

#[test]
fn test_a_version_equal_to_a_prerelease_tag_goes_on_from_it() {
    let mut rc = state(false, false, 3);
    rc.latest_tag = Some("v1.3.0-rc.1".to_string());
    rc.latest_version = Some(Version::parse("1.3.0-rc.1").unwrap());
    let declared = Version::parse("1.3.0-rc.1").unwrap();
    let stamped = stamp(&declared, Some("v"), Some(&rc), &Template::default()).unwrap();
    assert_eq!(stamped.text(), "v1.3.0-rc.1.dev.3+gabc1234");
    assert!(stamped.warnings.is_empty());
    rc.latest_tag = Some("v1.3.0-rc.2".to_string());
    rc.latest_version = Some(Version::parse("1.3.0-rc.2").unwrap());
    let behind = stamp(&declared, Some("v"), Some(&rc), &Template::default()).unwrap();
    assert_eq!(behind.text(), "v1.3.1-dev.3+gabc1234");
    assert_eq!(behind.warnings.len(), 1);
}
