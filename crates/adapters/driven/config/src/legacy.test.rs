use tidemark_files::Loader;
use tidemark_yaml::Yaml;

use super::*;

fn unknown(text: &str) -> Vec<String> {
    unknown_keys(&Yaml::default().tree(text).unwrap())
}

#[test]
fn test_every_key_the_go_file_had_is_known() {
    let text = "prefix: v\nprerelease:\n  template: a\n  stable: true\nmetadata:\n  template: b\n  git:\n    hashLength: 9\nrelease:\n  createBranch: false\nbranchVersioning:\n  enabled: true\n  mode: append\nlogging:\n  output: json\ndirty:\n  ignoreUntracked: true\ncustom:\n  Anything: 1\nupdates:\n  - file: a\n";
    assert_eq!(unknown(text), Vec::<String>::new());
}

#[test]
fn test_a_top_level_key_nobody_knows_is_named() {
    assert_eq!(unknown("prefix: v\nfuture: 1\n"), ["future"]);
}

#[test]
fn test_a_nested_key_nobody_knows_is_named_by_its_path() {
    assert_eq!(
        unknown("metadata:\n  git:\n    hashLength: 9\n    algo: sha1\nrelease:\n  tag: x\n"),
        ["metadata.git.algo", "release.tag"]
    );
}

#[test]
fn test_the_users_own_keys_under_custom_and_updates_are_not_unknown() {
    assert_eq!(
        unknown("custom:\n  A: 1\n  B: 2\nupdates:\n  - file: x\n    extra: y\n"),
        Vec::<String>::new()
    );
}

#[test]
fn test_a_document_that_is_not_a_mapping_has_no_keys() {
    assert_eq!(unknown_keys(&Value::Null), Vec::<String>::new());
}
