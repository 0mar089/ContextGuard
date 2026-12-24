# Integrations

The stable integrations in v0.1 are the ContextGuard normalized JSON format and an OpenTelemetry JSON/JSONL reader. The OTel reader consumes scalar `gen_ai.*` attributes such as `gen_ai.system`, `gen_ai.request.model`, `gen_ai.usage.input_tokens`, and `gen_ai.usage.output_tokens`, grouping spans by conversation/session ID where available. It ignores prompt and tool payloads.

Gemini CLI documents OpenTelemetry and local file output; OpenTelemetry GenAI semantic conventions provide standardized token attributes. A future adapter will accept a documented export format and retain source/provenance metadata. Claude Code, Cline, Cursor, Continue, Codex CLI, and Ollama require per-version capability tests before being marked stable. Until then, they are research targets, not claims of compatibility.
