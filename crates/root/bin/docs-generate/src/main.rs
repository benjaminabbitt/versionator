//! `docs-generate`: the command reference pages, from the schema that
//! `versionator-rs support schema` prints.
//!
//!     versionator-rs support schema | docs-generate docs/docs
//!
//! Pages go under `<docs>/commands/rust/` and `<docs>/templates/rust/`, beside
//! the Go program's generated pages and never over them.

mod render;

use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use file_system::{Fs, Perms};
use os::Mode;
use process_env::EnvSnapshot;

/// Where the pages go when no directory is named.
const DEFAULT_DOCS: &str = "docs/docs";

fn main() -> ExitCode {
    match run() {
        Ok(count) => {
            println!("docs-generate: wrote {count} pages");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("docs-generate: {message}");
            ExitCode::from(32)
        }
    }
}

fn run() -> Result<usize, String> {
    let docs = std::env::args_os()
        .nth(1)
        .map_or_else(|| PathBuf::from(DEFAULT_DOCS), PathBuf::from);
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .map_err(|e| format!("reading the schema: {e}"))?;
    let schema: serde_json::Value =
        serde_json::from_str(&input).map_err(|e| format!("the schema is not JSON: {e}"))?;
    let pages = render::pages(&schema)?;

    let env = EnvSnapshot::from_process();
    let cwd = env
        .cwd()
        .map_err(|e| format!("the working directory: {e}"))?;
    let fs = file_system::Os::new(os::host(), &cwd).map_err(|e| format!("{e}"))?;
    for (relative, text) in &pages {
        write(&fs, &cwd.join(&docs).join(relative), text)?;
    }
    Ok(pages.len())
}

// reprise:accept-drift: the docs generator and the acceptance harness each write a file through the file-system seam; they share no crate
fn write(fs: &dyn Fs, path: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs.create_dir_all(parent, Mode::DIR)
            .map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    fs.write_atomic(path, text.as_bytes(), Perms::KeepOr(Mode::FILE))
        .map_err(|e| format!("{}: {e}", path.display()))
}
