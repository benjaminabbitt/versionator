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
            sample.code().starts_with("versionator-git-"),
            "{}",
            sample.code()
        );
    }
}

#[test]
fn test_only_the_states_the_user_can_fix_are_refusals() {
    assert!(Error::ShallowClone.is_declined());
    assert!(Error::NoCommits { dir: String::new() }.is_declined());
    assert!(!Error::GitFailed {
        command: String::new(),
        dir: String::new(),
        stderr: String::new()
    }
    .is_declined());
    assert!(!Error::GitOutput {
        command: String::new(),
        output: String::new()
    }
    .is_declined());
}
