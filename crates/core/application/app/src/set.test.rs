use std::path::PathBuf;

use crate::fakes::World;
use crate::{Error, Options, SetRequest};

fn request(version: &str) -> SetRequest {
    SetRequest {
        version: version.to_string(),
    }
}

fn version_text(world: &World) -> String {
    world.files.borrow()[&PathBuf::from("/repo/VERSION")].clone()
}

#[test]
fn test_set_writes_the_version_bare_with_a_newline() {
    let world = World::new();
    let done = world
        .app("/repo")
        .set(Options::default(), &request("v2.0.0"))
        .unwrap();
    assert_eq!(version_text(&world), "2.0.0\n");
    assert_eq!(done.from.to_string(), "1.2.3");
    assert_eq!(done.to.to_string(), "2.0.0");
    assert_eq!(done.written, [PathBuf::from("/repo/VERSION")]);
}

#[test]
fn test_set_takes_what_valid_semver_allows() {
    for text in [
        "1.0.0-vendor",
        "0.0.0-20191109021931-daa7c04131f5",
        "1.0.0+5-x",
        "1.2.3.4",
    ] {
        let world = World::new();
        world
            .app("/repo")
            .set(Options::default(), &request(text))
            .unwrap();
        assert_eq!(version_text(&world), format!("{text}\n"));
    }
}

#[test]
fn test_set_refuses_what_is_not_a_version_and_writes_nothing() {
    let world = World::new();
    let error = world
        .app("/repo")
        .set(Options::default(), &request("1.0.*"))
        .unwrap_err();
    assert!(matches!(error, Error::InvalidVersion { .. }));
    assert!(world.files.borrow().is_empty());
}

#[test]
fn test_set_makes_every_configured_update_before_it_writes_anything() {
    let mut world = World::new();
    world.settings.updates = vec![versionator_ports::Update {
        file: "package.json".to_string(),
        path: "version".to_string(),
        template: "{{MajorMinorPatch}}{{PreReleaseWithDash}}".to_string(),
        format: None,
    }];
    world.file("/repo/package.json", "old");
    let done = world
        .app("/repo")
        .set(Options::default(), &request("0.7.0-pre1"))
        .unwrap();
    assert_eq!(
        world.files.borrow()[&PathBuf::from("/repo/package.json")],
        "version=0.7.0-pre1"
    );
    assert_eq!(
        done.written,
        [
            PathBuf::from("/repo/package.json"),
            PathBuf::from("/repo/VERSION")
        ]
    );
}

#[test]
fn test_a_failing_update_leaves_every_file_as_it_was() {
    let mut world = World::new();
    world.settings.updates = vec![versionator_ports::Update {
        file: "gone.json".to_string(),
        path: "version".to_string(),
        template: "{{MajorMinorPatch}}".to_string(),
        format: None,
    }];
    let error = world
        .app("/repo")
        .set(Options::default(), &request("2.0.0"))
        .unwrap_err();
    assert!(matches!(error, Error::Port(_)));
    assert!(
        world.files.borrow().is_empty(),
        "VERSION was not written either"
    );
}

#[test]
fn test_set_without_a_version_file_is_refused() {
    let mut world = World::new();
    world.version_path = None;
    let error = world
        .app("/repo")
        .set(Options::default(), &request("2.0.0"))
        .unwrap_err();
    assert!(matches!(error, Error::NoVersionFile { .. }));
}
