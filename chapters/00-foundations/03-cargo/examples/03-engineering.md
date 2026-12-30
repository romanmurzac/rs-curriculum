# Engineering: rebuild from the lock file, then update

This example treats `Cargo.lock` as part of a real package: rebuild from the locked versions, then update a dependency on purpose. Later project work keeps the same lock-file discipline.

Create a scratch package outside this repository and add a dependency:

```console
cargo new cargo_lock --vcs none
cd cargo_lock
cargo add rand
cargo build
```

Record the `rand` version in `Cargo.lock`. Then rebuild:

```console
cargo build
```

Expected result: Cargo uses the versions already recorded in `Cargo.lock`. The locked `rand` version stays the same.

Then update on purpose:

```console
cargo update
```

Expected result:

- `cargo update` selects newer versions that still satisfy the requirements in `Cargo.toml`.
- Cargo writes the new exact versions to `Cargo.lock`.
- `Cargo.toml` still contains the version requirement, not the lock-file snapshot.

Do not edit `Cargo.lock` by hand. Change `Cargo.toml` or run `cargo update`.

Remove the scratch directory when finished.
