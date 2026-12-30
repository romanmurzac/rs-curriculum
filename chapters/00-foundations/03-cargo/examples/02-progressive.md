# Progressive: add a crates.io dependency

This example adds a crates.io dependency to a Cargo package and observes `Cargo.toml` and `Cargo.lock`. It builds on creating and running a package.

Create a scratch package outside this repository:

```console
cargo new cargo_deps --vcs none
cd cargo_deps
cargo add rand
cargo build
```

Expected result:

- `cargo add rand` writes a `rand` entry under `[dependencies]` in `Cargo.toml`.
- `cargo build` updates the crates.io index, downloads `rand` and its transitive dependencies, and writes `Cargo.lock`.
- `Cargo.toml` contains a version requirement such as `rand = "0.10.1"`.
- `Cargo.lock` records the exact versions Cargo selected.

Open both files. The manifest states the requirement. The lock file states the resolved versions.

Run `cargo build` again without changing anything. Cargo reuses the lock file and does not need to resolve a new graph.

Remove the scratch directory when finished.
