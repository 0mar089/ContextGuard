# Changelog

## [1.0.0] - Unreleased

Release candidate for the local, privacy-first ContextGuard CLI.

- Added normalized session analysis and OpenTelemetry JSON/JSONL ingestion.
- Added SQLite history with integer micro-USD provenance, migrations, verification,
  non-overwriting backups, and export.
- Added incremental JSONL/log watching with partial-line recovery and replacement
  detection.
- Added calendar-aware advisory budgets, shell completions, safe agent discovery,
  and deterministic offline demo mode.
- Documented the threat model, data model, benchmark limits, and independent
  release audit.

The release remains local-only. It does not send telemetry, call an LLM, or
require an API key.
