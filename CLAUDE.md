# versionator

A semantic-version CLI: a `VERSION` file, a stamp for every build, bumps from
commits, releases, and the version written into other files. A Rust
workspace in the suite's hexagonal layout; `crates/root/bin/versionator/tests/PARITY.md`
is the history of the rewrite from Go and the decisions in it.

## Commands

Everything goes through `just` (the root `justfile` forwards to `rust.justfile`; ltk redirects raw tools):

- `just rust-build`, `rust-fmt`, `rust-fmt-check`, `rust-lint` (clippy, OS, fixture and architecture gates), `rust-lint-deps` (cargo-deny)
- `just rust-test`: unit tests and the whole acceptance checklist against the built binary
- `just rust-test-pkg <crate>...`: the quick loop
- `just rust-mutants-paths <dir>...` (cherenkov over the committed tree), `rust-mutants-staged`
- `just rust-reprise`: duplicate groups under `crates/` and the drift gate
- `just rust-set-version <v>`: write VERSION and the binary's crate version with this repository's own binary; then commit and tag `v<v>`
- `just docs-generate`: the command reference, from `versionator support schema`

Builds, tests and mutation runs go through steve (the machine's make jobserver);
check `uptime` before a mutation run and wait while the 1-minute load is above the core count.

## Layout

`crates/<ring>/<role>/<crate>`: the ring and role are the architecture (`arch-rules.toml`).

- `core/domain`: `version` (SemVer parse and arithmetic), `commits` (what a commit asks of the version), `stamp` (the build's version), `emit` (Mustache templates, formats, CI providers). Pure: no clock, file, process or environment.
- `core/ports`: the traits the application needs (repository, files, config, CI output, history, publisher, file updates, config edits).
- `core/application/app`: one use case per command; `fakes` (feature `test-support`) is the fake of every port.
- `adapters/driven`: `git` (the git CLI), `version-file`, `config` (`.versionator.yaml` through tidemark), `ci-env`, `file-updates` (JSON, YAML, TOML edited in place).
- `adapters/driving/cli`: clap tree, rendering, exit codes. `root/bin/versionator`: the composition root (and the acceptance harness in `tests/`); `root/bin/docs-generate`.

## Rules

- Tests go beside the code in `foo.test.rs` (`#[cfg(test)] #[path = "foo.test.rs"] mod tests;`), named for the requirement; write them first and watch them fail.
- Diagnostics are coded (`coded-diagnostic`): every error and warning has a code, args, and a message in the crate's `locales/en-US/messages.ftl`; a `-fix` message says what to do. No `anyhow`, `thiserror`, `tracing`.
- No branching on strings; error messages are constants or catalog entries. Messages the user reads live in the catalogs.
- The core reads no clock, file, process or environment: ports. Files go through the file-system seam; the environment is read once, at the composition root.
- Edits to other tools' files are lossless (tidemark): never rewrite a file whole to change a key.
- A tag or branch name reaches git as a full ref or after `--`, never where git would read an option. Never amend, never `--no-verify`.
- Exit codes: 0 success, 16-31 detailed successes, 32-47 failures, 48-63 refusals. JSON when stdout is not a terminal; `--format text` for scripts.
- Duplicates: reuse before writing; a deliberate one carries `// reprise:accept-drift: <why>`.
- Cross-repository dependencies are git dependencies pinned by full commit; no `path` to another repository, no patched lock committed.

## The acceptance checklist

`crates/root/bin/versionator/features/*.feature` drives the binary as a black box (`VERSIONATOR_TEST_BINARY`, `VERSIONATOR_TEST_TAGS`, `VERSIONATOR_TEST_FORMAT`, `VERSIONATOR_TEST_EXPECT`). Tags: `@parity` (unchanged from Go), `@changed`, `@new`, `@bugfix`, `@assumed` (a name or value an owner decision still covers). A change of behaviour changes a scenario in the same commit.

## Releases

A person cuts a release: `just rust-set-version <v>`, commit, push the tag `v<v>` (`release.yml` refuses a tag that is not VERSION's). CI's Version Guard fails a pull request whose VERSION is already tagged. Agents prepare the bump and the pull request; they do not tag.
