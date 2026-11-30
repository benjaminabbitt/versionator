---
title: Quick Start
description: Get up and running with versionator in minutes
sidebar_position: 3
---

# Quick Start

## Start a project

```bash
versionator init --config      # VERSION (0.0.1) and a .versionator.yaml
versionator config prefix set v
```

## Change the version

```bash
versionator bump patch increment   # 0.0.1 -> 0.0.2
versionator bump minor increment   # 0.0.2 -> 0.1.0
versionator set 1.0.0              # any SemVer version
versionator bump                   # as the commits since the latest tag say
```

`bump` with no level reads the commits since the latest version tag
(`+semver:major|minor|patch|skip` markers and Conventional Commits). It counts
from the tag, so running it twice over the same commits changes nothing.

## The stamp of a build

```bash
versionator output version
# v1.0.0                              on the tag, clean
# v1.0.1-dev.3+g1a2b3c4               three commits past it
# v1.0.1-dev.3+g1a2b3c4.20261127T143000Z   and the tree is dirty
```

Off a terminal the answer is JSON; in a script, `versionator --format text output version`.

## Release

```bash
versionator release          # commit VERSION, tag v1.0.0, make branch release/v1.0.0
versionator release push     # the same, then push the tag and the branch atomically
```

## Keep other files in step

```yaml
# .versionator.yaml
schema_version: 1
prefix: v
updates:
  - file: package.json
    path: version
    template: "{{major_minor_patch}}{{prerelease_with_dash}}"
```

`set`, `bump` and `release` write the version into each listed field, editing
only that value; JSON, YAML and TOML files keep their comments and layout.

## Use it in CI and in code

```bash
eval "$(versionator --format text output ci --provider shell)"
versionator output emit python --output mypackage/_version.py
```
