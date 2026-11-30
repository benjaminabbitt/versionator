---
title: Installation
description: How to install versionator on your system
sidebar_position: 2
---

# Installation

Versionator is a single binary with no dependencies. Each release on
[GitHub](https://github.com/benjaminabbitt/versionator/releases) carries archives
for Linux (x86-64), macOS (arm64 and x86-64) and Windows (x86-64), each with its
debug file, an installer for each shell family, and `SHA256SUMS`.

## Linux and macOS

```bash
curl -fsSL https://github.com/benjaminabbitt/versionator/releases/latest/download/install.sh | sh
```

## Windows

```powershell
irm https://github.com/benjaminabbitt/versionator/releases/latest/download/install.ps1 | iex
```

## From source

The toolchain is the one `rust-toolchain.toml` names:

```bash
cargo install --git https://github.com/benjaminabbitt/versionator versionator
```

## Verify

```bash
versionator version
versionator support completion zsh > ~/.zfunc/_versionator   # bash, zsh, fish or powershell
```
