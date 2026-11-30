---
title: Configuration file
description: .versionator.yaml, schema version 1
sidebar_position: 1
---

# `.versionator.yaml`

The file sits beside `VERSION`. Its JSON Schema is `versionator support schema --config`.
Every `config` command edits it where it stands: comments and keys it does not
name stay. A file written by the Go program (no `schema_version`) is read as it
was, with a warning for each key that has no place now, and written back as
schema 1 by the first `config` command that changes it.

```yaml
schema_version: 1
prefix: v                 # what precedes a version in tags and in what is printed
dirty:
  counts: all             # all | tracked
git:
  hash:
    short_length: 7
    medium_length: 12
stamp:                    # rules that add identifiers to the stamp
  metadata:
    - when: [off-tag]
      value: "g{short_hash}"
    - when: [dirty]
      value: "{datetime}"
custom:                   # variables of your own, for every template
  Env: production
bump:
  pre_1_0: unstable       # unstable | strict
release:
  branch: create          # create | none
  tagTemplate: "{{prefix}}{{major_minor_patch}}{{prerelease_with_dash}}"
updates:                  # fields of other files the version is written into
  - file: package.json
    path: version
    template: "{{major_minor_patch}}"
```

| Command | Writes |
|---|---|
| `config prefix set\|enable\|disable` | `prefix` |
| `config dirty set` | `dirty.counts` |
| `config stamp add\|remove\|reset` | `stamp.prerelease`, `stamp.metadata` |
| `config custom set\|delete` | `custom` |
| `config release branch\|set` | `release` |
| `config updates add\|remove` | `updates` |
| `config prerelease\|metadata set\|clear` | the VERSION file, not this one |

A list under `stamp` replaces the default rules of its target; `stamp reset` removes it.
A rule's `when` conditions all hold: `on-tag`, `off-tag`, `dirty`, `clean`,
`branch:<glob>`, `not-branch:<glob>`; `value` is dot-separated identifiers with
`{hash}`, `{short_hash}`, `{medium_hash}`, `{datetime}`, `{commits_since}`, `{branch}`, `{latest_tag}`.
