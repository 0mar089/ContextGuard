# Mission 4 audit

Audit date: 2026-12-24

## Repository state

The local source of truth is `main`, clean, and three commits ahead of `origin/main`. The current head is `8fb3f75`; no Mission 4 changes had been made at audit time. Formatting, strict Clippy, all tests, and a release build pass before this mission.

## Verified architecture

ContextGuard is a synchronous Rust CLI. `src/lib.rs` contains the normalized session domain, OpenTelemetry normalization, pricing, diagnostics, and demo data. `src/storage.rs` owns SQLite schema creation, v1→v3 migration, transactional ingestion, idempotency, history, and aggregations. `src/main.rs` owns command parsing, filesystem selection, rendering, imports, and the polling watcher.

The product is local-first: it has no HTTP client, model runtime, prompt store, cloud account, or automatic price download. The supported evidence paths are normalized ContextGuard JSON and scalar OpenTelemetry JSON/JSONL attributes. Gemini CLI is usable through its documented local telemetry export; private storage formats for other agents remain intentionally unclaimed.

## Strengths

- Stable CLI commands for demo, analysis, import, history, statistics, costs, watching, database status/export, and completions.
- Token-category known flags and incomplete-usage diagnostics.
- Integer micro-USD persisted alongside display USD and pricing source metadata.
- Transactional, idempotent SQLite ingestion with a migration test.
- Privacy regression test proving prompt-like attributes are not emitted.
- Release workflow prepared for Linux, macOS ARM64, and Windows artifacts.

## Release risks and gaps

1. The watcher still polls and reparses changed files; it has no byte offsets, rotation identity, or filesystem notification backend.
2. JSONL parsing is bounded but not streaming, so a near-limit file can still use substantial memory.
3. Calendar budgets are parsed as configuration but need explicit calendar-window evaluation and timezone semantics.
4. Database lifecycle lacked verify, backup, and migrate commands in the CLI.
5. Analytics lack date-range filters and richer exact/estimated summaries.
6. There is no benchmark harness for large synthetic telemetry or SQLite query performance.
7. Release workflow is prepared but has not run on GitHub, and artifacts are not signed.

## Prioritized Mission 4 plan

1. Add explicit timezone-aware daily, ISO-week, and monthly policy evaluation.
2. Add safe database status, migrate, verify, and backup operations with tests.
3. Harden input and database error handling and add recovery fixtures.
4. Add a deterministic benchmark harness without publishing unsupported performance claims.
5. Improve documentation and capability matrix; keep unsupported private-agent formats honest.

## Deliberate non-goals

No dashboard, TUI, local HTTP server, or private agent parser will be added merely to increase feature count. They would expand attack surface and maintenance cost without a verified user need in the current evidence model.
