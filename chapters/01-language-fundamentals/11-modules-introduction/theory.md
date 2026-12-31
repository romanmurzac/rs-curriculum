# Modules introduction

## Introduction

A module groups related items and controls which of those items other code can name. Paths locate an item in that tree. `use` brings a path into the current scope. `pub` makes an item visible outside its module. A module can live in the same file as its parent, or in a separate file that the parent loads with `mod`.

This subchapter covers files, visibility, paths, `use`, and `pub`. Chapter 00.03 and 00.04 introduced packages, crates, `src/main.rs`, and `src/lib.rs`. Chapter 01.08 introduced functions as items. Chapter 01.10 used `use std::collections::HashMap` as the import that type needs. Crate and module decomposition, including how to split a program by responsibility, is taught in 01.12. Re-exports with `pub use`, restricted visibility such as `pub(crate)`, crate organization, and workspaces are taught in Chapter 04. Structs and the extra `pub` rule for struct fields are taught in Chapter 03. This subchapter uses functions, constants, and nested modules.

Chapter 01.10 imported `HashMap` with `use`. This subchapter explains the module tree that import belongs to, and how a program names items that live in another module or another file.

## Core theory

### Crates, crate roots, and modules

A crate is the unit the compiler builds. A binary crate starts at `src/main.rs` or at a single `.rs` file passed to `rustc`. A library crate starts at `src/lib.rs`. That starting file is the crate root. Its contents form the root module named `crate`.

A module is a container of items: functions, constants, other modules, and later structs, enums, and traits. `mod batch { ... }` defines a module inline. `mod batch;` declares a module whose body lives in another file.

```rust
mod batch {
    pub fn len() -> usize {
        3
    }
}

fn main() {
    println!("{}", batch::len());
}
```

Modules nest. The crate root can contain `job`, and `job` can contain `load`. Two items with the same name in the same module are `E0428`.

Packages and crate targets were taught in Chapter 00. This subchapter uses those crate roots as the start of the module tree.

### Paths

A path names an item. Segments are separated by `::`.

An absolute path in the current crate starts with `crate`:

```rust
crate::job::load::name()
```

A relative path starts from the current module:

```rust
job::load::name()
```

`self` names the current module. `super` names the parent module. From the crate root, `job::load::name()` and `crate::job::load::name()` both reach the same function when privacy allows the path.

An external crate starts with the crate name. The standard library is the crate `std`, so `std::collections::HashMap` is an absolute path into that crate.

### Privacy and `pub`

Items are private by default. A private item is visible in its own module and in descendant modules. A parent module cannot name a private item of a child module.

```rust
mod batch {
    fn len() -> usize {
        3
    }
}

fn main() {
    println!("{}", batch::len());
}
```

That call is `E0603`: function `len` is private. Write `pub fn len`.

`pub mod load` makes the module visible to ancestor modules. The items inside `load` stay private until they are also marked `pub`. Calling a private function through a public module is still `E0603`. Calling a public function through a private module is `E0603` for the private module.

A child module can call a private function of its parent:

```rust
fn deliver() -> &'static str {
    "ok"
}

mod inner {
    pub fn call() -> &'static str {
        super::deliver()
    }
}
```

`inner::call()` returns `"ok"`. Privacy hides inner details from ancestors. Descendants can still see the modules that contain them.

### `use`

`use` creates a shortcut for a path in the current scope:

```rust
mod job {
    pub fn name() -> &'static str {
        "daily-load"
    }
}

use crate::job::name;

fn main() {
    println!("{}", name());
}
```

The shortcut applies only in the scope that contains the `use`. A child module does not inherit that shortcut. Calling `name()` from a child module after a crate-root `use` is `E0425`. The unused crate-root import also warns `unused_imports`.

`use` still checks privacy. Importing a private item fails the same way as naming it with a path.

Braces import several names that share a prefix:

```rust
use std::collections::{HashMap, HashSet};
```

`as` gives the imported name a local alias: `use crate::job::name as job_name;`. That alias is useful when two items would otherwise share one name. Importing `name` and also defining `fn name` in the same module is `E0255`.

An unused `use` warns `unused_imports`.

Idiomatic imports bring a function's parent module into scope, or bring a type such as `HashMap` in by its full path. Functions that are only used once can also be called by path without `use`.

A glob import `use crate::job::*;` brings every public item of `job` into scope. A glob makes it harder to see where a name came from. Prefer a named import unless a test module or a prelude is the intended use.

### Files

`mod batch;` tells the compiler to load the module body from a file. For a crate root, the compiler looks for `batch.rs` or `batch/mod.rs` beside that crate root. In a Cargo package those files live under `src/`. `mod batch;` with neither file present is `E0583`. The compiler names the files it looked for.

A child module of `batch` lives under a directory named `batch`:

```text
src/
├── main.rs
├── batch.rs
└── batch/
    └── window.rs
```

`src/main.rs` contains `mod batch;`. `src/batch.rs` contains `pub mod window;`. `src/batch/window.rs` contains the `window` module body.

`mod` loads the file once into the module tree. Other modules refer to those items by path. `use` does not load a file. The older `mod.rs` layout still works. Using both `batch.rs` and `batch/mod.rs` for the same module is an error.

A single-file program can keep every module inline. A growing program moves a module body to its own file and leaves `mod name;` in the parent.

### What this introduction leaves for later

`pub use` re-exports a name from a new path. Restricted forms such as `pub(crate)` and `pub(super)` limit visibility to part of the crate. Those forms, together with crate organization, are taught in 01.12 and Chapter 04.

A public struct can still have private fields. That rule is taught with structs in Chapter 03. A public enum makes its variants public.

## Syntax and semantics

The compiler builds the module tree from the crate root, then resolves paths, then checks privacy.

```rust
mod job {
    pub fn name() -> &'static str {
        "daily-load"
    }
}

use crate::job::name;

fn main() {
    println!("{}", name());
    println!("{}", crate::job::name());
}
```

The compiler rejects a private function or module used from a parent with `E0603`. It rejects an unknown type such as `HashMap` with no import with `E0433`. It rejects a name that is not in the current scope with `E0425`. It rejects a `use` that collides with a local item with `E0255`. It rejects two items with the same name in one module with `E0428`. It rejects `mod batch;` when the module file is missing with `E0583`. It warns about an unused import.

Useful commands while studying modules:

```console
cargo fmt
cargo check
cargo run
```

Call a private function from `main`, omit `use std::collections::HashMap`, write `mod batch;` with no `batch.rs`, or import a name that is already defined in the same module, then read the compiler result.

## Code examples

The examples for this subchapter live in [`examples/`](examples/).

- [`01-minimal.rs`](examples/01-minimal.rs) defines an inline module with a public function and calls that function from `main`.
- [`02-progressive.rs`](examples/02-progressive.rs) combines nested modules, `crate` and `super` paths, `use`, and `HashMap` with the types and collections from 01.08 through 01.10.
- [`03-engineering.rs`](examples/03-engineering.rs) groups job and batch helpers in modules, keeps a private helper, and imports the public names used by `main`.

Read the theory first, then compile and run each example. Remove `pub` from a function called in `main`, omit the `HashMap` import, call an imported name from a child module, or add `mod batch;` with no matching file, and read the result.

## Common mistakes

- **Calling a private function from a parent module.** Mark the function `pub` when a parent or another module needs it.
- **Marking a module `pub` and leaving its functions private.** `pub mod` exposes the module name. Each function that ancestors must call still needs `pub`.
- **Using `HashMap` without `use`.** Write `use std::collections::HashMap;`.
- **Expecting a `use` in the crate root to apply inside a child module.** Repeat the `use` in that child, or name the item with a path such as `crate::job::name`.
- **Writing `mod batch;` and leaving the body in the same file.** A semicolon declaration loads another file. An inline body uses braces.
- **Putting a child module file beside the crate root.** A child of `batch` belongs in `batch/window.rs` or `batch/window/mod.rs`.
- **Treating `use` as a file include.** `mod` loads a file. `use` only shortens a path to an item that is already in the crate.
- **Importing two items with the same name.** Rename one import with `as`, or keep the parent path.
- **Using a glob import for ordinary application code.** A named import shows where each name comes from.

## Engineering applications

Modules show up in ordinary program structure:

- Job helpers live in a `job` module with a public `name` function.
- Batch helpers live in a `batch` module with a public `accepted` function and a private size check.
- `main` imports the public names it calls.
- `HashMap` and `HashSet` are imported from `std::collections`.
- A growing module moves from an inline body to `batch.rs`.
- A child module such as `batch::window` lives in `batch/window.rs`.

`rs-runframe` will keep job naming, batch acceptance, and the program entry in separate modules. Those steps need a module tree, paths that name the public helpers, and `pub` on the items `main` is allowed to call.

## Summary

- A crate root starts the module tree. `mod` defines a module inline or loads it from a file.
- A path names an item with `::`. `crate` starts at the crate root. `self` and `super` start at the current or parent module.
- Items are private by default. `pub` makes a module or function visible to ancestor modules. Descendants can use private items of their ancestors.
- `use` brings a path into the current scope. Nested braces, `as`, and glob imports are additional `use` forms.
- `mod name;` looks for `name.rs` or `name/mod.rs`. `use` does not load files.
- Re-exports, restricted visibility, and splitting a program by responsibility are taught in 01.12 and Chapter 04.
