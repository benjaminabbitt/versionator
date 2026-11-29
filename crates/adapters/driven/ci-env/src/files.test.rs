use std::collections::BTreeMap;
use std::path::Path;

use coded_diagnostic::Diagnostic;
use file_system::{Fs, Rooted};
use versionator_emit::Provider;

use super::*;

fn vars() -> BTreeMap<String, String> {
    BTreeMap::from([
        ("VERSION".to_string(), "v1.2.3".to_string()),
        ("VERSION_MAJOR".to_string(), "1".to_string()),
    ])
}

fn at(path: &str) -> Option<PathBuf> {
    Some(Path::new(path).to_path_buf())
}

fn read(fs: &Rooted, path: &str) -> String {
    fs.read_to_string(Path::new(path)).unwrap()
}

#[test]
fn test_github_appends_lower_dashed_names_to_the_output_file() {
    let fs = Rooted::temp().unwrap();
    let targets = Targets {
        github_output: at("/out"),
        ..Targets::default()
    };
    let said = CiFiles::new(&fs, targets)
        .deliver(Provider::Github, &vars())
        .unwrap();
    assert_eq!(read(&fs, "/out"), "version=v1.2.3\nversion-major=1\n");
    assert_eq!(said, "Set 2 variables in GitHub Actions\n");
}

#[test]
fn test_github_appends_the_names_as_they_are_to_the_env_file() {
    let fs = Rooted::temp().unwrap();
    let targets = Targets {
        github_env: at("/env"),
        ..Targets::default()
    };
    CiFiles::new(&fs, targets)
        .deliver(Provider::Github, &vars())
        .unwrap();
    assert_eq!(read(&fs, "/env"), "VERSION=v1.2.3\nVERSION_MAJOR=1\n");
}

#[test]
fn test_github_adds_to_what_the_files_hold() {
    let fs = Rooted::temp().unwrap();
    let targets = Targets {
        github_env: at("/env"),
        ..Targets::default()
    };
    let files = CiFiles::new(&fs, targets);
    files.deliver(Provider::Github, &vars()).unwrap();
    files.deliver(Provider::Github, &vars()).unwrap();
    assert_eq!(read(&fs, "/env").lines().count(), 4);
}

#[test]
fn test_github_outside_actions_prints_the_variables() {
    let fs = Rooted::temp().unwrap();
    let said = CiFiles::new(&fs, Targets::default())
        .deliver(Provider::Github, &vars())
        .unwrap();
    assert_eq!(said, Provider::Github.format(&vars()));
    assert!(said.starts_with("# GitHub Actions Output Variables\n"));
}

#[test]
fn test_circleci_appends_exports_to_bash_env() {
    let fs = Rooted::temp().unwrap();
    let targets = Targets {
        bash_env: at("/bash"),
        ..Targets::default()
    };
    let said = CiFiles::new(&fs, targets)
        .deliver(Provider::Circleci, &vars())
        .unwrap();
    assert_eq!(
        read(&fs, "/bash"),
        "export VERSION=\"v1.2.3\"\nexport VERSION_MAJOR=\"1\"\n"
    );
    assert_eq!(said, "Appended 2 variables to BASH_ENV\n");
}

#[test]
fn test_circleci_without_bash_env_prints_the_exports() {
    let fs = Rooted::temp().unwrap();
    let said = CiFiles::new(&fs, Targets::default())
        .deliver(Provider::Circleci, &vars())
        .unwrap();
    assert_eq!(said, Provider::Circleci.format(&vars()));
}

#[test]
fn test_the_other_providers_print_even_when_the_files_are_known() {
    let fs = Rooted::temp().unwrap();
    let targets = Targets {
        github_output: at("/out"),
        github_env: at("/env"),
        bash_env: at("/bash"),
    };
    let files = CiFiles::new(&fs, targets);
    for provider in [
        Provider::Gitlab,
        Provider::Azure,
        Provider::Jenkins,
        Provider::Shell,
    ] {
        assert_eq!(
            files.deliver(provider, &vars()).unwrap(),
            provider.format(&vars())
        );
    }
    assert!(!fs.exists(Path::new("/out")).unwrap());
}

#[test]
fn test_a_file_that_cannot_be_appended_to_is_a_failure_naming_it() {
    let fs = Rooted::temp().unwrap();
    let targets = Targets {
        github_env: at("/missing/dir/env"),
        ..Targets::default()
    };
    let error = CiFiles::new(&fs, targets)
        .deliver(Provider::Github, &vars())
        .unwrap_err();
    assert!(!error.declined);
    assert_eq!(error.cause.code(), "versionator-ci-env-append-failed");
    assert!(error.cause.to_string().contains("GITHUB_ENV"));
}
