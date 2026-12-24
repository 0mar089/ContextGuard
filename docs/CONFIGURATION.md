# Configuration

Configuration is TOML. `contextguard init` never overwrites an existing file. Pass `--config FILE` to any report command; otherwise ContextGuard checks the platform config directory under `contextguard/config.toml`.

Schema version 1 supports `prices`, `budget`, and (for future adapter discovery) `session_paths`. Prices are local and explicit. Budget limits can be scoped to a session, provider, model, or project. There is no network refresh in v0.1.

Example policy section:

```toml
[budget]
session_usd = 1.00
warning_percent = 80

[budget.provider_usd]
openai-compatible = 5.00

[budget.model_usd]
my-model = 2.00
```

Policies are advisory/monitoring-only in this release. They produce diagnostics and non-zero report exit codes; they do not intercept external agent requests.
