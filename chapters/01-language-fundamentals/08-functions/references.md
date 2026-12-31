# 01.08 - References

These sources support the functions lesson. Study [`theory.md`](theory.md) and [`examples/`](examples/) first, then use the cited sections for original wording and further depth.

Citation rules are defined in [references-policy.md](../../../docs/references-policy.md). Catalog entries live in [`resources/`](../../../resources/).

## Official documentation

The Rust Programming Language, "Functions", sections "Parameters", "Statements and Expressions", and "Functions with Return Values"
https://doc.rust-lang.org/book/ch03-03-how-functions-work.html
Used for `fn`, definition order, `snake_case` names, required parameter types, arguments, statements versus expressions, the last expression as the return value, `return` for an early exit, and the `E0308` error when a trailing semicolon discards that value.

The Rust Programming Language, "The Slice Type", sections "String Slices as Parameters" and "Other Slices"
https://doc.rust-lang.org/book/ch04-03-slices.html
Used for `&str` as a function parameter that accepts a string literal or a `String` view, and for `&[T]` as a slice parameter. Borrowing rules are taught in Chapter 02.

The Rust Programming Language, "Validating References with Lifetimes", sections "In Function Signatures" and "Lifetime Elision"
https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html
Used for a function that returns `&str` from one `&str` input without a lifetime name, and for the case where two reference inputs need a named lifetime. Named lifetimes are taught in Chapter 02.

The Rust Reference, "Functions", sections "Function parameters" and "Function body"
https://doc.rust-lang.org/reference/items/functions.html
Used for the `fn` item, parameters as bindings, an omitted return type as `()`, and the body whose tail expression is returned. Parameter destructuring is taught in 01.09. Methods, generics, `const fn`, and `async fn` are taught later.

The Rust Reference, "`return` expressions"
https://doc.rust-lang.org/reference/expressions/return-expr.html
Used for `return` with an optional value, transfer of control to the caller, and the diverging type `!`.

The Rust Reference, "Call expressions"
https://doc.rust-lang.org/reference/expressions/call-expr.html
Used for a call as a function operand followed by a parenthesized argument list. Method and trait calls are taught in Chapter 03. Closure calls are taught in Chapter 04.

The Standard Library, primitive `unit`
https://doc.rust-lang.org/std/primitive.unit.html
Used for `()` as the return type of a function with no `->` clause, and for a trailing semicolon that discards a value.

The Standard Library, primitive `never`
https://doc.rust-lang.org/std/primitive.never.html
Used for `return` as a diverging expression of type `!`.

The Standard Library, enum `std::option::Option`, including `copied`
https://doc.rust-lang.org/std/option/enum.Option.html
Used for a function that returns `Option<u32>` from `get`, and for `copied` when the element implements `Copy`. `Option` as an error-handling type is taught in Chapter 03.

The Standard Library, primitive `slice`, including `get`
https://doc.rust-lang.org/std/primitive.slice.html
Used for `get` returning `Option` of a reference to the element, or `None` when the index is missing.

The Standard Library, trait `std::marker::Copy`
https://doc.rust-lang.org/std/marker/trait.Copy.html
Used for a `u32` argument that remains usable after a call, and for `copied` on `Option<&u32>`. Ownership of moved values is taught in Chapter 02.

Rust By Example, "Functions"
https://doc.rust-lang.org/rust-by-example/fn.html
Used for typed parameters, `->` return types, a trailing expression as the result, early `return`, `()` as the unit return, and definition order. Methods are taught in Chapter 03.

The rustc book, "Warn-by-default lints", section "`unused_variables`"
https://doc.rust-lang.org/rustc/lints/listing/warn-by-default.html
Used for the warning on an unused parameter and the suggestion to prefix the name with `_`.

The Rust Style Guide, "Other style advice", section "Names"
https://doc.rust-lang.org/style-guide/advice.html
Used for `snake_case` function names.

rustc error codes, "E0061"
https://doc.rust-lang.org/error_codes/E0061.html
Used for a call whose argument count does not match the function signature, and for the rule that ordinary Rust functions have a fixed argument count.

rustc error codes, "E0106"
https://doc.rust-lang.org/error_codes/E0106.html
Used for a missing lifetime, including `fn pick(a: &str, b: &str) -> &str`.

rustc error codes, "E0308"
https://doc.rust-lang.org/error_codes/E0308.html
Used for a type mismatch, including a wrong argument type, a trailing semicolon on a required return value, and `return 1` in a function that returns `()`.

rustc error codes, "E0384"
https://doc.rust-lang.org/error_codes/E0384.html
Used for assignment to an immutable parameter.

rustc error codes, "E0382"
https://doc.rust-lang.org/error_codes/E0382.html
Used for use of a `String` after it has been moved into a function parameter. Ownership of moved values is taught in Chapter 02.

rustc error codes, "E0277"
https://doc.rust-lang.org/error_codes/E0277.html
Used for a missing trait implementation, including printing a function item with `{}` when the call needs parentheses.

rustc error codes, "E0428"
https://doc.rust-lang.org/error_codes/E0428.html
Used for a name defined more than once, including two functions with the same name in one module.

## Books

Programming Rust, 2nd Edition, Chapter 2, "A Tour of Rust", section "Rust Functions"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch02.html
Used for `fn`, parameter types, `->` return types, and a trailing expression as the function result.

Programming Rust, 2nd Edition, Chapter 6, "Expressions", sections "return Expressions" and "Function and Method Calls"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch06.html
Used for `return` as an early exit and for a function call as an expression. Method calls are taught in Chapter 03.

Rust in Action, Chapter 2, "Language foundations", sections "Defining variables and calling functions" and "Defining functions"
https://www.rustinaction.com/
Used for required parameter and return types, a function call, and a trailing expression as the returned value.

## External resources

Rust Playground
https://play.rust-lang.org/
Used to compile and run the small programs in this subchapter.
