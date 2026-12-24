# Benchmarks

This document records reproducible smoke measurements, not universal performance claims.

## OpenTelemetry JSONL parse

Command shape:

```bash
cargo build --release
/usr/bin/time -f 'elapsed_seconds=%e max_rss_kb=%M' \
  target/release/contextguard otlp telemetry-10000.jsonl --format json >/dev/null
```

Dataset: 10,000 deterministic synthetic OTLP JSON documents, 3,457,788 bytes total, one span per line, 100 input tokens and 20 output tokens per span. No prompts or tool payloads were included.

Recorded on 2026-12-24 in the development environment:

- Linux 6.17.0-40-generic, x86_64
- Rust 1.99.1
- 12 logical CPUs
- Release binary
- Elapsed time: 0.14 seconds
- Maximum resident set size: 103,716 KB

This measures the current full-file `otlp` command, which intentionally loads a bounded input file for normalization. The `watch --otlp` path uses persisted byte offsets for append-only `.jsonl` and `.log` files and is the preferred mode for continuously growing telemetry.

The result is a baseline for future changes, not a comparison with another product.
