# Mission 3 audit

Audit date: 2026-12-24

## Verified baseline

The repository is on `main` with a clean working tree at commit `405a40a`. The existing CLI, OpenTelemetry JSON/JSONL reader, SQLite history, import, history, stats, costs, watcher, demo, documentation, and CI all exist in source rather than only in the README. Before changes, formatting, Clippy, tests, and a release build passed.

## Strengths

- Local-only architecture with no model, account, or network requirement.
- Normalized session domain independent of the current file readers.
- OpenTelemetry reader ignores prompt/tool payload attributes.
- SQLite ingestion is transactional and deduplicated by source plus session ID.
- Watcher retries files after parse failures and only marks successful ingestion.
- Deterministic CLI tests cover malformed input, idempotency, privacy, and watcher `--once` behavior.

## Release risks found

1. `Usage` used numeric zero for every OpenTelemetry token field that was absent. The coarse `measurement` enum was not enough to distinguish a known zero from a missing category.
2. Cost aggregation used `f64` as its persisted source of truth. This is acceptable for display estimates but weak for reproducible historical aggregation.
3. Price entries had no catalog/version provenance in reports or historical rows.
4. The SQLite schema had a schema metadata table but no actual migration path or database inspection command.
5. The watcher is deliberately polling and one-level; it does not yet support incremental byte offsets for append-only JSONL files.
6. Agent support is correctly limited to normalized JSON and generic OpenTelemetry; Gemini CLI is the strongest documented source, while private agent session formats remain unclaimed.
7. Analytics lack date filters and richer exact/estimated/unknown summaries.

## Mission 3 implementation order

1. Preserve backward compatibility while adding per-category token-known flags and incomplete-usage diagnostics.
2. Add integer micro-USD storage and explicit pricing provenance.
3. Add SQLite schema migration/status/backup/export safety features.
4. Improve analytics and diagnostics without adding a dashboard or cloud service.
5. Add compatibility fixtures and security/resource-limit tests.
6. Add shell completion and release workflow preparation, without publishing releases.

## Explicit non-goals

ContextGuard will not claim private Claude Code, Cursor, Cline, or Codex session compatibility without a documented, testable source contract. It will not retain prompts, act as a proxy, or silently fetch prices.
