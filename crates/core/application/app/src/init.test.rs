use std::path::PathBuf;

use crate::fakes::World;
use crate::{Error, InitRequest};

fn init(world: &World, request: &InitRequest) -> Result<Vec<PathBuf>, Error> {
    world.app("/new").init(request)
}

#[test]
fn test_init_writes_a_first_version_in_the_working_directory() {
    let world = World::new();
    let files = init(&world, &InitRequest::default()).unwrap();
    assert_eq!(files, [PathBuf::from("/new/VERSION")]);
    assert_eq!(
        world.files.borrow()[&PathBuf::from("/new/VERSION")],
        "0.0.1\n"
    );
}

#[test]
fn test_init_takes_the_version_asked_for_bare() {
    let world = World::new();
    let request = InitRequest {
        version: Some("v2.0.0".to_string()),
        ..InitRequest::default()
    };
    init(&world, &request).unwrap();
    assert_eq!(
        world.files.borrow()[&PathBuf::from("/new/VERSION")],
        "2.0.0\n"
    );
}

#[test]
fn test_init_refuses_a_version_that_is_not_one() {
    let world = World::new();
    let request = InitRequest {
        version: Some("x".to_string()),
        ..InitRequest::default()
    };
    assert!(matches!(
        init(&world, &request),
        Err(Error::InvalidVersion { .. })
    ));
}

#[test]
fn test_init_does_not_replace_a_version_file_without_force() {
    let world = World::new();
    world.file("/new/VERSION", "9.9.9\n");
    assert!(matches!(
        init(&world, &InitRequest::default()),
        Err(Error::AlreadyThere { .. })
    ));
    assert_eq!(
        world.files.borrow()[&PathBuf::from("/new/VERSION")],
        "9.9.9\n"
    );
    let forced = InitRequest {
        force: true,
        ..InitRequest::default()
    };
    init(&world, &forced).unwrap();
    assert_eq!(
        world.files.borrow()[&PathBuf::from("/new/VERSION")],
        "0.0.1\n"
    );
}

#[test]
fn test_init_with_config_writes_a_configuration_that_names_its_schema_and_prefix() {
    let world = World::new();
    let request = InitRequest {
        config: true,
        ..InitRequest::default()
    };
    let files = init(&world, &request).unwrap();
    assert_eq!(files.len(), 2);
    let config = world.files.borrow()[&PathBuf::from("/new/.versionator.yaml")].clone();
    assert!(config.starts_with("schema_version: 1\n"));
    assert!(config.contains("prefix:"));
}

#[test]
fn test_init_checks_every_file_before_it_writes_one() {
    let world = World::new();
    world.file("/new/.versionator.yaml", "x");
    let request = InitRequest {
        config: true,
        ..InitRequest::default()
    };
    assert!(init(&world, &request).is_err());
    assert!(!world
        .files
        .borrow()
        .contains_key(&PathBuf::from("/new/VERSION")));
}

#[test]
fn test_the_sample_configuration_uses_the_current_variable_names() {
    let world = World::new();
    let request = InitRequest {
        config: true,
        ..InitRequest::default()
    };
    init(&world, &request).unwrap();
    let config = world.files.borrow()[&PathBuf::from("/new/.versionator.yaml")].clone();
    assert!(
        config.contains("{{major_minor_patch}}{{prerelease_with_dash}}"),
        "{config}"
    );
    assert!(
        !config.contains("MajorMinorPatch") && !config.contains("PreReleaseWithDash"),
        "{config}"
    );
}
