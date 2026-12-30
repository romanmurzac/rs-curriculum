# Progressive: library, module, example, and test

This example starts from a binary package and adds a library, an extra module file, an example, and an integration test. It builds on the layout from the minimal example.

Create a scratch package outside this repository:

```console
cargo new layout_app --vcs none
cd layout_app
```

Add a library crate root and a module file.

`src/lib.rs`:

```rust
mod greeting;

pub fn greet(name: &str) -> String {
    greeting::message(name)
}
```

`src/greeting.rs`:

```rust
pub fn message(name: &str) -> String {
    format!("Hello, {name}!")
}
```

Replace `src/main.rs` with a small binary that calls the library:

```rust
fn main() {
    println!("{}", layout_app::greet("world"));
}
```

Add an example at `examples/simple.rs`:

```rust
fn main() {
    println!("{}", layout_app::greet("example"));
}
```

Add an integration test at `tests/greet.rs`:

```rust
use layout_app::greet;

#[test]
fn greets() {
    assert_eq!(greet("world"), "Hello, world!");
}
```

Run the package, the example, and the tests:

```console
cargo run
cargo run --example simple
cargo test
```

Expected result:

- `cargo run` prints `Hello, world!`.
- `cargo run --example simple` prints `Hello, example!`.
- `cargo test` runs the integration test and compiles the example.
- The package now has one library crate and one binary crate, both named `layout_app`.
- `src/greeting.rs` is part of the library because `src/lib.rs` declares `mod greeting;`.

Remove `mod greeting;` from `src/lib.rs`, rebuild, and observe the compiler error. Restore the declaration afterwards.

Remove the scratch directory when finished.
