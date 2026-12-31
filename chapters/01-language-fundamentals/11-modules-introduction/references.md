# 01.11 - References

These sources support the modules introduction. Study [`theory.md`](theory.md) and [`examples/`](examples/) first, then use the cited sections for original wording and further depth.

Citation rules are defined in [references-policy.md](../../../docs/references-policy.md). Catalog entries live in [`resources/`](../../../resources/).

## Official documentation

The Rust Programming Language, "Packages, Crates, and Modules"
https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html
Used for the module system as packages, crates, modules, `use`, and paths. Workspaces are taught in Chapter 04 and Chapter 09.

The Rust Programming Language, "Packages and Crates"
https://doc.rust-lang.org/book/ch07-01-packages-and-crates.html
Used for a crate as the unit the compiler builds, binary and library crate roots, and modules defined in files loaded with the crate. Packages and crate targets were taught in 00.03 and 00.04.

The Rust Programming Language, "Control Scope and Privacy with Modules", sections "Modules Cheat Sheet" and "Grouping Related Code in Modules"
https://doc.rust-lang.org/book/ch07-02-defining-modules-to-control-scope-and-privacy.html
Used for crate roots, `mod` as an inline body or a file, submodule lookup, paths, private-by-default items, `pub`, `use`, and the module tree.

The Rust Programming Language, "Paths for Referring to an Item in the Module Tree", sections "Exposing Paths with the `pub` Keyword" and "Starting Relative Paths with `super`"
https://doc.rust-lang.org/book/ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html
Used for absolute paths that start with `crate`, relative paths, the `E0603` errors for a private module and a private function, `pub mod` leaving inner items private, descendant access to ancestor items, and `super`. Public struct fields and public enum variants are taught in Chapter 03. A binary crate that calls a library crate through the package name is taught in 01.12.

The Rust Programming Language, "Bringing Paths into Scope with the `use` Keyword", sections "Creating Idiomatic `use` Paths", "Providing New Names with the `as` Keyword", "Using External Packages", "Using Nested Paths to Clean Up `use` Lists", and "Importing Items with the Glob Operator"
https://doc.rust-lang.org/book/ch07-04-bringing-paths-into-scope-with-the-use-keyword.html
Used for a `use` shortcut that applies in one scope, privacy checks on imported paths, the `unused_imports` warning, idiomatic function and `HashMap` imports, `as`, nested braces, `self` in braces, and glob imports. Re-exports with `pub use` are taught in Chapter 04. Glob imports in test modules are taught in Chapter 09.

The Rust Programming Language, "Separating Modules into Different Files", section "Alternate File Paths"
https://doc.rust-lang.org/book/ch07-05-separating-modules-into-different-files.html
Used for `mod name;` loading `name.rs`, child modules under a directory named for the parent, one `mod` declaration per file, `use` as a path shortcut, and the still-supported `mod.rs` layout. Using both `name.rs` and `name/mod.rs` for the same module is an error.

The Rust Reference, "Crates and source files"
https://doc.rust-lang.org/reference/crates-and-source-files.html
Used for a crate as a tree of nested module scopes, one crate root file, and other source files loaded as modules.

The Rust Reference, "Modules", section "Module source filenames"
https://doc.rust-lang.org/reference/items/modules.html
Used for `mod` syntax, nested modules, unique names in one module, `name.rs` and `mod.rs` file lookup, and the rule that both filenames for the same module are not allowed. The `path` attribute is taught in Chapter 04.

The Rust Reference, "Paths", section "Path qualifiers"
https://doc.rust-lang.org/reference/paths.html
Used for `::` path segments, `crate`, `self`, and `super`. Qualified trait paths are taught in Chapter 03.

The Rust Reference, "Visibility and privacy"
https://doc.rust-lang.org/reference/visibility-and-privacy.html
Used for private-by-default items, public enum variants, access through ancestor modules, and descendant access to private items. Restricted forms `pub(crate)`, `pub(super)`, `pub(self)`, and `pub(in path)`, together with re-exports, are taught in Chapter 04.

The Rust Reference, "Use declarations", sections "Use Visibility", "`as` renames", "Brace syntax", and "Glob imports"
https://doc.rust-lang.org/reference/items/use-declarations.html
Used for a `use` binding, brace lists, `as`, glob imports, and the duplicate-name restriction. Public `use` re-exports are taught in Chapter 04.

The Standard Library, module `std::prelude`
https://doc.rust-lang.org/std/prelude/index.html
Used for names such as `Vec` that are imported automatically. `HashMap` and `HashSet` are imported from `std::collections`.

The Standard Library, `std::collections::HashMap`
https://doc.rust-lang.org/std/collections/struct.HashMap.html
Used for `HashMap` as a type reached by `std::collections::HashMap` or by a `use` import. Hash-map operations were taught in 01.10.

The Cargo Book, "Cargo Targets", sections "Library" and "Binaries"
https://doc.rust-lang.org/cargo/reference/cargo-targets.html
Used for `src/lib.rs` and `src/main.rs` as crate roots that start the module tree. Crate targets were taught in 00.04.

Rust By Example, "Modules"
https://doc.rust-lang.org/rust-by-example/mod.html
Used for a module as a collection of items, including functions and other modules.

Rust By Example, "Visibility"
https://doc.rust-lang.org/rust-by-example/mod/visibility.html
Used for private-by-default items, `pub`, nested modules, and a private parent module hiding a public child item. Restricted visibility such as `pub(crate)` is taught in Chapter 04.

Rust By Example, "The `use` declaration"
https://doc.rust-lang.org/rust-by-example/mod/use.html
Used for binding a path to a shorter name and for `as`. Re-exports with `pub use` are taught in Chapter 04.

Rust By Example, "`super` and `self`"
https://doc.rust-lang.org/rust-by-example/mod/super.html
Used for `self` as the current module and `super` as the parent module.

Rust By Example, "File hierarchy"
https://doc.rust-lang.org/rust-by-example/mod/split.html
Used for `mod my;` loading `my.rs`, and for child modules loaded from `my/nested.rs`.

The rustc book, "Warn-by-default lints", section "`unused_imports`"
https://doc.rust-lang.org/rustc/lints/listing/warn-by-default.html
Used for the warning on a `use` that the current scope never names.

The Rust Style Guide, "Other style advice", section "Modules"
https://doc.rust-lang.org/style-guide/advice.html
Used for avoiding `#[path]` annotations when the default module file names already match the module tree.

rustc error codes, "E0255"
https://doc.rust-lang.org/error_codes/E0255.html
Used for a `use` that brings in a name already defined in the same module, and for `as` as a rename.

rustc error codes, "E0425"
https://doc.rust-lang.org/error_codes/E0425.html
Used for an unresolved name, including a function called from a child module after a crate-root `use`.

rustc error codes, "E0428"
https://doc.rust-lang.org/error_codes/E0428.html
Used for a name defined more than once, including two functions with the same name in one module.

rustc error codes, "E0432"
https://doc.rust-lang.org/error_codes/E0432.html
Used for an unresolved `use` path. Paths in current editions are relative to the current module unless they start with `crate` or an external crate name.

rustc error codes, "E0433"
https://doc.rust-lang.org/error_codes/E0433.html
Used for an undeclared type such as `HashMap` with no import, and for a child module that names a parent `use` shortcut.

rustc error codes, "E0583"
https://doc.rust-lang.org/error_codes/E0583.html
Used for `mod batch;` when neither `batch.rs` nor `batch/mod.rs` is present.

rustc error codes, "E0603"
https://doc.rust-lang.org/error_codes/E0603.html
Used for a private item used outside its module, including a private function or module.

## Books

Programming Rust, 2nd Edition, Chapter 8, "Crates and Modules", sections "Modules", "Nested Modules", "Modules in Separate Files", "Paths and Imports", and "The Standard Prelude"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch08.html
Used for modules as namespaces, nested modules, file modules, paths, `use`, `pub`, and the prelude. Re-exports, restricted visibility, and public struct fields are taught later. Crates, dependencies, and workspaces were introduced in Chapter 00.

Rust in Action, Chapter 5, "Data in depth", section "A brief look at Rust's module system"
https://www.rustinaction.com/
Used for modules combined into crates, inline and directory modules, private-by-default items, `pub`, and `use`. Restricted visibility forms and `mod tests` are taught later.

## External resources

Rust Playground
https://play.rust-lang.org/
Used to compile and run the small programs in this subchapter.
