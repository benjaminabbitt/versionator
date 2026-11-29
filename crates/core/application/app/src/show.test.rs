use super::*;
use crate::fakes::{snapshot, World};

fn request(template: &str) -> ShowRequest {
    ShowRequest {
        template: Some(template.to_string()),
        set: vec![],
    }
}

#[test]
fn test_without_a_template_the_stamp_is_the_answer() {
    let world = World::new();
    let shown = world
        .app("/repo")
        .show(Options::default(), &ShowRequest::default())
        .unwrap();
    assert_eq!(shown.stamp.text(), "v1.2.3");
    assert_eq!(shown.rendered, None);
    assert!(shown.warnings.is_empty());
}

#[test]
fn test_a_template_is_rendered_with_the_stamps_version() {
    let mut world = World::new();
    world.snapshot = Some(snapshot(false, false, 5));
    let shown = world
        .app("/repo")
        .show(
            Options::default(),
            &request("{{prefix}}{{major_minor_patch}}|{{prerelease}}|{{metadata}}|{{short_hash}}"),
        )
        .unwrap();
    assert_eq!(
        shown.rendered.as_deref(),
        Some("v1.2.4|dev.5|gabc1234|abc1234")
    );
}

#[test]
fn test_set_values_win_over_the_configurations_custom_variables() {
    let mut world = World::new();
    world.settings.custom = vec![("Env".to_string(), "dev".to_string())];
    let both = ShowRequest {
        template: Some("{{Env}}".to_string()),
        set: vec![("Env".to_string(), "prod".to_string())],
    };
    let shown = world.app("/repo").show(Options::default(), &both).unwrap();
    assert_eq!(shown.rendered.as_deref(), Some("prod"));
    let configured = world
        .app("/repo")
        .show(Options::default(), &request("{{Env}}"))
        .unwrap();
    assert_eq!(configured.rendered.as_deref(), Some("dev"));
}

#[test]
fn test_an_old_variable_name_renders_and_is_reported() {
    let world = World::new();
    let shown = world
        .app("/repo")
        .show(Options::default(), &request("{{MajorMinorPatch}}"))
        .unwrap();
    assert_eq!(shown.rendered.as_deref(), Some("1.2.3"));
    assert_eq!(
        shown.warnings.last().unwrap().to_string(),
        "versionator-app-deprecated-variable old=MajorMinorPatch new=major_minor_patch"
    );
}

#[test]
fn test_an_unknown_variable_is_an_error() {
    let world = World::new();
    let error = world
        .app("/repo")
        .show(Options::default(), &request("{{nope}}"))
        .unwrap_err();
    assert_eq!(
        error,
        Error::Emit(versionator_emit::Error::UnknownVariable {
            name: "nope".to_string(),
            line: 1
        })
    );
}

#[test]
fn test_a_template_that_does_not_parse_is_an_error() {
    let world = World::new();
    let error = world
        .app("/repo")
        .show(Options::default(), &request("{{open"))
        .unwrap_err();
    assert_eq!(
        error,
        Error::Emit(versionator_emit::Error::UnclosedTag { line: 1 })
    );
}

#[test]
fn test_the_dirty_variables_follow_the_snapshot() {
    let mut world = World::new();
    world.snapshot = Some(snapshot(false, true, 2));
    let shown = world
        .app("/repo")
        .show(
            Options::default(),
            &request("[{{uncommitted_changes}}|{{dirty}}]"),
        )
        .unwrap();
    assert_eq!(shown.rendered.as_deref(), Some("[1|dirty]"));
}
