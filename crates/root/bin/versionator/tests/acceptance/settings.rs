//! What a run of the harness is told through the environment, read once.

use std::path::PathBuf;
use std::sync::OnceLock;

use process_env::EnvSnapshot;

/// The binary under test (default: the one cargo built for this package).
pub const BINARY: &str = "VERSIONATOR_TEST_BINARY";
/// A tag expression choosing the scenarios to run (default: the scenarios the
/// Rust binary must pass, `@smoke`, the read path's `@readpath` and the write path's `@writepath`, run with
/// `--format text`: they are written for the plain answer).
pub const TAGS: &str = "VERSIONATOR_TEST_TAGS";
/// What the chosen scenarios must do: `pass` (default), `fail` (each fails in
/// an assertion, never in its setup) or `report` (counted, never fatal).
pub const EXPECT: &str = "VERSIONATOR_TEST_EXPECT";
/// `json` or `text`: put `--format <it>` before the arguments of every
/// `versionator` call, so scenarios written once also run against a binary
/// that answers json off a terminal. `text` when the default scenarios run;
/// none otherwise, as the Go binary has no such flag.
pub const FORMAT: &str = "VERSIONATOR_TEST_FORMAT";

/// A file (an absolute path) to write each scenario's end to, one line each:
/// `<passed|skipped|assertion-failed|setup-failed>`, a tab, the scenario, a
/// tab, why. The recipes tally it.
pub const REPORT: &str = "VERSIONATOR_TEST_REPORT";

const DEFAULT_TAGS: &str = "@smoke or @readpath or @writepath";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Expect {
    Pass,
    Fail,
    Report,
}

#[derive(Debug)]
pub struct Settings {
    pub binary: PathBuf,
    pub tags: String,
    pub expect: Expect,
    pub format: Option<String>,
    pub report: Option<PathBuf>,
}

/// The settings of this process.
pub fn settings() -> &'static Settings {
    static SETTINGS: OnceLock<Settings> = OnceLock::new();
    SETTINGS.get_or_init(|| read(&EnvSnapshot::from_process()))
}

fn read(env: &EnvSnapshot) -> Settings {
    let default_scenarios = env.utf8(TAGS).is_none();
    Settings {
        binary: env.non_empty(BINARY).map_or_else(
            || PathBuf::from(env!("CARGO_BIN_EXE_versionator-rs")),
            PathBuf::from,
        ),
        tags: env.utf8(TAGS).unwrap_or(DEFAULT_TAGS).to_string(),
        expect: expect_of(env.utf8(EXPECT)),
        format: env
            .utf8(FORMAT)
            .map(str::to_string)
            .or_else(|| default_scenarios.then(|| "text".to_string())),
        report: env.non_empty(REPORT).map(PathBuf::from),
    }
}

fn expect_of(value: Option<&str>) -> Expect {
    match value {
        None | Some("pass") => Expect::Pass,
        Some("fail") => Expect::Fail,
        Some("report") => Expect::Report,
        Some(other) => panic!("{EXPECT} is pass, fail or report, not {other:?}"),
    }
}

#[cfg(test)]
#[path = "settings.test.rs"]
mod tests;
