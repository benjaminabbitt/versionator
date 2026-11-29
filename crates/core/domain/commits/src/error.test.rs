use super::*;

#[test]
fn test_the_catalog_agrees_with_the_errors() {
    let (name, text) = EN_US;
    assert_eq!(name, env!("CARGO_PKG_NAME"));
    assert_eq!(
        coded_diagnostic::catalog::check(name, text, &diagnostic_samples()),
        []
    );
}

#[test]
fn test_every_code_starts_with_the_crate_name() {
    for sample in diagnostic_samples() {
        assert!(
            sample.code().starts_with("versionator-commits-"),
            "{}",
            sample.code()
        );
    }
}
