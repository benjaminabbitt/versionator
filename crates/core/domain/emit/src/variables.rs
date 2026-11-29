//! The variables a template can name, built from the version, the stamp and
//! the repository's facts.
//!
//! Names are snake_case, and the groups of one thing are dotted
//! (`commit.author`, `build.date_utc`). The old PascalCase names of the Go
//! build stay as deprecated aliases: a template that uses one renders, and is
//! told (the renderer lists them in [`Rendered::deprecated`]).

use crate::mustache::{Context, Value};
use versionator_stamp::UtcDateTime;
use versionator_version::Version;

/// The old names, and what replaces each.
pub const ALIASES: &[(&str, &str)] = &[
    ("Major", "major"),
    ("Minor", "minor"),
    ("Patch", "patch"),
    ("Revision", "revision"),
    ("MajorMinorPatch", "major_minor_patch"),
    ("MajorMinor", "major_minor"),
    ("Prefix", "prefix"),
    ("PreRelease", "prerelease"),
    ("PreReleaseWithDash", "prerelease_with_dash"),
    ("PreReleaseLabel", "prerelease_label"),
    ("PreReleaseNumber", "prerelease_number"),
    ("Metadata", "metadata"),
    ("MetadataWithPlus", "metadata_with_plus"),
    ("Hash", "hash"),
    ("ShortHash", "short_hash"),
    ("MediumHash", "medium_hash"),
    ("BranchName", "branch_name"),
    ("EscapedBranchName", "escaped_branch_name"),
    ("CommitsSinceTag", "commits_since_tag"),
    ("BuildNumber", "build_number"),
    ("BuildNumberPadded", "build_number_padded"),
    ("UncommittedChanges", "uncommitted_changes"),
    ("Dirty", "dirty"),
    ("VersionSourceHash", "version_source_hash"),
    ("TagName", "tag_name"),
    ("AtTag", "at_tag"),
    ("DateTimeDirty", "date_time_dirty"),
    ("CommitAuthor", "commit.author"),
    ("CommitUser", "commit.author"),
    ("CommitAuthorEmail", "commit.author_email"),
    ("CommitUserEmail", "commit.author_email"),
    ("CommitDate", "commit.date"),
    ("CommitDateTime", "commit.date"),
    ("CommitDateCompact", "commit.date_compact"),
    ("CommitDateTimeCompact", "commit.date_compact"),
    ("CommitDateShort", "commit.date_short"),
    ("CommitYear", "commit.year"),
    ("CommitMonth", "commit.month"),
    ("CommitDay", "commit.day"),
    ("BuildDateTimeUTC", "build.date_time_utc"),
    ("BuildDateTimeCompact", "build.date_time_compact"),
    ("BuildDateTimeISOBasic", "build.date_time_iso_basic"),
    ("BuildDateUTC", "build.date_utc"),
    ("BuildYear", "build.year"),
    ("BuildMonth", "build.month"),
    ("BuildDay", "build.day"),
];

/// What the repository says, when there is one.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Facts {
    /// HEAD's full hash.
    pub hash: String,
    pub branch: String,
    /// Commits since the latest version tag; none when there is no tag.
    pub commits_since_tag: Option<u64>,
    pub uncommitted_changes: u64,
    /// The commit the latest tag points to.
    pub version_source_hash: String,
    pub commit_author: String,
    pub commit_author_email: String,
    pub commit_date: Option<UtcDateTime>,
    /// HEAD is the release tag of the version.
    pub at_tag: bool,
    /// The tag at HEAD, if any.
    pub tag_name: String,
}

/// Everything a template's variables are made from.
#[derive(Clone, Debug)]
pub struct Inputs<'a> {
    /// The version the variables describe (the stamped one, without a prefix).
    pub version: &'a Version,
    pub prefix: &'a str,
    /// The pre-release to show, when it is not the version's own.
    pub prerelease: Option<&'a str>,
    /// The metadata to show, when it is not the version's own.
    pub metadata: Option<&'a str>,
    pub facts: Option<&'a Facts>,
    /// When the build is made.
    pub build: UtcDateTime,
    /// Variables of the user's: they are set last, by their exact names, and
    /// may replace a built-in one.
    pub custom: &'a [(String, String)],
}

fn group(entries: &[(&str, String)]) -> Value {
    Value::Map(
        entries
            .iter()
            .map(|(name, text)| ((*name).to_string(), Value::Text(text.clone())))
            .collect(),
    )
}

/// The context a template renders against.
pub fn variables(inputs: &Inputs<'_>) -> Context {
    let version = inputs.version;
    let mut context = Context::new().with_aliases(ALIASES);
    let text = |context: &mut Context, name: &str, value: String| context.set_text(name, value);

    text(&mut context, "major", version.major().to_string());
    text(&mut context, "minor", version.minor().to_string());
    text(&mut context, "patch", version.patch().to_string());
    text(
        &mut context,
        "revision",
        version
            .revision()
            .map(|r| r.to_string())
            .unwrap_or_default(),
    );
    text(&mut context, "major_minor_patch", version.core_string());
    text(&mut context, "major_minor", version.major_minor_string());
    text(&mut context, "prefix", inputs.prefix.to_string());

    let prerelease = inputs
        .prerelease
        .map_or_else(|| version.prerelease_string(), str::to_string);
    let metadata = inputs
        .metadata
        .map_or_else(|| version.metadata_string(), str::to_string);
    text(
        &mut context,
        "prerelease_with_dash",
        dashed("-", &prerelease),
    );
    text(&mut context, "prerelease", prerelease);
    text(&mut context, "prerelease_label", version.prerelease_label());
    text(
        &mut context,
        "prerelease_number",
        version
            .prerelease_number()
            .filter(|n| *n >= 0)
            .map(|n| n.to_string())
            .unwrap_or_default(),
    );
    text(&mut context, "metadata_with_plus", dashed("+", &metadata));
    text(&mut context, "metadata", metadata);

    git_variables(&mut context, inputs);
    build_variables(&mut context, &inputs.build);
    for (name, value) in inputs.custom {
        context.set_text(name, value.clone());
    }
    context
}

/// `separator` and `text`, or nothing when there is no text.
fn dashed(separator: &str, text: &str) -> String {
    if text.is_empty() {
        String::new()
    } else {
        format!("{separator}{text}")
    }
}

fn git_variables(context: &mut Context, inputs: &Inputs<'_>) {
    let facts = inputs.facts;
    let hash = facts.map(|f| f.hash.as_str()).unwrap_or_default();
    let branch = facts.map(|f| f.branch.as_str()).unwrap_or_default();
    let commits = facts.and_then(|f| f.commits_since_tag);
    let changes = facts.map_or(0, |f| f.uncommitted_changes);

    context.set_text("hash", hash);
    context.set_text("short_hash", hash.get(..7).unwrap_or(hash));
    context.set_text("medium_hash", hash.get(..12).unwrap_or(hash));
    context.set_text("branch_name", branch);
    context.set_text("escaped_branch_name", branch.replace('/', "-"));
    context.set_text(
        "commits_since_tag",
        commits.map(|n| n.to_string()).unwrap_or_default(),
    );
    context.set_text(
        "build_number",
        commits.map(|n| n.to_string()).unwrap_or_default(),
    );
    context.set_text(
        "build_number_padded",
        commits.map(|n| format!("{n:04}")).unwrap_or_default(),
    );
    context.set_text("uncommitted_changes", changes.to_string());
    context.set_text("dirty", if changes > 0 { "dirty" } else { "" });
    context.set_text(
        "date_time_dirty",
        if changes > 0 {
            format!(".{}", inputs.build.digits())
        } else {
            String::new()
        },
    );
    context.set_text(
        "version_source_hash",
        facts
            .map(|f| f.version_source_hash.as_str())
            .unwrap_or_default(),
    );
    context.set_text(
        "tag_name",
        facts.map(|f| f.tag_name.as_str()).unwrap_or_default(),
    );
    context.set("at_tag", Value::Bool(facts.is_some_and(|f| f.at_tag)));

    let date = facts.and_then(|f| f.commit_date);
    let when = |format: fn(&UtcDateTime) -> String| date.as_ref().map(format).unwrap_or_default();
    context.set(
        "commit",
        group(&[
            (
                "author",
                facts.map(|f| f.commit_author.clone()).unwrap_or_default(),
            ),
            (
                "author_email",
                facts
                    .map(|f| f.commit_author_email.clone())
                    .unwrap_or_default(),
            ),
            ("date", when(UtcDateTime::iso)),
            ("date_compact", when(UtcDateTime::digits)),
            ("date_short", when(UtcDateTime::date)),
            ("year", when(UtcDateTime::year_string)),
            ("month", when(UtcDateTime::month_string)),
            ("day", when(UtcDateTime::day_string)),
        ]),
    );
}

fn build_variables(context: &mut Context, build: &UtcDateTime) {
    context.set(
        "build",
        group(&[
            ("date_time_utc", build.iso()),
            ("date_time_compact", build.digits()),
            ("date_time_iso_basic", build.compact()),
            ("date_utc", build.date()),
            ("year", build.year_string()),
            ("month", build.month_string()),
            ("day", build.day_string()),
        ]),
    );
}

#[cfg(test)]
#[path = "variables.test.rs"]
mod tests;
