# get-cargo-lock

`get-cargo-lock` lets an external crate's build script obtain the exact
`Cargo.lock` used by the workspace that consumes it.

A dependency downloaded from crates.io is built from Cargo's cache, outside the
consuming workspace. Searching upward from that dependency would therefore
inspect the wrong directory. For this reason, the published library does not
search: `get_cargo_lock::get_cargo_lock()` deliberately panics with setup
instructions until the consumer activates a workspace-local proxy.

## Use from an external crate

1. Add the library as a build dependency:

   ```toml
   [build-dependencies]
   get-cargo-lock = "0.1"
   ```

2. Call it from `build.rs`:

   ```rust
   fn main() {
       let lockfile = get_cargo_lock::get_cargo_lock();
       println!("cargo:rerun-if-changed={}", lockfile.display());
       // Use lockfile for reflection or a nested Cargo invocation.
   }
   ```

## Configure the consuming workspace

The workspace owner performs this setup once:

```console
cargo install get-cargo-lock
cargo get-cargo-lock install .
cargo check
```

The install command creates a small `get-cargo-lock` package in the workspace,
adds it to `workspace.members`, and adds this override:

```toml
[patch.crates-io]
get-cargo-lock = { path = "get-cargo-lock" }
```

Cargo consequently compiles the injected package in place of the crates.io
dependency. Its `get_cargo_lock::get_cargo_lock()` is the same API, but its
build script can find the workspace's `Cargo.lock` because the package is
inside that workspace. The installer activates that behavior by removing the
blocking file; it does not modify the copied Rust sources. Re-running the
command is safe and refreshes a proxy previously created by this tool.

The command accepts a workspace directory, its `Cargo.toml`, or a standalone
package. A standalone package is converted to a workspace containing itself
and the proxy. The installer refuses to overwrite an existing unrecognized
`get-cargo-lock` directory.

## Relation to `project-root`

[`project-root`](https://crates.io/crates/project-root) is sufficient for a
project inside a workspace to find the workspace root and, consequently, its
`Cargo.lock`. `get-cargo-lock` provides the workspace root and `Cargo.lock`
location to crates that are developed separately and may be reused by multiple
projects.

## License

Licensed under either Apache-2.0 or MIT, at your option.
