# The Rust workspace's recipes, run as `just --justfile rust.justfile <recipe>`
# or, from the root justfile (which keeps the Go tree's recipes), as
# `just rust-<recipe>`. gates/ names this file wherever it calls `just`.
#
# The pre-commit gates and their machinery (fmt,
# fmt-check, fmt-staged, test, test-staged, test-commit, mutants-staged, mutants-paths,
# lint-deps, secrets-scan-staged, `_run` and the extractors) are
# gates/gates.just; the OS gates (lint-os, lint-clippy-sync, check-windows),
# the fixture gate (lint-fixtures) and the architecture gate (lint-arch) are
# rust-support's templates, copied into gates/. This file gives them
# versionator's parameters and keeps its own recipes (build, lint, test-pkg,
# hooks-install).
#
# Needs: just, git, bash, jq, flock, setsid, ps, pkill, cargo-nextest,
# cargo-deny, cherenkov (with gdb 14 or later), gitleaks and lefthook.

TOP := `git rev-parse --show-toplevel`

import 'gates/gates.just'
import 'gates/os-gates.just'
import 'gates/fixture-gates.just'
import 'gates/arch-gates.just'

# rust-support, pinned as in Cargo.toml: its arch-lint binary, and where a
# checkout of it holds the clippy template `lint-clippy-sync` compares with.
rust_support_url := "https://github.com/benjaminabbitt/rust-support"
rust_support_rev := "a23f001a25048d01e67f033770ccbfb6971b45fd"
rust_support_checkout := env("RUST_SUPPORT_CHECKOUT", TOP / "../../worktrees/rust-support")

# What gates/os-gates.just takes from this justfile. No crate here names an
# OS or touches the filesystem itself, so check-windows compiles them all.
windows_packages := "--workspace"
clippy_template := rust_support_checkout / "templates/clippy-disallowed.toml"

# What gates/arch-gates.just takes from this justfile: arch-lint, installed
# from the pinned rust-support commit under target/tools.
arch_lint := TOP / "target/tools/bin/arch-lint"

_arch-lint-ready:
    #!/usr/bin/env bash
    set -euo pipefail
    stamp={{TOP}}/target/tools/arch-lint.rev
    if [ -x '{{arch_lint}}' ] && [ "$(cat "$stamp" 2>/dev/null)" = '{{rust_support_rev}}' ]; then
        exit 0
    fi
    cargo install -q --git '{{rust_support_url}}' --rev '{{rust_support_rev}}' \
        arch-lint --locked --root {{TOP}}/target/tools
    echo '{{rust_support_rev}}' > "$stamp"

# The staged tree is a sibling of the checkout, not under target/: cargo reads
# .cargo/config.toml from every parent directory, so under the checkout it
# would pick up a local [patch] and gate the sibling checkouts instead of the
# commit's pinned dependencies.
staged_tree := "../.{name}.staged"

# No feature is turned on by what a commit changes.
feature_rules := ""
features_prepare := ""

# Mutation kill-rate thresholds, percent, by crate path: the one place they
# are stated. A mutant is judged by the longest prefix its file matches; one
# matching none fails the gate.
mutation_thresholds := "crates/core=90 crates/adapters=90 crates/root=60"

# Staged paths outside any crate that change what every crate builds or tests.
workspace_wide := "Cargo.toml Cargo.lock rust-toolchain.toml clippy.toml crates/core/clippy.toml .cargo/config.toml .cargo/config .cargo/mutants.toml .config/nextest.toml"

# Build every crate.
[no-exit-message]
build:
    #!/usr/bin/env bash
    set -euo pipefail
    terse=(-q --message-format=short)
    [ "${VERBOSE:-}" = 1 ] && terse=()
    exec just --justfile {{TOP}}/rust.justfile _run build workspace cargo \
        cargo build "${terse[@]}" --manifest-path {{TOP}}/Cargo.toml --workspace

# Clippy, warnings denied (lefthook's `clippy` step), after the OS, fixture
# and architecture gates. The core's clippy.toml repeats the root's nesting
# threshold, since clippy reads only the nearest one.
[no-exit-message]
lint: lint-os lint-fixtures lint-arch
    #!/usr/bin/env bash
    set -euo pipefail
    root=$(grep '^excessive-nesting-threshold' {{TOP}}/clippy.toml)
    core=$(grep '^excessive-nesting-threshold' {{TOP}}/crates/core/clippy.toml)
    if [ "$root" != "$core" ]; then
        echo "FAIL lint: clippy.toml ($root) and crates/core/clippy.toml ($core) disagree on nesting" >&2
        exit 1
    fi
    terse=(-q --message-format=short)
    [ "${VERBOSE:-}" = 1 ] && terse=()
    exec just --justfile {{TOP}}/rust.justfile _run lint workspace cargo \
        cargo clippy "${terse[@]}" --manifest-path {{TOP}}/Cargo.toml --workspace --all-targets -- -D warnings

# The tests of the named crates only, by cargo-nextest: the quick loop on one
# crate. `just test` runs every crate's.
[no-exit-message]
test-pkg +packages: (_require-nextest "test-pkg")
    @just --justfile '{{TOP}}/rust.justfile' _run test-pkg "{{packages}}" tests just --justfile '{{TOP}}/rust.justfile' _tests {{packages}}

# Wire lefthook's git hooks into .git/hooks: once per clone, and again when
# lefthook.yml or gates/lefthook.yml names a hook not installed yet.
hooks-install:
    lefthook install

# Run the Rust versionator from source: `just --justfile rust.justfile run --version`.
run *args:
    @cargo run -q --manifest-path {{TOP}}/Cargo.toml -p versionator --bin versionator -- {{args}}

# Remove the build output.
clean-target:
    cargo clean --manifest-path {{TOP}}/Cargo.toml

# The Go build against the parity harness: the Go acceptance suite's scenarios
# (crates/root/bin/versionator/features, tests/PARITY.md) are the rewrite's
# checklist, and the Go binary is the proof the harness reads it right. Builds
# the Go versionator with the root justfile's `build` (bin/versionator), then
# requires every @parity scenario to pass and every @bugfix scenario to FAIL,
# in an assertion. Needs go and zsh (the Go recipes').
[no-exit-message]
parity-go:
    #!/usr/bin/env bash
    set -euo pipefail
    just --justfile {{TOP}}/justfile build
    export VERSIONATOR_TEST_BINARY={{TOP}}/bin/versionator
    mkdir -p {{TOP}}/target/parity
    VERSIONATOR_TEST_TAGS='@parity' VERSIONATOR_TEST_EXPECT=pass \
        VERSIONATOR_TEST_REPORT={{TOP}}/target/parity/go-parity.tsv \
        just --justfile {{TOP}}/rust.justfile test-pkg versionator
    VERSIONATOR_TEST_TAGS='@bugfix' VERSIONATOR_TEST_EXPECT=fail \
        VERSIONATOR_TEST_REPORT={{TOP}}/target/parity/go-bugfix.tsv \
        just --justfile {{TOP}}/rust.justfile test-pkg versionator
    for report in go-parity go-bugfix; do
        echo "$report: $(cut -f1 {{TOP}}/target/parity/$report.tsv | sort | uniq -c | tr -s ' \n' ' ')"
    done

# The Rust binary against every scenario, counted and never fatal: how far the
# rewrite is from the checklist. Not part of `test`: it is expected to fail
# until the phases that fill the crates in have landed. --format text is put
# in front of every call, as the scenarios are written for a plain answer.
[no-exit-message]
parity-rs:
    #!/usr/bin/env bash
    set -euo pipefail
    mkdir -p {{TOP}}/target/parity
    VERSIONATOR_TEST_TAGS='@parity or @changed or @new or @bugfix' VERSIONATOR_TEST_EXPECT=report \
        VERSIONATOR_TEST_FORMAT=text \
        VERSIONATOR_TEST_REPORT={{TOP}}/target/parity/rs.tsv \
        just --justfile {{TOP}}/rust.justfile test-pkg versionator
    echo "rs: $(cut -f1 {{TOP}}/target/parity/rs.tsv | sort | uniq -c | tr -s ' \n' ' ')"

# Duplicate detection over the Rust crates (reprise): the ranked groups whose
# members are all under crates/, then the drift gate against the base ref, the
# one lefthook runs. Report-only for the groups; the check fails on a copy that
# drifted. A deliberate duplicate carries `// reprise:accept-drift: <why>`.
[no-exit-message]
reprise:
    #!/usr/bin/env bash
    set -euo pipefail
    reprise scan {{TOP}} --top 0 | grep -E '^#|^    \./crates/' || true
    reprise check {{TOP}}

# The shipped binary, built with the release profile; stdout is its path alone
# (versionator.exe on Windows), for a caller to take with `$(just ... release-binary)`.
# CARGO_BUILD_TARGET, when set, is cargo's target (a cross build), and the
# binary is under target/<triple>/release/. The gate line goes to stderr.
[no-exit-message]
release-binary profile="release":
    #!/usr/bin/env bash
    set -euo pipefail
    case '{{profile}}' in
        release) ;;
        *) echo "FAIL release-binary: profile '{{profile}}' is not release" >&2; exit 1 ;;
    esac
    terse=(-q --message-format=short)
    [ "${VERBOSE:-}" = 1 ] && terse=()
    target=${CARGO_TARGET_DIR:-{{TOP}}/target}
    built="$target/${CARGO_BUILD_TARGET:+$CARGO_BUILD_TARGET/}{{profile}}/versionator"
    just --justfile {{TOP}}/rust.justfile _run release-binary versionator cargo \
        cargo build "${terse[@]}" --profile '{{profile}}' --manifest-path {{TOP}}/Cargo.toml \
        --package versionator --bin versionator >&2
    [ -f "$built.exe" ] && built=$built.exe
    echo "$built"

# The release's files for `os` (linux, macos or windows): the binary, stripped,
# next to its debug file, in `out`, named `versionator-<stamp>-<os>-<arch>`
# (the version is the binary's own, from `version`).
# stdout: the files' paths, one per line.
[no-exit-message]
release-package os out="dist" name="" profile="release":
    #!/usr/bin/env bash
    set -euo pipefail
    bin=$(just --justfile {{TOP}}/rust.justfile release-binary '{{profile}}')
    name='{{name}}'
    if [ -z "$name" ]; then
        stamp=$("$bin" --format json version | jq -r .version | tr -d '\r')
        name="versionator-$stamp-{{os}}-$(uname -m)"
    fi
    {{TOP}}/scripts/release-package.sh '{{os}}' "${bin%.exe}" '{{out}}' "$name"

# versionator versions itself: VERSION and the version of its crate, written
# by the binary this repository builds. A person then commits, and tags v<version>.
set-version version:
    cargo run -q --manifest-path {{TOP}}/Cargo.toml -p versionator --bin versionator -- set {{version}}
