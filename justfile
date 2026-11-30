# Recipes for versionator. Everything builds, tests and gates through the Rust
# workspace (rust.justfile); the recipes below are the documentation site's and
# the forwards to rust.justfile's.

default:
    @just --list

# ==================== Documentation ====================

# Start documentation dev server
docs-dev:
    cd docs && npm start

# Build documentation site
docs-build:
    cd docs && npm run build

# Generate the command reference from the binary's schema: docs/docs/commands
# and docs/docs/templates/variables.md.
docs-generate:
    #!/usr/bin/env bash
    set -euo pipefail
    cargo build -q --manifest-path "{{TOP}}/Cargo.toml" -p versionator -p docs-generate
    "{{TOP}}/target/debug/versionator" support schema | "{{TOP}}/target/debug/docs-generate" "{{TOP}}/docs/docs"

# Install documentation dependencies
docs-install:
    cd docs && npm install

# Serve built documentation locally
docs-serve:
    cd docs && npm run serve

# Clean documentation build
docs-clean:
    rm -rf docs/build docs/.docusaurus

# ==================== The Rust workspace ====================
# The recipes are rust.justfile's (the suite's gate kit, in gates/); these run
# them from here. `just rust <recipe> [args]` runs any other of them
# (`just --justfile rust.justfile --list` shows them).

rust_justfile := justfile_directory() / "rust.justfile"
TOP := `git rev-parse --show-toplevel`

# Run any recipe of rust.justfile
rust +args:
    just --justfile {{rust_justfile}} {{args}}

# Build every Rust crate
rust-build:
    just --justfile {{rust_justfile}} build

# Clippy (warnings denied) and the OS, fixture and architecture gates
rust-lint:
    just --justfile {{rust_justfile}} lint

# The architecture lint alone
rust-lint-arch:
    just --justfile {{rust_justfile}} lint-arch

# cargo-deny over the Rust dependency graph
rust-lint-deps:
    just --justfile {{rust_justfile}} lint-deps

# Format the Rust crates
rust-fmt:
    just --justfile {{rust_justfile}} fmt

# Check the Rust crates are formatted
rust-fmt-check:
    just --justfile {{rust_justfile}} fmt-check

# Every Rust test, by cargo-nextest (unit tests and the acceptance harness)
rust-test:
    just --justfile {{rust_justfile}} test

# The tests of the named Rust crates only
rust-test-pkg +packages:
    just --justfile {{rust_justfile}} test-pkg {{packages}}

# The shipped binary, built with the release profile (prints its path)
rust-release-binary profile="release":
    @just --justfile {{rust_justfile}} release-binary '{{profile}}'

# The release's files for linux, macos or windows: rust-release-package <os> [out] [name]
rust-release-package os out="dist" name="" profile="release":
    @just --justfile {{rust_justfile}} release-package '{{os}}' '{{out}}' '{{name}}' '{{profile}}'

# Write a version to VERSION and the crate that carries it, with versionator's own binary
rust-set-version version:
    just --justfile {{rust_justfile}} set-version {{version}}

# Duplicate detection over the Rust crates, and the drift gate
rust-reprise:
    just --justfile {{rust_justfile}} reprise

# The Rust binary against every parity scenario, counted, never fatal
rust-parity-rs:
    just --justfile {{rust_justfile}} parity-rs

# Mutation testing (cherenkov) over the staged Rust diff
rust-mutants-staged:
    just --justfile {{rust_justfile}} mutants-staged

# Mutation testing (cherenkov) over whole directories of the committed Rust tree
rust-mutants-paths +paths:
    just --justfile {{rust_justfile}} mutants-paths {{paths}}

# Scan the staged diff for secrets
rust-secrets-scan-staged:
    just --justfile {{rust_justfile}} secrets-scan-staged

# Run the Rust versionator from source
rust-run *args:
    just --justfile {{rust_justfile}} run {{args}}

# Remove the Rust build output
rust-clean-target:
    just --justfile {{rust_justfile}} clean-target

# Install the git hooks (lefthook.yml)
rust-hooks-install:
    just --justfile {{rust_justfile}} hooks-install
