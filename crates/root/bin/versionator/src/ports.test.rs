use std::path::PathBuf;

use os::host;

use super::*;

fn snapshot(vars: &[(&str, &str)]) -> EnvSnapshot {
    EnvSnapshot::from_parts(
        host().flavor(),
        Ok(PathBuf::from("/")),
        PathBuf::from("/tmp"),
        vars.iter().map(|(k, v)| ((*k).into(), (*v).into())),
    )
}

#[test]
fn test_the_clock_reads_a_time_after_this_was_written() {
    assert!(SystemClock.now().compact().as_str() > "20260101T000000Z");
}

#[test]
fn test_a_variable_is_its_value_and_a_missing_one_is_none() {
    let env = snapshot(&[("GITHUB_REF_NAME", "main")]);
    let vars = SnapshotEnvironment(&env);
    assert_eq!(vars.var("GITHUB_REF_NAME").as_deref(), Some("main"));
    assert_eq!(vars.var("CIRCLE_BRANCH"), None);
}
