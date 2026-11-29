use super::*;
use crate::Error;

fn context(major: u64, pre_1_0: Pre1_0) -> Context {
    Context { major, pre_1_0 }
}

fn analyze_all(messages: &[&str], major: u64) -> Analysis {
    analyze(messages, Mode::All, context(major, Pre1_0::Unstable))
}

#[test]
fn test_the_highest_level_wins() {
    let analysis = analyze_all(&["fix: bug", "feat: new", "fix: another"], 1);
    assert_eq!(analysis.bump, Kind::Minor);
    assert_eq!(analysis.triggering, Some(1));
    assert_eq!(analysis.count, 3);
    assert_eq!(analysis.commits.len(), 3);
}

#[test]
fn test_the_first_of_equal_levels_is_the_triggering_commit() {
    let analysis = analyze_all(&["feat: a", "feat: b"], 1);
    assert_eq!(analysis.triggering, Some(0));
}

#[test]
fn test_no_bump_when_nothing_bumps() {
    let analysis = analyze_all(&["chore: tidy", "docs: words"], 1);
    assert_eq!(analysis.bump, Kind::None);
    assert_eq!(analysis.triggering, None);
    assert_eq!(analysis.outcome(), Outcome::Nothing);
}

#[test]
fn test_no_commits_is_no_bump() {
    let analysis = analyze_all(&[], 1);
    assert_eq!((analysis.bump, analysis.count), (Kind::None, 0));
    assert_eq!(analysis.outcome(), Outcome::Nothing);
}

#[test]
fn test_skip_beats_everything_and_stops_the_reading() {
    let analysis = analyze_all(&["feat!: big", "chore: x +semver:skip", "fix: later"], 1);
    assert_eq!(analysis.bump, Kind::Skip);
    assert_eq!(analysis.triggering, Some(1));
    assert_eq!(
        analysis.commits.len(),
        2,
        "the commits after the skip are not read"
    );
    assert_eq!(analysis.count, 3);
    assert_eq!(analysis.outcome(), Outcome::Skip { commit: 1 });
}

#[test]
fn test_the_outcome_names_the_level_and_the_commit() {
    assert_eq!(
        analyze_all(&["fix: a"], 1).outcome(),
        Outcome::Bump {
            level: Level::Patch,
            commit: 0
        }
    );
    assert_eq!(
        analyze_all(&["chore: a", "feat: b"], 1).outcome(),
        Outcome::Bump {
            level: Level::Minor,
            commit: 1
        }
    );
    assert_eq!(
        analyze_all(&["feat!: a"], 1).outcome(),
        Outcome::Bump {
            level: Level::Major,
            commit: 0
        }
    );
}

#[test]
fn test_before_1_0_a_breaking_change_bumps_the_minor_and_a_feature_the_patch() {
    assert_eq!(analyze_all(&["feat!: a"], 0).bump, Kind::Minor);
    assert_eq!(analyze_all(&["feat: a"], 0).bump, Kind::Patch);
    assert_eq!(analyze_all(&["fix: a"], 0).bump, Kind::Patch);
    assert_eq!(
        analyze_all(&["fix: a\n\nBREAKING CHANGE: b"], 0).bump,
        Kind::Minor
    );
    assert_eq!(analyze_all(&["chore: a"], 0).bump, Kind::None);
}

#[test]
fn test_before_1_0_the_levels_are_compared_after_the_rule() {
    let analysis = analyze_all(&["feat: a", "feat!: b", "fix: c"], 0);
    assert_eq!(analysis.bump, Kind::Minor);
    assert_eq!(analysis.triggering, Some(1));
}

#[test]
fn test_a_footer_on_a_plain_message_is_softened_like_a_breaking_header() {
    assert_eq!(
        analyze_all(&["tidy\n\nBREAKING CHANGE: x"], 0).bump,
        Kind::Minor
    );
    assert_eq!(
        analyze_all(&["tidy\n\nBREAKING CHANGE: x"], 1).bump,
        Kind::Major
    );
    let strict = analyze(
        &["tidy\n\nBREAKING CHANGE: x"],
        Mode::All,
        context(0, Pre1_0::Strict),
    );
    assert_eq!(strict.bump, Kind::Major);
}

#[test]
fn test_a_semver_marker_is_not_softened_before_1_0() {
    assert_eq!(
        analyze_all(&["chore: x +semver:major"], 0).bump,
        Kind::Major
    );
    assert_eq!(
        analyze_all(&["chore: x +semver:minor"], 0).bump,
        Kind::Minor
    );
    assert_eq!(
        analyze_all(&["chore: x +semver:patch"], 0).bump,
        Kind::Patch
    );
}

#[test]
fn test_strict_reads_a_breaking_change_as_major_before_1_0() {
    let strict = |messages: &[&str]| analyze(messages, Mode::All, context(0, Pre1_0::Strict)).bump;
    assert_eq!(strict(&["feat!: a"]), Kind::Major);
    assert_eq!(strict(&["feat: a"]), Kind::Minor);
    assert_eq!(strict(&["fix: a"]), Kind::Patch);
}

#[test]
fn test_from_1_0_the_rule_is_the_plain_one() {
    assert_eq!(analyze_all(&["feat!: a"], 1).bump, Kind::Major);
    assert_eq!(analyze_all(&["feat: a"], 1).bump, Kind::Minor);
    assert_eq!(analyze_all(&["feat!: a"], 2).bump, Kind::Major);
}

#[test]
fn test_the_mode_applies_to_every_commit() {
    let only_markers = analyze(
        &["feat!: a", "chore: b +semver:patch"],
        Mode::Semver,
        context(1, Pre1_0::Unstable),
    );
    assert_eq!(only_markers.bump, Kind::Patch);
    let only_conventional = analyze(
        &["chore: a +semver:major", "fix: b"],
        Mode::Conventional,
        context(1, Pre1_0::Unstable),
    );
    assert_eq!(only_conventional.bump, Kind::Patch);
}

#[test]
fn test_each_commit_keeps_the_kind_it_was_read_with() {
    let analysis = analyze_all(&["feat!: a"], 0);
    assert_eq!(analysis.commits[0].kind, Kind::Major, "read as written");
}

#[test]
fn test_kind_levels_and_names() {
    assert_eq!(Kind::Major.level(), Some(Level::Major));
    assert_eq!(Kind::Minor.level(), Some(Level::Minor));
    assert_eq!(Kind::Patch.level(), Some(Level::Patch));
    assert_eq!(Kind::None.level(), None);
    assert_eq!(Kind::Skip.level(), None);
    assert_eq!(Kind::Skip.to_string(), "skip");
    assert_eq!(Kind::None.to_string(), "none");
    assert!(
        Kind::Skip > Kind::Major
            && Kind::Major > Kind::Minor
            && Kind::Minor > Kind::Patch
            && Kind::Patch > Kind::None
    );
}

#[test]
fn test_the_words_of_the_settings() {
    assert_eq!("unstable".parse::<Pre1_0>(), Ok(Pre1_0::Unstable));
    assert_eq!("strict".parse::<Pre1_0>(), Ok(Pre1_0::Strict));
    assert_eq!(Pre1_0::default(), Pre1_0::Unstable);
    assert_eq!("semver".parse::<Mode>(), Ok(Mode::Semver));
    assert_eq!("conventional".parse::<Mode>(), Ok(Mode::Conventional));
    assert_eq!("all".parse::<Mode>(), Ok(Mode::All));
    assert_eq!(Mode::default(), Mode::All);
    assert_eq!(
        "loose".parse::<Pre1_0>(),
        Err(Error::UnknownSetting {
            setting: "bump.pre_1_0".to_string(),
            value: "loose".to_string()
        })
    );
    assert_eq!(
        "everything".parse::<Mode>(),
        Err(Error::UnknownSetting {
            setting: "mode".to_string(),
            value: "everything".to_string()
        })
    );
}
