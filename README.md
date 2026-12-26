# grokship

![CI Build & Test](https://github.com/kazukii22/grokship/actions/workflows/ci.yml/badge.svg)
![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)
![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-orange.svg)

**`grokship`** is a fast, security-conscious, single-binary Rust CLI powered by the **Grok API (xAI)**. It reads your actual Git diffs and commit history to automate the repetitive parts of shipping software:

- **`grokship commit`** - Generates Conventional Commit messages from staged diffs with interactive `[y]es / [e]dit / [r]egenerate / [n]o` control.
- **`grokship review`** - Runs a local pre-push security and bug review with CI-ready `--fail-on-issues` exit codes and `--json` output.
- **`grokship pr`** - Drafts a structured Pull Request title, summary, key changes, and testing checklist from your branch diff.
- **`grokship release`** - Generates a clean `CHANGELOG.md` update, GitHub Release notes, and an **X build-in-public post** in one command.
- **`grokship init`** - Scaffolds a `.grokship.toml` configuration file for custom defaults and excluded lockfiles.

## Security & Reliability by Default

- **Local Secret Redaction:** Masks PEM private keys, xAI/OpenAI/GitHub/AWS/Slack keys, and hardcoded credentials before any diff leaves your machine (`--strict-secrets` to abort).
- **Prompt Injection Boundaries:** Isolates diffs in `<untrusted_diff>` tags and validates Conventional Commit structure before allowing `--yes` auto-commits.
- **Noise Filtering:** Automatically excludes lockfiles (`Cargo.lock`, `package-lock.json`, `pnpm-lock.yaml`, `yarn.lock`) and minified assets so real code stays in context.
- **Resilient Networking:** Enforces HTTPS on `XAI_API_URL` and automatically retries transient `429` and `5xx` responses with backoff.

## Installation

### Pre-built binaries
Download the latest archive for **Windows, Linux, or macOS** from the [Releases](https://github.com/kazukii22/grokship/releases) page.

### Build from source
```bash
git clone https://github.com/kazukii22/grokship.git
cd grokship
cargo install --path .
```

### Set your xAI API key

Linux / macOS:
```bash
export XAI_API_KEY="your_xai_api_key"
```

Windows (PowerShell):
```powershell
$env:XAI_API_KEY="your_xai_api_key"
```

## Usage

### 1. Initialize project config (optional)
```bash
grokship init
```

### 2. AI-generated Conventional Commits
```bash
git add .
grokship commit
grokship commit --dry-run
grokship commit --strict-secrets --stats
```

### 3. Pre-push local code review (or CI gate)
```bash
grokship review
grokship review --staged --fail-on-issues
grokship review --json
```

### 4. Draft a Pull Request description
```bash
grokship pr
grokship pr --base main --json
```

### 5. Ship Changelog + Release Notes + X Post
```bash
grokship release --since v0.1.0
grokship release --since v0.1.0 --version-label v0.2.0 --write-changelog
grokship release --since v0.1.0 --only x
grokship release --since v0.1.0 --json
```

## Testing & Verification

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## License

MIT License. See [LICENSE](LICENSE) for details.
