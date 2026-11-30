# Default recipe to display help
default:
    @just --list

# Fix Go module cache permissions (try different approaches)
fix-perms:
    #!/bin/zsh
    set -e

    echo "Fixing Go module permissions..."

    # Fix /go directory permissions if it exists
    if [ -d "/go" ]; then
        echo "Fixing /go directory permissions..."
        if command -v sudo >/dev/null 2>&1; then
            sudo -n chown -R $(whoami):$(whoami) /go 2>/dev/null || true
            sudo -n chmod -R u+w /go 2>/dev/null || true
        else
            chown -R $(whoami):$(whoami) /go 2>/dev/null || true
            chmod -R u+w /go 2>/dev/null || true
        fi
    fi

    # Fix local GOPATH if it exists
    if [ -d "$HOME/go" ]; then
        echo "Fixing local GOPATH permissions..."
        chmod -R u+w $HOME/go 2>/dev/null || true
    fi

    # Create directories with proper permissions if they don't exist
    mkdir -p /go/pkg/mod 2>/dev/null || true
    mkdir -p /go/pkg/sumdb 2>/dev/null || true
    mkdir -p $HOME/go/pkg/mod 2>/dev/null || true

    # Set proper ownership for created directories
    if [ -d "/go" ] && command -v sudo >/dev/null 2>&1; then
        sudo -n chown -R $(whoami):$(whoami) /go 2>/dev/null || true
    fi

# Clean Go module cache and fix permissions
clean-cache: fix-perms
    #!/bin/zsh
    echo "Cleaning Go module cache..."
    GO111MODULE=on go clean -modcache || true

# Download dependencies with permission fix
deps: fix-perms
    #!/bin/zsh
    set -e
    echo "Fixing permissions before downloading dependencies..."
    echo "Downloading Go modules..."
    GO111MODULE=on go mod download
    echo "Tidying go.mod..."
    GO111MODULE=on go mod tidy
    echo "Dependencies downloaded successfully!"

# Build the application (static binary)
build: fix-git-dubious-ownership-warning
    #!/bin/zsh
    set -e
    just fix-perms
    mkdir -p bin/
    VERSION=$(cat VERSION 2>/dev/null || echo "dev")
    echo "Building versionator $VERSION (static binary)..."
    CGO_ENABLED=0 GO111MODULE=on go build -ldflags="-s -w -X github.com/benjaminabbitt/versionator/internal/buildinfo.Version=$VERSION" -trimpath -o bin/versionator .
    echo "Build completed: bin/versionator"

# Build with verbose output for debugging (static binary)
build-verbose: fix-git-dubious-ownership-warning
    #!/bin/zsh
    set -e
    just fix-perms
    mkdir -p bin/
    VERSION=$(cat VERSION 2>/dev/null || echo "dev")
    echo "Building versionator $VERSION (verbose, static binary)..."
    CGO_ENABLED=0 GO111MODULE=on go build -v -ldflags="-s -w -X github.com/benjaminabbitt/versionator/internal/buildinfo.Version=$VERSION" -trimpath -o bin/versionator .

# Run the application with arguments
run *args:
    @just build
    ./bin/versionator {{args}}

# Install the binary to ~/.local/bin
install:
    @just build
    mkdir -p ~/.local/bin
    cp bin/versionator ~/.local/bin/
    @echo "Installed to ~/.local/bin/versionator"
    @echo "Ensure ~/.local/bin is in your PATH"

# Uninstall the binary from ~/.local/bin
uninstall:
    rm -f ~/.local/bin/versionator
    @echo "Removed ~/.local/bin/versionator"

# Clean build artifacts
clean:
    rm -rf bin/
    GO111MODULE=on go clean

# Run tests
test:
    @just fix-perms
    GO111MODULE=on go test ./...

# Run tests with coverage
test-coverage:
    @just fix-perms
    GO111MODULE=on go test -cover ./...

# Format code
fmt:
    GO111MODULE=on go fmt ./...

# Run linter (if golangci-lint is available)
lint:
    #!/bin/zsh
    if command -v golangci-lint >/dev/null 2>&1; then
        GO111MODULE=on golangci-lint run
    else
        echo "golangci-lint not found, running go vet instead..."
        GO111MODULE=on go vet ./...
    fi

# Initialize project (run once after cloning)
init:
    #!/bin/zsh
    set -e
    echo "Initializing versionator project..."
    echo "Step 1: Cleaning cache and fixing permissions..."
    just clean-cache
    echo "Step 2: Downloading dependencies..."
    just deps
    echo "Step 3: Creating bin directory..."
    mkdir -p bin/
    echo "Initialization complete!"

# Development setup
dev-setup:
    #!/bin/zsh
    set -e
    echo "Setting up development environment..."
    just init
    echo "Building application..."
    just build
    echo "Development environment ready!"

# Build for all platforms with static linking and UPX compression
build-all: fix-perms fix-git-dubious-ownership-warning
    #!/bin/zsh
    set -e
    VERSION=$(cat VERSION 2>/dev/null || echo "dev")
    LDFLAGS="-s -w -X github.com/benjaminabbitt/versionator/internal/buildinfo.Version=$VERSION"
    echo "Building versionator $VERSION for all platforms with static linking..."
    mkdir -p bin/

    # Linux amd64
    echo "Building for Linux amd64..."
    CGO_ENABLED=0 GOOS=linux GOARCH=amd64 GO111MODULE=on go build -ldflags="$LDFLAGS" -trimpath -o bin/versionator-linux-amd64 .

    # Linux arm64
    echo "Building for Linux arm64..."
    CGO_ENABLED=0 GOOS=linux GOARCH=arm64 GO111MODULE=on go build -ldflags="$LDFLAGS" -trimpath -o bin/versionator-linux-arm64 .

    # macOS amd64 (Intel) - no UPX (breaks code signing)
    echo "Building for macOS amd64..."
    CGO_ENABLED=0 GOOS=darwin GOARCH=amd64 GO111MODULE=on go build -ldflags="$LDFLAGS" -trimpath -o bin/versionator-darwin-amd64 .

    # macOS arm64 (Apple Silicon) - no UPX (breaks code signing)
    echo "Building for macOS arm64..."
    CGO_ENABLED=0 GOOS=darwin GOARCH=arm64 GO111MODULE=on go build -ldflags="$LDFLAGS" -trimpath -o bin/versionator-darwin-arm64 .

    # Windows amd64
    echo "Building for Windows amd64..."
    CGO_ENABLED=0 GOOS=windows GOARCH=amd64 GO111MODULE=on go build -ldflags="$LDFLAGS" -trimpath -o bin/versionator-windows-amd64.exe .

    # Windows arm64
    echo "Building for Windows arm64..."
    CGO_ENABLED=0 GOOS=windows GOARCH=arm64 GO111MODULE=on go build -ldflags="$LDFLAGS" -trimpath -o bin/versionator-windows-arm64.exe .

    # FreeBSD amd64
    echo "Building for FreeBSD amd64..."
    CGO_ENABLED=0 GOOS=freebsd GOARCH=amd64 GO111MODULE=on go build -ldflags="$LDFLAGS" -trimpath -o bin/versionator-freebsd-amd64 .

    # UPX compression (Linux, Windows, FreeBSD - not macOS due to code signing issues)
    if command -v upx >/dev/null 2>&1; then
        echo "Compressing binaries with UPX..."
        upx --best --lzma bin/versionator-linux-amd64 || true
        upx --best --lzma bin/versionator-linux-arm64 || true
        upx --best --lzma bin/versionator-windows-amd64.exe || true
        upx --best --lzma bin/versionator-windows-arm64.exe || true
        upx --best --lzma bin/versionator-freebsd-amd64 || true
        echo "UPX compression completed!"
    else
        echo "UPX not found, skipping compression (install with: apt install upx)"
    fi

    echo "All builds completed successfully!"
    echo "Build artifacts:"
    ls -lh bin/

# Show project status
status:
    @echo "=== Versionator Project Status ==="
    @echo "Go version:"
    @go version
    @echo ""
    @echo "Current version:"
    @just version 2>/dev/null || echo "No VERSION file found"
    @echo ""
    @echo "Git Commands:"
    @echo "  commit          - Create git tag for current version"
    @echo "  commit-with-message MSG - Create git tag with custom message"
    @echo ""
    @echo "Module status:"
    @GO111MODULE=on go list -m all
    @echo ""
    @echo "Build status:"
    @ls -la bin/ 2>/dev/null || echo "No build artifacts found"

# Force rebuild everything
rebuild:
    #!/bin/zsh
    set -e
    echo "Rebuilding everything..."
    just clean
    just clean-cache
    just init
    just build
    echo "Rebuild complete!"

fix-git-dubious-ownership-warning:
    git config --global --add safe.directory /workspace

# Run Claude Code with permissions bypassed
claude:
    claude --dangerously-skip-permissions

# Run acceptance tests locally (requires versionator in PATH or bin/)
acceptance-test: build
    #!/bin/zsh
    set -e
    echo "Running acceptance tests locally..."
    # Tests look for $VERSIONATOR_PROJECT_ROOT/versionator
    export VERSIONATOR_PROJECT_ROOT=$(pwd)/bin
    GO111MODULE=on go test -v ./tests/acceptance/...

# Build acceptance test container image
acceptance-test-build:
    #!/bin/zsh
    set -e
    echo "Building acceptance test container..."
    docker build -f tests/acceptance/Dockerfile -t versionator-acceptance:latest .

# Run acceptance tests in container (fast tests only)
acceptance-test-container: acceptance-test-build
    #!/bin/zsh
    set -e
    echo "Running acceptance tests in container..."
    docker run --rm \
      -v "$(pwd)/tests:/app/tests:ro" \
      -e VERSIONATOR_PROJECT_ROOT=/usr/local/bin \
      versionator-acceptance:latest \
      sh -c "cd /app && go test -v ./tests/acceptance/..."

# Run ALL acceptance tests in container (including slow)
acceptance-test-container-all: acceptance-test-build
    #!/bin/zsh
    set -e
    echo "Running ALL acceptance tests in container (including slow)..."
    docker run --rm \
      -v "$(pwd)/tests:/app/tests:ro" \
      -e VERSIONATOR_PROJECT_ROOT=/usr/local/bin \
      versionator-acceptance:latest \
      sh -c "cd /app && go test -v ./tests/acceptance/... -run '.*'"

# Run acceptance tests via docker-compose
acceptance-test-compose:
    #!/bin/zsh
    set -e
    echo "Running acceptance tests via docker-compose..."
    docker compose -f tests/acceptance/docker-compose.yml up --build --abort-on-container-exit
    docker compose -f tests/acceptance/docker-compose.yml down

# Run slow acceptance tests via docker-compose
acceptance-test-compose-slow:
    #!/bin/zsh
    set -e
    echo "Running slow acceptance tests via docker-compose..."
    docker compose -f tests/acceptance/docker-compose.yml run --build acceptance-tests-slow
    docker compose -f tests/acceptance/docker-compose.yml down

# ==================== Grammar & Documentation ====================

# Generate railroad diagram HTML from parser grammar
grammar-railroad:
    #!/bin/zsh
    set -e
    echo "Generating railroad diagram..."
    go run ./docs/grammar/railroad > docs/grammar/railroad.html
    echo "Generated docs/grammar/railroad.html"

# Output EBNF grammar to stdout
grammar-ebnf:
    #!/bin/zsh
    go run ./docs/grammar/railroad 2>/dev/null | grep -A 1000 "<!-- EBNF Grammar -->" | grep -B 1000 "^-->" | head -n -1 | tail -n +3

# Start documentation dev server
docs-dev:
    cd docs && npm start

# Build documentation site
docs-build:
    cd docs && npm run build

# Generate the command reference of the Rust build from its schema, into
# docs/docs/commands/rust and docs/docs/templates/rust, beside the Go pages.
docs-generate:
    #!/usr/bin/env bash
    set -euo pipefail
    cargo build -q --manifest-path "{{TOP}}/Cargo.toml" -p versionator -p docs-generate
    "{{TOP}}/target/debug/versionator" support schema | "{{TOP}}/target/debug/docs-generate" "{{TOP}}/docs/docs"

# Generate the Go build's command reference docs from its schema (docs/docs/commands/*.md)
docs-generate-go: build
    #!/bin/zsh
    set -e
    export PATH="$(pwd)/bin:$PATH"
    node docs/scripts/generate-command-docs.js

# Install documentation dependencies
docs-install:
    cd docs && npm install

# Serve built documentation locally
docs-serve:
    cd docs && npm run serve

# Clean documentation build
docs-clean:
    rm -rf docs/build docs/.docusaurus


# ==================== Rust workspace ====================
# The Rust rewrite's recipes are rust.justfile's (the suite's gate kit, in
# gates/); these run them from here, beside the Go recipes above, which
# they never touch. `just rust <recipe> [args]` runs any other of them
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

# The Go binary against the parity harness: @parity scenarios must pass, @bugfix must fail
rust-parity-go:
    just --justfile {{rust_justfile}} parity-go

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

# Install the git hooks (lefthook.yml: the Go gates and the Rust gates)
rust-hooks-install:
    just --justfile {{rust_justfile}} hooks-install
