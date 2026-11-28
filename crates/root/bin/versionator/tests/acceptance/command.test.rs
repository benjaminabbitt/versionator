use super::*;

#[test]
fn test_words_are_split_on_spaces() {
    assert_eq!(
        split("versionator bump patch increment").unwrap(),
        ["versionator", "bump", "patch", "increment"]
    );
}

#[test]
fn test_single_quotes_group_a_template() {
    assert_eq!(
        split("versionator output version -t '{{Major}}.{{Minor}}'").unwrap(),
        [
            "versionator",
            "output",
            "version",
            "-t",
            "{{Major}}.{{Minor}}"
        ]
    );
}

#[test]
fn test_double_quotes_keep_a_single_quote_inside() {
    assert_eq!(
        split(r#"git commit -m "it's""#).unwrap(),
        ["git", "commit", "-m", "it's"]
    );
}

#[test]
fn test_runs_of_spaces_make_no_empty_words() {
    assert_eq!(split("a   b ").unwrap(), ["a", "b"]);
}

#[test]
fn test_an_empty_command_has_no_words() {
    assert!(split("").unwrap().is_empty());
}

#[test]
fn test_an_unclosed_quote_is_refused() {
    assert!(split("versionator 'oops")
        .unwrap_err()
        .contains("unclosed quote"));
}
