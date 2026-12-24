# Contributing

Run formatting, linting, and tests before opening a pull request:

```bash
cargo fmt -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

New adapters must include fixtures, malformed-input tests, a capability note, provenance handling, and privacy documentation. Do not commit provider credentials, real prompts, source code, or private session exports. Prefer small conventional commits.
