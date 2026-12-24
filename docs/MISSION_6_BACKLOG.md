# Mission 6 backlog

Status is updated as each release-gate task is completed. This file is part of
the release evidence and does not authorize publishing, tagging, or pushing.

## Completed

- [x] Independently verify repository version, branch, commits, and clean state.
- [x] Record Mission 5 findings and remaining release conditions.
- [x] Make CI exercise the required Ubuntu x86_64, macOS ARM64, and Windows
  x86_64 validation matrix, including locked release/package checks.
- [x] Add dependency advisory auditing to CI and resolve the SQLite advisory
  found in the current lockfile.
- [x] Re-run the complete acceptance scenario and inspect release artifact and
  checksum behavior.

## Highest-priority unfinished work

- [ ] Produce the final Mission 6 verdict with exact commands, results, commits,
  and Git status. **Completed locally as CONDITIONAL GO; hosted CI remains
  pending.**

## External gate

- [ ] Run the GitHub Actions matrix on all three required hosted platforms.
  This cannot be completed locally without pushing, which Mission 6 forbids.

## Local cross-target evidence

- [x] Installed `aarch64-apple-darwin` and `x86_64-pc-windows-msvc` Rust
  targets.
- [x] Attempted cross-target checks. macOS ARM64 is blocked by the host's lack
  of Apple `cc`/SDK; Windows MSVC is blocked by the host's lack of `lib.exe`.
  These are environment limitations, not product-test passes, and hosted CI is
  still required.
