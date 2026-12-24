# Integrations

The stable integration in v0.1 is the ContextGuard normalized JSON format. This is intentionally useful for exported data and deterministic fixtures without pretending to understand undocumented private agent files.

Gemini CLI documents OpenTelemetry and local file output; OpenTelemetry GenAI semantic conventions provide standardized token attributes. A future adapter will accept a documented export format and retain source/provenance metadata. Claude Code, Cline, Cursor, Continue, Codex CLI, and Ollama require per-version capability tests before being marked stable. Until then, they are research targets, not claims of compatibility.
