# CLI reference

## `scan`

Discover known local directories and analyze JSON sessions. Use repeated `--path` to limit reading to explicit locations. `--format json` and `--format markdown` are suitable for automation and exports.

## `analyze`

Analyze one or more JSON files or one-level directories. Parse failures return exit code 2. A report containing an error diagnostic returns exit code 1.

## `otlp`

Analyze OTLP JSON or newline-delimited JSON exports using scalar OpenTelemetry GenAI attributes. Prompt and tool payloads are ignored. Usage is marked exact only when input or output token attributes are present.

## `demo`

Analyze deterministic fictional sessions. It never uses network access or provider credentials.

## `doctor`

Validate the selected configuration and show which non-recursive discovery paths exist. It does not repair or modify anything.

## `init`

Create a starter TOML configuration. Existing files are never overwritten.
