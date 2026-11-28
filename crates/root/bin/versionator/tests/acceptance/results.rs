//! What each scenario of a run came to, collected as it finishes, and the
//! judgement of a run against what it was expected to do.

use std::sync::Mutex;

use crate::settings::Expect;

/// How one scenario ended.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum End {
    Passed,
    /// A step was skipped or undefined: the scenario did not run through.
    Skipped,
    /// A step failed, and it was an assertion about what the binary did.
    AssertionFailed(String),
    /// A step failed that was not such an assertion (a setup, a missing
    /// binary, a step that matches no definition).
    SetupFailed(String),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Scenario {
    /// `file:line name`: an outline's examples share a name, not a line.
    pub id: String,
    pub end: End,
}

static RUN: Mutex<Vec<Scenario>> = Mutex::new(Vec::new());

pub fn record(scenario: Scenario) {
    RUN.lock().expect("the results lock").push(scenario);
}

pub fn recorded() -> Vec<Scenario> {
    RUN.lock().expect("the results lock").clone()
}

/// Why a run did not meet `expect`, or nothing when it did. A run that chose
/// no scenario never meets `pass` or `fail`: a tag expression that matches
/// nothing would otherwise pass for ever.
pub fn judge(expect: Expect, run: &[Scenario]) -> Result<(), String> {
    if expect == Expect::Report {
        return Ok(());
    }
    if run.is_empty() {
        return Err("no scenario was selected".to_string());
    }
    let wrong: Vec<String> = run
        .iter()
        .filter_map(|scenario| wrong_end(expect, scenario))
        .collect();
    if wrong.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} of {} scenarios:\n{}",
            wrong.len(),
            run.len(),
            wrong.join("\n")
        ))
    }
}

fn wrong_end(expect: Expect, scenario: &Scenario) -> Option<String> {
    let id = &scenario.id;
    match (expect, &scenario.end) {
        (Expect::Pass, End::Passed) | (Expect::Fail, End::AssertionFailed(_)) => None,
        (Expect::Pass, End::Skipped) => Some(format!("  skipped: {id}")),
        (Expect::Pass, End::AssertionFailed(why) | End::SetupFailed(why)) => {
            Some(format!("  failed: {id}: {why}"))
        }
        (Expect::Fail, End::Passed) => Some(format!("  passed, expected to fail: {id}")),
        (Expect::Fail, End::Skipped) => Some(format!("  skipped, expected to fail: {id}")),
        (Expect::Fail, End::SetupFailed(why)) => Some(format!(
            "  failed in its setup, not in an assertion: {id}: {why}"
        )),
        (Expect::Report, _) => None,
    }
}

impl End {
    fn kind(&self) -> &'static str {
        match self {
            End::Passed => "passed",
            End::Skipped => "skipped",
            End::AssertionFailed(_) => "assertion-failed",
            End::SetupFailed(_) => "setup-failed",
        }
    }

    fn why(&self) -> String {
        match self {
            End::AssertionFailed(why) | End::SetupFailed(why) => why.replace('\n', " "),
            End::Passed | End::Skipped => String::new(),
        }
    }
}

/// The run as the report file holds it: a line per scenario, sorted by id.
pub fn report(run: &[Scenario]) -> String {
    let mut lines: Vec<String> = run
        .iter()
        .map(|s| format!("{}\t{}\t{}", s.end.kind(), s.id, s.end.why()))
        .collect();
    lines.sort_by(|a, b| a.split('\t').nth(1).cmp(&b.split('\t').nth(1)));
    lines.join("\n") + "\n"
}

/// `passed`, `failed` and `skipped` counts of a run, for the report line.
pub fn counts(run: &[Scenario]) -> (usize, usize, usize) {
    let passed = run.iter().filter(|s| s.end == End::Passed).count();
    let skipped = run.iter().filter(|s| s.end == End::Skipped).count();
    (passed, run.len() - passed - skipped, skipped)
}

#[cfg(test)]
#[path = "results.test.rs"]
mod tests;
