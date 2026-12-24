# Getting started

Run the demo first:

```bash
cargo run -- demo
```

Create a config when you want cost estimates:

```bash
cargo run -- init --path ./contextguard.toml
cargo run -- demo --config ./contextguard.toml
```

Place normalized JSON sessions in `.contextguard/sessions/` and run `cargo run -- scan`. For explicit files use `cargo run -- analyze path/to/session.json --format json`.
