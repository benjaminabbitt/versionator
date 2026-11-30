//! `support`: the completion scripts and the schema.

use std::io::Write;
use std::path::PathBuf;

use clap_complete::{generate, Shell};
use cli_support::Failure;

use crate::command::{command, CONFIG, OUTPUT, SHELL};
use crate::handle::{app_failure, write_failure, Run};
use crate::schema::describe;

/// The name completion scripts are made for: the command's, not the
/// binary's.
const PROGRAM: &str = "versionator";

impl Run<'_, '_> {
    /// The program's own version: `{"name": ..., "version": ...}` or one line.
    pub fn program_version(
        &self,
        version: &'static str,
        out: &mut dyn Write,
    ) -> Result<(), Failure> {
        let answer = serde_json::json!({ "name": PROGRAM, "version": version });
        self.answer(out, &answer, |out| writeln!(out, "{PROGRAM} {version}"))
    }

    pub fn completion(&self, version: &'static str, out: &mut dyn Write) -> Result<(), Failure> {
        let shell = match self.matches.get_one::<String>(SHELL).map(String::as_str) {
            Some("zsh") => Shell::Zsh,
            Some("fish") => Shell::Fish,
            Some("powershell") => Shell::PowerShell,
            _ => Shell::Bash,
        };
        let mut tree = command(version);
        generate(shell, &mut tree, PROGRAM, out);
        Ok(())
    }

    /// The schema is JSON whatever `--format` says: it is the answer.
    pub fn schema(
        &self,
        version: &'static str,
        config_schema: &'static str,
        out: &mut dyn Write,
    ) -> Result<(), Failure> {
        let text = if self.matches.get_flag(CONFIG) {
            let value: serde_json::Value =
                serde_json::from_str(config_schema).unwrap_or(serde_json::Value::Null);
            pretty(&value)
        } else {
            pretty(&describe(&command(version), version))
        };
        match self.matches.get_one::<String>(OUTPUT) {
            Some(file) => self
                .app
                .write_file(&PathBuf::from(file), &text)
                .map(drop)
                .map_err(app_failure),
            None => out.write_all(text.as_bytes()).map_err(write_failure),
        }
    }
}

fn pretty(value: &serde_json::Value) -> String {
    let mut text = serde_json::to_string_pretty(value).unwrap_or_default();
    text.push('\n');
    text
}
