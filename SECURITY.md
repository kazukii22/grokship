# Security Policy

## Local Secret Protection

`grokship` scans Git diffs locally before sending any data to the xAI Grok API:

* Known credential formats (PEM private keys, xAI, OpenAI, GitHub, AWS, Slack tokens, and hardcoded secret assignments) are automatically replaced with `[REDACTED_SECRET]`.
* Pass `--strict-secrets` to abort immediately if any potential secret is detected.
* All diffs and commit logs are wrapped in `<untrusted_diff>` boundaries to defend against prompt injection.
* `XAI_API_URL` enforces `https://` (allowing `http://localhost` and `http://127.0.0.1` only for local testing).

## Reporting a Vulnerability

If you discover a security vulnerability, please open a private security advisory on GitHub or contact the maintainer before public disclosure.
