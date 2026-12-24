# Data model

The stable v1 input is one `Session` JSON object per file. A session identifies an agent, provider, model, timestamps, optional context capacity, usage counters, request count, project, and source.

Usage fields are non-negative integers. `measurement` is mandatory in serialized input and communicates whether the provider supplied the values (`Exact`), an adapter estimated them (`Estimated`), or the source did not establish them (`Unknown`). Costs are derived values and are never stored as source-of-truth data.

Reports are versioned with `schema_version`. Unknown pricing is represented by `priced: false`, not by a zero-cost claim. Missing input, output, or cached-token categories carry per-category known flags; incomplete reports emit `incomplete-usage` and do not claim a complete utilization calculation. Diagnostics carry a severity, stable code, evidence, remediation, and a `confirmed` flag so heuristic warnings cannot be mistaken for facts. Historical records are stored in SQLite without prompt or tool payload columns; ingestion is keyed by source plus session ID for idempotent updates. Database schema version 2 adds integer micro-USD storage and pricing source metadata, with automatic migration from version 1.
