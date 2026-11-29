use std::cmp::Ordering;

use versionator_version::Version;

use super::*;
use crate::{Condition, Error, Rule, Target, Template, UtcDateTime};

const HASH: &str = "abc1234def5678901234567890123456789012ab";

fn state(on_tag: bool, dirty: bool, commits_since: u64) -> RepoState {
    RepoState {
        on_tag,
        dirty,
        commits_since,
        hash: HASH.to_string(),
        branch: Some("main".to_string()),
        datetime: UtcDateTime::new(2026, 11, 27, 14, 30, 0).unwrap(),
        latest_tag: Some("v1.2.3".to_string()),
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
fn test_commits_past_the_tag_target_the_next_patch_as_dev() {
    assert_eq!(
        text("1.2.3", &state(false, false, 5)),
        "v1.2.4-dev.5.gabc1234"
    );
}

#[test]
fn test_a_dirty_tree_adds_the_datetime_and_the_dirty_marker() {
    assert_eq!(
        text("1.2.3", &state(false, true, 5)),
        "v1.2.4-dev.5.gabc1234.20261127T143000+dirty"
    );
}

#[test]
fn test_a_dirty_tree_on_the_tag_is_treated_like_ahead() {
    assert_eq!(
        text("1.2.3", &state(true, true, 0)),
        "v1.2.4-dev.0.gabc1234.20261127T143000+dirty"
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
fn test_a_declared_prerelease_gets_identifiers_after_it_and_no_new_target() {
    assert_eq!(text("1.3.0-rc.1", &state(true, false, 0)), "v1.3.0-rc.1");
    assert_eq!(
        text("1.3.0-rc.1", &state(false, false, 3)),
        "v1.3.0-rc.1.gabc1234"
    );
    assert_eq!(
        text("1.3.0-rc.1", &state(false, true, 3)),
        "v1.3.0-rc.1.gabc1234.20261127T143000+dirty"
    );
    assert_eq!(
        text("1.3.0-rc.1", &state(true, true, 0)),
        "v1.3.0-rc.1.gabc1234.20261127T143000+dirty"
    );
}

#[test]
fn test_declared_metadata_stays_and_the_dirty_marker_follows_it() {
    assert_eq!(
        text("1.2.3+b", &state(false, false, 2)),
        "v1.2.4-dev.2.gabc1234+b"
    );
    assert_eq!(
        text("1.2.3+b", &state(false, true, 2)),
        "v1.2.4-dev.2.gabc1234.20261127T143000+b.dirty"
    );
    assert_eq!(text("1.2.3+b", &state(true, false, 0)), "v1.2.3+b");
}

#[test]
fn test_a_four_part_version_targets_its_next_patch_with_the_revision_reset() {
    assert_eq!(
        text("1.2.3.4", &state(false, false, 1)),
        "v1.2.4.0-dev.1.gabc1234"
    );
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
            found: "v".to_string()
        }]
    );
}

#[test]
fn test_a_prefixed_version_alone_keeps_its_prefix_and_warns() {
    let declared = Version::parse("V1.2.3").unwrap();
    let stamped = stamp(&declared, None, None, &Template::default()).unwrap();
    assert_eq!(stamped.text(), "V1.2.3");
    assert_eq!(
        stamped.warnings,
        vec![Warning::PrefixedVersion {
            found: "V".to_string()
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
fn test_a_user_may_remove_the_dirty_rule() {
    let mut rules = Template::default().rules().to_vec();
    rules.retain(|rule| rule.target() != Target::Metadata);
    let template = Template::from_rules(rules).unwrap();
    let declared = Version::parse("1.2.3").unwrap();
    let stamped = stamp(
        &declared,
        Some("v"),
        Some(&state(false, true, 5)),
        &template,
    )
    .unwrap();
    assert_eq!(stamped.text(), "v1.2.4-dev.5.gabc1234.20261127T143000");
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
        "2.0.0-rc.1.bfeature-x+n7"
    );
    let mut on_release = state(false, false, 7);
    on_release.branch = Some("release/2".to_string());
    assert_eq!(
        stamp(&declared, None, Some(&on_release), &template)
            .unwrap()
            .text(),
        "2.0.0-rc.1.rel+n7"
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
    let declared = Version::parse("1.0.0-x").unwrap();
    let stamped = stamp(&declared, None, Some(&state(false, false, 9)), &template).unwrap();
    assert_eq!(
        stamped.text(),
        format!("1.0.0-x.h{HASH}.sabc1234.mabc1234def56.d20261127T143000.c9.tv1.2.3")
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
    let declared = Version::parse("1.0.0-x").unwrap();
    let mut detached = state(false, false, 3);
    detached.branch = None;
    detached.latest_tag = None;
    assert_eq!(
        stamp(&declared, None, Some(&detached), &template)
            .unwrap()
            .text(),
        "1.0.0-x.a.3"
    );
}

#[test]
fn test_a_rendered_identifier_is_held_to_semver() {
    let template =
        Template::from_rules(vec![Rule::new(vec![], Target::Prerelease, "a_b")]).unwrap();
    let declared = Version::parse("1.0.0-x").unwrap();
    let result = stamp(&declared, None, Some(&state(false, false, 1)), &template);
    assert!(
        matches!(result, Err(Error::InvalidIdentifier { ref value, .. }) if value == "a_b"),
        "{result:?}"
    );
}

#[test]
fn test_a_numeric_prerelease_identifier_has_no_leading_zero_but_metadata_may() {
    let declared = Version::parse("1.0.0-x").unwrap();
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
        "1.0.0-x+0123456"
    );
}

#[test]
fn test_an_empty_segment_is_an_empty_identifier() {
    let template =
        Template::from_rules(vec![Rule::new(vec![], Target::Prerelease, "a..b")]).unwrap();
    let declared = Version::parse("1.0.0-x").unwrap();
    assert!(matches!(
        stamp(&declared, None, Some(&state(false, false, 1)), &template),
        Err(Error::InvalidIdentifier { .. })
    ));
}

#[test]
fn test_with_no_tag_at_all_the_count_is_whatever_the_state_says() {
    let mut untagged = state(false, false, 12);
    untagged.latest_tag = None;
    assert_eq!(text("0.0.1", &untagged), "v0.0.2-dev.12.gabc1234");
}

#[test]
fn test_short_and_medium_hashes_are_the_first_seven_and_twelve_characters() {
    let state = state(false, false, 1);
    assert_eq!(state.short_hash(), "abc1234");
    assert_eq!(state.medium_hash(), "abc1234def56");
    let mut short = state.clone();
    short.hash = "abc".to_string();
    assert_eq!((short.short_hash(), short.medium_hash()), ("abc", "abc"));
}

#[test]
fn test_the_escaped_branch_replaces_slashes_with_dashes() {
    let mut s = state(false, false, 1);
    s.branch = Some("feature/a/b".to_string());
    assert_eq!(s.escaped_branch(), "feature-a-b");
    s.branch = None;
    assert_eq!(s.escaped_branch(), "");
}
