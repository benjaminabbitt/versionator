# Versionator

A semantic version management CLI tool that manages versions in a plain text `VERSION` file.

**Documentation:** https://benjaminabbitt.github.io/versionator/

## Features

- **Single source of truth**: Plain text VERSION file
- **SemVer 2.0.0 compliant**: Full support for pre-release and build metadata
- **Deliberate version control**: Explicit `major`/`minor`/`patch` commands for teams who prefer manual versioning
- **Auto-bump available**: Optional commit message parsing via `bump` command (+semver: tags or Conventional Commits)
- **Code embedding**: Generate version constants for 10+ languages
- **CI/CD integration**: Output version variables for GitHub Actions, GitLab CI, etc.
- **Git integration**: Create tags and release branches
- **Manifest sync**: Keep `Cargo.toml`, `package.json`, `Chart.yaml`, ... versions in sync with VERSION (`updates:` in `.versionator.yaml`), editing only the version value
- **Tracked-only dirtiness**: `dirty.ignoreUntracked: true` (or `--ignore-untracked`) makes `{{Dirty}}` mean what `git describe --dirty` means

## Language Support

Generate version constants for your codebase (sorted by [TIOBE Index](https://www.tiobe.com/tiobe-index/)):

| Language | Format | Documentation |
|----------|--------|---------------|
| [Python](https://benjaminabbitt.github.io/versionator/integration/languages/python) | `python` | `_version.py` |
| [C](https://benjaminabbitt.github.io/versionator/integration/languages/c) | `c`, `c-header` | `version.c`, `version.h` |
| [C++](https://benjaminabbitt.github.io/versionator/integration/languages/cpp) | `cpp`, `cpp-header` | `version.cpp`, `version.hpp` |
| [Java](https://benjaminabbitt.github.io/versionator/integration/languages/java) | `java` | `Version.java` |
| [C#](https://benjaminabbitt.github.io/versionator/integration/languages/csharp) | `csharp` | `Version.cs` |
| [JavaScript](https://benjaminabbitt.github.io/versionator/integration/languages/javascript) | `js` | `version.js` |
| [Go](https://benjaminabbitt.github.io/versionator/integration/languages/go) | `go` | `version.go` |
| [TypeScript](https://benjaminabbitt.github.io/versionator/integration/languages/typescript) | `ts` | `version.ts` |
| [PHP](https://benjaminabbitt.github.io/versionator/integration/languages/php) | `php` | `Version.php` |
| [Swift](https://benjaminabbitt.github.io/versionator/integration/languages/swift) | `swift` | `Version.swift` |
| [Kotlin](https://benjaminabbitt.github.io/versionator/integration/languages/kotlin) | `kotlin` | `Version.kt` |
| [Rust](https://benjaminabbitt.github.io/versionator/integration/languages/rust) | `rust` | `version.rs` |
| [Ruby](https://benjaminabbitt.github.io/versionator/integration/languages/ruby) | `ruby` | `version.rb` |

**Data formats:** JSON (`json`), YAML (`yaml`) — see [emit command](https://benjaminabbitt.github.io/versionator/commands/output#emit)

**Container files:** [Docker](https://benjaminabbitt.github.io/versionator/integration/languages/docker) — Containerfile/Dockerfile with OCI labels

## Documentation

Full documentation: **https://benjaminabbitt.github.io/versionator/**

## Quick Install

```bash
# Linux (x64)
curl -LO https://github.com/benjaminabbitt/versionator/releases/latest/download/versionator-linux-amd64.tar.gz
tar xzf versionator-linux-amd64.tar.gz
sudo mv versionator-linux-amd64 /usr/local/bin/versionator

# Or use container (Docker/Podman)
docker run --rm -v $(pwd):/workspace ghcr.io/benjaminabbitt/versionator version
```

See [Installation](https://benjaminabbitt.github.io/versionator/installation) for all platforms.

## Quick Start

```bash
versionator init        # Create VERSION file (0.0.1)
versionator patch +     # 0.0.1 -> 0.0.2  (aliases: increment, inc, +)
versionator release     # Create tag v0.0.2
```

## The Rust rewrite (`versionator-rs`)

Off a terminal the Rust build answers in JSON; in a script ask for the plain
text:

```sh
VERSION=$(versionator-rs --format text output version)
eval "$(versionator-rs --format text output ci --provider shell)"
```

To check the stamp from a git hook, run it from lefthook (there is no
`init hook`):

```yaml
# lefthook.yml
pre-push:
  commands:
    version:
      run: versionator --format text output version
```

## About This Project

Versionator is a hobby project solving a real problem. It could be solved with less—a regex parses most version strings just fine. Instead, there's a [370-line formal EBNF grammar](docs/grammar/version.ebnf) covering SemVer, Go pseudo-versions, .NET assembly versions, and more. Written on a Sunday afternoon because formal grammars are fun and passion projects permit glorious digressions.

The grammar might have value to someone, sometime. If it doesn't, that's fine too. It has value to me.

See [Grammar-Based Parser](https://benjaminabbitt.github.io/versionator/concepts/grammar) for the full philosophy.

## License

Apache-2.0 OR BSD-3-Clause, at your option: see [LICENSE-APACHE](LICENSE-APACHE)
and [LICENSE-BSD](LICENSE-BSD).
