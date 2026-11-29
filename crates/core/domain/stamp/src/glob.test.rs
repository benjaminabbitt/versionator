use super::*;

#[test]
fn test_a_literal_matches_itself_only() {
    assert!(matches("main", "main"));
    assert!(!matches("main", "mainline"));
    assert!(!matches("main", "domain"));
    assert!(!matches("main", ""));
    assert!(matches("", ""));
}

#[test]
fn test_star_matches_any_run_including_slashes() {
    assert!(matches("release/*", "release/1.2"));
    assert!(matches("release/*", "release/"));
    assert!(matches("release/*", "release/a/b"));
    assert!(!matches("release/*", "releases/1"));
    assert!(matches("*", "anything"));
    assert!(matches("*", ""));
    assert!(matches("a*b*c", "aXXbYYc"));
    assert!(matches("a*b*c", "abc"));
    assert!(!matches("a*b*c", "acb"));
    assert!(matches("*-fix", "hot-fix"));
    assert!(!matches("*-fix", "hot-fixes"));
}

#[test]
fn test_question_mark_matches_one_character() {
    assert!(matches("v?", "v1"));
    assert!(!matches("v?", "v"));
    assert!(!matches("v?", "v12"));
    assert!(matches("?", "\u{e9}"));
}

#[test]
fn test_a_star_backtracks() {
    assert!(matches("*ab", "aab"));
    assert!(matches("*a*a", "banana"));
    assert!(!matches("*a*a", "bandit"));
}

#[test]
fn test_a_star_can_take_several_characters_before_the_rest_matches() {
    assert!(matches("a*b", "aXYZb"));
    assert!(!matches("a*b", "aXYZ"));
    assert!(matches("*.rs", "foo.bar.rs"));
    assert!(matches("a*c*e", "aXbXcXdXe"));
    assert!(!matches("a*c*e", "aXbXcXdX"));
}
