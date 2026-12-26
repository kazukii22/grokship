# grokship

![CI Build & Test](https://github.com/kazukii22/grokship/actions/workflows/ci.yml/badge.svg)
![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)
![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-orange.svg)

**`grokship`** is a fast, single-binary Rust CLI powered by the **Grok API (xAI)** that reads your actual Git diffs and commit history to automate the repetitive parts of shipping software:

* **`grokship commit`** - Generates clean Conventional Commit messages straight from `git diff --staged`.
* **`grokship review`** - Runs a fast local pre-push review to catch logic bugs, edge cases, and accidentally leaked secrets.
* **`grokship release`** - Turns recent commits into a `CHANGELOG.md` update, GitHub Release notes, and a punchy **X build-in-public post** in one command.

---

## Why Rust?

No Python virtualenvs, no Node.js runtime bloat. `grokship` compiles into a single native binary for **Windows, Linux, and macOS** with instant startup and minimal memory overhead.

---

## Installation

### Build from source (requires Rust 1.75+)
```bash
git clone [https://github.com/kazukii22/grokship.git](https://github.com/kazukii22/grokship.git)
cd grokship
cargo install --path .
```

### Set your xAI API key
**Linux / macOS:**
```bash
export XAI_API_KEY="your_xai_api_key"
```

**Windows (PowerShell):**
```powershell
$env:XAI_API_KEY="your_xai_api_key"
```

*(Optional)* Override the default model (`grok-4`):
```bash
export GROKSHIP_MODEL="grok-4"
```

---

## Usage

### 1. AI-generated Conventional Commits
Stage your changes and let `grokship` write the commit message:
```bash
git add .
grokship commit
```
Preview without committing:
```bash
grokship commit --dry-run
```

### 2. Pre-push local code review
Catch bugs or hardcoded keys before pushing:
```bash
grokship review
# Or review only staged changes:
grokship review --staged
```

### 3. Ship release notes + X post in one shot
Analyze commits since your last tag and generate Changelog + Release Notes + an X post:
```bash
grokship release --since v0.1.0
```
Automatically prepend to `CHANGELOG.md`:
```bash
grokship release --since v0.1.0 --write-changelog
```

---

## Testing

```bash
cargo test
```

---

## Roadmap

- [x] `commit`, `review`, and `release` subcommands via xAI REST API
- [x] Cross-platform CI testing on Linux & Windows
- [ ] Pre-built GitHub Release binaries (Windows `.exe`, Linux, macOS)
- [ ] Direct GitHub PR description generation (`grokship pr`)
- [ ] Interactive TUI diff picker & custom prompt templates (`.grokship.toml`)

---

## License

MIT License. See [LICENSE](LICENSE) for details.
