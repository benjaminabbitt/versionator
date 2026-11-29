//! Which of a repository's tags are releases of a project, and which of them
//! the stamp is counted from. Pure: the names come from git.

use std::cmp::Ordering;

use versionator_version::Version;

/// A tag that names a version of the project.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Tag {
    /// The tag's name as git has it.
    pub name: String,
    /// The version in the name, without scope or prefix.
    pub version: Version,
}

/// The tag names of one project: `<scope><prefix><semver>`.
#[derive(Clone, Copy, Debug)]
pub struct Names<'a> {
    /// What precedes the prefix: the project's directory with a trailing
    /// slash (`tools/`), or none.
    pub scope: &'a str,
    /// The configured prefix; none reads `v`, `V` and no prefix alike.
    pub prefix: Option<&'a str>,
}

impl Names<'_> {
    /// The version `name` tags, when it is a tag of this project's.
    pub fn parse(&self, name: &str) -> Option<Tag> {
        let rest = name.strip_prefix(self.scope)?;
        let text = match self.prefix {
            Some(prefix) => rest.strip_prefix(prefix)?,
            None => rest.strip_prefix(['v', 'V']).unwrap_or(rest),
        };
        Version::parse_strict(text).ok().map(|version| Tag {
            name: name.to_string(),
            version,
        })
    }
}

/// The tags the stamp reads off a repository.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Selection {
    /// What the commits are counted from: the highest release tag reachable
    /// from HEAD, a pre-release tag counting only when it is the declared
    /// version's own.
    pub latest: Option<Tag>,
    /// The tag at HEAD that is the declared version's (its pre-release too),
    /// or else the highest version tag at HEAD.
    pub at_head: Option<Tag>,
    /// HEAD carries a tag of the declared version.
    pub on_tag: bool,
}

/// `reachable` and `at_head` are tag names, as git lists them.
pub fn select(
    names: Names<'_>,
    declared: &Version,
    reachable: &[String],
    at_head: &[String],
) -> Selection {
    let same = |tag: &Tag| tag.version.precedence_cmp(declared) == Ordering::Equal;
    let latest = highest(
        reachable
            .iter()
            .filter_map(|name| names.parse(name))
            .filter(|tag| !tag.version.is_prerelease() || same(tag)),
    );
    let tagged: Vec<Tag> = at_head
        .iter()
        .filter_map(|name| names.parse(name))
        .collect();
    let own = highest(tagged.iter().filter(|tag| same(tag)).cloned());
    let on_tag = own.is_some();
    Selection {
        latest,
        at_head: own.or_else(|| highest(tagged.into_iter())),
        on_tag,
    }
}

fn highest(tags: impl Iterator<Item = Tag>) -> Option<Tag> {
    tags.max_by(|a, b| {
        a.version
            .precedence_cmp(&b.version)
            .then_with(|| a.name.cmp(&b.name))
    })
}

#[cfg(test)]
#[path = "tags.test.rs"]
mod tests;
