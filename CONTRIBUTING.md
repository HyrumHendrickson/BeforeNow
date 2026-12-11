# Contributing

Thanks for your interest in Before Now.

1. Open an issue to discuss larger changes before starting.
2. Fork, create a branch, and keep changes focused.
3. Before opening a pull request run:
   ```sh
   cargo fmt --all
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```
4. Add or update tests and the `CHANGELOG.md` entry for user-visible changes.
5. For visual changes, include a screenshot in the pull request.

See [AGENTS.md](AGENTS.md) for architecture notes. By contributing you agree that your work is licensed under the
[MIT License](LICENSE). Participation is governed by the [Code of Conduct](CODE_OF_CONDUCT.md).
