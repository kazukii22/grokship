# Security Policy

## Local Secret Protection

`grokship` scans Git diffs and commit logs locally before sending any data to the xAI Grok API:

- Known credential formats (PEM private keys, xAI, Anthropic, OpenAI, Google, Stripe, GitHub, AWS `AKIA`/`ASIA`, Slack, JWT tokens, URL credentials, quoted credentials, and unquoted `.env` assignments) are automatically replaced with `[REDACTED_SECRET]`.
- Pass `--strict-secrets` to abort immediately if any potential secret is detected.
- All diffs and commit logs are isolated inside `<untrusted_diff>` / `<untrusted_git_log>` boundaries, and `review` uses structured JSON output for CI gating.
- `XAI_API_URL` enforces `https://` (allowing `http://localhost` and `[http://127.0.0.1](http://127.0.0.1)` only for local testing).
- Interactive commit editing uses secure OS-managed temporary files (`NamedTempFile`).
- CI runs `cargo audit` on dependencies, and GitHub Releases publish `.sha256` checksum files alongside every binary archive.

## Reporting a Vulnerability

If you discover a security vulnerability, please open a private security advisory on GitHub or contact the maintainer before public disclosure.
