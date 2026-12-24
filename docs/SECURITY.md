# Security policy

ContextGuard is local-first. The core CLI does not make network requests, store prompts, read source files, or modify agent configuration. It reads only explicit paths and a small set of non-recursive discovery directories. It caps individual text inputs at 64 MiB to avoid accidental resource exhaustion, and it never deletes session data.

Please report vulnerabilities privately to the repository maintainers rather than opening an issue with exploit details. Include the version, operating system, command, and a minimal reproduction that does not contain credentials or private prompts.
