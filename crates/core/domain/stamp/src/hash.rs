//! How much of a commit hash a stamp shows.

use crate::Error;

/// The lengths of the short and the medium hash: `git.hash.short_length` and
/// its medium sibling. 7 and 12 unless set; each from 1 to 64, the short one
/// not longer than the medium one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct HashLengths {
    short: usize,
    medium: usize,
}

impl HashLengths {
    pub fn new(short: usize, medium: usize) -> Result<HashLengths, Error> {
        let valid = (1..=64).contains(&short) && (1..=64).contains(&medium) && short <= medium;
        if valid {
            Ok(HashLengths { short, medium })
        } else {
            Err(Error::InvalidHashLength { short, medium })
        }
    }

    pub fn short(&self) -> usize {
        self.short
    }

    pub fn medium(&self) -> usize {
        self.medium
    }
}

impl Default for HashLengths {
    fn default() -> HashLengths {
        HashLengths {
            short: 7,
            medium: 12,
        }
    }
}
