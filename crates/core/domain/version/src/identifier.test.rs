use super::*;
use crate::Error;

#[test]
fn test_a_prerelease_identifier_may_be_alphanumeric_numeric_or_dashes() {
    for text in [
        "alpha", "rc1", "0", "7", "x-y-z", "--", "5114f85", "0abc", "1abc",
    ] {
        assert_eq!(
            Identifier::prerelease(text).unwrap().as_str(),
            text,
            "{text}"
        );
    }
}

#[test]
fn test_a_numeric_prerelease_identifier_has_no_leading_zero() {
    for text in ["01", "00", "007"] {
        assert_eq!(
            Identifier::prerelease(text),
            Err(Error::LeadingZero {
                part: text.to_string()
            }),
            "{text}"
        );
    }
}

#[test]
fn test_a_metadata_identifier_may_have_a_leading_zero() {
    assert_eq!(Identifier::metadata("001").unwrap().as_str(), "001");
    assert_eq!(
        Identifier::metadata("21AF26D3----117B344092BD")
            .unwrap()
            .as_str(),
        "21AF26D3----117B344092BD"
    );
}

#[test]
fn test_an_empty_identifier_is_refused() {
    assert_eq!(
        Identifier::prerelease(""),
        Err(Error::EmptyIdentifier {
            section: "pre-release".to_string()
        })
    );
    assert_eq!(
        Identifier::metadata(""),
        Err(Error::EmptyIdentifier {
            section: "metadata".to_string()
        })
    );
}

#[test]
fn test_a_character_outside_the_identifier_alphabet_is_refused() {
    for (text, bad) in [
        ("a_b", '_'),
        ("\u{e9}", '\u{e9}'),
        ("a b", ' '),
        ("a+b", '+'),
        ("a.b", '.'),
    ] {
        assert_eq!(
            Identifier::prerelease(text),
            Err(Error::InvalidCharacter {
                section: "pre-release".to_string(),
                character: bad
            }),
            "{text}"
        );
    }
    assert_eq!(
        Identifier::metadata("a_b"),
        Err(Error::InvalidCharacter {
            section: "metadata".to_string(),
            character: '_'
        })
    );
}

#[test]
fn test_numeric_means_digits_only() {
    assert!(Identifier::prerelease("12").unwrap().is_numeric());
    assert!(Identifier::metadata("007").unwrap().is_numeric());
    assert!(!Identifier::prerelease("1a").unwrap().is_numeric());
    assert!(!Identifier::prerelease("--").unwrap().is_numeric());
}

#[test]
fn test_a_list_is_split_on_dots_and_each_part_checked() {
    let ids = Identifier::prerelease_list("alpha.1.x-y").unwrap();
    assert_eq!(
        ids.iter().map(Identifier::as_str).collect::<Vec<_>>(),
        ["alpha", "1", "x-y"]
    );
    assert_eq!(Identifier::prerelease_list(""), Ok(Vec::new()));
    assert_eq!(
        Identifier::prerelease_list("a..b"),
        Err(Error::EmptyIdentifier {
            section: "pre-release".to_string()
        })
    );
    assert_eq!(
        Identifier::metadata_list("build.01"),
        Ok(vec![
            Identifier::metadata("build").unwrap(),
            Identifier::metadata("01").unwrap()
        ])
    );
}

#[test]
fn test_numeric_identifiers_compare_as_numbers_and_below_alphanumeric() {
    use std::cmp::Ordering::*;
    let p = |s| Identifier::prerelease(s).unwrap();
    assert_eq!(p("2").precedence_cmp(&p("11")), Less);
    assert_eq!(p("11").precedence_cmp(&p("2")), Greater);
    assert_eq!(p("1").precedence_cmp(&p("alpha")), Less);
    assert_eq!(p("alpha").precedence_cmp(&p("1")), Greater);
    assert_eq!(p("alpha").precedence_cmp(&p("beta")), Less);
    assert_eq!(p("beta").precedence_cmp(&p("alpha")), Greater);
    assert_eq!(p("rc").precedence_cmp(&p("rc")), Equal);
    assert_eq!(
        p("Z").precedence_cmp(&p("a")),
        Less,
        "ASCII order: upper before lower"
    );
}

#[test]
fn test_numeric_identifiers_longer_than_a_u64_still_compare_as_numbers() {
    use std::cmp::Ordering::*;
    let big = Identifier::prerelease("123456789012345678901234567890").unwrap();
    let bigger = Identifier::prerelease("123456789012345678901234567891").unwrap();
    assert_eq!(big.precedence_cmp(&bigger), Less);
    assert_eq!(
        bigger.precedence_cmp(&Identifier::prerelease("99999999999999999999").unwrap()),
        Greater
    );
}
