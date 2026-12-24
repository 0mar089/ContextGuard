# Architecture

ContextGuard is a single local CLI. The dependency direction is deliberately simple:

```text
CLI -> discovery/input -> normalized domain -> analysis
                                      |-> pricing
                                      |-> diagnostics
                                      |-> terminal/JSON/Markdown reports
```

The normalized domain is independent of an agent implementation. Adapters are responsible for converting observed files or telemetry into `Session` values and must preserve provenance (`Exact`, `Estimated`, or `Unknown`). The CLI owns filesystem selection and exit codes; analysis is deterministic and side-effect free.

Rust was selected over Go, TypeScript, and Python for this first release because a single statically-linked CLI, strong enums for provenance/diagnostics, predictable cross-platform builds, and a mature test toolchain fit a local developer utility. The trade-off is a higher contribution barrier than Python; the code avoids macros and framework-heavy abstractions to keep that cost reasonable.

There is no service, database, background daemon, automatic telemetry, or model runtime. Future adapters should remain optional and file-based where possible.
