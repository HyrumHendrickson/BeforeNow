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
4. Keep the code simple and shared: extend the existing systems rather than adding a second version of one, leave no
   dead code, and add a test only when it guards something that would silently break (saves, room links, the layout
   audit). Update `CHANGELOG.md` for user-visible changes.
5. For visual changes, include a screenshot in the pull request.

See [AGENTS.md](AGENTS.md) for the vision, principles and code map, and [STYLE.md](STYLE.md) for the art rules. By contributing you agree that your work is licensed under the
[MIT License](LICENSE). Participation is governed by the [Code of Conduct](CODE_OF_CONDUCT.md).

## Releasing

1. Move the `[Unreleased]` entries in `CHANGELOG.md` under a new `## [x.y.z]` heading and set `version` in `Cargo.toml` to
   the same number (run `cargo build` so `Cargo.lock` follows).
2. Make sure fmt, clippy and the tests pass and CI is green on the commit.
3. Tag and push: `git tag vx.y.z && git push origin vx.y.z`. The Release workflow checks the tag against `Cargo.toml`,
   builds Windows, macOS (Apple silicon) and Linux packages, and attaches them to a GitHub release whose notes are the
   changelog section for that version.
4. The builds are not code-signed, so Windows SmartScreen and macOS Gatekeeper may warn on first launch.
