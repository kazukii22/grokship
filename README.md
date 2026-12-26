# grokship

![grokship Architecture](assets/grokship-architecture.jpg)

![CI Build & Test](https://github.com/kazukii22/grokship/actions/workflows/ci.yml/badge.svg)
![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)
![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-orange.svg)

**`grokship`** is a fast, security-first, single-binary Rust CLI powered by the **Grok API (xAI)**. It reads your actual Git diffs and commit history to automate the repetitive parts of shipping software:

- **`grokship commit`** - Generates Conventional Commit messages from staged diffs with interactive `[y]es / [e]dit / [r]egenerate / [n]o` control.
- **`grokship review`** - Runs a local pre-push security and bug review using structured JSON output with CI-ready `--fail-on-issues` exit codes.
- **`grokship pr`** - Drafts a structured Pull Request title, summary, key changes, and testing checklist from your branch diff.
- **`grokship release`** - Auto-detects your latest tag and generates a clean `CHANGELOG.md` update, GitHub Release notes, and an **X build-in-public post** in one command.
- **`grokship hook`** - Installs or uninstalls managed `pre-push` and `prepare-commit-msg` Git hooks.
- **`grokship doctor`** - Verifies Git, `.grokship.toml`, `XAI_API_KEY`, and live xAI `/v1/models` connectivity.

## Example Output

![grokship in Action](assets/grokship-action.jpg)

```text
$ grokship review --fail-on-issues --stats
[security] Redacted 1 potential secret(s) (unquoted env secret) before sending to Grok API.
[grokship] Reviewing diff with grok-4...
[stats] tokens: prompt=842, completion=96, total=938

Summary: Found 1 blocking security issue in authentication middleware.

- [CRITICAL] src/auth.rs: JWT signature verification is skipped when debug mode is enabled.
```

```text
$ grokship release --version-label v0.3.0 --write-changelog --only x
[grokship] Auto-detected latest tag: v0.2.0
[grokship] Generating release bundle with grok-4...
Shipped grokship v0.3.0 in Rust: local .env redaction, JSON reviews, Git hooks & xAI doctor checks.
[ok] Updated CHANGELOG.md with section [v0.3.0].
```

## Security & Reliability by Default

- **Expanded Local Secret Redaction:** Masks PEM keys, xAI, Anthropic, OpenAI, Google, Stripe, GitHub, AWS (`AKIA`/`ASIA`), Slack, JWT tokens, URL credentials, quoted secrets, and unquoted `.env` secrets before any payload leaves your machine (`--strict-secrets` to abort).
- **Prompt Injection Defenses:** Isolates diffs and commit logs in `<untrusted_diff>` / `<untrusted_git_log>` boundaries, enforces structured JSON output in `review`, and validates Conventional Commit structure before `--yes` auto-commits.
- **Noise Filtering:** Automatically excludes lockfiles (`Cargo.lock`, `package-lock.json`, `pnpm-lock.yaml`, `yarn.lock`) and minified assets so real code stays in context.
- **Resilient Networking & Supply Chain:** Enforces HTTPS on `XAI_API_URL`, retries transient `429`/`5xx` errors with `Retry-After` backoff, runs `cargo audit` in CI, and ships `.sha256` checksums with every release archive.

## Installation

### Pre-built binaries
Download the latest archive and `.sha256` checksum for **Windows, Linux, or macOS** from the [Releases](https://github.com/kazukii22/grokship/releases) page.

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

### 1. Check setup & xAI API access
```bash
grokship doctor --check-api
```

### 2. Initialize project config (optional)
```bash
grokship init
```

### 3. AI-generated Conventional Commits
```bash
git add .
grokship commit
grokship commit --dry-run --raw
grokship commit --strict-secrets --stats
```

### 4. Pre-push local code review (or CI gate)
```bash
grokship review
grokship review --staged --fail-on-issues
grokship review --json
```

### 5. Install managed Git hooks
```bash
grokship hook install pre-push
grokship hook install prepare-commit-msg
grokship hook uninstall pre-push
```

### 6. Draft a Pull Request description
```bash
grokship pr
grokship pr --base main --json
```

### 7. Ship Changelog + Release Notes + X Post
```bash
grokship release
grokship release --version-label v0.3.0 --write-changelog
grokship release --only x
grokship release --json
```

## Testing & Verification

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## License

MIT License. See [LICENSE](LICENSE) for details.
