# Releasing

Publishing is performed by GitHub Actions; do not create the tag manually.

1. Update `Cargo.toml`, `CHANGELOG.md`, and documentation on a pull request.
2. Merge only after CI passes.
3. In GitHub, open **Actions → Publish → Run workflow** on `main` and enter the
   exact version from `Cargo.toml` (for example, `0.1.0`).
4. The workflow verifies and packages the crate, publishes it to crates.io,
   then creates the `v<version>` tag and GitHub release.

The `crates-io` GitHub environment must be configured for crates.io trusted
publishing. Until trusted publishing is configured, add a `CARGO_REGISTRY_TOKEN`
secret to that environment; the workflow supports either authentication mode.

If publication succeeds but release creation fails, rerun the same workflow.
It detects the already-published version and proceeds to the tag and release
steps. A mismatched existing tag is rejected.
