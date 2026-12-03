# Changelog

[![commits since latest release](https://img.shields.io/github/commits-since/imazen/cargo-copter/latest?style=flat-square)](https://github.com/imazen/cargo-copter/releases)

All notable changes to cargo-copter are documented here. This project adheres to
[Keep a Changelog](https://keepachangelog.com/) and [Semantic Versioning](https://semver.org/).

## [Unreleased]

### QUEUED BREAKING CHANGES

None.

### Changed
- Dependencies: `dirs` 7; floors raised to the tested versions (`clap` 4.6.7, `toml` 1.1.6, `ureq` 3.4.2, ...) (5ef5b1f).

### Fixed
- The `copter-dependents-test` and `rgb-compat-test` workflows referenced a nonexistent action (`dtolnay/rust-action`) and failed at their first step; they now use `dtolnay/rust-toolchain` (09c1ad1).

- Automatic `latest` and `latest-preview` selection excludes yanked releases; explicit version requests remain available (19de9cf).
- Forced overrides retain workspace features and default-feature settings, including renamed and target-specific dependency entries (af98ceba).
- Restore local manifests and workspace lockfiles after successful and failed audits; stale `Cargo.toml.original.txt` files no longer overwrite local edits (af98ceba).
- Verify resolved versions against the tested workspace member with the build's patch configuration, before restoring files (af98ceba).
- Baseline/WIP CLI regression testing now requires a passing baseline and a real WIP compilation failure, using an edition-compatible fixture MSRV (c6d9356).

### Added

- `cargo copter ...` (the cargo-subcommand space form) now works: the leading
  `copter` argument cargo passes to external subcommands is stripped before
  parsing. The direct `cargo-copter ...` form is unchanged. READMEs reconciled:
  installed binaries accept both forms; a locally compiled binary invoked by
  path is always the direct form.

### Security

- `tar` 0.4.45 → 0.4.46. The lockfile was sitting on 0.4.45, which is inside the
  vulnerable range (`<= 0.4.45`) of the advisory patched in 0.4.46.

### Changed

- Every dependency requirement written out in full instead of truncated, at the
  version now locked and tested: `clap` 4.5 → 4.6.6, `semver` 1.0 → 1.0.28,
  `toml` 1 → 1.1.4, `toml_edit` 0.25 → 0.25.13, `log` 0.4 → 0.4.34,
  `env_logger` 0.11 → 0.11.11, `ureq` 3 → 3.4.0, `serde` 1.0 → 1.0.229,
  `serde_json` 1.0 → 1.0.151, `tempfile` 3.8 → 3.27.0, `lazy_static` 1.4 →
  1.5.0, `term` 1 → 1.2.1, `crates_io_api` 0.12 → 0.12.0, `unicode-width` 0.2 →
  0.2.2, `terminal_size` 0.4 → 0.4.4, `fs2` 0.4 → 0.4.3, `chrono` 0.4 → 0.4.45,
  `flate2` 1.0 → 1.1.10, `dirs` 6.0 → 6.0.0, `regex` 1.10 → 1.13.1, `glob` 0.3 →
  0.3.4. Full transitive lockfile refresh (161 packages); no zen-family crate in
  this graph. Test suite unchanged at 8 suites / 98 passed / 0 failed.

### Fixed

- `clippy::collapsible_if` in `resolve_workspace_version` — three nested
  `if let`s are now one let-chain (edition 2024). Newer clippy releases error on
  this under CI's `-D warnings`, and `src/compile.rs` had `cargo fmt` drift, so
  both would have turned the currently-green CI red on the next run.

### Fixed
- Skip inapplicable reverse-deps/versions instead of aborting the run: a reverse-dep with no resolvable published version (yanked, unpublished, or path-only), and a historical dependent version that predates the dependency on the base crate, are now logged and skipped (0eb6f29).
- Unify transitive workspace-sibling path-deps when testing a local WIP (`--path`), avoiding "multiple versions of crate X" (E0308) when a dependent also pulls in those siblings — `--config patch.crates-io.<sibling>.path=` is applied at the build root for the base crate and every local sibling (eb04f2b).

### Changed
- README overhaul: trimmed badge row for a CLI (CI / crates.io / license), reconciled CLI options and report paths against source, documented the workspace-sibling unification and skip-inapplicable behavior, and split the crates.io README into a generated `README.crates.md` (`readme = "README.crates.md"`; no badges, absolute links).
- Documented the local-WIP recipe and the "default discovery needs your crate published" precondition; reconciled output-path/default-N contradictions (#14, a393023).
- Trimmed non-user-facing files (dev docs, CI config) from the published package (5d718b1).
- README badges switched to `flat-square` style; fixed a rustdoc footnote link (6cfaae9, 8a343a1).
- Added this CHANGELOG.

### Dependencies
- Bump rand 0.9.2 → 0.9.4 (#11) and rustls-webpki 0.103.10 → 0.103.13 (#12).

## [0.3.0] - 2026-03-24

### Added
- `--top-versions <Q>`: breadth-first dependent selection plus popularity-ranked depth testing (98fca41).
- `--dependent-glob` and `--dependent-dir` for discovering local dependents (e4bfa37).
- Failure-categorization engine that classifies baseline failures by root cause (yanked deps, system libs, build.rs, nightly, version conflicts, platform-specific) (5e14600, 709f9dd).
- Debug invariant assertions ported from the refactor branch (4a66b5f).

### Fixed
- Distinguish check failures from test failures in summary reporting (2be8284).
- Avoid a double summary in simple mode; integrate categorization into output (3087a06).

## [0.2.7] - 2026-02-02

## [0.2.4] - 2025-12-27

## [0.2.3] - 2025-12-15

## [0.2.2] - 2025-12-15

## [0.2.1] - 2025-12-15

## [0.2.0] - 2025-12-15

### Added
- Docker support (`--docker`) for security isolation when building/testing untrusted dependents.

[Unreleased]: https://github.com/imazen/cargo-copter/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/imazen/cargo-copter/releases/tag/v0.3.0
[0.2.7]: https://github.com/imazen/cargo-copter/releases/tag/v0.2.7
[0.2.4]: https://github.com/imazen/cargo-copter/releases/tag/v0.2.4
[0.2.3]: https://github.com/imazen/cargo-copter/releases/tag/v0.2.3
[0.2.2]: https://github.com/imazen/cargo-copter/releases/tag/v0.2.2
[0.2.1]: https://github.com/imazen/cargo-copter/releases/tag/v0.2.1
[0.2.0]: https://github.com/imazen/cargo-copter/releases/tag/v0.2.0
