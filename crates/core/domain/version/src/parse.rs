//! Reading a version from text.
//!
//! The grammar is `docs/grammar/version.ebnf`: an optional `v` or `V`, one to
//! four numbers, an optional `-` pre-release and an optional `+` metadata,
//! the identifiers `[0-9A-Za-z-]+` separated by dots. Go pseudo-versions and
//! four-part assembly versions are versions of this shape; a wildcard
//! (`1.0.*`) is not.

use crate::{Error, Identifier, Prefix, Version};

struct Cursor {
    chars: Vec<char>,
    at: usize,
}

impl Cursor {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    /// A run of digits as a number of the core.
    fn number(&mut self) -> Result<u64, Error> {
        match self.peek() {
            None => {
                return Err(Error::UnexpectedEnd {
                    expected: "a number".to_string(),
                })
            }
            Some(c) if !c.is_ascii_digit() => {
                return Err(Error::UnexpectedCharacter {
                    found: c,
                    position: self.at,
                })
            }
            Some(_) => {}
        }
        let start = self.at;
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.at += 1;
        }
        let digits: String = self.chars[start..self.at].iter().collect();
        if digits.len() > 1 && digits.starts_with('0') {
            return Err(Error::LeadingZero { part: digits });
        }
        digits
            .parse()
            .map_err(|_| Error::NumberTooLarge { number: digits })
    }

    /// The text up to the next `+`, or to the end.
    fn until_plus(&mut self) -> String {
        let start = self.at;
        while self.peek().is_some_and(|c| c != '+') {
            self.at += 1;
        }
        self.chars[start..self.at].iter().collect()
    }

    fn rest(&mut self) -> String {
        let text = self.chars[self.at..].iter().collect();
        self.at = self.chars.len();
        text
    }
}

impl Version {
    /// A version in any form the VERSION file has held: with or without a
    /// prefix, a partial one (`1`, `1.2`), a four-part one, with a pre-release
    /// and metadata. White space around it is ignored.
    pub fn parse(input: &str) -> Result<Version, Error> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return Err(Error::Empty);
        }
        let mut cursor = Cursor {
            chars: trimmed.chars().collect(),
            at: 0,
        };

        let prefix = match cursor.peek() {
            Some(c @ ('v' | 'V')) => {
                cursor.at += 1;
                Some(if c == 'v' {
                    Prefix::Lower
                } else {
                    Prefix::Upper
                })
            }
            _ => None,
        };

        let mut numbers = vec![cursor.number()?];
        while numbers.len() < 4 && cursor.peek() == Some('.') {
            cursor.at += 1;
            numbers.push(cursor.number()?);
        }
        if cursor.peek() == Some('.') {
            return Err(Error::TooManyComponents);
        }
        if let Some(found) = cursor.peek().filter(|c| *c != '-' && *c != '+') {
            return Err(Error::UnexpectedCharacter {
                found,
                position: cursor.at,
            });
        }

        let prerelease = if cursor.peek() == Some('-') {
            cursor.at += 1;
            Identifier::required_list("pre-release", &cursor.until_plus())?
        } else {
            Vec::new()
        };
        let metadata = if cursor.peek() == Some('+') {
            cursor.at += 1;
            Identifier::required_list("metadata", &cursor.rest())?
        } else {
            Vec::new()
        };

        let number = |at: usize| numbers.get(at).copied().unwrap_or(0);
        Ok(Version {
            prefix,
            major: number(0),
            minor: number(1),
            patch: number(2),
            revision: numbers.get(3).copied(),
            partial: numbers.len() < 3,
            prerelease,
            metadata,
        })
    }

    /// Canonical SemVer only: no prefix, three numbers, no revision.
    pub fn parse_strict(input: &str) -> Result<Version, Error> {
        let version = Version::parse(input)?;
        let reason = if version.prefix.is_some() {
            "a prefix"
        } else if version.partial {
            "a partial version"
        } else if version.revision.is_some() {
            "a fourth component"
        } else {
            return Ok(version);
        };
        Err(Error::NotSemVer {
            reason: reason.to_string(),
        })
    }
}

#[cfg(test)]
#[path = "parse.test.rs"]
mod tests;
