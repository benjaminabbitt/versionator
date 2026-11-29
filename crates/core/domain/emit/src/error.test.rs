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
fn test_every_code_starts_with_the_crate_name_and_is_distinct() {
    let codes: Vec<String> = diagnostic_samples()
        .iter()
        .map(|d| d.code().to_string())
        .collect();
    assert!(
        codes.iter().all(|c| c.starts_with("versionator-emit-")),
        "{codes:?}"
    );
    let mut unique = codes.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), codes.len());
}
