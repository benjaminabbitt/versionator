use process_env::EnvSnapshot;

use super::*;

#[test]
fn test_defaults_run_the_whole_checklist_in_text_against_the_cargo_binary() {
    let settings = read(&EnvSnapshot::of(Vec::<(String, String)>::new()));
    assert_eq!(
        settings.tags,
        "@smoke or @parity or @changed or @new or @bugfix"
    );
    assert_eq!(settings.expect, Expect::Pass);
    assert_eq!(settings.format.as_deref(), Some("text"));
    assert!(
        settings.binary.ends_with("versionator-rs")
            || settings.binary.ends_with("versionator-rs.exe")
    );
}

#[test]
fn test_environment_names_the_binary_tags_expectation_and_format() {
    let env = EnvSnapshot::of([
        (BINARY, "/opt/versionator"),
        (TAGS, "@parity and not @slow"),
        (EXPECT, "fail"),
        (FORMAT, "text"),
    ]);
    let settings = read(&env);
    assert_eq!(settings.binary, PathBuf::from("/opt/versionator"));
    assert_eq!(settings.tags, "@parity and not @slow");
    assert_eq!(settings.expect, Expect::Fail);
    assert_eq!(settings.format.as_deref(), Some("text"));
}

#[test]
fn test_chosen_tags_inject_no_format_unless_one_is_named() {
    let chosen = read(&EnvSnapshot::of([(TAGS, "@parity")]));
    assert_eq!(chosen.format, None);
    let named = read(&EnvSnapshot::of([(TAGS, "@parity"), (FORMAT, "json")]));
    assert_eq!(named.format.as_deref(), Some("json"));
}

#[test]
fn test_empty_binary_variable_means_the_cargo_binary() {
    let settings = read(&EnvSnapshot::of([(BINARY, "")]));
    assert!(settings.binary.to_string_lossy().contains("versionator-rs"));
}

#[test]
#[should_panic(expected = "pass, fail or report")]
fn test_unknown_expectation_is_refused() {
    expect_of(Some("sometimes"));
}
