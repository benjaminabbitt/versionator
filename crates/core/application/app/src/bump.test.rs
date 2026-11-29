use std::path::PathBuf;

use versionator_commits::{Mode, Pre1_0};
use versionator_version::Level;

use crate::fakes::{snapshot, World};
use crate::{BumpRequest, Bumped, Direction, Error, Options, Why};

fn asked(step: Option<(Level, Direction)>) -> BumpRequest {
    BumpRequest {
        step,
        mode: Mode::All,
        dry_run: false,
    }
}

fn written(world: &World) -> Option<String> {
    world
        .files
        .borrow()
        .get(&PathBuf::from("/repo/VERSION"))
        .cloned()
}

fn commits(world: &mut World, messages: &[&str]) {
    world.snapshot = Some(snapshot(false, false, messages.len() as u64));
    world.messages = messages.iter().map(|m| m.to_string()).collect();
}

fn auto(world: &World) -> Bumped {
    world
        .app("/repo")
        .bump(Options::default(), &asked(None))
        .unwrap()
        .bumped
}

#[test]
fn test_a_level_and_a_direction_move_the_version_and_write_it() {
    let world = World::new();
    world
        .app("/repo")
        .bump(
            Options::default(),
            &asked(Some((Level::Minor, Direction::Increment))),
        )
        .unwrap();
    assert_eq!(written(&world).as_deref(), Some("1.3.0\n"));
}

#[test]
fn test_an_increment_clears_the_declared_prerelease_and_keeps_the_metadata() {
    let mut world = World::new();
    world.version_text = "1.2.3-rc.1+b.5\n".to_string();
    world
        .app("/repo")
        .bump(
            Options::default(),
            &asked(Some((Level::Patch, Direction::Increment))),
        )
        .unwrap();
    assert_eq!(written(&world).as_deref(), Some("1.2.4+b.5\n"));
}

#[test]
fn test_a_decrement_below_zero_is_a_failure_and_writes_nothing() {
    let mut world = World::new();
    world.version_text = "0.0.0\n".to_string();
    let error = world
        .app("/repo")
        .bump(
            Options::default(),
            &asked(Some((Level::Major, Direction::Decrement))),
        )
        .unwrap_err();
    assert!(matches!(error, Error::Version(_)));
    assert_eq!(error.class(), crate::Class::Failed);
    assert_eq!(written(&world), None);
}

#[test]
fn test_a_dry_run_says_what_would_move_and_writes_nothing() {
    let world = World::new();
    let mut request = asked(Some((Level::Major, Direction::Increment)));
    request.dry_run = true;
    let done = world
        .app("/repo")
        .bump(Options::default(), &request)
        .unwrap();
    assert!(matches!(done.bumped, Bumped::Moved { dry_run: true, .. }));
    assert_eq!(written(&world), None);
}

#[test]
fn test_the_commits_since_the_tag_choose_the_level() {
    let mut world = World::new();
    commits(&mut world, &["fix: bug", "feat: new thing", "chore: tidy"]);
    let Bumped::Moved {
        to, level, because, ..
    } = auto(&world)
    else {
        panic!()
    };
    assert_eq!(to.to_string(), "1.3.0");
    assert_eq!(level, Level::Minor);
    assert_eq!(because.as_deref(), Some("feat: new thing"));
    assert_eq!(written(&world).as_deref(), Some("1.3.0\n"));
}

#[test]
fn test_the_commits_are_asked_for_after_the_latest_tag() {
    let mut world = World::new();
    commits(&mut world, &["fix: bug"]);
    auto(&world);
    assert_eq!(world.calls.borrow()[0], "messages-since Some(\"v1.2.3\")");
}

#[test]
fn test_a_bump_is_counted_from_the_tag_so_running_it_twice_changes_nothing() {
    let mut world = World::new();
    commits(&mut world, &["feat: new thing"]);
    auto(&world);
    // VERSION now says 1.3.0; the tag is still v1.2.3 and the commits the same.
    world.version_text = written(&world).unwrap();
    let Bumped::Unchanged { why, version } = auto(&world) else {
        panic!()
    };
    assert_eq!(why, Why::UpToDate);
    assert_eq!(version.to_string(), "1.3.0");
    assert_eq!(written(&world).as_deref(), Some("1.3.0\n"));
}

#[test]
fn test_a_version_set_past_what_the_commits_ask_is_left_alone() {
    let mut world = World::new();
    commits(&mut world, &["fix: bug"]);
    world.version_text = "2.0.0\n".to_string();
    assert!(matches!(
        auto(&world),
        Bumped::Unchanged {
            why: Why::UpToDate,
            ..
        }
    ));
}

#[test]
fn test_no_commit_that_asks_for_a_bump_leaves_the_version() {
    let mut world = World::new();
    commits(&mut world, &["chore: tidy"]);
    assert!(matches!(
        auto(&world),
        Bumped::Unchanged {
            why: Why::NoCommits,
            ..
        }
    ));
    assert_eq!(written(&world), None);
}

#[test]
fn test_a_skip_marker_leaves_the_version() {
    let mut world = World::new();
    commits(&mut world, &["feat: new thing +semver:skip"]);
    assert!(matches!(
        auto(&world),
        Bumped::Unchanged {
            why: Why::Skipped,
            ..
        }
    ));
}

#[test]
fn test_before_1_0_a_breaking_change_bumps_the_minor_unless_strict() {
    let mut world = World::new();
    world.snapshot = Some(snapshot(false, false, 1));
    world.snapshot.as_mut().unwrap().state.latest_tag = Some("v0.4.2".to_string());
    world.snapshot.as_mut().unwrap().state.latest_version =
        Some(versionator_version::Version::parse("0.4.2").unwrap());
    world.version_text = "0.4.2\n".to_string();
    world.messages = vec!["feat!: breaking".to_string()];
    let Bumped::Moved { to, .. } = auto(&world) else {
        panic!()
    };
    assert_eq!(to.to_string(), "0.5.0");
    world.settings.pre_1_0 = Pre1_0::Strict;
    let Bumped::Moved { to, .. } = auto(&world) else {
        panic!()
    };
    assert_eq!(to.to_string(), "1.0.0");
}

#[test]
fn test_without_a_tag_the_commits_count_from_the_version_file() {
    let mut world = World::new();
    commits(&mut world, &["fix: bug"]);
    let state = &mut world.snapshot.as_mut().unwrap().state;
    state.latest_tag = None;
    state.latest_version = None;
    let Bumped::Moved { to, .. } = auto(&world) else {
        panic!()
    };
    assert_eq!(to.to_string(), "1.2.4");
    assert_eq!(world.calls.borrow()[0], "messages-since None");
}

#[test]
fn test_the_mode_chooses_which_markers_count() {
    let mut world = World::new();
    commits(&mut world, &["feat: ignored", "chore: stuff +semver:patch"]);
    let mut request = asked(None);
    request.mode = Mode::Semver;
    let done = world
        .app("/repo")
        .bump(Options::default(), &request)
        .unwrap();
    let Bumped::Moved { to, .. } = done.bumped else {
        panic!()
    };
    assert_eq!(to.to_string(), "1.2.4");
}

#[test]
fn test_a_bump_writes_the_configured_updates_with_the_version() {
    let mut world = World::new();
    world.settings.updates = vec![versionator_ports::Update {
        file: "Cargo.toml".to_string(),
        path: "package.version".to_string(),
        template: "{{MajorMinorPatch}}".to_string(),
        format: None,
    }];
    world.file("/repo/Cargo.toml", "x");
    world
        .app("/repo")
        .bump(
            Options::default(),
            &asked(Some((Level::Minor, Direction::Increment))),
        )
        .unwrap();
    assert_eq!(
        world.files.borrow()[&PathBuf::from("/repo/Cargo.toml")],
        "package.version=1.3.0"
    );
}
