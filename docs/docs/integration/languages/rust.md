---
title: Rust
description: Embed version in Rust binaries
sidebar_position: 2
---

# Rust

**Location:** [`examples/rust/`](https://github.com/benjaminabbitt/versionator/tree/master/examples/rust)

Rust reads environment variables at compile time with `option_env!()`:

```rust title="examples/rust/main.rs"
fn main() {
    // VERSION will be set by the compiler during build via environment variable
    let version = option_env!("VERSION").unwrap_or("0.0.0");

    println!("Sample Rust Application");
    println!("Version: {}", version);
}
```

```makefile title="examples/rust/Makefile (excerpt)"
build:
    VERSION=$$(versionator version); \
    VERSION="$$VERSION" rustc -o sample-app main.rs
```

## Version stamp from a build script

`versionator output emit rust-stamp --prefix` renders one `pub const STAMP: &str`, in three forms:

| Tree | Stamp |
|---|---|
| HEAD is exactly the release tag (`v<VERSION>`), no tracked change | `v1.2.3` |
| any other commit, no tracked change | `v1.2.3-<shorthash>` |
| a tracked file changed | `v1.2.3-<shorthash>-<YYYYMMDDTHHMMSS>` (UTC build time) |

Untracked files count as changes unless `dirty.ignoreUntracked: true` is set in `.versionator.yaml`. The stamp uses `{{AtTag}}`, which stays true on a dirty tree at the tag, so the template decides.

```rust title="build.rs"
let out = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("stamp.rs");
let status = std::process::Command::new("versionator")
    .args(["output", "emit", "rust-stamp", "--prefix", "--output"])
    .arg(&out)
    .status()
    .expect("versionator on PATH");
assert!(status.success());
// in the crate: include!(concat!(env!("OUT_DIR"), "/stamp.rs"));
```

## Run it

```bash
$ cd examples/rust && just run
Getting version from versionator...
Building sample application with version: 0.0.16
Build completed: sample-app
./sample-app
Sample Rust Application
Version: 0.0.16
```

## Source Code

- [`main.rs`](https://github.com/benjaminabbitt/versionator/blob/master/examples/rust/main.rs)
- [`justfile`](https://github.com/benjaminabbitt/versionator/blob/master/examples/rust/justfile)
- [`Makefile`](https://github.com/benjaminabbitt/versionator/blob/master/examples/rust/Makefile)
- [`Containerfile`](https://github.com/benjaminabbitt/versionator/blob/master/examples/rust/Containerfile)
