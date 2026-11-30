//! The CI formatters: the version's variables as each provider takes them.
//!
//! Pure text. Appending to the files a provider names (`GITHUB_OUTPUT`,
//! `GITHUB_ENV`, `BASH_ENV`) is the CI adapter's.

use std::collections::BTreeMap;
use std::str::FromStr;

use crate::Error;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Provider {
    Github,
    Gitlab,
    Azure,
    Circleci,
    Jenkins,
    Shell,
}

const ALL: [Provider; 6] = [
    Provider::Github,
    Provider::Gitlab,
    Provider::Azure,
    Provider::Circleci,
    Provider::Jenkins,
    Provider::Shell,
];

impl Provider {
    pub fn all() -> &'static [Provider] {
        &ALL
    }

    pub fn name(self) -> &'static str {
        match self {
            Provider::Github => "github",
            Provider::Gitlab => "gitlab",
            Provider::Azure => "azure",
            Provider::Circleci => "circleci",
            Provider::Jenkins => "jenkins",
            Provider::Shell => "shell",
        }
    }

    /// The provider whose marker variable `var` reports, checked in the order
    /// GitHub, GitLab, Azure, CircleCI, Jenkins. None outside CI, where the
    /// caller falls back to `Shell`.
    pub fn detect(var: impl Fn(&str) -> Option<String>) -> Option<Provider> {
        let is = |name: &str, value: &str| var(name).is_some_and(|found| found == value);
        if is("GITHUB_ACTIONS", "true") {
            Some(Provider::Github)
        } else if is("GITLAB_CI", "true") {
            Some(Provider::Gitlab)
        } else if is("TF_BUILD", "True") {
            Some(Provider::Azure)
        } else if is("CIRCLECI", "true") {
            Some(Provider::Circleci)
        } else if var("JENKINS_URL").is_some_and(|found| !found.is_empty()) {
            Some(Provider::Jenkins)
        } else {
            None
        }
    }

    /// The variables as the provider's output reads, sorted by name.
    pub fn format(self, vars: &BTreeMap<String, String>) -> String {
        let mut out = String::new();
        if self == Provider::Github {
            out.push_str("# GitHub Actions Output Variables\n");
        }
        for (name, value) in vars {
            out.push_str(&match self {
                Provider::Shell | Provider::Circleci => {
                    format!("export {name}=\"{}\"\n", value.replace('"', "\\\""))
                }
                Provider::Gitlab => format!("{name}={}\n", gitlab_value(value)),
                Provider::Azure => format!("##vso[task.setvariable variable={name}]{value}\n"),
                Provider::Jenkins => format!("{name}={}\n", jenkins_value(value)),
                Provider::Github => format!("{name}={value}\n"),
            });
        }
        out
    }
}

impl FromStr for Provider {
    type Err = Error;

    // reprise:accept-drift: parsing two unrelated enums from their names
    fn from_str(text: &str) -> Result<Provider, Error> {
        ALL.iter()
            .copied()
            .find(|provider| provider.name() == text)
            .ok_or_else(|| Error::UnknownProvider {
                provider: text.to_string(),
                supported: ALL.iter().map(|p| p.name()).collect::<Vec<_>>().join(", "),
            })
    }
}

/// dotenv: quoted when it holds a space, a tab, a newline or a quote.
fn gitlab_value(value: &str) -> String {
    if value.contains([' ', '\t', '\n', '"', '\'']) {
        format!("\"{}\"", value.replace('"', "\\\""))
    } else {
        value.to_string()
    }
}

/// A properties file: backslash, newline, carriage return and tab escaped.
fn jenkins_value(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

/// The branch a CI run says it is on, for a checkout whose HEAD is detached:
/// the first of the providers' variables that holds one.
pub fn branch(var: impl Fn(&str) -> Option<String>) -> Option<String> {
    const VARIABLES: [&str; 6] = [
        "GITHUB_HEAD_REF",
        "GITHUB_REF_NAME",
        "CI_COMMIT_REF_NAME",
        "BUILD_SOURCEBRANCHNAME",
        "CIRCLE_BRANCH",
        "BRANCH_NAME",
    ];
    VARIABLES
        .iter()
        .find_map(|name| var(name).filter(|value| !value.is_empty()))
}

/// The lines for `$GITHUB_OUTPUT`: names in lower case with `-` for `_`.
pub fn github_output(vars: &BTreeMap<String, String>) -> String {
    vars.iter()
        .map(|(name, value)| format!("{}={value}\n", name.replace('_', "-").to_lowercase()))
        .collect()
}

/// The lines for `$GITHUB_ENV`.
pub fn github_env(vars: &BTreeMap<String, String>) -> String {
    vars.iter()
        .map(|(name, value)| format!("{name}={value}\n"))
        .collect()
}

/// What is said after the GitHub files are written.
pub fn github_summary(count: usize) -> String {
    format!("Set {count} variables in GitHub Actions\n")
}

/// What is said after `$BASH_ENV` is appended to.
pub fn circleci_summary(count: usize) -> String {
    format!("Appended {count} variables to BASH_ENV\n")
}

/// The standard set of version variables every provider exports.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Variables {
    pub version: String,
    pub version_semver: String,
    pub version_core: String,
    pub major: String,
    pub minor: String,
    pub patch: String,
    pub revision: String,
    pub prerelease: String,
    pub metadata: String,
    pub git_sha: String,
    pub git_sha_short: String,
    pub git_branch: String,
    pub build_number: String,
    pub dirty: String,
}

impl Variables {
    /// By their exported names, each with `prefix` in front.
    pub fn to_map(&self, prefix: &str) -> BTreeMap<String, String> {
        [
            ("VERSION", &self.version),
            ("VERSION_SEMVER", &self.version_semver),
            ("VERSION_CORE", &self.version_core),
            ("VERSION_MAJOR", &self.major),
            ("VERSION_MINOR", &self.minor),
            ("VERSION_PATCH", &self.patch),
            ("VERSION_REVISION", &self.revision),
            ("VERSION_PRERELEASE", &self.prerelease),
            ("VERSION_METADATA", &self.metadata),
            ("GIT_SHA", &self.git_sha),
            ("GIT_SHA_SHORT", &self.git_sha_short),
            ("GIT_BRANCH", &self.git_branch),
            ("BUILD_NUMBER", &self.build_number),
            ("DIRTY", &self.dirty),
        ]
        .into_iter()
        .map(|(name, value)| (format!("{prefix}{name}"), value.clone()))
        .collect()
    }
}

#[cfg(test)]
#[path = "ci.test.rs"]
mod tests;
