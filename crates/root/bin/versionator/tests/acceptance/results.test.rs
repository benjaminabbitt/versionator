use super::*;

fn scenario(id: &str, end: End) -> Scenario {
    Scenario {
        id: id.to_string(),
        end,
    }
}

fn failed() -> End {
    End::AssertionFailed("expected 1".to_string())
}

#[test]
fn test_pass_is_met_when_every_scenario_passed() {
    let run = [scenario("a", End::Passed), scenario("b", End::Passed)];
    assert_eq!(judge(Expect::Pass, &run), Ok(()));
}

#[test]
fn test_pass_names_each_scenario_that_did_not() {
    let run = [
        scenario("a", End::Passed),
        scenario("b", failed()),
        scenario("c", End::Skipped),
    ];
    let why = judge(Expect::Pass, &run).unwrap_err();
    assert!(why.starts_with("2 of 3 scenarios"), "{why}");
    assert!(why.contains("failed: b: expected 1"), "{why}");
    assert!(why.contains("skipped: c"), "{why}");
}

#[test]
fn test_fail_is_met_when_every_scenario_failed_in_an_assertion() {
    let run = [scenario("a", failed()), scenario("b", failed())];
    assert_eq!(judge(Expect::Fail, &run), Ok(()));
}

#[test]
fn test_fail_refuses_a_scenario_that_passed() {
    let why = judge(Expect::Fail, &[scenario("a", End::Passed)]).unwrap_err();
    assert!(why.contains("passed, expected to fail: a"), "{why}");
}

#[test]
fn test_fail_refuses_a_failure_in_the_setup() {
    let run = [scenario("a", End::SetupFailed("git init".to_string()))];
    let why = judge(Expect::Fail, &run).unwrap_err();
    assert!(
        why.contains("failed in its setup, not in an assertion: a: git init"),
        "{why}"
    );
}

#[test]
fn test_fail_refuses_a_skipped_scenario() {
    assert!(judge(Expect::Fail, &[scenario("a", End::Skipped)]).is_err());
}

#[test]
fn test_an_empty_selection_meets_neither_pass_nor_fail() {
    assert!(judge(Expect::Pass, &[]).is_err());
    assert!(judge(Expect::Fail, &[]).is_err());
}

#[test]
fn test_report_is_never_fatal() {
    let run = [scenario("a", failed()), scenario("b", End::Skipped)];
    assert_eq!(judge(Expect::Report, &run), Ok(()));
    assert_eq!(judge(Expect::Report, &[]), Ok(()));
}

#[test]
fn test_counts_split_passed_failed_and_skipped() {
    let run = [
        scenario("a", End::Passed),
        scenario("b", failed()),
        scenario("c", End::SetupFailed("x".to_string())),
        scenario("d", End::Skipped),
    ];
    assert_eq!(counts(&run), (1, 2, 1));
}

#[test]
fn test_report_is_a_tab_separated_line_per_scenario_sorted_by_id() {
    let run = [
        scenario(
            "b.feature:2 two",
            End::AssertionFailed("not\n1.0.0".to_string()),
        ),
        scenario("a.feature:1 one", End::Passed),
    ];
    assert_eq!(
        report(&run),
        "passed\ta.feature:1 one\t\nassertion-failed\tb.feature:2 two\tnot 1.0.0\n"
    );
}
