use std::ffi::OsString;

use versionator_app::fakes::World;

use super::*;

pub(crate) const VERSION: &str = "9.9.9";

pub(crate) struct Answer {
    pub ended: Ended,
    pub out: String,
    pub err: String,
}

impl Answer {
    pub fn status(&self) -> u8 {
        self.ended.statuses.code(self.ended.exit)
    }
}

/// The catalogs of every crate a call's diagnostics can come from.
pub(crate) fn catalogs() -> Vec<Source> {
    vec![
        EN_US,
        versionator_app::EN_US,
        versionator_stamp::EN_US,
        versionator_emit::EN_US,
        versionator_version::EN_US,
        versionator_commits::EN_US,
    ]
}

pub(crate) fn versionator_in(
    world: &World,
    cwd: &str,
    words: &[&str],
    stdout_is_terminal: bool,
) -> Answer {
    let args: Vec<OsString> = std::iter::once("versionator")
        .chain(words.iter().copied())
        .map(OsString::from)
        .collect();
    let app = world.app(cwd);
    let sources = catalogs();
    let context = Context {
        version: VERSION,
        args,
        stdout_is_terminal,
        app: &app,
        catalogs: &sources,
        config_schema: "{}",
    };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let ended = run(&context, &mut out, &mut err);
    Answer {
        ended,
        out: String::from_utf8(out).expect("stdout is UTF-8"),
        err: String::from_utf8(err).expect("stderr is UTF-8"),
    }
}

fn versionator(words: &[&str], stdout_is_terminal: bool) -> Answer {
    versionator_in(&World::new(), "/repo", words, stdout_is_terminal)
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
