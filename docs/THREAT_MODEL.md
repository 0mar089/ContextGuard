# Threat model

## Assets

ContextGuard may read local telemetry metadata, project labels, model names, timestamps, and token counts. It must not retain prompts, source code, tool arguments, or provider credentials by default.

## Trust boundaries

- Input files are untrusted and may be malformed, truncated, oversized, or hostile.
- SQLite files may be interrupted or copied from another version.
- Configuration is user-controlled TOML and must not trigger network or external writes.
- The CLI does not expose a server or accept remote requests.

## Controls

- Explicit paths and non-recursive discovery only.
- 64 MiB input-file limit and 4 MiB incremental JSONL record limit.
- Scalar-only OpenTelemetry normalization; prompt/tool attributes are ignored.
- Transactional SQLite ingestion and idempotent session keys.
- Schema migrations and integrity verification.
- Backup refuses to overwrite an existing destination.
- No automatic network access, prompt storage, telemetry upload, or agent configuration mutation.
- Diagnostics avoid echoing input contents.

## Residual risks

Users should treat database files and JSON exports as sensitive metadata. The current watcher follows explicit filesystem paths and uses polling; a future filesystem-notification backend must preserve reconciliation and path-safety behavior. There is no local HTTP server or dashboard in this release, so browser exposure is not part of the current threat surface.
