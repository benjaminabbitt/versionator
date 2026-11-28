use std::ffi::OsString;

use super::*;

const VERSION: &str = "9.9.9";

struct Answer {
    ended: Ended,
    out: String,
    err: String,
}

impl Answer {
    fn status(&self) -> u8 {
        self.ended.statuses.code(self.ended.exit)
    }
}

fn versionator(words: &[&str], stdout_is_terminal: bool) -> Answer {
    let args: Vec<OsString> = std::iter::once("versionator")
        .chain(words.iter().copied())
        .map(OsString::from)
        .collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let ended = run(VERSION, args, stdout_is_terminal, &mut out, &mut err);
    Answer {
        ended,
        out: String::from_utf8(out).expect("stdout is UTF-8"),
        err: String::from_utf8(err).expect("stderr is UTF-8"),
    }
}

#[test]
fn test_version_flag_answers_the_version_and_exits_ok() {
    let answer = versionator(&["--version"], false);
    assert_eq!(answer.out.trim(), "versionator 9.9.9");
    assert_eq!(answer.err, "");
    assert_eq!(answer.status(), 0);
}

#[test]
fn test_help_flag_answers_the_help_and_exits_ok() {
    for flag in ["-h", "--help"] {
        let answer = versionator(&[flag], false);
        assert!(answer.out.contains("Usage: versionator"), "{flag}");
        assert!(answer.out.contains("--format"), "{flag}");
        assert_eq!(answer.err, "", "{flag}");
        assert_eq!(answer.status(), 0, "{flag}");
    }
}

#[test]
fn test_bare_line_answers_the_help() {
    let answer = versionator(&[], false);
    assert!(answer.out.contains("Usage: versionator"));
    assert_eq!(answer.status(), 0);
}

#[test]
fn test_detailed_exitcode_makes_an_ok_16() {
    let answer = versionator(&["--detailed-exitcode", "--version"], false);
    assert_eq!(answer.status(), 16);
}

#[test]
fn test_unknown_flag_is_refused_with_48_and_nothing_on_stdout() {
    let answer = versionator(&["--bogus"], false);
    assert_eq!(answer.status(), 48);
    assert_eq!(answer.out, "");
}

#[test]
fn test_usage_error_is_json_when_stdout_is_not_a_terminal() {
    let answer = versionator(&["--bogus"], false);
    assert!(
        answer.err.contains(r#""code": "versionator-cli-usage""#),
        "{}",
        answer.err
    );
    assert!(answer.err.contains("--bogus"), "{}", answer.err);
}

#[test]
fn test_usage_error_is_text_on_a_terminal() {
    let answer = versionator(&["--bogus"], true);
    assert!(answer.err.starts_with("versionator: "), "{}", answer.err);
    assert!(!answer.err.contains(r#""code""#), "{}", answer.err);
}

#[test]
fn test_format_text_overrides_the_json_default() {
    for words in [
        ["--format", "text", "--bogus"],
        ["--format=text", "--bogus", ""],
    ] {
        let words: Vec<&str> = words.into_iter().filter(|word| !word.is_empty()).collect();
        let answer = versionator(&words, false);
        assert!(
            answer.err.starts_with("versionator: "),
            "{words:?}: {}",
            answer.err
        );
    }
}

#[test]
fn test_format_json_overrides_the_text_default() {
    let answer = versionator(&["--format", "json", "--bogus"], true);
    assert!(
        answer.err.contains(r#""code": "versionator-cli-usage""#),
        "{}",
        answer.err
    );
}

#[test]
fn test_unknown_format_value_is_refused_with_48() {
    let answer = versionator(&["--format", "yaml"], false);
    assert_eq!(answer.status(), 48);
    assert!(answer.err.contains("yaml"), "{}", answer.err);
}

#[test]
fn test_last_format_wins() {
    let answer = versionator(&["--format", "json", "--format", "text", "--bogus"], false);
    assert!(answer.err.starts_with("versionator: "), "{}", answer.err);
}

#[test]
fn test_words_after_double_dash_are_not_flags() {
    let answer = versionator(&["--bogus", "--", "--format", "text"], false);
    assert!(answer.err.contains(r#""code""#), "{}", answer.err);
}
