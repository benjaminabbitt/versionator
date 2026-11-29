use std::path::Path;

use versionator_emit::Provider;

use super::*;
use crate::fakes::{snapshot, World};

#[test]
fn test_the_standard_variables_follow_the_stamp() {
    let mut world = World::new();
    world.snapshot = Some(snapshot(false, true, 5));
    let request = CiRequest {
        provider: Some(Provider::Shell),
        ..CiRequest::default()
    };
    let shown = world.app("/repo").ci(Options::default(), &request).unwrap();
    for line in [
        "export BUILD_NUMBER=\"5\"",
        "export DIRTY=\"true\"",
        "export GIT_BRANCH=\"main\"",
        "export GIT_SHA=\"abc1234def5678901234567890123456789012ab\"",
        "export GIT_SHA_SHORT=\"abc1234\"",
        "export VERSION=\"v1.2.4-dev.5+gabc1234.20261127T143000Z\"",
        "export VERSION_CORE=\"1.2.4\"",
        "export VERSION_MAJOR=\"1\"",
        "export VERSION_METADATA=\"gabc1234.20261127T143000Z\"",
        "export VERSION_MINOR=\"2\"",
        "export VERSION_PATCH=\"4\"",
        "export VERSION_PRERELEASE=\"dev.5\"",
        "export VERSION_REVISION=\"0\"",
        "export VERSION_SEMVER=\"1.2.4-dev.5\"",
    ] {
        assert!(
            shown.text.contains(&format!("{line}\n")),
            "{line} in {}",
            shown.text
        );
    }
}

#[test]
fn test_on_a_tag_the_version_is_the_tag() {
    let world = World::new();
    let request = CiRequest {
        provider: Some(Provider::Shell),
        ..CiRequest::default()
    };
    let shown = world.app("/repo").ci(Options::default(), &request).unwrap();
    assert!(shown.text.contains("export VERSION=\"v1.2.3\"\n"));
    assert!(shown.text.contains("export DIRTY=\"false\"\n"));
}

#[test]
fn test_the_prefix_goes_before_every_name() {
    let world = World::new();
    let request = CiRequest {
        provider: Some(Provider::Shell),
        prefix: "MYAPP_".to_string(),
        output: None,
    };
    let shown = world.app("/repo").ci(Options::default(), &request).unwrap();
    assert!(shown.text.contains("export MYAPP_VERSION=\"v1.2.3\"\n"));
    assert!(shown.text.contains("export MYAPP_VERSION_MAJOR=\"1\"\n"));
    assert!(!shown.text.contains("export VERSION="));
}

#[test]
fn test_the_provider_is_detected_from_the_environment_and_falls_back_to_the_shell() {
    let mut world = World::new();
    world.env = vec![("TF_BUILD", "True")];
    let azure = world
        .app("/repo")
        .ci(Options::default(), &CiRequest::default())
        .unwrap();
    assert_eq!(azure.provider, Provider::Azure);
    assert!(azure
        .text
        .contains("##vso[task.setvariable variable=VERSION]v1.2.3"));
    world.env = vec![];
    let shell = world
        .app("/repo")
        .ci(Options::default(), &CiRequest::default())
        .unwrap();
    assert_eq!(shell.provider, Provider::Shell);
}

#[test]
fn test_an_explicit_provider_wins_over_the_environment() {
    let mut world = World::new();
    world.env = vec![("TF_BUILD", "True")];
    let request = CiRequest {
        provider: Some(Provider::Gitlab),
        ..CiRequest::default()
    };
    assert_eq!(
        world
            .app("/repo")
            .ci(Options::default(), &request)
            .unwrap()
            .provider,
        Provider::Gitlab
    );
}

#[test]
fn test_the_provider_delivers_what_it_prints() {
    let world = World::new();
    let request = CiRequest {
        provider: Some(Provider::Github),
        ..CiRequest::default()
    };
    world.app("/repo").ci(Options::default(), &request).unwrap();
    assert_eq!(*world.delivered.borrow(), [(Provider::Github, 14)]);
}

#[test]
fn test_an_output_file_gets_the_formatted_variables_and_nothing_is_delivered() {
    let world = World::new();
    let request = CiRequest {
        provider: Some(Provider::Shell),
        prefix: String::new(),
        output: Some("version.env".into()),
    };
    let shown = world
        .app("/repo/sub")
        .ci(Options::default(), &request)
        .unwrap();
    assert_eq!(
        shown.written.as_deref(),
        Some(Path::new("/repo/sub/version.env"))
    );
    assert_eq!(shown.text, "");
    let written = world
        .files
        .borrow()
        .get(Path::new("/repo/sub/version.env"))
        .cloned()
        .unwrap();
    assert!(written.contains("export VERSION=\"v1.2.3\"\n"));
    assert!(world.delivered.borrow().is_empty());
}

#[test]
fn test_outside_a_repository_the_git_variables_are_empty() {
    let mut world = World::new();
    world.snapshot = None;
    world.root = None;
    let request = CiRequest {
        provider: Some(Provider::Shell),
        ..CiRequest::default()
    };
    let shown = world.app("/repo").ci(Options::default(), &request).unwrap();
    assert!(shown.text.contains("export GIT_SHA=\"\"\n"));
    assert!(shown.text.contains("export BUILD_NUMBER=\"\"\n"));
    assert!(shown.text.contains("export DIRTY=\"false\"\n"));
}
