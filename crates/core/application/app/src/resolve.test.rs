use std::path::Path;

use coded_diagnostic::Report;

use super::*;
use crate::fakes::{snapshot, World};
use crate::Class;

#[test]
fn test_the_scope_is_the_project_directory_below_the_root_with_a_slash() {
    let root = Path::new("/repo");
    assert_eq!(scope_of(Path::new("/repo"), Some(root)), "");
    assert_eq!(scope_of(Path::new("/repo/tools"), Some(root)), "tools/");
    assert_eq!(scope_of(Path::new("/repo/a/b"), Some(root)), "a/b/");
    assert_eq!(scope_of(Path::new("/elsewhere"), Some(root)), "");
    assert_eq!(scope_of(Path::new("/repo/tools"), None), "");
}

#[test]
fn test_the_stamp_is_made_from_the_version_file_and_the_snapshot() {
    let world = World::new();
    let resolved = world.app("/repo").resolve(Options::default()).unwrap();
    assert_eq!(resolved.stamp.text(), "v1.2.3");
}

#[test]
fn test_the_query_names_the_scope_the_prefix_and_the_dirty_counting() {
    let mut world = World::new();
    world.version_path = Some("/repo/tools/VERSION".into());
    world
        .app("/repo/tools/src")
        .resolve(Options::default())
        .unwrap();
    assert_eq!(
        *world.queried.borrow(),
        [(
            "tools/".to_string(),
            DirtyCounts::All,
            Some("v".to_string())
        )]
    );
}

#[test]
fn test_ignore_untracked_overrides_the_configured_dirty_counting() {
    let world = World::new();
    world
        .app("/repo")
        .resolve(Options {
            ignore_untracked: true,
        })
        .unwrap();
    assert_eq!(world.queried.borrow()[0].1, DirtyCounts::Tracked);
}

#[test]
fn test_no_version_file_is_a_refusal_naming_the_directory() {
    let mut world = World::new();
    world.version_path = None;
    let error = world
        .app("/repo/sub")
        .resolve(Options::default())
        .err()
        .unwrap();
    assert_eq!(
        error,
        Error::NoVersionFile {
            dir: "/repo/sub".to_string()
        }
    );
    assert_eq!(error.class(), Class::Declined);
}

#[test]
fn test_a_version_file_that_is_not_a_version_names_its_path() {
    let mut world = World::new();
    world.version_text = "not a version".to_string();
    let error = world
        .app("/repo")
        .resolve(Options::default())
        .err()
        .unwrap();
    assert!(
        matches!(error, Error::BadVersionFile { ref path, .. } if path == "/repo/VERSION"),
        "{error:?}"
    );
}

#[test]
fn test_a_detached_head_takes_its_branch_from_the_ci_variables() {
    let mut world = World::new();
    let mut detached = snapshot(false, false, 3);
    detached.state.branch = None;
    detached.facts.branch = String::new();
    world.snapshot = Some(detached);
    world.env = vec![("GITHUB_REF_NAME", "feature/x")];
    let resolved = world.app("/repo").resolve(Options::default()).unwrap();
    let snapshot = resolved.snapshot.unwrap();
    assert_eq!(snapshot.state.branch.as_deref(), Some("feature/x"));
    assert_eq!(snapshot.facts.branch, "feature/x");
}

#[test]
fn test_a_branch_git_knows_is_not_replaced_by_the_ci_variables() {
    let mut world = World::new();
    world.env = vec![("GITHUB_REF_NAME", "feature/x")];
    let resolved = world.app("/repo").resolve(Options::default()).unwrap();
    assert_eq!(
        resolved.snapshot.unwrap().state.branch.as_deref(),
        Some("main")
    );
}

#[test]
fn test_outside_a_repository_the_stamp_is_the_declared_version() {
    let mut world = World::new();
    world.snapshot = None;
    world.root = None;
    let resolved = world.app("/work").resolve(Options::default()).unwrap();
    assert_eq!(resolved.stamp.text(), "v1.2.3");
    assert!(resolved.snapshot.is_none());
}

#[test]
fn test_the_configs_warnings_and_the_stamps_come_together() {
    let mut world = World::new();
    world.version_text = "v1.2.3".to_string();
    world.config_warnings = vec![Report::new("versionator-config-migrated")];
    let resolved = world.app("/repo").resolve(Options::default()).unwrap();
    let codes: Vec<String> = resolved.warnings.iter().map(|w| w.to_string()).collect();
    assert_eq!(codes.len(), 2, "{codes:?}");
    assert!(codes[0].starts_with("versionator-config-migrated"));
    assert!(codes[1].starts_with("versionator-stamp-prefixed-version"));
}

#[test]
fn test_the_hash_lengths_of_the_settings_reach_the_stamp() {
    let mut world = World::new();
    world.snapshot = Some(snapshot(false, false, 5));
    world.settings.hash_lengths = versionator_stamp::HashLengths::new(10, 12).unwrap();
    let resolved = world.app("/repo").resolve(Options::default()).unwrap();
    assert_eq!(resolved.stamp.text(), "v1.2.4-dev.5+gabc1234def");
}

#[test]
fn test_custom_variables_are_the_settings_with_set_over_them() {
    let mut world = World::new();
    world.settings.custom = vec![("Env".to_string(), "dev".to_string())];
    let resolved = world.app("/repo").resolve(Options::default()).unwrap();
    let custom = resolved.custom(&[("Env".to_string(), "prod".to_string())]);
    assert_eq!(
        custom,
        [
            ("Env".to_string(), "dev".to_string()),
            ("Env".to_string(), "prod".to_string())
        ]
    );
}
