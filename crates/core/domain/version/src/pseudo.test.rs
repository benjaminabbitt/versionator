use super::*;
use crate::Version;

fn pseudo(text: &str) -> Option<Pseudo> {
    Version::parse(text).unwrap().pseudo()
}

#[test]
fn test_a_pseudo_version_before_any_release_has_a_zero_base() {
    let p = pseudo("v0.0.0-20191109021931-daa7c04131f5").unwrap();
    assert_eq!(p.kind, PseudoKind::Zero);
    assert_eq!(p.timestamp, "20191109021931");
    assert_eq!(p.hash, "daa7c04131f5");
}

#[test]
fn test_a_pseudo_version_after_a_prerelease_ends_in_zero_dot() {
    let p = pseudo("v1.2.3-pre.0.20191109021931-daa7c04131f5").unwrap();
    assert_eq!(p.kind, PseudoKind::AfterPrerelease);
}

#[test]
fn test_a_pseudo_version_after_a_release_has_a_zero_prerelease_base() {
    let p = pseudo("v1.2.4-0.20191109021931-daa7c04131f5").unwrap();
    assert_eq!(p.kind, PseudoKind::AfterRelease);
}

#[test]
fn test_a_major_with_zero_minor_and_patch_is_a_zero_base() {
    assert_eq!(
        pseudo("v2.0.0-20191109021931-daa7c04131f5").unwrap().kind,
        PseudoKind::Zero
    );
}

#[test]
fn test_the_prefix_is_not_required() {
    assert!(pseudo("0.0.0-20191109021931-daa7c04131f5").is_some());
}

#[test]
fn test_ordinary_versions_are_not_pseudo_versions() {
    for text in [
        "1.2.3",
        "1.2.3-rc.1",
        "1.2.3-20191109021931",
        "1.2.3-daa7c04131f5",
        "v1.2.3+20191109021931-daa7c04131f5",
    ] {
        assert_eq!(pseudo(text), None, "{text}");
    }
}

#[test]
fn test_the_timestamp_is_fourteen_digits_and_the_hash_twelve_hex_digits() {
    assert_eq!(
        pseudo("v0.0.0-2019110902193-daa7c04131f5"),
        None,
        "13 digits"
    );
    assert_eq!(
        pseudo("v0.0.0-201911090219311-daa7c04131f5"),
        None,
        "15 digits"
    );
    assert_eq!(
        pseudo("v0.0.0-20191109021931-daa7c04131f"),
        None,
        "11 hex digits"
    );
    assert_eq!(
        pseudo("v0.0.0-20191109021931-daa7c04131f55"),
        None,
        "13 hex digits"
    );
    assert_eq!(
        pseudo("v0.0.0-20191109021931-daa7c04131fg"),
        None,
        "not hex"
    );
    assert!(
        pseudo("v0.0.0-20191109021931-DAA7C04131F5").is_some(),
        "upper-case hex"
    );
}

#[test]
fn test_a_pseudo_version_needs_its_base_to_match_a_kind() {
    assert_eq!(
        pseudo("v1.2.3-20191109021931-daa7c04131f5"),
        None,
        "nonzero minor with no pre-release base"
    );
    assert_eq!(
        pseudo("v1.2.3-pre.1.20191109021931-daa7c04131f5"),
        None,
        "base does not end in 0"
    );
    assert_eq!(
        pseudo("v1.2.3-pre.0.x.20191109021931-daa7c04131f5"),
        None,
        "the base is not the last before the stamp"
    );
}

#[test]
fn test_a_zero_base_needs_both_minor_and_patch_zero() {
    assert_eq!(pseudo("v1.0.3-20191109021931-daa7c04131f5"), None);
    assert_eq!(pseudo("v1.2.0-20191109021931-daa7c04131f5"), None);
}
