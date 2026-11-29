use coded_diagnostic::Report;
use versionator_ports::PortError;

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
            sample.code().starts_with("versionator-app-"),
            "{}",
            sample.code()
        );
    }
}

#[test]
fn test_what_the_user_can_correct_is_a_refusal_the_rest_failures() {
    assert_eq!(
        Error::NoVersionFile {
            dir: "/p".to_string()
        }
        .class(),
        Class::Declined
    );
    assert_eq!(
        Error::Port(PortError::declined(Report::new("x"))).class(),
        Class::Declined
    );
    assert_eq!(
        Error::Port(PortError::failed(Report::new("x"))).class(),
        Class::Failed
    );
    assert_eq!(
        Error::InvalidSet {
            argument: "x".to_string()
        }
        .class(),
        Class::Declined
    );
    assert_eq!(Error::EmitNeedsAFormat.class(), Class::Declined);
    assert_eq!(
        Error::Emit(versionator_emit::Error::EmptyTag { line: 1 }).class(),
        Class::Failed
    );
    for refused in [
        versionator_emit::Error::UnsupportedFormat {
            format: "x".to_string(),
            supported: "y".to_string(),
        },
        versionator_emit::Error::UnknownProvider {
            provider: "x".to_string(),
            supported: "y".to_string(),
        },
    ] {
        assert_eq!(Error::Emit(refused).class(), Class::Declined);
    }
    assert_eq!(
        Error::BadVersionFile {
            path: "/p".to_string(),
            cause: versionator_version::Error::Empty
        }
        .class(),
        Class::Failed
    );
    assert_eq!(
        Error::Stamp(versionator_stamp::Error::InvalidHashLength {
            short: 0,
            medium: 1
        })
        .class(),
        Class::Failed
    );
}

#[test]
fn test_a_passed_through_error_keeps_the_code_and_args_of_its_origin() {
    let port = Error::Port(PortError::failed(
        Report::new("versionator-git-timeout").arg("seconds", 30u64),
    ));
    assert_eq!(port.code(), "versionator-git-timeout");
    assert_eq!(port.to_string(), "versionator-git-timeout seconds=30");
    let emit = Error::from(versionator_emit::Error::UnknownProvider {
        provider: "x".to_string(),
        supported: "y".to_string(),
    });
    assert_eq!(emit.code(), "versionator-emit-unknown-provider");
    let stamp = Error::from(versionator_stamp::Error::InvalidHashLength {
        short: 0,
        medium: 1,
    });
    assert_eq!(stamp.code(), "versionator-stamp-invalid-hash-length");
}

#[test]
fn test_the_warning_is_a_report() {
    let warning = Warning::DeprecatedVariable {
        old: "Major".to_string(),
        new: "major".to_string(),
    };
    assert_eq!(
        warning.report().to_string(),
        "versionator-app-deprecated-variable old=Major new=major"
    );
}
