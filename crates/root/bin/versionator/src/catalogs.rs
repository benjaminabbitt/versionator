//! Every crate's catalog: what a diagnostic from any of them is said from.

use presentation::Source;

pub fn all() -> Vec<Source> {
    vec![
        versionator_cli::EN_US,
        versionator_app::EN_US,
        versionator_version::EN_US,
        versionator_commits::EN_US,
        versionator_stamp::EN_US,
        versionator_emit::EN_US,
        versionator_git::EN_US,
        versionator_version_file::EN_US,
        versionator_config::EN_US,
        versionator_ci_env::EN_US,
        versionator_file_updates::EN_US,
        run_within::EN_US,
        tidemark::EN_US,
        tidemark_files::EN_US,
        file_system::EN_US,
    ]
}

#[cfg(test)]
#[path = "catalogs.test.rs"]
mod tests;
