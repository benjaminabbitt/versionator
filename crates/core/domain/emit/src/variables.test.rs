use versionator_stamp::{HashLengths, UtcDateTime};
use versionator_version::Version;

use super::*;
use crate::{Context, Deprecated, Template};

fn build_time() -> UtcDateTime {
    UtcDateTime::new(2026, 11, 27, 14, 30, 5).unwrap()
}

fn facts() -> Facts {
    Facts {
        hash: "abc1234def5678901234567890123456789012ab".to_string(),
        branch: "feature/x".to_string(),
        commits_since_tag: Some(12),
        uncommitted_changes: 0,
        version_source_hash: "5555555555555555555555555555555555555555".to_string(),
        commit_author: "Ada".to_string(),
        commit_author_email: "ada@example.com".to_string(),
        commit_date: Some(UtcDateTime::new(2026, 1, 2, 3, 4, 5).unwrap()),
        on_tag: false,
        tag_name: String::new(),
    }
}

fn inputs<'a>(version: &'a Version, facts: Option<&'a Facts>) -> Inputs<'a> {
    Inputs {
        version,
        prefix: "v",
        prerelease: None,
        metadata: None,
        facts,
        build: build_time(),
        hash_lengths: HashLengths::default(),
        custom: &[],
    }
}

fn get(context: &Context, name: &str) -> String {
    let rendered = Template::parse(&format!("{{{{{name}}}}}"))
        .unwrap()
        .render(context)
        .unwrap();
    rendered.text
}

#[test]
fn test_the_version_parts_are_variables() {
    let version = Version::parse("1.2.3-alpha.5+b.1").unwrap();
    let c = variables(&inputs(&version, None));
    assert_eq!(get(&c, "major"), "1");
    assert_eq!(get(&c, "minor"), "2");
    assert_eq!(get(&c, "patch"), "3");
    assert_eq!(get(&c, "revision"), "");
    assert_eq!(get(&c, "major_minor_patch"), "1.2.3");
    assert_eq!(get(&c, "major_minor"), "1.2");
    assert_eq!(get(&c, "prefix"), "v");
    assert_eq!(get(&c, "prerelease"), "alpha.5");
    assert_eq!(get(&c, "prerelease_with_dash"), "-alpha.5");
    assert_eq!(get(&c, "prerelease_label"), "alpha");
    assert_eq!(get(&c, "prerelease_number"), "5");
    assert_eq!(get(&c, "metadata"), "b.1");
    assert_eq!(get(&c, "metadata_with_plus"), "+b.1");
}

#[test]
fn test_a_four_part_version_has_a_revision_and_a_core_with_it() {
    let version = Version::parse("1.2.3.4").unwrap();
    let c = variables(&inputs(&version, None));
    assert_eq!(get(&c, "revision"), "4");
    assert_eq!(get(&c, "major_minor_patch"), "1.2.3.4");
}

#[test]
fn test_no_prerelease_or_metadata_renders_empty_without_a_dash_or_plus() {
    let version = Version::parse("1.2.3").unwrap();
    let c = variables(&inputs(&version, None));
    for name in [
        "prerelease",
        "prerelease_with_dash",
        "prerelease_label",
        "prerelease_number",
        "metadata",
        "metadata_with_plus",
    ] {
        assert_eq!(get(&c, name), "", "{name}");
    }
}

#[test]
fn test_a_prerelease_with_no_number_has_no_number() {
    let version = Version::parse("1.2.3-alpha").unwrap();
    assert_eq!(
        get(&variables(&inputs(&version, None)), "prerelease_number"),
        ""
    );
    let negative = Version::parse("1.2.3-rc.-5").unwrap();
    assert_eq!(
        get(&variables(&inputs(&negative, None)), "prerelease_number"),
        ""
    );
}

#[test]
fn test_the_stamps_prerelease_and_metadata_override_the_versions() {
    let version = Version::parse("1.2.3-old+old").unwrap();
    let mut i = inputs(&version, None);
    i.prerelease = Some("dev.5");
    i.metadata = Some("dirty");
    let c = variables(&i);
    assert_eq!(get(&c, "prerelease"), "dev.5");
    assert_eq!(get(&c, "prerelease_with_dash"), "-dev.5");
    assert_eq!(get(&c, "metadata_with_plus"), "+dirty");
    i.prerelease = Some("");
    i.metadata = Some("");
    let c = variables(&i);
    assert_eq!(get(&c, "prerelease_with_dash"), "");
    assert_eq!(get(&c, "metadata_with_plus"), "");
}

#[test]
fn test_the_git_variables_come_from_the_facts() {
    let version = Version::parse("1.2.3").unwrap();
    let facts = facts();
    let c = variables(&inputs(&version, Some(&facts)));
    assert_eq!(get(&c, "hash"), "abc1234def5678901234567890123456789012ab");
    assert_eq!(get(&c, "short_hash"), "abc1234");
    assert_eq!(get(&c, "medium_hash"), "abc1234def56");
    assert_eq!(get(&c, "branch_name"), "feature/x");
    assert_eq!(get(&c, "escaped_branch_name"), "feature-x");
    assert_eq!(get(&c, "commits_since_tag"), "12");
    assert_eq!(get(&c, "build_number"), "12");
    assert_eq!(get(&c, "build_number_padded"), "0012");
    assert_eq!(
        get(&c, "version_source_hash"),
        "5555555555555555555555555555555555555555"
    );
    assert_eq!(get(&c, "tag.name"), "");
    assert_eq!(get(&c, "on_tag"), "false");
}

#[test]
fn test_outside_a_repository_the_git_variables_are_empty() {
    let version = Version::parse("1.2.3").unwrap();
    let c = variables(&inputs(&version, None));
    for name in [
        "hash",
        "short_hash",
        "medium_hash",
        "branch_name",
        "escaped_branch_name",
        "commits_since_tag",
        "build_number",
        "build_number_padded",
        "version_source_hash",
        "tag.name",
        "commit.author",
        "commit.date",
    ] {
        assert_eq!(get(&c, name), "", "{name}");
    }
    assert_eq!(get(&c, "uncommitted_changes"), "0");
    assert_eq!(get(&c, "dirty"), "");
    assert_eq!(get(&c, "on_tag"), "false");
}

#[test]
fn test_no_tag_leaves_the_commit_count_empty() {
    let version = Version::parse("1.2.3").unwrap();
    let mut facts = facts();
    facts.commits_since_tag = None;
    let c = variables(&inputs(&version, Some(&facts)));
    assert_eq!(get(&c, "commits_since_tag"), "");
    assert_eq!(get(&c, "build_number_padded"), "");
}

#[test]
fn test_a_dirty_tree_sets_dirty_and_the_dotted_datetime() {
    let version = Version::parse("1.2.3").unwrap();
    let mut facts = facts();
    facts.uncommitted_changes = 3;
    let c = variables(&inputs(&version, Some(&facts)));
    assert_eq!(get(&c, "uncommitted_changes"), "3");
    assert_eq!(get(&c, "dirty"), "dirty");
    let clean = variables(&inputs(&version, Some(&self::facts())));
    assert_eq!(get(&clean, "uncommitted_changes"), "0");
    assert_eq!(get(&clean, "dirty"), "");
}

#[test]
fn test_on_tag_is_a_bool_a_section_can_test() {
    let version = Version::parse("1.2.3").unwrap();
    let mut facts = facts();
    facts.on_tag = true;
    facts.tag_name = "v1.2.3".to_string();
    let c = variables(&inputs(&version, Some(&facts)));
    let template =
        Template::parse("{{#on_tag}}release {{tag.name}}{{/on_tag}}{{^on_tag}}build{{/on_tag}}")
            .unwrap();
    assert_eq!(template.render(&c).unwrap().text, "release v1.2.3");
    assert_eq!(get(&c, "on_tag"), "true");
}

#[test]
fn test_the_commit_variables_are_a_dotted_group() {
    let version = Version::parse("1.2.3").unwrap();
    let facts = facts();
    let c = variables(&inputs(&version, Some(&facts)));
    assert_eq!(get(&c, "commit.author"), "Ada");
    assert_eq!(get(&c, "commit.author_email"), "ada@example.com");
    assert_eq!(get(&c, "commit.date"), "2026-01-02T03:04:05Z");
    assert_eq!(get(&c, "commit.date_short"), "2026-01-02");
    assert_eq!(get(&c, "commit.year"), "2026");
    assert_eq!(get(&c, "commit.month"), "01");
    assert_eq!(get(&c, "commit.day"), "02");
}

#[test]
fn test_the_build_variables_are_a_dotted_group() {
    let version = Version::parse("1.2.3").unwrap();
    let c = variables(&inputs(&version, None));
    assert_eq!(get(&c, "build.date_time_utc"), "2026-11-27T14:30:05Z");
    assert_eq!(get(&c, "build.date_utc"), "2026-11-27");
    assert_eq!(get(&c, "build.year"), "2026");
    assert_eq!(get(&c, "build.month"), "11");
    assert_eq!(get(&c, "build.day"), "27");
}

#[test]
fn test_custom_variables_are_set_by_their_exact_name_and_may_override() {
    let version = Version::parse("1.2.3").unwrap();
    let custom = [
        ("Environment".to_string(), "staging".to_string()),
        ("major".to_string(), "X".to_string()),
    ];
    let mut i = inputs(&version, None);
    i.custom = &custom;
    let c = variables(&i);
    assert_eq!(get(&c, "Environment"), "staging");
    assert_eq!(get(&c, "major"), "X");
}

#[test]
fn test_every_old_pascal_case_name_is_a_deprecated_alias_of_a_current_one() {
    let version = Version::parse("1.2.3-rc.1").unwrap();
    let facts = facts();
    let c = variables(&inputs(&version, Some(&facts)));
    for (old, new) in ALIASES {
        let old_text = Template::parse(&format!("{{{{{old}}}}}"))
            .unwrap()
            .render(&c)
            .unwrap();
        let new_text = Template::parse(&format!("{{{{{new}}}}}"))
            .unwrap()
            .render(&c)
            .unwrap();
        assert_eq!(old_text.text, new_text.text, "{old} -> {new}");
        assert_eq!(
            old_text.deprecated,
            vec![Deprecated {
                old: old.to_string(),
                new: new.to_string()
            }],
            "{old}"
        );
        assert!(new_text.deprecated.is_empty(), "{new}");
    }
    assert_eq!(ALIASES.len(), 39);
}

#[test]
fn test_the_alias_table_names_every_variable_the_go_build_had() {
    let go = [
        "Major",
        "Minor",
        "Patch",
        "MajorMinorPatch",
        "MajorMinor",
        "Prefix",
        "PreRelease",
        "PreReleaseWithDash",
        "PreReleaseLabel",
        "PreReleaseNumber",
        "Metadata",
        "MetadataWithPlus",
        "Hash",
        "ShortHash",
        "MediumHash",
        "BranchName",
        "EscapedBranchName",
        "CommitsSinceTag",
        "BuildNumber",
        "BuildNumberPadded",
        "UncommittedChanges",
        "Dirty",
        "VersionSourceHash",
        "CommitAuthor",
        "CommitUser",
        "CommitAuthorEmail",
        "CommitUserEmail",
        "CommitDate",
        "CommitDateTime",
        "CommitDateShort",
        "CommitYear",
        "CommitMonth",
        "CommitDay",
        "BuildDateTimeUTC",
        "BuildDateUTC",
        "BuildYear",
        "BuildMonth",
        "BuildDay",
        "Revision",
    ];
    for name in go {
        assert!(ALIASES.iter().any(|(old, _)| *old == name), "{name}");
    }
}

#[test]
fn test_a_deprecated_name_is_reported_once_however_often_it_is_used() {
    let version = Version::parse("1.2.3").unwrap();
    let c = variables(&inputs(&version, None));
    let rendered = Template::parse("{{Major}}{{Major}}{{Minor}}{{major}}")
        .unwrap()
        .render(&c)
        .unwrap();
    assert_eq!(rendered.text, "1121");
    assert_eq!(
        rendered.deprecated,
        vec![
            Deprecated {
                old: "Major".to_string(),
                new: "major".to_string()
            },
            Deprecated {
                old: "Minor".to_string(),
                new: "minor".to_string()
            },
        ]
    );
}

#[test]
fn test_a_custom_variable_named_like_an_old_name_wins_over_the_alias() {
    let version = Version::parse("1.2.3").unwrap();
    let custom = [("Major".to_string(), "mine".to_string())];
    let mut i = inputs(&version, None);
    i.custom = &custom;
    let rendered = Template::parse("{{Major}}")
        .unwrap()
        .render(&variables(&i))
        .unwrap();
    assert_eq!(rendered.text, "mine");
    assert!(rendered.deprecated.is_empty());
}

#[test]
fn test_an_old_name_inside_a_section_is_an_alias_too() {
    let version = Version::parse("1.2.3").unwrap();
    let mut facts = facts();
    facts.uncommitted_changes = 1;
    let c = variables(&inputs(&version, Some(&facts)));
    let rendered = Template::parse("{{#Dirty}}d{{/Dirty}}")
        .unwrap()
        .render(&c)
        .unwrap();
    assert_eq!(rendered.text, "d");
    assert_eq!(
        rendered.deprecated,
        vec![Deprecated {
            old: "Dirty".to_string(),
            new: "dirty".to_string()
        }]
    );
}

#[test]
fn test_the_datetimes_are_rfc_3339_and_there_is_one_form() {
    let version = Version::parse("1.2.3").unwrap();
    let facts = facts();
    let c = variables(&inputs(&version, Some(&facts)));
    assert_eq!(get(&c, "build.date_time_utc"), "2026-11-27T14:30:05Z");
    assert_eq!(get(&c, "commit.date"), "2026-01-02T03:04:05Z");
    for gone in [
        "date_time_dirty",
        "commit.date_compact",
        "build.date_time_compact",
        "build.date_time_iso_basic",
    ] {
        let error = Template::parse(&format!("{{{{{gone}}}}}"))
            .unwrap()
            .render(&c)
            .unwrap_err();
        assert!(
            matches!(error, crate::Error::UnknownVariable { .. }),
            "{gone}"
        );
    }
}

#[test]
fn test_the_hash_lengths_are_an_input() {
    let version = Version::parse("1.2.3").unwrap();
    let facts = facts();
    let mut i = inputs(&version, Some(&facts));
    i.hash_lengths = HashLengths::new(10, 20).unwrap();
    let c = variables(&i);
    assert_eq!(get(&c, "short_hash"), "abc1234def");
    assert_eq!(get(&c, "medium_hash"), "abc1234def5678901234");
    assert_eq!(get(&c, "hash"), "abc1234def5678901234567890123456789012ab");
}
