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

The runtime has no HTTP client, telemetry exporter, LLM integration, API-key lookup, shell execution, or recursive agent-directory scan. Input is read from explicit files/configuration and stored locally in SQLite. The repository has no vendored secrets in the audited tree. `cargo-audit` was not installed in this environment, so advisory-database scanning remains a CI/operator follow-up rather than a claimed result.

The release workflow builds Linux x86_64, macOS ARM64, and Windows x86_64 artifacts and now emits SHA-256 sidecars. GitHub Actions and those non-Linux binaries were not executed locally, so the workflow remains unverified evidence.

## Verdict

**CONDITIONAL GO for v1.0.0 release candidate.**

The local product, migrations, watcher lifecycle, backup path, cost precision, privacy posture, documentation, release packaging, and clean installation are evidenced by passing checks above. Final publication should remain conditional on a successful GitHub Actions run for all three release targets and a dependency-advisory scan (`cargo audit` or equivalent) in CI. No local blocker remains for creating that release candidate, but those external checks were not available to this audit.
