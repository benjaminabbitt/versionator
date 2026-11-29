//! Go pseudo-versions: a version that names a commit rather than a release
//! (`v0.0.0-20191109021931-daa7c04131f5`).

use crate::Version;

/// Where in the history the pseudo-version's base sits.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PseudoKind {
    /// `vX.0.0-yyyymmddhhmmss-abcdefabcdef`: no version before it.
    Zero,
    /// `vX.Y.Z-pre.0.yyyymmddhhmmss-abcdefabcdef`: after a pre-release.
    AfterPrerelease,
    /// `vX.Y.Z-0.yyyymmddhhmmss-abcdefabcdef`: after a release (the base is
    /// the next patch).
    AfterRelease,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Pseudo {
    pub kind: PseudoKind,
    /// `yyyymmddhhmmss`, UTC.
    pub timestamp: String,
    /// Twelve hex digits of the commit.
    pub hash: String,
}

/// `<14 digits>-<12 hex digits>` as one identifier.
fn stamp(identifier: &str) -> Option<(&str, &str)> {
    let (timestamp, hash) = identifier.split_once('-')?;
    let timestamp_ok = timestamp.len() == 14 && timestamp.bytes().all(|b| b.is_ascii_digit());
    let hash_ok = hash.len() == 12 && hash.bytes().all(|b| b.is_ascii_hexdigit());
    (timestamp_ok && hash_ok).then_some((timestamp, hash))
}

impl Version {
    /// The pseudo-version this is, if it has the shape of one.
    pub fn pseudo(&self) -> Option<Pseudo> {
        let ids: Vec<&str> = self.prerelease.iter().map(|id| id.as_str()).collect();
        let (last, before) = ids.split_last()?;
        let (timestamp, hash) = stamp(last)?;
        let kind = match before {
            [] if self.minor == 0 && self.patch == 0 => PseudoKind::Zero,
            ["0"] => PseudoKind::AfterRelease,
            [.., "0"] => PseudoKind::AfterPrerelease,
            _ => return None,
        };
        Some(Pseudo {
            kind,
            timestamp: timestamp.to_string(),
            hash: hash.to_string(),
        })
    }
}

#[cfg(test)]
#[path = "pseudo.test.rs"]
mod tests;
