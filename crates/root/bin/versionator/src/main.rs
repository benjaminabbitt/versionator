//! `versionator-rs`: the composition root. It reads the process once (its
//! arguments, terminal and environment), builds the adapters, hands them to
//! the application, and turns the command line's exit into the status the
//! line asked for (`--detailed-exitcode`, bound once by the command line).

mod catalogs;
mod ports;

use std::ffi::OsString;
use std::io::{self, IsTerminal};
use std::path::PathBuf;
use std::process::ExitCode;

use file_system::Fs;
use process_env::EnvSnapshot;
use versionator_app::{App, Services};
use versionator_ci_env::{CiFiles, Targets};
use versionator_cli::{run, Context};
use versionator_config::ConfigFile;
use versionator_file_updates::FileEdits;
use versionator_git::Git;
use versionator_version_file::{TextFile, VersionFile};

use crate::ports::{SnapshotEnvironment, SystemClock};

fn main() -> ExitCode {
    let env = EnvSnapshot::from_process();
    let fs = match env.cwd() {
        Ok(cwd) => file_system::Os::new(os::host(), &cwd),
        Err(why) => Ok(file_system::Os::without_cwd(os::host(), why)),
    };
    let fs = match fs {
        Ok(fs) => fs,
        Err(_) => return ExitCode::from(32),
    };
    let cwd = match fs.cwd() {
        Ok(cwd) => cwd.to_path_buf(),
        Err(_) => return ExitCode::from(32),
    };

    let git = Git::new(
        "git",
        env.vars().map(|(k, v)| (k.into(), v.into())).collect(),
    );
    let version_files = VersionFile::new(&fs);
    let text_files = TextFile::new(&fs);
    let config = ConfigFile::new(&fs);
    let ci = CiFiles::new(&fs, targets(&env));
    let updates = FileEdits::new(&fs);
    let environment = SnapshotEnvironment(&env);
    let app = App::new(
        Services {
            clock: &SystemClock,
            repository: &git,
            environment: &environment,
            version_files: &version_files,
            text_files: &text_files,
            config: &config,
            ci: &ci,
            history: &git,
            publisher: &git,
            updates: &updates,
            config_edits: &config,
        },
        cwd,
    );

    let args: Vec<OsString> = std::env::args_os().collect();
    let context = Context {
        version: env!("CARGO_PKG_VERSION"),
        args,
        stdout_is_terminal: io::stdout().is_terminal(),
        app: &app,
        catalogs: &catalogs::all(),
        config_schema: versionator_config::SCHEMA,
    };
    let ended = run(&context, &mut io::stdout().lock(), &mut io::stderr().lock());
    ended.statuses.process(ended.exit)
}

/// The files CI providers are given by their environment.
fn targets(env: &EnvSnapshot) -> Targets {
    let path = |name: &str| env.non_empty(name).map(PathBuf::from);
    Targets {
        github_output: path("GITHUB_OUTPUT"),
        github_env: path("GITHUB_ENV"),
        bash_env: path("BASH_ENV"),
    }
}
