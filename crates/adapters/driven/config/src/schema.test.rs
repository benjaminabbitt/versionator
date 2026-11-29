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

fn go(text: &str) -> ConfigV0 {
    tidemark_yaml::Yaml::default().read(text).unwrap()
}

use tidemark_files::Loader;

#[test]
fn test_a_prerelease_template_becomes_an_unconditional_rule_with_the_new_placeholders() {
    let new = migrated(go(
        "prerelease:\n  template: \"alpha-{{CommitsSinceTag}}\"\n",
    ));
    assert_eq!(
        new.stamp.prerelease,
        Some(vec![RuleV1 {
            when: vec![],
            value: "alpha-{commits_since}".to_string()
        }])
    );
    assert_eq!(new.stamp.metadata, None);
    assert_eq!(new.notes, []);
}

#[test]
fn test_a_metadata_template_becomes_a_metadata_rule() {
    let new = migrated(go(
        "metadata:\n  template: \"{{BuildDateTimeCompact}}.{{ShortHash}}\"\n",
    ));
    assert_eq!(
        new.stamp.metadata.unwrap()[0].value,
        "{datetime}.{short_hash}"
    );
}

#[test]
fn test_a_variable_a_rule_cannot_hold_is_left_out_and_said() {
    let new = migrated(go(
        "prerelease:\n  template: \"x-{{CommitAuthor}}-{{ShortHash}}\"\n",
    ));
    assert_eq!(new.stamp.prerelease.unwrap()[0].value, "x--{short_hash}");
    assert_eq!(
        new.notes,
        [Note::TemplateUnrepresentable {
            key: "prerelease.template".to_string(),
            template: "x-{{CommitAuthor}}-{{ShortHash}}".to_string(),
            variables: "CommitAuthor".to_string(),
        }]
    );
}

#[test]
fn test_stable_is_dropped_and_said_for_each_key_that_had_it() {
    let new = migrated(go(
        "prerelease:\n  stable: true\nmetadata:\n  stable: false\n",
    ));
    assert_eq!(
        new.notes,
        [
            Note::StableDropped {
                key: "prerelease.stable".to_string()
            },
            Note::StableDropped {
                key: "metadata.stable".to_string()
            },
        ]
    );
    assert_eq!(new.stamp.prerelease, None);
}

#[test]
fn test_branch_versioning_becomes_not_branch_rules_over_the_main_branches() {
    let new = migrated(go(
        "branchVersioning:\n  enabled: true\n  mainBranches: [main, \"release/*\"]\n  prereleaseTemplate: \"{{EscapedBranchName}}\"\n",
    ));
    assert_eq!(
        new.stamp.prerelease,
        Some(vec![RuleV1 {
            when: vec![
                "not-branch:main".to_string(),
                "not-branch:release/*".to_string()
            ],
            value: "{branch}".to_string()
        }])
    );
    assert_eq!(new.notes, []);
}

#[test]
fn test_branch_versioning_defaults_are_the_gos() {
    let new = migrated(go("branchVersioning:\n  enabled: true\n"));
    let rule = &new.stamp.prerelease.unwrap()[0];
    assert_eq!(
        rule.when,
        [
            "not-branch:main",
            "not-branch:master",
            "not-branch:release/*"
        ]
    );
    assert_eq!(rule.value, "{branch}-{commits_since}");
}

#[test]
fn test_the_branch_mode_is_dropped_and_said() {
    let new = migrated(go("branchVersioning:\n  enabled: true\n  mode: append\n"));
    assert!(new.notes.contains(&Note::ModeDropped));
}

#[test]
fn test_disabled_branch_versioning_makes_no_rule_and_is_said() {
    let new = migrated(go("branchVersioning:\n  enabled: false\n"));
    assert_eq!(new.stamp.prerelease, None);
    assert_eq!(
        new.notes,
        [Note::KeyDropped {
            key: "branchVersioning".to_string()
        }]
    );
}

#[test]
fn test_updates_and_the_release_block_are_carried_through() {
    let new = migrated(go(
        "release:\n  createBranch: false\n  tagTemplate: \"t\"\n  branchPrefix: \"rel/\"\nupdates:\n  - file: package.json\n    path: version\n    template: \"{{MajorMinorPatch}}\"\n    format: json\n",
    ));
    assert_eq!(new.release.branch.as_deref(), Some("none"));
    assert_eq!(new.release.tag_template.as_deref(), Some("t"));
    assert_eq!(new.release.branch_prefix.as_deref(), Some("rel/"));
    assert_eq!(
        new.updates,
        [UpdateV1 {
            file: "package.json".to_string(),
            path: "version".to_string(),
            template: "{{MajorMinorPatch}}".to_string(),
            format: Some("json".to_string()),
        }]
    );
    let create = migrated(go("release:\n  createBranch: true\n"));
    assert_eq!(create.release.branch.as_deref(), Some("create"));
}

#[test]
fn test_logging_is_dropped_and_said() {
    let new = migrated(go("logging:\n  output: json\n"));
    assert_eq!(
        new.notes,
        [Note::KeyDropped {
            key: "logging.output".to_string()
        }]
    );
}

#[test]
fn test_either_branch_key_alone_with_versioning_off_is_said() {
    for text in [
        "branchVersioning:\n  mainBranches: [main]\n",
        "branchVersioning:\n  prereleaseTemplate: \"x\"\n",
    ] {
        let new = migrated(go(text));
        assert_eq!(
            new.notes,
            [Note::KeyDropped {
                key: "branchVersioning".to_string()
            }],
            "{text}"
        );
    }
    assert_eq!(migrated(go("prefix: v\n")).notes, []);
}
