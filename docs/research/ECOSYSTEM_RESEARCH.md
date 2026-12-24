# Ecosystem research

Research date: 2026-12-24. Sources were checked live where available. Popularity numbers were intentionally not copied because they change and are not needed for product decisions.

## Patterns worth adopting

- [bat README](https://github.com/sharkdp/bat/blob/master/README.md) demonstrates a strong CLI README: a one-line identity, concrete command examples, installation, configuration, alternatives, development, and security links.
- [uv GitHub Actions guide](https://github.com/astral-sh/uv/blob/main/docs/guides/integration/github.md) favors pinned, reproducible CI actions and makes the local/CI command path explicit.
- [GitHub CLI](https://cli.github.com/) is a useful reference for discoverable subcommands and machine-friendly output.
- [OpenTelemetry GenAI metrics](https://opentelemetry.io/docs/specs/semconv/gen-ai/gen-ai-metrics/) standardizes token metrics when providers or instrumentation expose them. ContextGuard should consume standard telemetry rather than invent a competing vocabulary.
- [LiteLLM spend tracking](https://docs.litellm.ai/docs/proxy/cost_tracking) shows the value of per-model pricing maps and the need to keep pricing data current. Its [model cost map](https://docs.litellm.ai/docs/proxy/model_cost_map) also makes clear that unknown prices must not be treated as zero.

## Agent evidence and limitations

- [Cline task management](https://docs.cline.bot/core-workflows/task-management) documents task-local storage, token usage, API costs, and context limits. This confirms user value, but it does not establish a stable external file schema for a third-party reader.
- [Gemini CLI telemetry](https://github.com/google-gemini/gemini-cli/blob/main/docs/cli/telemetry.md) documents OpenTelemetry support and local file output, while warning that detailed prompt/tool data is disabled by default. This is a credible future adapter target with a privacy-preserving path.
- [Codex CLI documentation](https://learn.chatgpt.com/docs/codex/cli) documents session resume and usage features, but public user-facing docs do not provide a stable third-party session export contract. ContextGuard therefore does not claim a Codex adapter in v0.1.
- Claude Code documentation exposes monitoring and hooks, but integration behavior is version-sensitive. Private session stores are not treated as public APIs until an adapter has fixtures and compatibility tests.

## Product implications

1. Normalize exact, estimated, and unknown values separately.
2. Make local reports useful without accounts, API keys, or model downloads.
3. Keep prompt/source content out of the default schema.
4. Prefer standards such as OpenTelemetry when they are actually present.
5. Treat agent-specific integrations as capability matrices, not blanket compatibility claims.

Limitations: this is a targeted research pass, not an exhaustive issue-by-issue survey of every agent repository. Search results and documentation can change; future adapter work must re-check the relevant versioned source before implementation.
