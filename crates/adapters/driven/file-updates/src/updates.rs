use std::path::{Path, PathBuf};
use std::str::FromStr;

use coded_diagnostic::Report;
use file_system::Fs;
use tidemark_files::{DocPath, Edit, Value, Writer};
use tidemark_json::Json;
use tidemark_toml::Toml;
use tidemark_yaml::Yaml;
use versionator_ports::{FileUpdates, PortError, PortResult, Rewrite, UpdateRequest};
use versionator_version::Version;

use crate::Error;

fn port(error: Error) -> PortError {
    let cause = Report::of(&error);
    if error.is_declined() {
        PortError::declined(cause)
    } else {
        PortError::failed(cause)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Format {
    Json,
    Yaml,
    Toml,
}

impl Format {
    /// The format a file's name or an update's `format` says.
    fn of(request: &UpdateRequest) -> Result<Format, Error> {
        let word = match &request.format {
            Some(word) => word.to_ascii_lowercase(),
            None => request
                .file
                .extension()
                .and_then(|extension| extension.to_str())
                .unwrap_or_default()
                .to_ascii_lowercase(),
        };
        match word.as_str() {
            "json" => Ok(Format::Json),
            "yaml" | "yml" => Ok(Format::Yaml),
            "toml" => Ok(Format::Toml),
            _ => Err(Error::UnknownFormat {
                file: request.file.display().to_string(),
            }),
        }
    }
}

/// Fields set in a document by path, on the text, in any of the formats.
fn set(
    format: Format,
    text: &str,
    path: &DocPath,
    value: &str,
    file: &str,
) -> Result<String, Error> {
    match format {
        Format::Json => set_in(&Json::default(), text, path, value, file),
        Format::Yaml => set_in(&Yaml::default(), text, path, value, file),
        Format::Toml => set_in(&Toml, text, path, value, file),
    }
}

fn set_in<F: Writer>(
    form: &F,
    text: &str,
    path: &DocPath,
    value: &str,
    file: &str,
) -> Result<String, Error> {
    let unreadable = |cause: tidemark_files::FilesError| Error::Unreadable {
        file: file.to_string(),
        format: form.name().to_string(),
        cause: Report::of(&cause),
    };
    let tree = form.tree(text).map_err(unreadable)?;
    if tree.get(path).is_none() {
        return Err(Error::PathNotFound {
            file: file.to_string(),
            path: path.to_string(),
        });
    }
    let edit = Edit::Set {
        path: path.clone(),
        value: Value::Str(value.to_string()),
    };
    form.apply(text, &[edit]).map_err(unreadable)
}

/// Cargo takes three parts, SemVer's: a fourth is no Cargo version.
fn check_cargo(request: &UpdateRequest) -> Result<(), Error> {
    let is_cargo = request
        .file
        .file_name()
        .is_some_and(|name| name == "Cargo.toml");
    if is_cargo && Version::parse_strict(&request.value).is_err() {
        return Err(Error::BadCargoVersion {
            file: request.file.display().to_string(),
            value: request.value.clone(),
        });
    }
    Ok(())
}

/// The files of a release, edited on the file-system seam.
#[derive(Debug)]
pub struct FileEdits<'a> {
    fs: &'a dyn Fs,
}

impl<'a> FileEdits<'a> {
    pub fn new(fs: &'a dyn Fs) -> FileEdits<'a> {
        FileEdits { fs }
    }

    fn read(&self, file: &Path) -> Result<String, Error> {
        self.fs
            .read_to_string(file)
            .map_err(|_| Error::FileNotFound {
                file: file.display().to_string(),
            })
    }

    fn make(&self, requests: &[UpdateRequest]) -> Result<Vec<Rewrite>, Error> {
        let mut rewrites: Vec<Rewrite> = Vec::new();
        for request in requests {
            let file = request.file.display().to_string();
            let format = Format::of(request)?;
            check_cargo(request)?;
            let path = DocPath::from_str(&request.path).map_err(|cause| Error::BadPath {
                path: request.path.clone(),
                cause: cause.to_string(),
            })?;
            let index = match rewrites.iter().position(|r| r.file == request.file) {
                Some(index) => index,
                None => {
                    let before = self.read(&request.file)?;
                    rewrites.push(Rewrite {
                        file: PathBuf::from(&request.file),
                        after: before.clone(),
                        before,
                    });
                    rewrites.len() - 1
                }
            };
            let after = set(format, &rewrites[index].after, &path, &request.value, &file)?;
            rewrites[index].after = after;
        }
        Ok(rewrites)
    }
}

impl FileUpdates for FileEdits<'_> {
    fn plan(&self, requests: &[UpdateRequest]) -> PortResult<Vec<Rewrite>> {
        self.make(requests).map_err(port)
    }
}

#[cfg(test)]
#[path = "updates.test.rs"]
mod tests;
