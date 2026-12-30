# 01.02 - References

These sources support the variables lesson. Study [`theory.md`](theory.md) and [`examples/`](examples/) first, then use the cited sections for original wording and further depth.

Citation rules are defined in [references-policy.md](../../../docs/references-policy.md). Catalog entries live in [`resources/`](../../../resources/).

## Official documentation

The Rust Programming Language, "Programming a Guessing Game", sections "Storing Values with Variables" and "Comparing the Guess to the Secret Number"
https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html
Used for `let`, default immutability, `mut`, type inference, the `i32` integer default, `parse` type annotations, and shadowing.

The Rust Programming Language, "Variables and Mutability", sections "Declaring Constants" and "Shadowing"
https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html
Used for immutable bindings, `E0384`, `mut`, constants, constant expressions, `SCREAMING_SNAKE_CASE`, shadowing, and the `E0308` type error when mutation tries to change a type.

The Rust Programming Language, "Data Types", section "Integer Types"
https://doc.rust-lang.org/book/ch03-02-data-types.html
Used for static typing, type annotations, inference when many types are possible, `E0284` on `parse`, and the `i32` default for integer literals.

The Rust Reference, "Statements", section "`let` statements"
https://doc.rust-lang.org/reference/statements.html
Used for `let` syntax, optional type annotations, inference, and the scope of a local binding.

The Rust Reference, "Items"
https://doc.rust-lang.org/reference/items.html
Used for constants and statics as items, declaration in a module or block, and the rule that item names may be used before the item is declared.

The Rust Reference, "Constant items"
https://doc.rust-lang.org/reference/items/constant-items.html
Used for required constant types, the lack of a unique memory location, inlining of constant values, references to constants, and compile-time evaluation.

The Rust Reference, "Static items", including "Mutable statics" and "Using statics or consts"
https://doc.rust-lang.org/reference/items/static-items.html
Used for the single allocation of a static, `'static` lifetime, no `drop` at process exit, read-only placement, `unsafe` access to `static mut`, and when to prefer a constant.

The Rust Reference, "Constant evaluation", sections "Constant expressions" and "Const functions"
https://doc.rust-lang.org/reference/const_eval.html
Used for const contexts, compile-time overflow and panic as errors, and `const fn` calls in constant initializers.

The Rust Reference, "Inferred type"
https://doc.rust-lang.org/reference/types/inferred.html
Used for `_` as a request for inference, the `Vec<_>` generic example, and the ban on `_` in item signatures.

The Rust Reference, "Scopes", sections "Item scopes" and "Pattern binding scopes"
https://doc.rust-lang.org/reference/names/scopes.html
Used for the scope of a `let` binding after its declaration, the whole-block scope of an item, and shadowing.

The Standard Library, primitive `str`, method `parse`
https://doc.rust-lang.org/std/primitive.str.html#method.parse
Used for `parse` type inference, the annotation or turbofish needed to choose a result type, and `FromStr`.

Rust By Example, "Variable Bindings"
https://doc.rust-lang.org/rust-by-example/variable_bindings.html
Used for `let`, optional annotations, inference, and the unused-binding warning silenced by a leading underscore.

Rust By Example, "Mutability"
https://doc.rust-lang.org/rust-by-example/variable_bindings/mut.html
Used for default immutability, `mut`, and assignment to a mutable binding.

Rust By Example, "Declare first"
https://doc.rust-lang.org/rust-by-example/variable_bindings/declare.html
Used for declaring a binding before initialization and for the ban on using an uninitialized binding.

Rust By Example, "Scope and Shadowing"
https://doc.rust-lang.org/rust-by-example/variable_bindings/scope.html
Used for block scope and for shadowing an outer name.

Rust By Example, "constants"
https://doc.rust-lang.org/rust-by-example/custom_types/constants.html
Used for `const` and `static`, required type annotations, global scope, and `unsafe` access to a mutable static.

Rust By Example, "Inference"
https://doc.rust-lang.org/rust-by-example/types/inference.html
Used for inference from later uses of a binding, not only from the initializer.

Rust By Example, "Primitives"
https://doc.rust-lang.org/rust-by-example/primitives.html
Used for type annotations, the `i32` integer default, and inference from later assignment.

The Rust Style Guide, "Other style advice", section "Names"
https://doc.rust-lang.org/style-guide/advice.html
Used for `snake_case` locals and `SCREAMING_SNAKE_CASE` for constants and immutable statics.

rustc error codes, "E0384"
https://doc.rust-lang.org/error_codes/E0384.html
Used for reassignment of an immutable binding and the `mut` or shadowing fixes.

rustc error codes, "E0381"
https://doc.rust-lang.org/error_codes/E0381.html
Used for use of an uninitialized binding.

rustc error codes, "E0308"
https://doc.rust-lang.org/error_codes/E0308.html
Used for a type mismatch, including assignment of a value whose type differs from the binding.

rustc error codes, "E0425"
https://doc.rust-lang.org/error_codes/E0425.html
Used for an unresolved name, including a `let` binding used before its declaration.

rustc error codes, "E0282"
https://doc.rust-lang.org/error_codes/E0282.html
Used for failed inference that needs a type annotation.

rustc error codes, "E0284"
https://doc.rust-lang.org/error_codes/E0284.html
Used for a generic return type that inference cannot choose, including `parse`.

rustc error codes, "E0121"
https://doc.rust-lang.org/error_codes/E0121.html
Used for `_` in an item signature, such as a function, constant, or static.

rustc error codes, "E0015"
https://doc.rust-lang.org/error_codes/E0015.html
Used for calling a non-`const` function in a constant initializer.

rustc error codes, "E0080"
https://doc.rust-lang.org/error_codes/E0080.html
Used for a constant expression that fails to evaluate, including overflow.

rustc error codes, "E0133"
https://doc.rust-lang.org/error_codes/E0133.html
Used for unsafe operations, including access to `static mut`, outside an `unsafe` block.

## Books

Programming Rust, 2nd Edition, Chapter 2, "A Tour of Rust", section "Rust Functions"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch02.html
Used for `let`, default immutability, `mut`, local type inference, and required types on function signatures.

Programming Rust, 2nd Edition, Chapter 3, "Fundamental Types"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch03.html
Used for type inference of local bindings after the surrounding types are known.

Programming Rust, 2nd Edition, Chapter 8, "Crates and Modules", section "Statics and Constants"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch08.html
Used for crate-level constants and statics.

Rust in Action, Chapter 2, "Language foundations", section "Defining variables and calling functions"
https://www.rustinaction.com/
Used for `let` bindings, default immutability, and type annotations on local variables.

## External resources

Rust Playground
https://play.rust-lang.org/
Used to compile and run the small programs in this subchapter.
