# ContextGuard

Understand and control your AI coding context.

ContextGuard is a local-first CLI for inspecting coding-agent sessions, comparing token usage with context windows, estimating costs from an explicit local price catalog, and surfacing budget or telemetry diagnostics. It does not require an API key, a hosted dashboard, or a local model.

## Why it exists

Coding agents expose different slices of their usage data. Some report tokens, some emit OpenTelemetry, and some keep session data in private or changing formats. ContextGuard gives those signals a common, privacy-conscious report without becoming another agent or routing prompts through a service.

The first release is intentionally conservative: observed values are distinguished from estimates, unknown prices stay unknown, and unsupported agent internals are not guessed.

## Quick start

```bash
cargo run -- demo
cargo run -- demo --format json
cargo run -- demo --format markdown
cargo run -- otlp path/to/otlp.json --format json
cargo run -- import path/to/session.json --db ./contextguard.db
cargo run -- stats --db ./contextguard.db --by project
```

Example output:

```text
ContextGuard — AI coding context report

Sessions: 2  |  Input: 47300  |  Output: 11000  |  Cost: $0.0000

  ContextGuard demo   demo-coder            22600 tokens  17.7% context    cost unknown
    [warning] unknown-pricing: No local price profile for demo-coder
  ContextGuard demo   demo-coder            35700 tokens  55.8% context    cost unknown
    [warning] unknown-pricing: No local price profile for demo-coder
    [info] estimated-usage: Token usage is not provider-reported exact usage
```

Demo data is fictional and deterministic. It is never presented as provider usage.

## Installation

With Rust 1.80 or newer:

```bash
git clone git@github.com:0mar089/ContextGuard.git
cd ContextGuard
cargo install --path . --locked
```

The repository currently has no release binaries; `cargo install` is the reproducible development installation.

## Commands

```text
contextguard scan [--path PATH] [--config FILE] [--format terminal|json|markdown]
contextguard analyze FILE_OR_DIRECTORY... [--config FILE] [--format ...]
contextguard otlp OTLP_JSON_OR_JSONL... [--config FILE] [--format ...]
contextguard import FILE_OR_DIRECTORY... [--db FILE] [--otlp]
contextguard history [--db FILE] [--limit N]
contextguard stats [--db FILE] [--by project|provider|model|agent|day]
contextguard costs [--db FILE]
contextguard watch [--path PATH] [--db FILE] [--otlp] [--once]
contextguard db status [--db FILE]
contextguard db export [--db FILE] [--limit N]
contextguard db migrate [--db FILE]
contextguard db verify [--db FILE]
contextguard db backup [--db FILE] --destination FILE
contextguard agents [--format terminal|json]
contextguard demo [--format terminal|json|markdown]
contextguard doctor [--config FILE]
contextguard init [--path FILE]
```

`scan` checks `.contextguard/sessions` in the current project and known local directories. It never recursively scans the home directory, uploads data, or modifies an agent configuration. `analyze` reads explicit JSON files or one-level directories of JSON files.

## Historical analytics and monitoring

Import analyzed sessions into a local SQLite database:

```bash
contextguard import .contextguard/sessions --db .contextguard/history.db
contextguard history --db .contextguard/history.db
contextguard stats --db .contextguard/history.db --by project
contextguard costs --db .contextguard/history.db --format json
```

`watch` polls explicit directories, ignores unchanged files, retries files that are still being written, and marks a file as processed only after successful ingestion:

```bash
contextguard watch --path .gemini/telemetry.log --otlp --db .contextguard/history.db
```

Use `--once` in scripts and tests. The watcher is monitoring-only; it does not block requests or collect prompts.

The history database defaults to the platform local data directory under `contextguard/history.db`. Inspect it with `contextguard db status`, verify it with `contextguard db verify`, and create a non-overwriting backup with `contextguard db backup --destination ./history-backup.db`. Export stored metadata with `contextguard db export`. ContextGuard never deletes historical records automatically.

## Session schema

The current stable input is a single JSON object per file:

```json
{
  "id": "session-001",
  "agent": "my-agent",
  "provider": "openai-compatible",
  "model": "my-model",
  "started_at": "2026-01-15T09:00:00Z",
  "context_window": 128000,
  "usage": {
    "input_tokens": 12000,
    "output_tokens": 2400,
    "cached_input_tokens": 3000,
    "reasoning_tokens": 0,
    "measurement": "Exact"
  },
  "requests": 4,
  "source": "provider export"
}
```

`Exact`, `Estimated`, and `Unknown` are deliberate provenance labels. A context utilization percentage is only shown when a context window is supplied; it is not a claim about a provider's usable budget.

## Pricing and budgets

Run `contextguard init` to create a local TOML catalog. Prices are USD per million tokens and are never silently fetched or refreshed. A missing model price produces an explicit diagnostic and an unknown cost. This avoids turning stale pricing into a false invoice.

```toml
schema_version = 1
timezone = "Europe/Madrid"
pricing_catalog_version = "local-1"

[[prices]]
provider = "openai-compatible"
model = "my-model"
input_per_million = 2.00
output_per_million = 8.00
cached_input_per_million = 0.20

[budget]
warning_percent = 80
session_usd = 1.00

[budget.provider_usd]
openai-compatible = 5.00

[budget.model_usd]
my-model = 2.00

[budget.project_usd]
my-project = 3.00
```

Budget policies are declarative and monitoring-only. The first release validates session, provider, model, and project limits; it does not block requests sent by an agent that ContextGuard does not control.

## Integrations

| Source | Current status | Exact tokens | Context window | Notes |
|---|---|---:|---:|---|
| ContextGuard JSON | Stable | If supplied | If supplied | Versioned normalized input |
| OpenTelemetry GenAI JSON/JSONL | Stable | If exported | Usually absent | Reads scalar GenAI attributes; ignores prompt/tool payloads |
| Gemini CLI local telemetry | Planned | Depends on export | Depends on export | Officially supports local file telemetry |
| Claude Code / Cline / Cursor | Experimental research | Varies | Varies | Private storage formats are not treated as stable APIs |

`contextguard agents` exposes this matrix at runtime and reports only known path presence. Discovery is informational; it never enables telemetry or edits another tool's configuration.

## Privacy and security

Core operation is offline. ContextGuard stores no prompts or source code, does not make network calls, does not delete session data, refuses to overwrite an existing config with `init`, and reports file parse errors without echoing file contents. Integrations will be opt-in and documented by the files they read. See [SECURITY.md](SECURITY.md) and [docs/PRIVACY.md](docs/PRIVACY.md).

## Development

```bash
cargo fmt -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo run -- demo
```

The test suite is deterministic and has no model or provider dependency. Fixtures and integration tests will be expanded as adapters become stable enough to support.

## Documentation

- [Getting started](docs/GETTING_STARTED.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Data model](docs/DATA_MODEL.md)
- [Configuration](docs/CONFIGURATION.md)
- [Integrations](docs/INTEGRATIONS.md)
- [Pricing](docs/PRICING.md)
- [Security](docs/SECURITY.md)
- [Threat model](docs/THREAT_MODEL.md)
- [Research](docs/research/ECOSYSTEM_RESEARCH.md)
- [Competitive analysis](docs/COMPETITIVE_ANALYSIS.md)
- [Roadmap](docs/ROADMAP.md)
- [Release engineering](docs/RELEASING.md)
- [Benchmarks](docs/BENCHMARKS.md)

## Status and roadmap

This is the v0.1 foundation: normalized JSON sessions, OpenTelemetry ingestion, deterministic demo mode, cost calculation, diagnostics, JSON/Markdown output, SQLite history, monitoring, declarative advisory budgets, configuration, and tests. Direct private-format adapters and blocking enforcement remain future work because they require stable public contracts.

## Contributing and license

Contributions should preserve provenance and privacy guarantees. See [CONTRIBUTING.md](CONTRIBUTING.md) and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md). ContextGuard is released under the [MIT License](LICENSE).
