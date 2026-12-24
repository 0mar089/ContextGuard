# FAQ

### Does ContextGuard call an AI model?

No. The demo and test suite are deterministic and work without API keys or model downloads.

### Does it block an agent when a budget is exceeded?

Not in v0.1. It reports policy violations; blocking requires a supported interception point in the integration.

### Are token counts exact?

Only when the source says `Exact`. The provenance is carried in every session and surfaced in diagnostics.
