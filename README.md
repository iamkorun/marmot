# 🐹 marmot

> Audit your repo for files that should be in `.gitignore`.

[![Stars](https://img.shields.io/github/stars/iamkorun/marmot?style=flat&color=amber)](https://github.com/iamkorun/marmot)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Crates.io](https://img.shields.io/crates/v/marmot.svg)](https://crates.io/crates/marmot)
[![CI](https://github.com/iamkorun/marmot/actions/workflows/ci.yml/badge.svg)](https://github.com/iamkorun/marmot/actions)

---

## The Problem

You committed `.env` once. You won't do it again.

Except you will. Or your teammate will. Or some `id_rsa` will sneak in next to a 40MB `node_modules` you forgot to ignore. Git doesn't care. GitHub *really* doesn't care — until it does.

## The Solution

**marmot** is a tiny Rust CLI that guards your repo's burrow. It scans your tracked and untracked files for things that should never have been committed — secrets, build artifacts, OS junk, oversized blobs — and tells you exactly what to do about it. It honors your existing `.gitignore`, groups suggestions by category, and can append fixes for you in one shot.

## Demo

![demo](docs/demo.gif)

## Quick Start

```sh
cargo install marmot
marmot
```

## Installation

**Cargo (recommended)**
```sh
cargo install marmot
```

**From source**
```sh
git clone https://github.com/iamkorun/marmot
cd marmot
cargo install --path .
```

**Binary release**
```sh
# Coming soon — grab from GitHub Releases
curl -L https://github.com/iamkorun/marmot/releases/latest/download/marmot-x86_64-linux.tar.gz | tar xz
```

## Usage

Scan the current directory:

```sh
$ marmot
🐹 marmot — guarding your burrow

⚠️  TRACKED SECRETS (committed!)
   .env                 ← rotate immediately
   config/id_rsa        ← rotate immediately

🔐 Secrets (untracked, not in .gitignore)
   secrets/api.key
   prod.pem

📦 Build artifacts
   target/
   node_modules/
   dist/

🖥  OS junk
   .DS_Store

📝 Logs
   debug.log

📏 Large files (>5MB)
   assets/sample.bin   12.4 MB

→ Run `marmot --fix` to append these to .gitignore
exit 1
```

Auto-fix (idempotent — safe to run repeatedly):

```sh
$ marmot --fix
✔ Appended 7 entries to .gitignore
✔ Skipped 0 duplicates
```

JSON output for CI:

```sh
$ marmot --json
{
  "tracked_secrets": [".env"],
  "secrets": ["secrets/api.key"],
  "build": ["target/", "node_modules/"],
  "os": [".DS_Store"],
  "logs": ["debug.log"],
  "large_files": [{"path": "assets/sample.bin", "size": 13002342}]
}
```

## Features

- ✅ Detects secrets: `.env`, `*.key`, `*.pem`, `id_rsa`, credentials
- ✅ LOUD red warning for **tracked** secrets (real leaks, not hypotheticals)
- ✅ Catches build artifacts: `node_modules/`, `target/`, `dist/`, `build/`, `__pycache__/`
- ✅ Catches OS junk: `.DS_Store`, `Thumbs.db`, `*.swp`
- ✅ Flags large files (>5MB by default, configurable)
- ✅ Honors existing `.gitignore` — no noisy duplicates
- ✅ Skips descending into matched build dirs (fast on huge repos)
- ✅ `--fix` appends to `.gitignore` idempotently
- ✅ `--json` for CI pipelines
- ✅ Single static binary, zero dependencies

## CLI Flags

| Flag | Description |
|------|-------------|
| `--path <DIR>` | Path to scan (default: `.`) |
| `--max-size <BYTES>` | Threshold for large file detection (default: 5MB) |
| `--no-color` | Disable colored output |
| `--json` | Emit JSON instead of human report |
| `--fix` | Append findings to `.gitignore` |
| `-q`, `--quiet` | Only print errors |
| `-v`, `--verbose` | Show every checked path |
| `--version` | Print version |
| `--help` | Show help |

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Clean — nothing risky found |
| `1` | Suggestions found (untracked risks) |
| `2` | **Tracked secret detected** — fail your CI here |

Use it in CI:

```yaml
- name: Audit repo
  run: cargo install marmot && marmot --json
```

## Contributing

PRs welcome. Open an issue first for big changes. Run `cargo test` before submitting.

## License

MIT © Korun

---

## Star History

<a href="https://star-history.com/#iamkorun/marmot&Date">
  <img src="https://api.star-history.com/svg?repos=iamkorun/marmot&type=Date" alt="Star History Chart" width="600">
</a>

---

<p align="center">
  <a href="https://buymeacoffee.com/iamkorun"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy Me a Coffee" width="200"></a>
</p>
