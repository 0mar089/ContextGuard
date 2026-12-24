# Architecture

ContextGuard is a single local CLI with an embedded SQLite history store. The dependency direction is deliberately simple:

```text
CLI -> discovery/input -> normalized domain -> analysis
                                      |-> pricing
                                      |-> diagnostics
                                      |-> terminal/JSON/Markdown reports
                                      |-> SQLite history and aggregates
watcher -> explicit files -> idempotent ingestion -> SQLite
```

The normalized domain is independent of an agent implementation. Adapters are responsible for converting observed files or telemetry into `Session` values and must preserve provenance (`Exact`, `Estimated`, or `Unknown`). The CLI owns filesystem selection and exit codes; analysis is deterministic and side-effect free.

Rust was selected over Go, TypeScript, and Python for this first release because a single statically-linked CLI, strong enums for provenance/diagnostics, predictable cross-platform builds, and a mature test toolchain fit a local developer utility. The trade-off is a higher contribution barrier than Python; the code avoids macros and framework-heavy abstractions to keep that cost reasonable.

There is no service, cloud database, automatic telemetry, or model runtime. The watcher is an explicit polling command, not a background daemon. Adapters remain optional and file-based where possible.
