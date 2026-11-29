//! The current generation as the settings the application uses.

use coded_diagnostic::Report;
use versionator_commits::Pre1_0;
use versionator_ports::{DirtyCounts, Release, Settings, Update};
use versionator_stamp::{Condition, HashLengths, Rule, Target, Template};

use crate::schema::{ConfigV1, ReleaseV1, RuleV1};
use crate::Error;

const DIRTY_COUNTS: &str = "all, tracked";
const PRE_1_0: &str = "unstable, strict";

/// `config` as settings, every default applied. `path` names the file in
/// what is said of it.
pub fn settings_of(config: ConfigV1, path: &str) -> Result<Settings, Error> {
    let invalid = |key: &'static str, value: &str, allowed: &'static str| Error::InvalidValue {
        path: path.to_string(),
        key,
        value: value.to_string(),
        allowed,
    };
    let stamp = |cause: versionator_stamp::Error| Error::Settings {
        path: path.to_string(),
        cause: Report::of(&cause),
    };

    let dirty = match config.dirty.counts.as_deref() {
        None => DirtyCounts::default(),
        Some(word) => word
            .parse()
            .map_err(|()| invalid("dirty.counts", word, DIRTY_COUNTS))?,
    };
    let pre_1_0 = match config.bump.pre_1_0.as_deref() {
        None => Pre1_0::default(),
        Some(word) => word
            .parse()
            .map_err(|_| invalid("bump.pre_1_0", word, PRE_1_0))?,
    };

    let defaults = HashLengths::default();
    let length = |key: &'static str, text: &Option<String>, default: usize| match text {
        None => Ok(default),
        Some(text) => text.parse::<usize>().map_err(|_| Error::InvalidNumber {
            path: path.to_string(),
            key,
            value: text.clone(),
        }),
    };
    let hash_lengths = HashLengths::new(
        length(
            "git.hash.short_length",
            &config.git.hash.short_length,
            defaults.short(),
        )?,
        length(
            "git.hash.medium_length",
            &config.git.hash.medium_length,
            defaults.medium(),
        )?,
    )
    .map_err(stamp)?;

    let template = template_of(config.stamp.prerelease, config.stamp.metadata).map_err(stamp)?;

    Ok(Settings {
        prefix: config.prefix,
        dirty,
        hash_lengths,
        template,
        custom: config.custom.into_iter().collect(),
        pre_1_0,
        updates: config
            .updates
            .into_iter()
            .map(|update| Update {
                file: update.file,
                path: update.path,
                template: update.template,
                format: update.format,
            })
            .collect(),
        release: release_of(config.release, path)?,
    })
}

const BRANCH: &str = "create, none";

fn release_of(release: ReleaseV1, path: &str) -> Result<Release, Error> {
    let defaults = Release::default();
    let branch = match release.branch.as_deref() {
        None | Some("create") => true,
        Some("none") => false,
        Some(word) => {
            return Err(Error::InvalidValue {
                path: path.to_string(),
                key: "release.branch",
                value: word.to_string(),
                allowed: BRANCH,
            })
        }
    };
    Ok(Release {
        branch,
        branch_prefix: release.branch_prefix.unwrap_or(defaults.branch_prefix),
        tag_template: release.tag_template.unwrap_or(defaults.tag_template),
        branch_template: release.branch_template.unwrap_or(defaults.branch_template),
        message_template: release
            .message_template
            .unwrap_or(defaults.message_template),
    })
}

fn rules_of(rules: Vec<RuleV1>, target: Target) -> Result<Vec<Rule>, versionator_stamp::Error> {
    rules
        .into_iter()
        .map(|rule| {
            let when = rule
                .when
                .iter()
                .map(|word| word.parse::<Condition>())
                .collect::<Result<Vec<_>, _>>()?;
            Ok(Rule::new(when, target, rule.value))
        })
        .collect()
}

fn template_of(
    prerelease: Option<Vec<RuleV1>>,
    metadata: Option<Vec<RuleV1>>,
) -> Result<Template, versionator_stamp::Error> {
    let default = Template::default();
    let kept = |target: Target| {
        default
            .rules()
            .iter()
            .filter(move |rule| rule.target() == target)
            .cloned()
    };
    let mut rules = match prerelease {
        Some(given) => rules_of(given, Target::Prerelease)?,
        None => kept(Target::Prerelease).collect(),
    };
    rules.extend(match metadata {
        Some(given) => rules_of(given, Target::Metadata)?,
        None => kept(Target::Metadata).collect(),
    });
    Template::from_rules(rules)
}

#[cfg(test)]
#[path = "settings.test.rs"]
mod tests;
