use super::*;

fn parsed(message: &str) -> ParsedCommit {
    parse_commit(message, Mode::All)
}

#[test]
fn test_a_feature_bumps_the_minor_and_a_fix_the_patch() {
    assert_eq!(parsed("feat: add a thing").kind, Kind::Minor);
    assert_eq!(parsed("fix: mend a thing").kind, Kind::Patch);
}

#[test]
fn test_other_conventional_types_do_not_bump() {
    for ty in [
        "chore", "docs", "style", "refactor", "test", "ci", "perf", "build", "wip",
    ] {
        let commit = parsed(&format!("{ty}: something"));
        assert_eq!(commit.kind, Kind::None, "{ty}");
        assert_eq!(commit.format, Format::Conventional, "{ty}");
    }
}

#[test]
fn test_the_parts_of_a_conventional_header_are_kept() {
    let commit = parsed("Feat(parser)!: drop the old grammar");
    assert_eq!(commit.commit_type, "feat");
    assert_eq!(commit.scope, "parser");
    assert!(commit.breaking);
    assert_eq!(commit.kind, Kind::Major);
    assert_eq!(commit.format, Format::Conventional);
    assert_eq!(commit.message, "Feat(parser)!: drop the old grammar");
}

#[test]
fn test_a_bang_makes_any_type_breaking() {
    assert_eq!(parsed("feat!: x").kind, Kind::Major);
    assert_eq!(parsed("chore!: x").kind, Kind::Major);
    assert!(parsed("fix(api)!: x").breaking);
    assert!(!parsed("fix(api): x").breaking);
}

#[test]
fn test_a_breaking_change_footer_makes_a_conventional_commit_breaking() {
    for footer in [
        "BREAKING CHANGE: the api moved",
        "BREAKING-CHANGE: the api moved",
        "breaking change: moved",
        "Breaking-Change: moved",
    ] {
        let commit = parsed(&format!("fix: x\n\nbody\n\n{footer}"));
        assert!(commit.breaking, "{footer}");
        assert_eq!(commit.kind, Kind::Major, "{footer}");
    }
}

#[test]
fn test_a_footer_must_start_its_line_and_have_something_after_the_colon() {
    assert!(!parsed("fix: x\nnot BREAKING CHANGE: y").breaking);
    assert!(!parsed("fix: x\nBREAKING CHANGE:").breaking);
    assert!(!parsed("fix: x\nBREAKING CHANGE:\n\n").breaking);
    assert!(parsed("fix: x\nBREAKING CHANGE:\nthe api moved").breaking);
    assert!(parsed("fix: x\nBREAKING CHANGE: ").breaking);
    assert!(!parsed("fix: x\nBREAKING_CHANGE: y").breaking);
    assert!(!parsed("fix: x\nBREAKING  CHANGE: y").breaking);
}

#[test]
fn test_a_footer_counts_on_any_message() {
    let commit = parsed("tidy things\n\nBREAKING CHANGE: the api moved");
    assert_eq!(commit.kind, Kind::Major);
    assert!(commit.breaking);
    assert_eq!(commit.format, Format::Unknown);
    assert_eq!(
        parse_commit("tidy\nBREAKING-CHANGE: x", Mode::Conventional).kind,
        Kind::Major
    );
    assert_eq!(
        parse_commit("tidy\nBREAKING CHANGE: x", Mode::Semver).kind,
        Kind::None,
        "markers only: no footers"
    );
}

#[test]
fn test_a_marker_wins_over_a_footer() {
    let commit = parsed("tidy\n\nBREAKING CHANGE: x\n+semver:patch");
    assert_eq!(
        (commit.kind, commit.format, commit.breaking),
        (Kind::Patch, Format::Marker, false)
    );
}

#[test]
fn test_only_the_first_line_is_the_header() {
    assert_eq!(parsed("chore: x\nfeat: y").kind, Kind::None);
    assert_eq!(parsed("tidy\nfeat: y").format, Format::Unknown);
}

#[test]
fn test_the_header_grammar_is_the_go_one() {
    for (header, matches) in [
        ("feat: x", true),
        ("feat:x", true),
        ("feat : x", true),
        ("feat:   x", true),
        ("feat: ", true),
        ("feat:", false),
        ("feat !: x", false),
        ("feat(): x", false),
        ("feat(a)(b): x", false),
        ("feat(a b)!: x", true),
        ("feat_2: x", true),
        ("no colon here", false),
        (": x", false),
        ("(scope): x", false),
        ("fe\u{e9}t: x", false),
        ("feat(a: x", false),
        (" feat: x", false),
    ] {
        let format = parsed(header).format;
        assert_eq!(format == Format::Conventional, matches, "{header:?}");
    }
}

#[test]
fn test_semver_markers_name_the_bump() {
    assert_eq!(parsed("chore: x +semver:major").kind, Kind::Major);
    assert_eq!(parsed("chore: x +semver:minor").kind, Kind::Minor);
    assert_eq!(parsed("chore: x +semver:patch").kind, Kind::Patch);
    assert_eq!(parsed("chore: x +semver:skip").kind, Kind::Skip);
    assert_eq!(parsed("chore: x +semver:major").format, Format::Marker);
}

#[test]
fn test_a_marker_is_case_insensitive_and_allows_space_before_the_word() {
    assert_eq!(parsed("x +SEMVER:Major").kind, Kind::Major);
    assert_eq!(parsed("x +semver: minor").kind, Kind::Minor);
    assert_eq!(parsed("x +semver:\n\tpatch").kind, Kind::Patch);
    assert_eq!(parsed("subject\n\nbody +semver:skip\n").kind, Kind::Skip);
}

#[test]
fn test_a_marker_may_be_anywhere_and_the_first_valid_one_counts() {
    assert_eq!(parsed("+semver:minor at the start").kind, Kind::Minor);
    assert_eq!(parsed("x +semver:huge +semver:patch").kind, Kind::Patch);
    assert_eq!(parsed("x +semver:major +semver:minor").kind, Kind::Major);
    assert_eq!(parsed("x +semver:major, y").kind, Kind::Major);
    assert_eq!(parsed("x +semver:major-ish").kind, Kind::Major);
    assert_eq!(
        parsed("x +semver:major").kind,
        Kind::Major,
        "the word may end the message"
    );
}

#[test]
fn test_things_that_are_not_markers() {
    assert_eq!(parsed("x semver:major").format, Format::Unknown);
    assert_eq!(parsed("x + semver:major").format, Format::Unknown);
    assert_eq!(parsed("x +semver major").format, Format::Unknown);
    assert_eq!(parsed("x +semver:").format, Format::Unknown);
    assert_eq!(parsed("x +semver:mino").format, Format::Unknown);
    for word in [
        "majority", "minority", "patching", "skipped", "major_", "major2", "Majors",
    ] {
        assert_eq!(
            parsed(&format!("x +semver:{word}")).format,
            Format::Unknown,
            "{word}"
        );
    }
    assert_eq!(
        parsed("x +semver:majority +semver:patch").kind,
        Kind::Patch,
        "a later whole word still counts"
    );
}

#[test]
fn test_a_marker_wins_over_the_conventional_form() {
    let commit = parsed("feat!: big +semver:patch");
    assert_eq!(commit.kind, Kind::Patch);
    assert_eq!(commit.format, Format::Marker);
    assert!(!commit.breaking);
    assert_eq!(commit.commit_type, "");
}

#[test]
fn test_the_mode_chooses_which_forms_are_read() {
    let marker = "chore: x +semver:major";
    assert_eq!(parse_commit(marker, Mode::Semver).kind, Kind::Major);
    assert_eq!(parse_commit(marker, Mode::Conventional).kind, Kind::None);
    assert_eq!(
        parse_commit(marker, Mode::Conventional).format,
        Format::Conventional
    );
    assert_eq!(parse_commit("feat: x", Mode::Semver).kind, Kind::None);
    assert_eq!(
        parse_commit("feat: x", Mode::Semver).format,
        Format::Unknown
    );
    assert_eq!(
        parse_commit("feat: x", Mode::Conventional).kind,
        Kind::Minor
    );
    assert_eq!(parse_commit(marker, Mode::All).kind, Kind::Major);
}

#[test]
fn test_an_unrecognised_message_has_no_bump() {
    let commit = parsed("just some words");
    assert_eq!(
        (commit.kind, commit.format, commit.breaking),
        (Kind::None, Format::Unknown, false)
    );
    assert_eq!(parsed("").kind, Kind::None);
}
