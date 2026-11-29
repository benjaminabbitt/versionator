use std::path::Path;

use coded_diagnostic::Diagnostic;
use file_system::{Fs, Perms, Rooted};
use os::Mode;
use versionator_ports::DirtyCounts;

use super::*;

fn project(config: Option<&str>) -> Rooted {
    let fs = Rooted::temp().unwrap();
    fs.create_dir_all(Path::new("/p"), Mode::DIR).unwrap();
    if let Some(text) = config {
        fs.write_atomic(
            Path::new("/p/.versionator.yaml"),
            text.as_bytes(),
            Perms::KeepOr(Mode::FILE),
        )
        .unwrap();
    }
    fs
}

fn load_of(config: Option<&str>) -> PortResult<Loaded> {
    let fs = project(config);
    ConfigFile::new(&fs).load(Path::new("/p"))
}

#[test]
fn test_no_file_is_the_defaults_and_writes_nothing() {
    let fs = project(None);
    let loaded = ConfigFile::new(&fs).load(Path::new("/p")).unwrap();
    assert_eq!(loaded.settings, Settings::default());
    assert_eq!(loaded.path, None);
    assert!(loaded.warnings.is_empty());
    assert!(!fs.exists(Path::new("/p/.versionator.yaml")).unwrap());
}

#[test]
fn test_a_current_file_is_read_with_its_keys_and_no_warning() {
    let loaded = load_of(Some(
        "schema_version: 1\nprefix: v\ndirty:\n  counts: tracked\ngit:\n  hash:\n    short_length: 10\nbump:\n  pre_1_0: strict\ncustom:\n  Env: dev\n",
    ))
    .unwrap();
    assert_eq!(loaded.settings.prefix.as_deref(), Some("v"));
    assert_eq!(loaded.settings.dirty, DirtyCounts::Tracked);
    assert_eq!(loaded.settings.hash_lengths.short(), 10);
    assert_eq!(
        loaded.settings.custom,
        [("Env".to_string(), "dev".to_string())]
    );
    assert_eq!(
        loaded.path,
        Some(Path::new("/p/.versionator.yaml").to_path_buf())
    );
    assert!(loaded.warnings.is_empty());
}

#[test]
fn test_an_empty_prefix_is_no_prefix_not_an_unset_one() {
    let loaded = load_of(Some("schema_version: 1\nprefix: \"\"\n")).unwrap();
    assert_eq!(loaded.settings.prefix.as_deref(), Some(""));
}

#[test]
fn test_the_go_file_is_read_as_generation_0_with_a_warning() {
    let loaded = load_of(Some(
        "prefix: v\nmetadata:\n  git:\n    hashLength: 9\ndirty:\n  ignoreUntracked: true\ncustom:\n  Env: dev\n",
    ))
    .unwrap();
    assert_eq!(loaded.settings.prefix.as_deref(), Some("v"));
    assert_eq!(loaded.settings.hash_lengths.short(), 9);
    assert_eq!(loaded.settings.dirty, DirtyCounts::Tracked);
    assert_eq!(loaded.warnings.len(), 1);
    assert_eq!(loaded.warnings[0].code(), "versionator-config-migrated");
    assert!(loaded.warnings[0].to_string().contains("from=0"));
}

#[test]
fn test_keys_no_generation_knows_are_tolerated() {
    let go = load_of(Some(
        "prefix: v\nbranchVersioning:\n  enabled: true\nlogging:\n  output: json\nupdates:\n  - file: a\n",
    ))
    .unwrap();
    assert_eq!(go.settings.prefix.as_deref(), Some("v"));
    let current = load_of(Some("schema_version: 1\nfuture:\n  key: 1\n")).unwrap();
    assert_eq!(current.settings, Settings::default());
}

#[test]
fn test_a_file_of_a_newer_generation_is_refused_not_guessed_at() {
    let error = load_of(Some("schema_version: 9\nprefix: v\n")).unwrap_err();
    assert!(!error.declined);
    assert_eq!(error.cause.code(), "versionator-config-unreadable");
    assert!(error.cause.to_string().contains("9"), "{}", error.cause);
}

#[test]
fn test_a_file_that_is_not_yaml_is_refused_naming_the_path() {
    let error = load_of(Some("schema_version: 1\nprefix: [unclosed\n")).unwrap_err();
    assert_eq!(error.cause.code(), "versionator-config-unreadable");
    assert!(error.cause.to_string().contains("/p/.versionator.yaml"));
}

#[test]
fn test_a_schema_version_that_is_not_a_number_is_refused() {
    let error = load_of(Some("schema_version: new\n")).unwrap_err();
    assert_eq!(error.cause.code(), "versionator-config-unreadable");
}

#[test]
fn test_an_empty_file_is_the_go_generation_with_nothing_set() {
    let loaded = load_of(Some("# nothing yet\n")).unwrap();
    assert_eq!(loaded.settings, Settings::default());
}

#[test]
fn test_a_value_the_settings_refuse_is_a_failure_naming_the_key() {
    let error = load_of(Some("schema_version: 1\ndirty:\n  counts: some\n")).unwrap_err();
    assert_eq!(error.cause.code(), "versionator-config-invalid-value");
}

#[test]
fn test_loading_never_rewrites_the_file() {
    let fs = project(Some("prefix: v\n"));
    ConfigFile::new(&fs).load(Path::new("/p")).unwrap();
    assert_eq!(
        fs.read_to_string(Path::new("/p/.versionator.yaml"))
            .unwrap(),
        "prefix: v\n"
    );
    assert!(!fs.exists(Path::new("/p/.versionator.yaml.pre-0")).unwrap());
}
