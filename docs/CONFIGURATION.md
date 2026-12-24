# Configuration

Configuration is TOML. `contextguard init` never overwrites an existing file. Pass `--config FILE` to any report command; otherwise ContextGuard checks the platform config directory under `contextguard/config.toml`.

Schema version 1 supports `prices`, `budget`, `timezone`, `pricing_catalog_version`, and (for future adapter discovery) `session_paths`. Prices are local and explicit. Budget limits can be scoped to a session, provider, model, project, day, ISO week, or calendar month. Calendar windows use the configured IANA timezone; the default is `UTC`. There is no network refresh.

Example policy section:

```toml
[budget]
session_usd = 1.00
warning_percent = 80
daily_usd = 10.00
weekly_usd = 50.00
monthly_usd = 200.00

[budget.provider_usd]
openai-compatible = 5.00

[budget.model_usd]
my-model = 2.00
```

Policies are advisory/monitoring-only in this release. They produce diagnostics and non-zero report exit codes; they do not intercept external agent requests.
