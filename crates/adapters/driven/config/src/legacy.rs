//! The keys of the Go program's file, so that one with no place in the
//! current format is said, never dropped silently.

use tidemark_files::Value;

/// Keys the Go file had, by path; the children of `custom` and `updates` are
/// the user's own.
const KNOWN: &[&str] = &[
    "prefix",
    "prerelease",
    "prerelease.template",
    "prerelease.stable",
    "metadata",
    "metadata.template",
    "metadata.stable",
    "metadata.git",
    "metadata.git.hashLength",
    "release",
    "release.createBranch",
    "release.branchPrefix",
    "release.tagTemplate",
    "release.branchTemplate",
    "release.messageTemplate",
    "branchVersioning",
    "branchVersioning.enabled",
    "branchVersioning.mainBranches",
    "branchVersioning.prereleaseTemplate",
    "branchVersioning.mode",
    "logging",
    "logging.output",
    "dirty",
    "dirty.ignoreUntracked",
    "custom",
    "updates",
];

const FREE: &[&str] = &["custom", "updates"];

/// The paths in `tree` that the Go file never had.
pub fn unknown_keys(tree: &Value) -> Vec<String> {
    let mut found = Vec::new();
    walk(tree, "", &mut found);
    found
}

fn walk(value: &Value, path: &str, found: &mut Vec<String>) {
    let Value::Map(entries) = value else { return };
    // reprise:accept-drift: a key walk over a document; the test's walk is over a JSON schema, a different type
    for (key, child) in entries {
        let here = if path.is_empty() {
            key.clone()
        } else {
            format!("{path}.{key}")
        };
        if !KNOWN.contains(&here.as_str()) {
            found.push(here);
        } else if !FREE.contains(&here.as_str()) {
            walk(child, &here, found);
        }
    }
}

#[cfg(test)]
#[path = "legacy.test.rs"]
mod tests;
