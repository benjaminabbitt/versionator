//! The acceptance harness: the `.feature` files under `features/`, run
//! against the binary named by `VERSIONATOR_TEST_BINARY` (default: the one
//! cargo built for this package).
//!
//! The Go suite's scenarios are the rewrite's behavioural checklist
//! (`tests/PARITY.md`). The binary is a black box: a scenario only runs it
//! and reads its status, its output and the project's files and git
//! repository. Which scenarios run and what they must do is the environment's
//! (`settings.rs`): by default the whole checklist must pass: the `@smoke`, `@parity`, `@changed`,
//! `@new` and `@bugfix` scenarios, against the Rust binary.

#[path = "acceptance/command.rs"]
mod command;
#[path = "acceptance/results.rs"]
mod results;
#[path = "acceptance/settings.rs"]
mod settings;
#[path = "acceptance/steps.rs"]
mod steps;
#[path = "acceptance/versionfile.rs"]
mod versionfile;
#[path = "acceptance/world.rs"]
mod world;

use cucumber::cli;
use cucumber::gherkin::tagexpr::TagOperation;
use cucumber::{event, writer, World, WriterExt as _};
use futures::FutureExt as _;

use results::{End, Scenario};
use settings::settings;
use world::VersionatorWorld;

fn end_of(finished: &event::ScenarioFinished, world: Option<&mut VersionatorWorld>) -> End {
    match finished {
        event::ScenarioFinished::StepPassed => End::Passed,
        event::ScenarioFinished::StepSkipped => End::Skipped,
        event::ScenarioFinished::BeforeHookFailed(_) => End::SetupFailed("before hook".to_string()),
        event::ScenarioFinished::StepFailed(_, _, error) => match world {
            Some(world) if world.assertion_failed => {
                End::AssertionFailed(world.failure.clone().unwrap_or_default())
            }
            _ => End::SetupFailed(error.to_string()),
        },
    }
}

#[test]
fn test_selected_scenarios_meet_their_expectation() {
    let settings = settings();
    let tags: TagOperation = settings
        .tags
        .parse()
        .unwrap_or_else(|e| panic!("{}: not a tag expression: {e}", settings::TAGS));
    let options = cli::Opts::<_, _, _, cli::Empty> {
        tags_filter: Some(tags),
        ..Default::default()
    };
    let features = concat!(env!("CARGO_MANIFEST_DIR"), "/features");
    futures::executor::block_on(
        VersionatorWorld::cucumber()
            .with_writer(writer::Basic::stdout().summarized())
            .after(|feature, _rule, scenario, finished, world| {
                let id = format!(
                    "{}:{} {}",
                    feature
                        .path
                        .as_ref()
                        .map_or_else(String::new, |p| p.display().to_string()),
                    scenario.position.line,
                    scenario.name
                );
                results::record(Scenario {
                    id,
                    end: end_of(finished, world),
                });
                async {}.boxed_local()
            })
            .with_cli(options)
            .run(features),
    );

    let run = results::recorded();
    let (passed, failed, skipped) = results::counts(&run);
    println!(
        "{} [{}] against {}: {passed} passed, {failed} failed, {skipped} skipped",
        settings.tags,
        format!("{:?}", settings.expect).to_lowercase(),
        settings.binary.display()
    );
    if let Some(path) = &settings.report {
        let cwd = process_env::EnvSnapshot::from_process()
            .cwd()
            .expect("a working directory");
        let fs = file_system::Os::new(os::host(), &cwd).expect("the file system");
        file_system::Fs::write_atomic(
            &fs,
            path,
            results::report(&run).as_bytes(),
            file_system::Perms::KeepOr(os::Mode::FILE),
        )
        .unwrap_or_else(|e| panic!("writing {}: {e}", path.display()));
    }
    if let Err(why) = results::judge(settings.expect, &run) {
        panic!("{why}");
    }
}
