# Changelog

## [v0.3.0]

### Added
- `grokship doctor` with `--check-api` to verify Git, `.grokship.toml`, `XAI_API_KEY`, and live xAI `/v1/models` access.
- `grokship hook install` and `grokship hook uninstall` for managed `pre-push` and `prepare-commit-msg` Git hooks.
- Per-command model overrides (`commit_model`, `review_model`, `pr_model`, `release_model`) and optional `temperature` in `.grokship.toml`.
- Structured JSON schema enforcement for `grokship review --fail-on-issues` to prevent prompt-injection bypasses.
- Automatic latest Git tag detection in `grokship release` and 280-character validation for generated X posts.
- Local mock HTTP server tests for `429 Retry-After` backoff and `/v1/models` parsing, plus `cargo-audit` in CI and `.sha256` checksums in releases.

### Security
- Expanded local secret redaction to mask unquoted `.env` secrets, database/HTTP URL credentials, Anthropic, Google, Stripe, AWS temporary (`ASIA`), and JWT tokens.
- Added secret redaction and `--strict-secrets` protection to `grokship release`.
- Replaced predictable temporary commit editor files with `tempfile::NamedTempFile`.

### Fixed
- Resolved `.grokship.toml` and `CHANGELOG.md` paths from the Git repository root when running inside subdirectories.
- Fixed quoted editor paths containing spaces on Windows during `grokship commit` interactive editing.
- Added `[profile.release]` LTO and symbol stripping for smaller single-binary releases.

## [v0.2.0]

### Added
- Core CLI subcommands: `init`, `commit`, `review`, `pr`, and `release`.
- Local secret redaction, lockfile filtering, HTTPS enforcement, and automatic retries on `429`/`5xx`.
- Cross-platform GitHub Actions CI (`rustfmt`, `clippy`, unit/integration tests) and release packaging.
