# Releasing

The repository includes a release workflow at `.github/workflows/release.yml`. It is prepared to build Linux x86_64, macOS ARM64, and Windows x86_64 artifacts when a maintainer pushes a version tag such as `v0.1.0`.

No release is implied by the workflow file alone. Before creating a tag, maintainers should run the full validation commands locally, review the changelog, verify the version in `Cargo.toml`, and inspect the generated artifacts. The workflow currently packages the binary; signing, Homebrew, and package-manager distribution are deliberately postponed.
