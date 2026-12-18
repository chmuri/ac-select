# ac-select (Awesome Copilot Auto-Selector)

![ac-select banner](assets/banner.jpg)

[![CI](https://github.com/chmuri/ac-select/actions/workflows/ci.yml/badge.svg)](https://github.com/chmuri/ac-select/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/chmuri/ac-select)](https://github.com/chmuri/ac-select/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

A fast, lightweight single-binary Rust CLI that scans your project repository, fetches and caches the [`github/awesome-copilot`](https://github.com/github/awesome-copilot) resource index ([`llms.txt`](https://awesome-copilot.github.com/llms.txt)), and recommends matching **instructions**, **skills**, **agents**, and **plugins**.

## Features

- **Automatic stack detection** (`scanner`): detects Rust, .NET/C#, Go, JavaScript/Node.js, TypeScript, Python, Docker, Terraform, Ansible, Nginx, GitHub Actions, GitLab CI, and Kubernetes/Helm while ignoring `.git`, `target`, `node_modules`, `dist`, `bin`, `obj`, and `.venv`.
- **Cached index** (`index`): downloads [`llms.txt`](https://awesome-copilot.github.com/llms.txt) to your OS cache directory (`~/.cache/ac-select/` on Linux) with a 24-hour TTL, supporting `--refresh` and `--offline`.
- **Word-boundary scoring** (`matcher`): ranks resources by title/URL (`+10`) and description (`+4`) matches without false positives on short names like `go`.
- **Safe by default** (`installer`): runs in read-only dry-run mode unless `--apply` is explicitly passed, and asks for confirmation before installing plugins or writing `.github/instructions/` files.

## Installation

### Pre-built Binaries

Download the latest release archive for Linux, macOS, or Windows from [GitHub Releases](https://github.com/chmuri/ac-select/releases), extract it, and place `ac-select` in your `PATH`.

### Build from Source

```bash
cargo build --release
```

The binary will be available at `target/release/ac-select`.

## Usage

Scan the current directory (dry-run):

```bash
ac-select scan
```

Scan a specific path, filter by kind, and limit results:

```bash
ac-select scan /path/to/repo --kind instruction --limit 5
```

Output structured JSON (for scripts, `direnv`, or AI agents):

```bash
ac-select scan --json
```

Use offline cache or force a refresh:

```bash
ac-select scan --offline
ac-select scan --refresh
```

Interactively select recommendations and apply with confirmation:

```bash
ac-select scan --interactive --apply
```

Overwrite existing `.github/instructions/` files when applying:

```bash
ac-select scan --interactive --apply --force
```

Manage the local cache:

```bash
ac-select update
ac-select cache-path
```

## Awesome Copilot Links

- [github/awesome-copilot](https://github.com/github/awesome-copilot) — Official community-driven Awesome GitHub Copilot repository
- [Awesome Copilot Portal](https://awesome-copilot.github.com/) — Browse agents, instructions, skills, and learning hub guides
- [Awesome Copilot `llms.txt` Index](https://awesome-copilot.github.com/llms.txt) — Machine-readable index consumed by `ac-select`

## Security & Third-Party Resources

Resources indexed by [`https://awesome-copilot.github.com/llms.txt`](https://awesome-copilot.github.com/llms.txt) come from community contributors in [`github/awesome-copilot`](https://github.com/github/awesome-copilot). Because these files and plugins are authored by third parties:

- `ac-select` **never** installs plugins or writes files in default mode (dry-run only).
- Applying changes with `--apply` always prompts for explicit confirmation before executing `copilot plugin install <name>@awesome-copilot` or downloading files into `.github/instructions/`.
- Existing instruction files are **never** overwritten unless `--force` is explicitly provided.
- Always review third-party instructions, skills, agents, and plugins before applying them to your repository.

## Contributors

- [@chmuri](https://github.com/chmuri)
- Antigravity

## License

Licensed under the [MIT License](LICENSE).
