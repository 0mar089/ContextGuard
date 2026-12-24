# Architecture decision record: Rust CLI

Date: 2026-12-24

ContextGuard needs to inspect local files, normalize structured telemetry, calculate costs, produce stable machine-readable output, and ship as a dependable desktop CLI. It must not require a model runtime or a service.

Rust was selected over Go, TypeScript, and Python. Go would be a strong alternative, but Rust's enums and ownership model make measurement provenance and input boundaries explicit while still providing a mature CLI, serialization, testing, and cross-platform build ecosystem. TypeScript would ease contributor onboarding but adds a runtime/package-distribution dependency. Python is excellent for exploratory parsing but is less convenient for a self-contained executable and reproducible end-user install.

The trade-off is that contributors need Rust. The project keeps the code small, avoids a web framework and avoids unnecessary macros so the barrier remains manageable. The first release is a single binary with pure analysis functions and optional filesystem adapters.
