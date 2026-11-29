use std::cmp::Ordering::{self, *};

use super::*;
use crate::Error;

fn v(text: &str) -> Version {
    Version::parse(text).unwrap()
}

fn cmp(a: &str, b: &str) -> Ordering {
    v(a).precedence_cmp(&v(b))
}

#[test]
fn test_new_is_a_three_part_version_with_nothing_else() {
    let version = Version::new(1, 2, 3);
    assert_eq!(version.to_string(), "1.2.3");
    assert_eq!(version.form(), Form::SemVer);
    assert_eq!(version.prefix(), None);
}

#[test]
fn test_display_has_no_prefix_and_prefixed_has_it() {
    let version = v("V1.2.3-rc.1+b");
    assert_eq!(version.to_string(), "1.2.3-rc.1+b");
    assert_eq!(version.prefixed_string(), "V1.2.3-rc.1+b");
    assert_eq!(v("1.2.3").prefixed_string(), "1.2.3");
}

#[test]
fn test_the_string_forms_split_core_prerelease_and_metadata() {
    let version = v("v1.2.3.4-rc.1+b.9");
    assert_eq!(version.core_string(), "1.2.3.4");
    assert_eq!(version.semver_string(), "1.2.3.4-rc.1");
    assert_eq!(version.prerelease_string(), "rc.1");
    assert_eq!(version.metadata_string(), "b.9");
    assert_eq!(version.major_minor_string(), "1.2");
    assert_eq!(v("1.2.3").semver_string(), "1.2.3");
}

#[test]
fn test_the_assembly_form_pads_the_revision_with_zero() {
    assert_eq!(v("1.2.3").assembly_string(), "1.2.3.0");
    assert_eq!(v("1.2.3.9").assembly_string(), "1.2.3.9");
}

#[test]
fn test_precedence_follows_the_spec_example_chain() {
    let chain = [
        "1.0.0-alpha",
        "1.0.0-alpha.1",
        "1.0.0-alpha.beta",
        "1.0.0-beta",
        "1.0.0-beta.2",
        "1.0.0-beta.11",
        "1.0.0-rc.1",
        "1.0.0",
    ];
    for pair in chain.windows(2) {
        assert_eq!(cmp(pair[0], pair[1]), Less, "{} < {}", pair[0], pair[1]);
        assert_eq!(cmp(pair[1], pair[0]), Greater, "{} > {}", pair[1], pair[0]);
    }
}

#[test]
fn test_precedence_compares_major_then_minor_then_patch_numerically() {
    assert_eq!(cmp("2.0.0", "1.9.9"), Greater);
    assert_eq!(cmp("1.10.0", "1.9.0"), Greater);
    assert_eq!(cmp("1.0.10", "1.0.9"), Greater);
    assert_eq!(cmp("1.0.0", "1.0.0"), Equal);
    assert_eq!(cmp("1.2.0", "1.1.9"), Greater);
    assert_eq!(cmp("0.1.0", "0.0.9"), Greater);
}

#[test]
fn test_precedence_ignores_metadata_and_prefix() {
    assert_eq!(cmp("1.0.0+a", "1.0.0+b"), Equal);
    assert_eq!(cmp("v1.0.0", "1.0.0"), Equal);
    assert_ne!(
        v("1.0.0+a"),
        v("1.0.0+b"),
        "equality still sees the metadata"
    );
}

#[test]
fn test_precedence_puts_a_revision_after_the_patch() {
    assert_eq!(cmp("1.2.3.1", "1.2.3"), Greater);
    assert_eq!(cmp("1.2.3.0", "1.2.3"), Equal);
    assert_eq!(cmp("1.2.3.2", "1.2.3.10"), Less);
    assert_eq!(cmp("1.2.3-rc.1", "1.2.3.1-rc.1"), Less);
}

#[test]
fn test_a_prerelease_is_below_the_release_and_a_shorter_set_below_a_longer() {
    assert_eq!(cmp("1.0.0-alpha", "1.0.0"), Less);
    assert_eq!(cmp("1.0.0", "1.0.0-alpha"), Greater);
    assert_eq!(cmp("1.0.0-alpha", "1.0.0-alpha.1"), Less);
    assert_eq!(cmp("1.0.0-alpha.1", "1.0.0-alpha"), Greater);
    assert_eq!(cmp("1.0.0-1", "1.0.0-alpha"), Less);
}

#[test]
fn test_increment_resets_what_is_below_it_and_clears_the_prerelease() {
    assert_eq!(v("1.5.3").increment(Level::Major).to_string(), "2.0.0");
    assert_eq!(v("1.5.3").increment(Level::Minor).to_string(), "1.6.0");
    assert_eq!(v("1.5.3").increment(Level::Patch).to_string(), "1.5.4");
    assert_eq!(
        v("1.0.0-alpha").increment(Level::Patch).to_string(),
        "1.0.1"
    );
    assert_eq!(v("1.2.3.4").increment(Level::Minor).to_string(), "1.3.0.0");
    assert_eq!(v("1.2.3.4").increment(Level::Patch).to_string(), "1.2.4.0");
}

#[test]
fn test_increment_keeps_the_prefix_and_the_metadata() {
    assert_eq!(
        v("v1.0.0+build.1")
            .increment(Level::Patch)
            .prefixed_string(),
        "v1.0.1+build.1"
    );
}

#[test]
fn test_increment_makes_a_partial_version_whole() {
    assert_eq!(v("1").increment(Level::Minor).form(), Form::SemVer);
}

#[test]
fn test_decrement_resets_what_is_below_it_and_keeps_the_prerelease() {
    assert_eq!(
        v("2.0.0").decrement(Level::Major).unwrap().to_string(),
        "1.0.0"
    );
    assert_eq!(
        v("2.4.6").decrement(Level::Major).unwrap().to_string(),
        "1.0.0"
    );
    assert_eq!(
        v("1.5.3").decrement(Level::Minor).unwrap().to_string(),
        "1.4.0"
    );
    assert_eq!(
        v("1.0.5").decrement(Level::Patch).unwrap().to_string(),
        "1.0.4"
    );
    assert_eq!(
        v("1.0.5-rc.1").decrement(Level::Patch).unwrap().to_string(),
        "1.0.4-rc.1"
    );
    assert_eq!(
        v("1.2.3.4").decrement(Level::Patch).unwrap().to_string(),
        "1.2.2.0"
    );
}

#[test]
fn test_decrement_below_zero_is_refused_naming_the_level() {
    assert_eq!(
        v("0.5.0").decrement(Level::Major),
        Err(Error::CannotDecrement {
            level: "major".to_string()
        })
    );
    assert_eq!(
        v("1.0.5").decrement(Level::Minor),
        Err(Error::CannotDecrement {
            level: "minor".to_string()
        })
    );
    assert_eq!(
        v("1.5.0").decrement(Level::Patch),
        Err(Error::CannotDecrement {
            level: "patch".to_string()
        })
    );
}

#[test]
fn test_with_prerelease_sets_validates_and_clears() {
    assert_eq!(
        v("1.0.0").with_prerelease("alpha.1").unwrap().to_string(),
        "1.0.0-alpha.1"
    );
    assert_eq!(
        v("1.0.0-a").with_prerelease("").unwrap().to_string(),
        "1.0.0"
    );
    assert_eq!(
        v("1.0.0").with_prerelease("01"),
        Err(Error::LeadingZero {
            part: "01".to_string()
        })
    );
}

#[test]
fn test_with_metadata_sets_validates_and_clears() {
    assert_eq!(
        v("1.0.0").with_metadata("build.001").unwrap().to_string(),
        "1.0.0+build.001"
    );
    assert_eq!(v("1.0.0+x").with_metadata("").unwrap().to_string(), "1.0.0");
    assert!(v("1.0.0").with_metadata("a_b").is_err());
}

#[test]
fn test_with_prefix_and_without_prerelease_change_one_part() {
    assert_eq!(
        v("1.0.0-rc.1")
            .with_prefix(Some(Prefix::Lower))
            .prefixed_string(),
        "v1.0.0-rc.1"
    );
    assert_eq!(v("v1.0.0").with_prefix(None).prefixed_string(), "1.0.0");
    assert_eq!(
        v("1.0.0-rc.1+b").without_prerelease().to_string(),
        "1.0.0+b"
    );
    assert_eq!(
        v("1.0.0-rc.1+b").without_metadata().to_string(),
        "1.0.0-rc.1"
    );
}

#[test]
fn test_the_prerelease_may_be_extended_with_identifiers() {
    let version = v("1.3.0-rc.1")
        .with_prerelease_appended(&[Identifier::prerelease("gabc1234").unwrap()])
        .unwrap();
    assert_eq!(version.to_string(), "1.3.0-rc.1.gabc1234");
    let bare = v("1.3.0")
        .with_prerelease_appended(&[
            Identifier::prerelease("dev").unwrap(),
            Identifier::prerelease("5").unwrap(),
        ])
        .unwrap();
    assert_eq!(bare.to_string(), "1.3.0-dev.5");
    let meta = v("1.3.0+a")
        .with_metadata_appended(&[Identifier::metadata("dirty").unwrap()])
        .unwrap();
    assert_eq!(meta.to_string(), "1.3.0+a.dirty");
    let zero = Identifier::metadata("01").unwrap();
    assert_eq!(
        v("1.3.0").with_prerelease_appended(&[zero]),
        Err(Error::LeadingZero {
            part: "01".to_string()
        }),
        "a metadata identifier with a leading zero is no pre-release identifier"
    );
    let pre = Identifier::prerelease("rc").unwrap();
    assert!(v("1.3.0").with_metadata_appended(&[pre]).is_ok());
}

#[test]
fn test_is_prerelease_and_has_metadata() {
    assert!(v("1.0.0-a").is_prerelease());
    assert!(!v("1.0.0").is_prerelease());
    assert!(v("1.0.0+a").has_metadata());
    assert!(!v("1.0.0").has_metadata());
}

#[test]
fn test_the_prerelease_label_is_the_first_non_numeric_part() {
    assert_eq!(v("1.0.0-alpha.5").prerelease_label(), "alpha");
    assert_eq!(v("1.0.0-5.beta").prerelease_label(), "beta");
    assert_eq!(v("1.0.0-7").prerelease_label(), "7");
    assert_eq!(v("1.0.0").prerelease_label(), "");
}

#[test]
fn test_the_prerelease_number_is_the_last_numeric_part() {
    assert_eq!(v("1.0.0-alpha.5").prerelease_number(), Some(5));
    assert_eq!(v("1.0.0-1.alpha.2").prerelease_number(), Some(2));
    assert_eq!(v("1.0.0-alpha").prerelease_number(), None);
    assert_eq!(v("1.0.0").prerelease_number(), None);
    assert_eq!(v("1.0.0-rc.-5").prerelease_number(), Some(-5));
}

#[test]
fn test_level_names_round_trip() {
    assert_eq!(Level::Major.to_string(), "major");
    assert_eq!("minor".parse::<Level>(), Ok(Level::Minor));
    assert_eq!("patch".parse::<Level>(), Ok(Level::Patch));
    assert!("huge".parse::<Level>().is_err());
}

#[test]
fn test_prefix_text_round_trips() {
    assert_eq!(Prefix::Lower.as_str(), "v");
    assert_eq!(Prefix::Upper.as_str(), "V");
    assert_eq!(Prefix::parse("v"), Ok(Prefix::Lower));
    assert_eq!(Prefix::parse("V"), Ok(Prefix::Upper));
    assert_eq!(
        Prefix::parse("x"),
        Err(Error::InvalidPrefix {
            prefix: "x".to_string()
        })
    );
    assert_eq!(
        Prefix::parse(""),
        Err(Error::InvalidPrefix {
            prefix: String::new()
        })
    );
}

#[test]
fn test_the_accessors_return_the_parts() {
    let version = v("v7.8.9.10-rc.1+b.2");
    assert_eq!(
        (
            version.major(),
            version.minor(),
            version.patch(),
            version.revision()
        ),
        (7, 8, 9, Some(10))
    );
    assert_eq!(version.prerelease().len(), 2);
    assert_eq!(version.prerelease()[0].as_str(), "rc");
    assert_eq!(version.metadata().len(), 2);
    assert_eq!(version.metadata()[1].as_str(), "2");
}
