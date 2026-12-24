# Troubleshooting

If `scan` reports no sessions, use `analyze path/to/file.json` to verify the normalized schema and run `doctor` to inspect discovery paths. If a cost is unknown, add a matching `provider` and `model` price entry; unknown is safer than silently using an obsolete rate. If parsing fails, validate JSON and confirm that the file is a ContextGuard normalized session rather than a raw provider transcript.
