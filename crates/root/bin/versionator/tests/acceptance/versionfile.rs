//! The parts of a VERSION file's text, read the way the Go suite's steps
//! read them: the prefix is what precedes the first digit, the core runs to
//! the first `-` or `+`, the pre-release to the first `+`, the metadata to
//! the end.

#[derive(PartialEq, Eq, Debug)]
pub struct Parts {
    pub prefix: String,
    pub core: String,
    pub prerelease: String,
    pub metadata: String,
}

pub fn parts(text: &str) -> Parts {
    let text = text.trim();
    let first_digit = text.find(|c: char| c.is_ascii_digit());
    let (prefix, rest) = match first_digit {
        Some(at) => text.split_at(at),
        None => ("", text),
    };
    let (before_plus, metadata) = rest.split_once('+').unwrap_or((rest, ""));
    let (core, prerelease) = before_plus.split_once('-').unwrap_or((before_plus, ""));
    Parts {
        prefix: prefix.to_string(),
        core: core.to_string(),
        prerelease: prerelease.to_string(),
        metadata: metadata.to_string(),
    }
}

/// The text a VERSION file is written with: `[prefix]core[-prerelease][+metadata]`.
pub fn text(prefix: &str, version: &str, prerelease: &str, metadata: &str) -> String {
    let mut text = format!("{prefix}{version}");
    if !prerelease.is_empty() {
        text.push('-');
        text.push_str(prerelease);
    }
    if !metadata.is_empty() {
        text.push('+');
        text.push_str(metadata);
    }
    text.push('\n');
    text
}

#[cfg(test)]
#[path = "versionfile.test.rs"]
mod tests;
