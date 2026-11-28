use super::*;

fn parts_of(prefix: &str, core: &str, prerelease: &str, metadata: &str) -> Parts {
    Parts {
        prefix: prefix.into(),
        core: core.into(),
        prerelease: prerelease.into(),
        metadata: metadata.into(),
    }
}

#[test]
fn test_a_plain_version_has_only_a_core() {
    assert_eq!(parts("1.2.3\n"), parts_of("", "1.2.3", "", ""));
}

#[test]
fn test_prefix_prerelease_and_metadata_are_separated() {
    assert_eq!(
        parts("v1.2.3-rc.1+b.5"),
        parts_of("v", "1.2.3", "rc.1", "b.5")
    );
}

#[test]
fn test_metadata_without_a_prerelease() {
    assert_eq!(
        parts("1.0.0+build.123"),
        parts_of("", "1.0.0", "", "build.123")
    );
}

#[test]
fn test_a_dash_inside_the_metadata_is_not_a_prerelease() {
    assert_eq!(parts("1.0.0+a-b"), parts_of("", "1.0.0", "", "a-b"));
}

#[test]
fn test_text_writes_the_parts_back_with_a_newline() {
    assert_eq!(text("v", "1.0.0", "alpha", "b1"), "v1.0.0-alpha+b1\n");
    assert_eq!(text("", "1.0.0", "", ""), "1.0.0\n");
}
