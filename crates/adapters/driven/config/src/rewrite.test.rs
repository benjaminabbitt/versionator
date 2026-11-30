use std::path::Path;

use coded_diagnostic::Diagnostic;
use file_system::{Fs, Rooted};
use versionator_ports::{ConfigEdit, ConfigEdits, ConfigStore, ConfigValue, ConfigWritten};

use super::*;
use crate::testing::project;

fn text(fs: &Rooted) -> String {
    fs.read_to_string(Path::new("/p/.versionator.yaml"))
        .unwrap()
}

fn set(path: &[&str], value: &str) -> ConfigEdit {
    ConfigEdit::Set {
        path: path.iter().map(|k| k.to_string()).collect(),
        value: ConfigValue::Text(value.to_string()),
    }
}

fn remove(path: &[&str]) -> ConfigEdit {
    ConfigEdit::Remove {
        path: path.iter().map(|k| k.to_string()).collect(),
    }
}

fn edit(fs: &Rooted, edits: &[ConfigEdit]) -> PortResult<ConfigWritten> {
    ConfigFile::new(fs).edit(Path::new("/p"), edits)
}

#[test]
fn test_a_file_that_is_not_there_is_made_at_the_current_generation() {
    let fs = project(None);
    let written = edit(&fs, &[set(&["prefix"], "v")]).unwrap();
    assert!(written.created && !written.migrated);
    assert_eq!(text(&fs), "schema_version: 1\nprefix: v\n");
}

#[test]
fn test_a_key_is_set_where_it_is_and_every_comment_stays() {
    let fs = project(Some(
        "# the project\nschema_version: 1\nprefix: v   # tag prefix\ncustom:\n  A: \"1\" # one\n",
    ));
    edit(&fs, &[set(&["prefix"], "V")]).unwrap();
    let after = text(&fs);
    assert!(after.starts_with("# the project\n"), "{after}");
    assert!(after.contains("prefix: V   # tag prefix"), "{after}");
    assert!(after.contains("A: \"1\" # one"), "{after}");
}

#[test]
fn test_a_key_below_a_mapping_that_is_not_there_makes_the_mapping() {
    let fs = project(Some("schema_version: 1\n"));
    edit(&fs, &[set(&["git", "hash", "short_length"], "10")]).unwrap();
    let after = text(&fs);
    let tree = Yaml::default().tree(&after).unwrap();
    let want = path_of(&[
        "git".to_string(),
        "hash".to_string(),
        "short_length".to_string(),
    ]);
    assert_eq!(
        tree.get(&want),
        Some(&Value::Str("10".to_string())),
        "{after}"
    );
}

#[test]
fn test_a_custom_variable_is_added_next_to_the_others() {
    let fs = project(Some("schema_version: 1\ncustom:\n  A: one # keep\n"));
    edit(&fs, &[set(&["custom", "B"], "two")]).unwrap();
    let after = text(&fs);
    assert!(after.contains("A: one # keep"), "{after}");
    assert!(after.contains("B: two"), "{after}");
}

#[test]
fn test_a_key_is_removed_and_one_that_is_not_there_is_nothing() {
    let fs = project(Some(
        "schema_version: 1\nprefix: v\ncustom:\n  A: one\n  B: two\n",
    ));
    edit(
        &fs,
        &[remove(&["custom", "A"]), remove(&["nothing", "here"])],
    )
    .unwrap();
    let after = text(&fs);
    assert!(
        !after.contains("A: one") && after.contains("B: two"),
        "{after}"
    );
}

#[test]
fn test_a_list_is_written_as_a_list_of_mappings() {
    let fs = project(Some("schema_version: 1\n"));
    let rule = ConfigValue::Map(vec![
        (
            "when".to_string(),
            ConfigValue::List(vec![ConfigValue::Text("dirty".to_string())]),
        ),
        (
            "value".to_string(),
            ConfigValue::Text("{datetime}".to_string()),
        ),
    ]);
    edit(
        &fs,
        &[ConfigEdit::Set {
            path: vec!["stamp".to_string(), "metadata".to_string()],
            value: ConfigValue::List(vec![rule]),
        }],
    )
    .unwrap();
    let loaded = ConfigFile::new(&fs).load(Path::new("/p")).unwrap();
    assert_eq!(loaded.settings.template.rules().len(), 1);
    assert_eq!(loaded.settings.template.rules()[0].value(), "{datetime}");
}

#[test]
fn test_the_go_file_comes_out_at_schema_1_with_its_comments_and_new_names() {
    let go = "# versionator\nprefix: v # tag prefix\nmetadata:\n  git:\n    hashLength: 9 # longer\ndirty:\n  ignoreUntracked: true\ncustom:\n  Env: dev # where\n";
    let fs = project(Some(go));
    let written = edit(&fs, &[set(&["custom", "Other"], "x")]).unwrap();
    assert!(written.migrated);
    let after = text(&fs);
    assert!(after.contains("schema_version: 1"), "{after}");
    assert!(after.contains("# versionator"), "{after}");
    assert!(after.contains("# tag prefix"), "{after}");
    assert!(after.contains("Env: dev # where"), "{after}");
    assert!(
        !after.contains("hashLength") && !after.contains("ignoreUntracked"),
        "{after}"
    );
    let loaded = ConfigFile::new(&fs).load(Path::new("/p")).unwrap();
    assert_eq!(loaded.settings.hash_lengths.short(), 9);
    assert_eq!(
        loaded.settings.dirty,
        versionator_ports::DirtyCounts::Tracked
    );
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
}

#[test]
fn test_the_go_files_templates_are_written_as_rules_when_it_is_migrated() {
    let fs = project(Some(
        "prerelease:\n  template: \"alpha-{{CommitsSinceTag}}\"\n  stable: true\n",
    ));
    edit(&fs, &[set(&["prefix"], "v")]).unwrap();
    let after = text(&fs);
    assert!(after.contains("alpha-{commits_since}"), "{after}");
    assert!(!after.contains("stable"), "{after}");
}

#[test]
fn test_a_current_file_is_not_a_migration() {
    let fs = project(Some("schema_version: 1\n"));
    assert!(!edit(&fs, &[set(&["prefix"], "v")]).unwrap().migrated);
}

#[test]
fn test_an_edit_the_settings_refuse_writes_nothing_and_is_a_refusal() {
    let original = "schema_version: 1\nprefix: v\n";
    let fs = project(Some(original));
    let error = edit(&fs, &[set(&["dirty", "counts"], "none")]).unwrap_err();
    assert!(error.declined);
    assert_eq!(error.cause.code(), "versionator-config-invalid-value");
    assert_eq!(text(&fs), original);
}

#[test]
fn test_a_file_of_a_newer_generation_is_refused_and_left_alone() {
    let original = "schema_version: 9\nprefix: v\n";
    let fs = project(Some(original));
    let error = edit(&fs, &[set(&["prefix"], "V")]).unwrap_err();
    assert_eq!(error.cause.code(), "versionator-config-too-new");
    assert_eq!(text(&fs), original);
}

#[test]
fn test_a_file_that_is_not_yaml_is_refused_and_left_alone() {
    let original = "prefix: [unclosed\n";
    let fs = project(Some(original));
    assert!(edit(&fs, &[set(&["prefix"], "V")]).is_err());
    assert_eq!(text(&fs), original);
}

#[test]
fn test_an_edit_that_changes_nothing_does_not_rewrite_the_file() {
    let original = "schema_version: 1\nprefix: v\n";
    let fs = project(Some(original));
    edit(&fs, &[set(&["prefix"], "v")]).unwrap();
    assert_eq!(text(&fs), original);
}
