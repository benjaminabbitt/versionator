use super::*;
use crate::fakes::World;

#[test]
fn test_the_variables_are_listed_with_their_values_by_name() {
    let world = World::new();
    let shown = world.app("/repo").vars(Options::default()).unwrap();
    let get = |name: &str| {
        shown
            .entries
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    };
    assert_eq!(get("major"), Some("1"));
    assert_eq!(get("major_minor_patch"), Some("1.2.3"));
    assert_eq!(get("prefix"), Some("v"));
    assert_eq!(get("short_hash"), Some("abc1234"));
    assert_eq!(get("commit.author"), Some("Ada"));
    assert_eq!(get("build.year"), Some("2026"));
    assert_eq!(get("on_tag"), Some("true"));
    assert!(
        shown.entries.windows(2).all(|pair| pair[0].0 <= pair[1].0),
        "sorted by name"
    );
}

#[test]
fn test_the_custom_variables_are_listed_too() {
    let mut world = World::new();
    world.settings.custom = vec![("BuildEnv".to_string(), "production".to_string())];
    let shown = world.app("/repo").vars(Options::default()).unwrap();
    assert!(shown
        .entries
        .contains(&("BuildEnv".to_string(), "production".to_string())));
}

#[test]
fn test_no_version_file_is_the_same_refusal_as_elsewhere() {
    let mut world = World::new();
    world.version_path = None;
    assert!(matches!(
        world.app("/repo").vars(Options::default()),
        Err(Error::NoVersionFile { .. })
    ));
}
