//! Reading one commit message.
//!
//! The forms are the Go build's (`internal/commitparser`) with two fixes: a
//! `+semver:` marker anywhere wins (its word must be a whole word, so
//! `+semver:majority` is none); else a conventional header on the first line,
//! `type(scope)!: description`, whose `!` makes it breaking; and a
//! `BREAKING CHANGE:` footer makes any message breaking, with or without a
//! conventional header.

use crate::{Kind, Mode};

/// Which form a message was read as.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Format {
    Marker,
    Conventional,
    Unknown,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ParsedCommit {
    pub message: String,
    /// What the message asks, as written: a breaking change is `Major`.
    pub kind: Kind,
    pub format: Format,
    /// A conventional header's type, lower-cased.
    pub commit_type: String,
    pub scope: String,
    pub breaking: bool,
}

/// Read `message` in the forms `mode` allows.
pub fn parse_commit(message: &str, mode: Mode) -> ParsedCommit {
    let mut commit = ParsedCommit {
        message: message.to_string(),
        kind: Kind::None,
        format: Format::Unknown,
        commit_type: String::new(),
        scope: String::new(),
        breaking: false,
    };
    if mode.reads_markers() {
        if let Some(kind) = marker(message) {
            commit.kind = kind;
            commit.format = Format::Marker;
            return commit;
        }
    }
    if mode.reads_conventional() {
        let first_line = message.split('\n').next().unwrap_or_default();
        let header = header(first_line);
        if let Some(header) = &header {
            commit.format = Format::Conventional;
            commit.commit_type = header.commit_type.to_ascii_lowercase();
            commit.scope = header.scope.to_string();
        }
        commit.breaking = header.as_ref().is_some_and(|h| h.bang) || breaking_footer(message);
        commit.kind = if commit.breaking {
            Kind::Major
        } else {
            match commit.commit_type.as_str() {
                "feat" => Kind::Minor,
                "fix" => Kind::Patch,
                _ => Kind::None,
            }
        };
    }
    commit
}

/// `\+semver:\s*(major|minor|patch|skip)\b`, case-insensitive, the first
/// occurrence that has one of the words after it, as a whole word.
fn marker(message: &str) -> Option<Kind> {
    const OPENING: &[u8] = b"+semver:";
    const WORDS: [(&[u8], Kind); 4] = [
        (b"major", Kind::Major),
        (b"minor", Kind::Minor),
        (b"patch", Kind::Patch),
        (b"skip", Kind::Skip),
    ];
    let bytes = message.as_bytes();
    (0..bytes.len()).find_map(|start| {
        let after = bytes[start..].strip_prefix(OPENING).or_else(|| {
            let head = bytes.get(start..start + OPENING.len())?;
            head.eq_ignore_ascii_case(OPENING)
                .then(|| &bytes[start + OPENING.len()..])
        })?;
        let after = skip_spaces(after);
        WORDS.iter().find_map(|(word, kind)| {
            let head = after
                .get(..word.len())
                .filter(|head| head.eq_ignore_ascii_case(word))?;
            let whole = after
                .get(head.len())
                .is_none_or(|next| !(next.is_ascii_alphanumeric() || *next == b'_'));
            whole.then_some(*kind)
        })
    })
}

/// RE2's `\s`: space, tab, newline, form feed, carriage return.
fn is_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | 0x0c | b'\r')
}

fn skip_spaces(bytes: &[u8]) -> &[u8] {
    let skipped = bytes.iter().take_while(|b| is_space(**b)).count();
    &bytes[skipped..]
}

struct Header<'a> {
    commit_type: &'a str,
    scope: &'a str,
    bang: bool,
}

/// `^(\w+)(?:\(([^)]+)\))?(!)?\s*:\s*(.+)` on one line.
fn header(line: &str) -> Option<Header<'_>> {
    let bytes = line.as_bytes();
    let type_len = bytes
        .iter()
        .take_while(|b| b.is_ascii_alphanumeric() || **b == b'_')
        .count();
    if type_len == 0 {
        return None;
    }
    let mut at = type_len;
    let mut scope = "";
    if bytes.get(at) == Some(&b'(') {
        let close = line[at + 1..].find(')')?;
        if close == 0 {
            return None;
        }
        scope = &line[at + 1..at + 1 + close];
        at += close + 2;
    }
    let bang = bytes.get(at) == Some(&b'!');
    if bang {
        at += 1;
    }
    at += bytes[at..].iter().take_while(|b| is_space(**b)).count();
    if bytes.get(at) != Some(&b':') {
        return None;
    }
    let description = &line[at + 1..];
    (!description.is_empty()).then_some(Header {
        commit_type: &line[..type_len],
        scope,
        bang,
    })
}

/// `(?im)^BREAKING[ -]CHANGE:\s*(.+)` anywhere in the message: a line that
/// starts with the words, after whose colon the message holds a character
/// that is not a newline (the `\s*` may run over newlines to reach it).
fn breaking_footer(message: &str) -> bool {
    const WORDS: &[u8] = b"breaking?change:";
    let mut line_start = 0;
    loop {
        let line = &message.as_bytes()[line_start..];
        if line.len() >= WORDS.len()
            && line
                .iter()
                .zip(WORDS)
                .enumerate()
                .all(|(i, (have, want))| match (i, want) {
                    (8, _) => *have == b' ' || *have == b'-',
                    _ => have.eq_ignore_ascii_case(want),
                })
            && message[line_start + WORDS.len()..]
                .chars()
                .any(|c| c != '\n')
        {
            return true;
        }
        match message[line_start..].find('\n') {
            Some(newline) => line_start += newline + 1,
            None => return false,
        }
    }
}

#[cfg(test)]
#[path = "parse.test.rs"]
mod tests;
