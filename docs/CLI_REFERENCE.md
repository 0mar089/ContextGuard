# CLI reference

## `scan`

Discover known local directories and analyze JSON sessions. Use repeated `--path` to limit reading to explicit locations. `--format json` and `--format markdown` are suitable for automation and exports.

## `analyze`

Analyze one or more JSON files or one-level directories. Parse failures return exit code 2. A report containing an error diagnostic returns exit code 1.

## `otlp`

Analyze OTLP JSON or newline-delimited JSON exports using scalar OpenTelemetry GenAI attributes. Prompt and tool payloads are ignored. Usage is marked exact only when input or output token attributes are present.

## `import`, `history`, `stats`, and `costs`

`import` analyzes explicit files and stores normalized metadata in SQLite. `history` lists recent sessions. `stats --by project|provider|model|agent|day` aggregates usage, and `costs` is the model-cost view. Re-importing the same source/session key updates the record instead of inflating totals.

## `watch`

Polls explicit files or one-level directories. `--once` performs one pass; continuous mode sleeps between passes. Files are marked only after successful parsing and transactional ingestion, so partial writes are retried. For `.jsonl` and `.log` files with `--otlp`, byte offsets and an incomplete final line are persisted in SQLite; truncation resets the offset.

## `db status` and `db export`

`db status` reports schema and record counts. `db export` emits stored session metadata as JSON. These commands do not remove data.

`db migrate` opens the database and applies pending migrations. `db verify` runs SQLite integrity checks. `db backup --destination FILE` uses SQLite's online vacuum backup and refuses to overwrite an existing destination.

## `agents`

Reports only known, explicit locations and integration status. It does not recursively scan the home directory or read private conversation files. Gemini CLI is marked partial because its documented local OpenTelemetry file is supported when the user enables it; private agent directories are not treated as compatible session formats.

## `demo`

Analyze deterministic fictional sessions. It never uses network access or provider credentials.

## `doctor`

Validate the selected configuration and show which non-recursive discovery paths exist. It does not repair or modify anything.

## `init`

Create a starter TOML configuration. Existing files are never overwritten.
