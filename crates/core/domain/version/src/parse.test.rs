use super::*;
use crate::{Error, Form, Prefix};

fn ok(input: &str) -> Version {
    Version::parse(input).unwrap_or_else(|e| panic!("{input:?}: {e}"))
}

#[test]
fn test_a_plain_semver_parses() {
    let v = ok("1.2.3");
    assert_eq!((v.major(), v.minor(), v.patch()), (1, 2, 3));
    assert_eq!(v.revision(), None);
    assert_eq!(v.prefix(), None);
    assert_eq!(v.form(), Form::SemVer);
    assert!(v.prerelease().is_empty() && v.metadata().is_empty());
}

#[test]
fn test_prefix_prerelease_and_metadata_parse() {
    let v = ok("v1.2.3-rc.1+build.5");
    assert_eq!(v.prefix(), Some(Prefix::Lower));
    assert_eq!(v.prerelease_string(), "rc.1");
    assert_eq!(v.metadata_string(), "build.5");
    assert_eq!(ok("V1.0.0").prefix(), Some(Prefix::Upper));
}

#[test]
fn test_the_spec_examples_parse() {
    for text in [
        "1.0.0-alpha",
        "1.0.0-alpha.1",
        "1.0.0-0.3.7",
        "1.0.0-x.7.z.92",
        "1.0.0+20130313144700",
        "1.0.0-beta+exp.sha.5114f85",
        "1.0.0+21AF26D3----117B344092BD",
        "1.0.0-x-y-z.--",
        "1.0.0-alpha-1",
        "1.0.0-5114f85",
        "1.0.0-1abc",
        "1.0.0-0abc",
        "1.0.0-0",
        "1.0.0+--",
        "1.0.0+001",
    ] {
        assert_eq!(ok(text).to_string(), text);
    }
}

#[test]
fn test_identifiers_the_go_lexer_refused_parse() {
    for text in [
        "1.0.0-vendor",
        "1.0.0-v1",
        "1.0.0-rc.1+build.5-x",
        "0.0.0-20191109021931-daa7c04131f5",
    ] {
        assert_eq!(ok(text).to_string(), text);
    }
}

#[test]
fn test_partial_versions_default_the_missing_parts_to_zero() {
    let one = ok("1");
    assert_eq!((one.major(), one.minor(), one.patch()), (1, 0, 0));
    assert_eq!(one.form(), Form::Partial);
    assert_eq!(one.to_string(), "1.0.0");
    let two = ok("1.2");
    assert_eq!((two.major(), two.minor(), two.patch()), (1, 2, 0));
    assert_eq!(two.form(), Form::Partial);
    assert_eq!(ok("v2-rc.1").to_string(), "2.0.0-rc.1");
}

#[test]
fn test_a_four_part_version_is_an_assembly_version() {
    let v = ok("1.2.3.4");
    assert_eq!(v.revision(), Some(4));
    assert_eq!(v.form(), Form::Assembly);
    assert_eq!(v.to_string(), "1.2.3.4");
    assert_eq!(ok("v1.2.3.4-rc.1+b").to_string(), "1.2.3.4-rc.1+b");
}

#[test]
fn test_surrounding_whitespace_is_trimmed() {
    assert_eq!(ok(" 1.0.0\n").to_string(), "1.0.0");
    assert_eq!(ok("\t1.0.0 ").to_string(), "1.0.0");
}

#[test]
fn test_an_empty_input_is_refused() {
    assert_eq!(Version::parse(""), Err(Error::Empty));
    assert_eq!(Version::parse("  \n"), Err(Error::Empty));
}

#[test]
fn test_leading_zeros_in_the_core_are_refused() {
    for (text, part) in [
        ("01.2.3", "01"),
        ("1.02.3", "02"),
        ("1.2.03", "03"),
        ("1.2.3.04", "04"),
        ("00", "00"),
    ] {
        assert_eq!(
            Version::parse(text),
            Err(Error::LeadingZero {
                part: part.to_string()
            }),
            "{text}"
        );
    }
    assert!(Version::parse("0.0.0").is_ok());
    assert!(Version::parse("10.20.30").is_ok());
}

#[test]
fn test_leading_zeros_in_a_numeric_prerelease_are_refused_but_not_in_metadata() {
    assert_eq!(
        Version::parse("1.0.0-01"),
        Err(Error::LeadingZero {
            part: "01".to_string()
        })
    );
    assert_eq!(
        Version::parse("1.0.0-alpha.00"),
        Err(Error::LeadingZero {
            part: "00".to_string()
        })
    );
    assert!(Version::parse("1.0.0+001").is_ok());
}

#[test]
fn test_malformed_inputs_are_refused() {
    for text in [
        "v",
        "vv1.0.0",
        "-1.0.0",
        "+1.0.0",
        "1.0.0-",
        "1.0.0+",
        "1.0.0-alpha.",
        "1.0.0-alpha..1",
        "1.2.3.4.5",
        "1.0.*",
        "1.0.0-a_b",
        "1.0.0-\u{e9}",
        "1.",
        "1..2",
        ".1.0",
        "1.0.0a",
        "1.0.0 1",
        "a.b.c",
        "1.0.0-a+b+c",
        "1.0.0+a.",
        "1.0.0-+b",
    ] {
        assert!(Version::parse(text).is_err(), "{text:?} parsed");
    }
}

#[test]
fn test_an_unexpected_character_is_named_with_its_position() {
    assert_eq!(
        Version::parse("1.0.*"),
        Err(Error::UnexpectedCharacter {
            found: '*',
            position: 4
        })
    );
    assert_eq!(
        Version::parse("x1.0.0"),
        Err(Error::UnexpectedCharacter {
            found: 'x',
            position: 0
        })
    );
}

#[test]
fn test_the_end_of_input_where_more_is_needed_is_named() {
    assert_eq!(
        Version::parse("1."),
        Err(Error::UnexpectedEnd {
            expected: "a number".to_string()
        })
    );
    assert_eq!(
        Version::parse("v"),
        Err(Error::UnexpectedEnd {
            expected: "a number".to_string()
        })
    );
    assert_eq!(
        Version::parse("1.0.0-"),
        Err(Error::EmptyIdentifier {
            section: "pre-release".to_string()
        })
    );
    assert_eq!(
        Version::parse("1.0.0+"),
        Err(Error::EmptyIdentifier {
            section: "metadata".to_string()
        })
    );
}

#[test]
fn test_a_number_beyond_u64_is_refused() {
    assert_eq!(
        Version::parse("99999999999999999999.0.0"),
        Err(Error::NumberTooLarge {
            number: "99999999999999999999".to_string()
        })
    );
    assert!(Version::parse("18446744073709551615.0.0").is_ok());
    assert!(Version::parse("18446744073709551616.0.0").is_err());
}

#[test]
fn test_too_many_components_are_refused() {
    assert_eq!(Version::parse("1.2.3.4.5"), Err(Error::TooManyComponents));
}

#[test]
fn test_parse_strict_takes_canonical_semver_only() {
    assert!(Version::parse_strict("1.2.3-rc.1+b").is_ok());
    assert_eq!(
        Version::parse_strict("v1.2.3"),
        Err(Error::NotSemVer {
            reason: "a prefix".to_string()
        })
    );
    assert_eq!(
        Version::parse_strict("1.2"),
        Err(Error::NotSemVer {
            reason: "a partial version".to_string()
        })
    );
    assert_eq!(
        Version::parse_strict("1.2.3.4"),
        Err(Error::NotSemVer {
            reason: "a fourth component".to_string()
        })
    );
}

#[test]
fn test_from_str_is_the_lenient_parse() {
    assert_eq!("v1.2".parse::<Version>(), Version::parse("v1.2"));
}
