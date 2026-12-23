# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

_Nothing yet._

## [1.1.0] - 2026-12-23

### Added

- `--container-credentials [readonly|admin]`: run the script with the database credentials Liferay Cloud already gives the service's container (`LCP_SECRET_DATABASE_READONLY_USER` by default, or `LCP_SECRET_DATABASE_USER` with `admin`) instead of `--user` and `--password`. No password is prompted for, passed on the command line or echoed; the variables are expanded inside the container.

### Changed

- Document that Homebrew and Scoop pick up new releases automatically.
- Build the macOS x86_64 release binary natively on an Intel runner, and cancel superseded CI runs.
- Update Rust dependencies:
  - `execute` 0.2.15 → 0.3.0
  - `anyhow` 1.0.101 → 1.0.104
  - `serde` 1.0.228 → 1.0.229
  - `serde_json` 1.0.149 → 1.0.154
  - `clap` 4.5.59 → 4.5.60
- Update GitHub Actions:
  - `dtolnay/rust-toolchain` (pinned commit updated)

## [1.0.3] - 2026-11-11

### Changed

- Label Dependabot pull requests `no-issue-needed`, alongside the default `dependencies` and ecosystem labels, so bot PRs are marked as intentionally having no linked issue.
- Update Rust dependencies:
  - `tempfile` 3.25.0 → 3.27.0
  - `dialoguer` 0.11.0 → 0.12.0
  - `scraper` 0.18.1 → 0.29.0
  - `chrono` 0.4.43 → 0.4.45
  - `indicatif` 0.17.11 → 0.18.6
- Update GitHub Actions:
  - `dtolnay/rust-toolchain` (pinned commit updated)
  - `actions/upload-artifact` 7.0.1 → 7.0.2
  - `actions/download-artifact` 8.0.1 → 8.0.2

## [1.0.2] - 2026-11-11

### Added

- Add `--version` (`-V`) to the CLI.
- Add `CHANGELOG.md`, with sections backfilled for earlier releases.
- Add `scripts/release.py` (changelog note extraction and annotated tagging) and `scripts/doctor.py` (placeholder check, run by the pre-commit hook).
- Add `.github/dependabot.yml` for weekly `cargo` and GitHub Actions updates.
- Add `formula.rb.example` and `scoop.json.example` distribution templates.
- Add `repository` and `license` to `Cargo.toml`.

### Changed

- Align `Cargo.toml` with the released versions: the version was still `1.0.0` after the `v1.0.1` tag.
- Replace `.github/workflows/release.yml` with the template version: names are derived from `Cargo.toml`, tags must be annotated and match the `Cargo.toml` version, release notes come from `CHANGELOG.md`, and Intel macOS binaries are built.
- Pin GitHub Actions in `.github/workflows/rust.yml` to commit SHAs.
- Update `.gemini/prompts/update-distribution-channels.md` from the template.
- Remove the `cargo setup-hooks` alias, which could never work because Cargo aliases only run Cargo subcommands. Use `git config core.hooksPath .githooks`.
- Restructure `README.md` and add a Releasing section.

### Fixed

- Bump `openssl` to 0.10.82, `rand` to 0.8.8 and `rpassword` to 7.5.5 to resolve open security advisories.
- Correct README details: the default database user is the project-environment ID, the interactive environment prompt example no longer uses a hyphenated project ID, `-v/--verbose` is now documented, all example scripts are listed, and the `expect` requirement is stated.

### Removed

- Remove the unreferenced screenshot `temp/commerce_seed.png`.

## [1.0.1] - 2026-03-16

### Added

- Read the database password from the `LCP_DB_PASSWORD` environment variable when `--password` is not given.

## [1.0.0] - 2026-03-16

### Added

- Initial release: the `fetch` command uploads a local SQL script to a running Liferay Cloud service instance through `lcp shell` (automated with `expect`), runs it with `psql` or `mysql`, and downloads the output with `lcp files download`.
- Project ID detection with optional environment suffix and interactive environment prompt.
- Project validation against the Liferay Cloud API using the local `lcp` token.
- Secure password prompt, confirmation before running scripts with data-modifying keywords (bypassed with `--force`), and cleanup of remote files.
- Example SQL scripts in `examples/`.
- Release workflow building Linux, macOS (Apple Silicon) and Windows binaries.

<!-- markdownlint-disable MD049 -->

---

_Last Updated: 2026-11-11_ | _Last Reviewed: 2026-11-11_
