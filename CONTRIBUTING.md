# Contributing to grokship

Contributions, bug reports, and feature ideas are welcome!

## Development Setup

1. Fork and clone the repository:

```bash
git clone https://github.com/kazukii22/grokship.git
cd grokship
```

2. Run formatting, linting, and tests before opening a Pull Request:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Pull Requests

- Keep changes focused and well-tested.
- Follow Conventional Commits (e.g. `feat(cli): ...`, `fix(git): ...`).
- Never commit real API keys or sensitive credentials.
