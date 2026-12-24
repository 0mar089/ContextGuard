# Configuration

Configuration is TOML. `contextguard init` never overwrites an existing file. Pass `--config FILE` to any report command; otherwise ContextGuard checks the platform config directory under `contextguard/config.toml`.

Schema version 1 supports `prices`, `budget`, and (for future adapter discovery) `session_paths`. Prices are local and explicit. There is no network refresh in v0.1.
