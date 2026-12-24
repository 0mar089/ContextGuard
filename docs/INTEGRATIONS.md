# Integrations

The stable integrations in v0.1 are the ContextGuard normalized JSON format and an OpenTelemetry JSON/JSONL reader. The OTel reader consumes scalar `gen_ai.*` attributes such as `gen_ai.system`, `gen_ai.request.model`, `gen_ai.usage.input_tokens`, and `gen_ai.usage.output_tokens`, grouping spans by conversation/session ID where available. It ignores prompt and tool payloads.

Gemini CLI documents OpenTelemetry and local file output; its local telemetry can be analyzed with `contextguard otlp .gemini/telemetry.log`. OpenTelemetry GenAI semantic conventions provide standardized token attributes. ContextGuard does not auto-discover or enable Gemini telemetry. Claude Code, Cline, Cursor, Continue, Codex CLI, and Ollama require per-version capability tests before being marked stable. Until then, they are research targets, not claims of compatibility.

`contextguard agents` exposes this matrix at runtime and reports only known path presence. Discovery is informational; it never enables telemetry or edits another tool's configuration.
