//! The acceptance harness: every `.feature` under `features/`, run against
//! the binary named by `VERSIONATOR_TEST_BINARY`, else the one cargo built
//! for this package.
//!
//! The binary is a black box: scenarios only run it and read its status and
//! output. Pointing the variable at another build (the Go one, while it
//! stands) runs the same scenarios against it.

use std::path::PathBuf;
use std::process::{Command, Output};

use cucumber::writer::Stats as _;
use cucumber::{cli, then, when, writer, World, WriterExt as _};
use process_env::EnvSnapshot;

/// The variable naming the binary under test.
const BINARY_VARIABLE: &str = "VERSIONATOR_TEST_BINARY";

#[derive(Debug, Default, World)]
struct VersionatorWorld {
    ran: Option<Ran>,
}

#[derive(Debug)]
struct Ran {
    status: i32,
    stdout: String,
}

fn binary_under_test(env: &EnvSnapshot) -> PathBuf {
    env.non_empty(BINARY_VARIABLE).map_or_else(
        || PathBuf::from(env!("CARGO_BIN_EXE_versionator-rs")),
        PathBuf::from,
    )
}

#[when(expr = "I run {string}")]
fn run(world: &mut VersionatorWorld, line: String) {
    let env = EnvSnapshot::from_process();
    let output: Output = Command::new(binary_under_test(&env))
        .args(line.split_whitespace())
        .output()
        .expect("the binary under test runs");
    world.ran = Some(Ran {
        status: output
            .status
            .code()
            .expect("the binary exits with a status, not a signal"),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
    });
}

fn ran(world: &VersionatorWorld) -> &Ran {
    world.ran.as_ref().expect("a command was run")
}

#[then(expr = "the exit status is {int}")]
fn exit_status_is(world: &mut VersionatorWorld, status: i32) {
    assert_eq!(ran(world).status, status);
}

#[then(expr = "the output starts with {string}")]
fn output_starts_with(world: &mut VersionatorWorld, prefix: String) {
    let stdout = &ran(world).stdout;
    assert!(stdout.starts_with(&prefix), "stdout was: {stdout}");
}

#[test]
fn test_every_feature_passes() {
    let features = concat!(env!("CARGO_MANIFEST_DIR"), "/features");
    let summary = futures::executor::block_on(
        VersionatorWorld::cucumber()
            .with_writer(writer::Basic::stdout().summarized())
            // The test runner's own arguments (`--exact`, ...) are not
            // cucumber's; its options stay at their defaults.
            .with_cli(cli::Opts::<_, _, _, cli::Empty>::default())
            .run(features),
    );
    assert!(
        !summary.execution_has_failed() && summary.skipped_steps() == 0,
        "{} steps failed, {} skipped, {} parsing errors",
        summary.failed_steps(),
        summary.skipped_steps(),
        summary.parsing_errors()
    );
}
