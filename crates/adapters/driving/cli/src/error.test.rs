use cli_support::Exit;

use super::*;

#[test]
fn test_catalog_agrees_with_the_errors() {
    let (name, text) = EN_US;
    assert_eq!(name, env!("CARGO_PKG_NAME"));
    assert_eq!(
        coded_diagnostic::catalog::check(name, text, &diagnostic_samples()),
        []
    );
}

#[test]
fn test_usage_error_code_starts_with_the_crate_name() {
    let error = CliError::Usage {
        message: "x".to_string(),
    };
    assert_eq!(error.code(), "versionator-cli-usage");
}

#[test]
fn test_usage_error_is_refused_with_48() {
    let error = CliError::Usage {
        message: "x".to_string(),
    };
    assert_eq!(error.exit(), Exit::usage(true));
    assert_eq!(error.exit().code(false), 48);
}
