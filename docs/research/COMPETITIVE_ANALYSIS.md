# Competitive analysis

Research date: 2026-12-24.

| Project | Strength | Requirement / gap for ContextGuard |
|---|---|---|
| OpenTelemetry GenAI | Vendor-neutral semantic conventions and standard telemetry | Requires instrumentation/export; a local CLI can analyze exported data without operating a collector |
| LiteLLM | Broad provider routing and spend tracking with pricing maps | It is a gateway and often needs deployment/configuration; ContextGuard should complement it with offline analysis of local session data |
| Langfuse | Rich traces, prompts, costs, and hosted/self-hosted observability | More application-observability oriented and generally requires instrumentation/storage; ContextGuard focuses on coding-agent context and local diagnostics |
| Phoenix | Open-source LLM tracing/evaluation workflows | Powerful observability platform, but heavier than a one-command local report |
| Gemini CLI telemetry | Agent-native OTel signals and local file mode | Useful source, but provider/agent-specific and not a cross-agent governance layer |
| Cline | In-agent task history and usage display | Experience is close to the agent; users still need a cross-agent comparison and policy view |

ContextGuard's narrow differentiation is not another hosted dashboard or model gateway. It is a small, offline analysis layer that accepts explicit evidence, explains provenance, highlights context-window and pricing uncertainty, and can become a CI policy check. It should integrate with OTel and gateway exports rather than replacing them.
