//! One dot-separated identifier of a pre-release or of build metadata.

use std::cmp::Ordering;

use crate::Error;

const PRERELEASE: &str = "pre-release";
const METADATA: &str = "metadata";

/// `[0-9A-Za-z-]+`. In a pre-release a numeric identifier has no leading
/// zero; in metadata it may (SemVer 2.0.0, items 9 and 10).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Identifier {
    text: String,
}

impl Identifier {
    /// An identifier of a pre-release.
    pub fn prerelease(text: &str) -> Result<Identifier, Error> {
        Identifier::checked(PRERELEASE, text, true)
    }

    /// An identifier of build metadata.
    pub fn metadata(text: &str) -> Result<Identifier, Error> {
        Identifier::checked(METADATA, text, false)
    }

    /// The identifiers of a dot-separated pre-release; none for the empty
    /// text.
    pub fn prerelease_list(text: &str) -> Result<Vec<Identifier>, Error> {
        Identifier::list(PRERELEASE, text, true)
    }

    /// The identifiers of dot-separated build metadata; none for the empty
    /// text.
    pub fn metadata_list(text: &str) -> Result<Vec<Identifier>, Error> {
        Identifier::list(METADATA, text, false)
    }

    /// The identifiers of text that must name at least one (what follows a
    /// `-` or a `+`).
    pub(crate) fn required_list(section: &str, text: &str) -> Result<Vec<Identifier>, Error> {
        text.split('.')
            .map(|part| Identifier::checked(section, part, section == PRERELEASE))
            .collect()
    }

    fn list(section: &str, text: &str, no_leading_zero: bool) -> Result<Vec<Identifier>, Error> {
        if text.is_empty() {
            return Ok(Vec::new());
        }
        text.split('.')
            .map(|part| Identifier::checked(section, part, no_leading_zero))
            .collect()
    }

    fn checked(section: &str, text: &str, no_leading_zero: bool) -> Result<Identifier, Error> {
        if text.is_empty() {
            return Err(Error::EmptyIdentifier {
                section: section.to_string(),
            });
        }
        if let Some(character) = text
            .chars()
            .find(|c| !(c.is_ascii_alphanumeric() || *c == '-'))
        {
            return Err(Error::InvalidCharacter {
                section: section.to_string(),
                character,
            });
        }
        let identifier = Identifier {
            text: text.to_string(),
        };
        if no_leading_zero && identifier.is_numeric() && text.len() > 1 && text.starts_with('0') {
            return Err(Error::LeadingZero {
                part: text.to_string(),
            });
        }
        Ok(identifier)
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Digits only.
    pub fn is_numeric(&self) -> bool {
        self.text.bytes().all(|b| b.is_ascii_digit())
    }

    /// SemVer precedence of two identifiers: numeric ones as numbers (of any
    /// length), below alphanumeric ones, which compare in ASCII order.
    pub fn precedence_cmp(&self, other: &Identifier) -> Ordering {
        match (self.is_numeric(), other.is_numeric()) {
            (true, true) => {
                let (a, b) = (
                    self.text.trim_start_matches('0'),
                    other.text.trim_start_matches('0'),
                );
                a.len().cmp(&b.len()).then_with(|| a.cmp(b))
            }
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => self.text.cmp(&other.text),
        }
    }
}

#[cfg(test)]
#[path = "identifier.test.rs"]
mod tests;
