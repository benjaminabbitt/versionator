use super::*;

fn samples_all() -> Vec<Box<dyn coded_diagnostic::Diagnostic>> {
    diagnostic_samples()
}

#[test]
fn test_the_catalog_agrees_with_the_errors() {
    let (name, text) = EN_US;
    assert_eq!(name, env!("CARGO_PKG_NAME"));
    assert_eq!(
        coded_diagnostic::catalog::check(name, text, &samples_all()),
        []
    );
}

#[test]
fn test_every_code_starts_with_the_crate_name_and_is_distinct() {
    let codes: Vec<String> = samples_all().iter().map(|d| d.code().to_string()).collect();
    assert!(
        codes.iter().all(|c| c.starts_with("versionator-version-")),
        "{codes:?}"
    );
    let mut unique = codes.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), codes.len());
}

#[test]
fn test_display_is_the_code_then_the_args() {
    let error = Error::CannotDecrement {
        level: "major".to_string(),
    };
    assert_eq!(
        error.to_string(),
        "versionator-version-cannot-decrement level=major"
    );
}
