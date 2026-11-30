//! The rules that add identifiers to a stamp, and the default template.

use std::str::FromStr;

use crate::{glob, Error, HashLengths, RepoState};

/// When a rule applies.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Condition {
    OnTag,
    OffTag,
    Dirty,
    Clean,
    /// On a branch matching the glob.
    Branch(String),
    /// Not on a branch matching the glob (a detached HEAD is on none).
    NotBranch(String),
}

impl Condition {
    pub fn holds(&self, state: &RepoState) -> bool {
        let on = |glob: &str| {
            state
                .branch
                .as_deref()
                .is_some_and(|branch| glob::matches(glob, branch))
        };
        match self {
            Condition::OnTag => state.on_tag,
            Condition::OffTag => !state.on_tag,
            Condition::Dirty => state.dirty,
            Condition::Clean => !state.dirty,
            Condition::Branch(pattern) => on(pattern),
            Condition::NotBranch(pattern) => !on(pattern),
        }
    }
}

impl std::fmt::Display for Condition {
    /// The word `from_str` reads it back from.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Condition::OnTag => f.write_str("on-tag"),
            Condition::OffTag => f.write_str("off-tag"),
            Condition::Dirty => f.write_str("dirty"),
            Condition::Clean => f.write_str("clean"),
            Condition::Branch(glob) => write!(f, "branch:{glob}"),
            Condition::NotBranch(glob) => write!(f, "not-branch:{glob}"),
        }
    }
}

impl FromStr for Condition {
    type Err = Error;

    fn from_str(text: &str) -> Result<Condition, Error> {
        let invalid = || Error::InvalidCondition {
            condition: text.to_string(),
        };
        match text {
            "on-tag" => Ok(Condition::OnTag),
            "off-tag" => Ok(Condition::OffTag),
            "dirty" => Ok(Condition::Dirty),
            "clean" => Ok(Condition::Clean),
            _ => {
                let glob = |prefix: &str| text.strip_prefix(prefix).filter(|glob| !glob.is_empty());
                match (glob("branch:"), glob("not-branch:")) {
                    (Some(pattern), _) => Ok(Condition::Branch(pattern.to_string())),
                    (_, Some(pattern)) => Ok(Condition::NotBranch(pattern.to_string())),
                    _ => Err(invalid()),
                }
            }
        }
    }
}

/// Where a rule's identifiers go.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    Prerelease,
    Metadata,
}

const PLACEHOLDERS: [&str; 7] = [
    "hash",
    "short_hash",
    "medium_hash",
    "datetime",
    "commits_since",
    "branch",
    "latest_tag",
];

/// When every condition holds, `value` (dot-separated identifiers, with
/// `{name}` placeholders for the state) is appended to the target.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Rule {
    when: Vec<Condition>,
    target: Target,
    value: String,
}

impl Rule {
    pub fn new(when: Vec<Condition>, target: Target, value: impl Into<String>) -> Rule {
        Rule {
            when,
            target,
            value: value.into(),
        }
    }

    pub fn when(&self) -> &[Condition] {
        &self.when
    }

    pub fn target(&self) -> Target {
        self.target
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn holds(&self, state: &RepoState) -> bool {
        self.when.iter().all(|condition| condition.holds(state))
    }

    /// Every placeholder names something a stamp has. `index` is this rule's
    /// place in its template, for the error.
    pub fn validate(&self, index: usize) -> Result<(), Error> {
        for segment in self.value.split('{').skip(1) {
            let Some((name, _)) = segment.split_once('}') else {
                return Err(Error::UnterminatedPlaceholder { rule: index });
            };
            if !PLACEHOLDERS.contains(&name) {
                return Err(Error::UnknownPlaceholder {
                    rule: index,
                    name: name.to_string(),
                });
            }
        }
        Ok(())
    }

    /// The value with the state's facts in place of its placeholders.
    pub(crate) fn render(&self, state: &RepoState, lengths: HashLengths) -> String {
        let mut text = self.value.clone();
        for (name, value) in [
            ("hash", state.hash.clone()),
            ("short_hash", state.short_hash(lengths).to_string()),
            ("medium_hash", state.medium_hash(lengths).to_string()),
            ("datetime", state.datetime.compact()),
            ("commits_since", state.commits_since.to_string()),
            ("branch", state.escaped_branch()),
            ("latest_tag", state.latest_tag.clone().unwrap_or_default()),
        ] {
            text = text.replace(&format!("{{{name}}}"), &value);
        }
        text
    }
}

/// An ordered list of rules.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Template {
    rules: Vec<Rule>,
    hash_lengths: HashLengths,
}

impl Template {
    /// A template of `rules`, each checked.
    pub fn from_rules(rules: Vec<Rule>) -> Result<Template, Error> {
        let template = Template {
            rules,
            hash_lengths: HashLengths::default(),
        };
        template.validate()?;
        Ok(template)
    }

    pub fn rules(&self) -> &[Rule] {
        &self.rules
    }

    /// The lengths the template's `{short_hash}` and `{medium_hash}` take.
    pub fn with_hash_lengths(mut self, hash_lengths: HashLengths) -> Template {
        self.hash_lengths = hash_lengths;
        self
    }

    pub fn hash_lengths(&self) -> HashLengths {
        self.hash_lengths
    }

    pub fn validate(&self) -> Result<(), Error> {
        self.rules
            .iter()
            .enumerate()
            .try_for_each(|(index, rule)| rule.validate(index))
    }
}

impl Default for Template {
    /// The canonical stamp's rules, all of them metadata (identity, never
    /// ordering): the commit once the build is not the clean release
    /// (`g<short hash>`), and the datetime of a dirty tree. A user's template
    /// may drop either, or add its own (a `dirty` identifier, say).
    fn default() -> Template {
        let metadata = |when: Vec<Condition>, value: &str| Rule::new(when, Target::Metadata, value);
        Template {
            hash_lengths: HashLengths::default(),
            rules: vec![
                metadata(vec![Condition::OffTag], "g{short_hash}"),
                metadata(vec![Condition::OnTag, Condition::Dirty], "g{short_hash}"),
                metadata(vec![Condition::Dirty], "{datetime}"),
            ],
        }
    }
}

#[cfg(test)]
#[path = "rules.test.rs"]
mod tests;
