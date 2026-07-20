# Releasing

Releases are published entirely by GitHub Actions. Do not run `cargo publish`
or create the release tag locally.

## One-time repository setup

1. On crates.io, sign in as an owner of `get-cargo-lock` and add a trusted
   publisher with these values:

   - GitHub owner: `milyin`
   - repository: `get-cargo-lock`
   - workflow: `publish.yml`
   - environment: `crates-io`

2. In the GitHub repository, create an environment named `crates-io`. Add
   required reviewers if publication should require explicit approval. No
   long-lived crates.io token is required.
3. Protect `main` and require the `CI` checks before merging. The publishing
   workflow can only run from `main`.

The publishing job requests `id-token: write` and uses
`rust-lang/crates-io-auth-action` to exchange GitHub's identity token for a
short-lived crates.io token. The token is revoked automatically after the job.

## Prepare a release

1. Create a release branch and update the version in `Cargo.toml`.
2. Update `Cargo.lock` with `cargo check` and confirm that the package version
   changed there as well.
3. Add a `## <version>` section to `CHANGELOG.md` describing user-visible
   changes. Update `README.md` and API documentation when necessary.
4. Run the same checks used by CI:

   ```console
   cargo fmt --all -- --check
   cargo clippy --locked --all-targets --all-features -- -D warnings
   cargo test --locked --all-targets --all-features
   cargo package --locked
   ```

5. Open a pull request and merge it only after all CI jobs pass.

`cargo package --locked` builds the exact archive that Cargo would upload and
verifies that its contents compile. Inspect it with
`cargo package --list --locked` when changing package metadata or the
`include` list.

## Publish

1. Open **Actions → Publish → Run workflow**.
2. Select the `main` branch.
3. Enter the exact version from `Cargo.toml` without a `v` prefix, such as
   `0.1.0`, and run the workflow.
4. If the `crates-io` environment requires reviewers, approve the deployment.
5. Confirm that the workflow completed and that the version appears on both
   crates.io and docs.rs.

Before uploading, the workflow verifies all formatting, Clippy, tests, package
contents, the requested version, and the matching changelog section. After a
successful upload it creates the annotated `v<version>` tag on the published
commit and a GitHub release generated from that tag.

## Recover from a partial release

The workflow is safe to rerun with the same version. It queries crates.io
before publishing:

- If the version is not published, it uploads it before creating the tag.
- If the version is already published, it skips the upload and resumes tag and
  GitHub release creation.
- If `v<version>` already points at the workflow commit, it is reused.
- If that tag points at another commit, the workflow stops without moving it.

Published crate versions and release tags are immutable. Fix a bad published
release with a new version; do not attempt to replace its archive or move its
tag.
