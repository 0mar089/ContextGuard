# v1.0.0 release audit

Audit started: 2026-12-24

## Baseline

The local `main` branch is clean and five commits ahead of `origin/main`; no remote changes were made. The repository builds with Rust 1.99.1 in the current environment. Baseline validation passed: formatting, strict Clippy, 6 unit tests, 11 CLI integration tests, and a release build.

## Verified capabilities

- Offline Rust CLI with normalized JSON and OpenTelemetry JSON/JSONL input.
- Token provenance, incomplete-usage diagnostics, local pricing, and integer micro-USD history.
- SQLite history, idempotent imports, schema migration, status, export, verify, and non-overwriting backup.
- Polling watcher with incremental `.jsonl`/`.log` offsets, pending final-line recovery, and malformed-record isolation.
- Session/provider/model/project and calendar-aware daily/weekly/monthly advisory budgets.
- Shell completions, safe agent discovery, deterministic demo mode, and release workflow configuration.

## Findings and remediations

1. SQLite now rejects schema versions newer than the supported v3 and performs legacy column/version migration in one transaction. v1 migration and future-version rejection are covered by integration tests.
2. Incremental `.jsonl`/`.log` watching now tracks a processed-prefix fingerprint, validates buffered partial data, resets safely on truncation/replacement, and includes a bounded event identity in provenance/session keys. Same-size replacement and truncation are covered by integration tests.
3. `db backup` remains non-overwriting and the backup is independently opened and passed through `db verify` in the test suite.
4. `CHANGELOG.md` and this audit are now part of the release candidate; package metadata is `1.0.0`.
5. Standalone OTLP input remains bounded to 64 MiB and whole-file. This is documented as a deliberate limitation; incremental watcher mode is the path for continuously growing logs.
6. Pricing arithmetic rejects non-finite, negative, and overflowing values instead of silently saturating. The resulting diagnostic is explicit and machine-readable.

## Validation evidence

- `cargo fmt --check`: passed.
- `cargo clippy --all-targets --all-features -- -D warnings`: passed.
- `cargo check --all-features`: passed.
- `cargo test --all-features`: passed — 7 unit tests and 14 CLI integration tests.
- `cargo build --release --locked`: passed.
- Clean `cargo install --path . --locked --root <temporary directory>`: passed; installed binary reported `contextguard 1.0.0`.
- Installed binary `--help` and offline `demo --format json`: passed.
- `git diff --check`: passed.
- No push, tag, publish, amend, or force-push was performed.

## Privacy, security, and dependency posture

The runtime has no HTTP client, telemetry exporter, LLM integration, API-key lookup, shell execution, or recursive agent-directory scan. Input is read from explicit files/configuration and stored locally in SQLite. The repository has no vendored secrets in the audited tree. `cargo audit` now exits successfully against the current lockfile after upgrading rusqlite/libsqlite3-sys to the patched SQLite line. It reports only two unmaintained dependency warnings for chrono and chrono-tz; both advisories state that no fixed upgrade is available, and the dependencies are used only for timezone-aware policy calendar calculations.

The CI workflow now targets Linux x86_64, macOS ARM64, and Windows x86_64 and runs formatting, strict Clippy, all-features tests, locked release builds, and locked packaging on each. A separate RustSec audit job runs on every push and pull request. The release workflow builds the same targets, verifies the package version against the tag, emits SHA-256 sidecars, and generates release notes. GitHub Actions and those non-Linux binaries were not executed locally, so the workflow remains unverified evidence.

## Verdict

**CONDITIONAL GO for v1.0.0 release candidate.**

The local product, migrations, watcher lifecycle, backup path, cost precision, privacy posture, documentation, dependency audit, release packaging, and clean installation are evidenced by passing checks above. Final publication remains conditional on a successful GitHub Actions run for all three release targets. No local blocker remains for creating that release candidate, but the remote cross-platform checks were not available to this audit.

## Mission 6 final-gate addendum

The final local gate was rerun on 2026-12-25:

- `cargo audit`: exit 0; zero vulnerabilities, with only the documented unmaintained chrono/chrono-tz warnings.
- `cargo fmt --all -- --check`: passed.
- `cargo clippy --all-targets --all-features -- -D warnings`: passed.
- `cargo test --all-features`: passed — 7 unit tests and 14 CLI integration tests.
- `cargo build --release --locked`: passed.
- `cargo package --locked --no-verify`: passed for `contextguard v1.0.0`.
- Release binary acceptance scenario: passed for init, demo, database status/verify, backup and backup verification, agents discovery, and shell completions.
- Linux archive plus SHA-256 sidecar: independently verified with `sha256sum -c`; packaged binary help invocation passed.
- Final Git status: clean, `main` ahead of `origin/main` by 10 commits.

The required GitHub Actions matrix is configured but has not run. The local Rust installation contains only `x86_64-unknown-linux-gnu`; therefore macOS ARM64 and Windows x86_64 hosted execution cannot be represented as local passes. This keeps the final verdict at **CONDITIONAL GO**, not GO.

As an additional local check, the two Rust targets were installed and cross-target compilation was attempted. The macOS ARM64 attempt stopped because the Linux host lacks Apple `cc`/SDK support; the Windows MSVC attempt stopped because the Linux host lacks MSVC `lib.exe`. These failures are toolchain limitations, not evidence that the source passes those platforms, so the hosted matrix remains the authoritative pending gate.
