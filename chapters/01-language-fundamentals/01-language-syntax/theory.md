# Language syntax

## Introduction

Rust programs are built from tokens, comments, statements, and expressions. A crate is compiled from that source. If the source is not valid Rust, the compiler rejects it before a binary or library is produced. The language is expression-oriented: most constructs produce a value, and a function body is a block whose value is the function’s result unless an earlier `return` leaves first.

This subchapter covers statements, expressions, blocks, comments, formatting, a keywords overview, formatted printing, `Display`, and `Debug`. Chapter 00 used `println!` and `fn main` as part of the toolchain and Cargo workflow. Variables, primitive types, operators, control flow, and functions are taught in the later Chapter 01 subchapters. Traits, including custom `Display` and `Debug` implementations, are taught in Chapter 03. Documentation comments were introduced in 00.07. rustfmt was introduced in 00.05.

Chapter 00 established a runnable package. This subchapter explains the language surface of the source that package already contains, and the rules that make that source compile.

## Core theory

### Source, tokens, and identifiers

A Rust source file is UTF-8 text. The compiler tokenizes that text into keywords, identifiers, literals, punctuation, and comments. Whitespace separates tokens. It does not otherwise change meaning, except inside string and character literals.

An identifier names a variable, function, type, module, or other item. By convention, functions and variables use `snake_case`. Types and traits use `UpperCamelCase`. Those conventions are style, not language rules. The language rule is that an identifier cannot be a strict or reserved keyword unless it is written as a raw identifier.

```rust
fn r#match() {}
```

`r#match` is a raw identifier. It lets a keyword be used as a name when the surrounding API requires that spelling. Raw identifiers are an interoperability tool. Ordinary names stay ordinary identifiers. Raw string literals are taught in 01.05.

### Comments

Comments are ignored as program text. They are for people reading the source.

A line comment starts with `//` and continues to the end of the line:

```rust
// This line is ignored by the compiler.
let ready = true; // A trailing comment is also ignored.
```

A block comment starts with `/*` and ends with `*/`. Block comments can span lines and can nest:

```rust
/* A block comment
   can cover several lines.
   /* Nested block comments are valid. */
*/
```

Documentation comments use `///` and `//!`. 00.07 covered those forms, rustdoc, and doctests. 01.01 uses ordinary comments for notes in the source. API documentation still belongs in documentation comments.

The style guide prefers line comments, a space after `//`, and comments that are complete sentences. rustfmt may leave comment wrapping to the author.

### Keywords overview

A keyword is a reserved word with a special meaning. Rust divides keywords into three groups.

**Strict keywords** can appear only in their language roles. They cannot be used as ordinary identifiers. The current stable set includes:

`as`, `async`, `await`, `break`, `const`, `continue`, `crate`, `dyn`, `else`, `enum`, `extern`, `false`, `fn`, `for`, `if`, `impl`, `in`, `let`, `loop`, `match`, `mod`, `move`, `mut`, `pub`, `ref`, `return`, `self`, `Self`, `static`, `struct`, `super`, `trait`, `true`, `type`, `unsafe`, `use`, `where`, `while`, and `_`.

**Reserved keywords** are unused today and forbidden as identifiers so later language versions can adopt them. They include `abstract`, `become`, `box`, `do`, `final`, `gen`, `macro`, `override`, `priv`, `try`, `typeof`, `unsized`, `virtual`, and `yield`. Edition 2024 added `gen` to this reserved set.

**Weak keywords** have special meaning only in certain contexts. `union`, `macro_rules`, `raw`, `safe`, and `'static` belong to this group. `union` is a keyword when it declares a union. Outside that context it can be an ordinary identifier.

Each later subchapter introduces the keywords it needs. 01.01 needs enough of this list to read source and to avoid naming collisions. `fn`, `let`, `true`, `false`, and `return` appear in the examples here. `if`, `match`, `struct`, and `trait` are named only so the overview is complete.

### Statements and expressions

Rust has two kinds of statement: declaration statements and expression statements.

A declaration statement introduces a name. A `let` statement binds a local name. An item declaration, such as `fn`, introduces an item. 01.02 teaches `let` bindings in depth. 01.08 teaches functions. The syntax fact that matters now is that a declaration is a statement. It does not itself produce a value that another expression can consume.

```rust
let count = 3;
```

An expression always produces a value. It may also have effects, such as printing or calling a function. Literals, paths, calls, macros, operators, and blocks are expressions.

An expression statement evaluates an expression and discards the result. A semicolon turns an expression into an expression statement:

```rust
println!("ready");
```

`println!("ready")` is an expression. The semicolon makes it a statement. The discarded value is `()`, the unit value, because printing produces no useful result for the surrounding code.

A statement cannot be used where a value is required:

```rust
// This does not compile: `let` is a statement, not an expression.
// let value = (let count = 3);
```

Assignment in Rust is an expression that produces `()`. It does not produce the assigned value, so chained assignment of the C form `a = b = 1` is not the Rust pattern.

### Blocks

A block is an expression written with braces. It contains any number of statements and an optional final expression:

```rust
let total = {
    let left = 2;
    let right = 3;
    left + right
};
```

The block evaluates its statements in order. If a final expression is present, the block’s value is that expression’s value. If no final expression is present, the block’s value is `()`. Adding a semicolon after `left + right` would make that line a statement, and the block would then evaluate to `()`.

A function body is a block. When 01.08 covers return values, the same rule applies: the last expression of the body is the returned value when its type matches the declared return type.

Blocks also create a scope. A name declared inside a block is visible from its declaration to the end of that block. Nested blocks can declare names that hide outer names for the duration of the inner block. Shadowing is taught with variables in 01.02.

### Expressions that the rest of Chapter 01 will fill in

Several expression forms are used here only as syntax:

- A literal such as `3`, `true`, or `"ready"` is an expression.
- A path such as `count` is an expression that reads a name.
- A call such as `status()` is an expression.
- A macro invocation such as `println!("ready")` is an expression.
- Parentheses group an expression: `(1 + 2)`.
- `if`, `match`, and loops are expressions. 01.07 and 01.09 teach them.

Operators are taught in 01.06. The examples in this subchapter use `+` only as a small expression whose value a block can return.

### Formatting the source

Rust source has a community style: four-space indentation, a 100-character line width, trailing commas in multiline lists, and braces placed according to rustfmt. 00.05 introduced `cargo fmt`. 01.01 treats that formatted layout as the readable form of the syntax.

Formatting is not the same as language validity. An unformatted file can still compile. A formatted file can still be invalid. Daily work formats first, then asks the compiler whether the source is valid.

### Formatted printing

`println!` writes a line to standard output. It is a macro. The `!` marks a macro invocation rather than a function call. Macros can take a format string that the compiler checks before the program runs.

```rust
println!("ready");
println!("count = {}", 3);
println!("count = {count}", count = 3);
```

The first argument is a format string and must be a string literal. Later arguments fill the placeholders. `{}` uses `Display`. `{:?}` uses `Debug`. `{name}` reads a named argument or a variable of that name in the current scope.

Related macros use the same format language:

| Macro | Destination | Newline |
|---|---|---|
| `print!` | standard output | no |
| `println!` | standard output | yes |
| `eprint!` | standard error | no |
| `eprintln!` | standard error | yes |
| `format!` | a `String` | no |

`format!` returns the formatted text instead of writing it. `eprintln!` is the usual choice for diagnostic messages, so program output and error output stay separate.

The compiler rejects a format string that does not match its arguments. A missing argument, an extra argument, or a placeholder whose type does not implement the requested formatting trait is a compile-time error.

A literal brace in a format string is written twice: `{{` or `}}`.

Width, alignment, precision, and numeric bases are format parameters after a colon:

```rust
println!("{:>5}", 3);
println!("{:.2}", 3.14159);
println!("{:x}", 255);
```

Those parameters are enough for ordinary output. The full list lives in `std::fmt`. Numeric types themselves are taught in 01.03.

### `Display` and `Debug`

`Display` is the user-facing formatting trait. `{}` asks a value to format itself for a person reading program output. Integers, booleans, characters, and string types implement `Display`.

`Debug` is the programmer-facing formatting trait. `{:?}` asks for a diagnostic representation. `{:#?}` asks for the pretty-printed form, with line breaks and indentation. `Debug` can be derived for many user-defined types:

```rust
#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}
```

`Display` cannot be derived. A custom type implements `Display` only when there is a deliberate user-facing form. Implementing either trait is a Chapter 03 topic. 01.01 uses the traits as formatting contracts: `{}` requires `Display`, `{:?}` requires `Debug`.

`dbg!` prints a file name, line number, expression, and `Debug` value to standard error, then returns the value. It is a development aid. It is not a substitute for a program’s intended output.

```rust
let count = dbg!(2 + 3);
```

A type that implements `Display` also gains `to_string()`, which produces a `String` using the same user-facing form.

## Syntax and semantics

A block, a function body, and a crate of statements are nested forms of the same idea: statements run for their effects, expressions produce values, and a trailing expression is the value of the enclosing block.

The semicolon is the boundary between those roles:

```rust
fn answer() -> i32 {
    42
}

fn silent() {
    42;
}
```

`answer` returns `42`. `silent` evaluates `42` and discards it, so the function returns `()`. If a function is declared to return `i32` and its body ends with `42;`, the compiler reports a type mismatch: the body produced `()`, and `i32` was required.

Control-flow expressions that produce `()` can omit a trailing semicolon when they stand as statements. A block used as a statement must produce `()`. These rules keep statement position and value position distinct.

Format checking happens during compilation. An invalid format string fails the crate the same way a type error does. Printing itself happens at runtime, after a successful compile.

Keywords are recognized during lexing. A strict keyword used as a function name fails unless it is written as a raw identifier.

Useful commands while studying this syntax:

```console
cargo fmt
cargo check
cargo run
```

`cargo fmt` applies the community layout. `cargo check` asks whether the syntax, names, types, and format strings are valid. `cargo run` builds and runs the binary so printed output can be inspected.

## Code examples

The examples for this subchapter live in [`examples/`](examples/).

- [`01-minimal.rs`](examples/01-minimal.rs) is a small program built from comments, a block, statements, and `println!`.
- [`02-progressive.rs`](examples/02-progressive.rs) combines expressions, a trailing block value, and formatted printing.
- [`03-engineering.rs`](examples/03-engineering.rs) separates user-facing `Display` output from `Debug` diagnostics.

Read the theory first, then compile and run each example. Remove a semicolon, change `{}` to `{:?}`, or turn a trailing expression into a statement, and read the compiler or the printed result.

## Common mistakes

- **Using a statement where a value is required.** `let` does not produce a value. A block or other expression is required on the right-hand side of a later binding.
- **Adding a semicolon to a trailing expression.** The semicolon discards the value. A block or function that needed that value then produces `()`.
- **Expecting a custom type to print with `{}`.** User-defined types do not implement `Display` by default. `{:?}` works after `#[derive(Debug)]`.
- **Passing a runtime `String` as the format string.** The format string must be a literal so the compiler can check it.
- **Omitting a format argument, or leaving an unused argument.** Both are compile-time errors.
- **Using a keyword as an ordinary name.** `fn match()` does not compile. Choose another name, or use a raw identifier when the spelling is required.
- **Treating comments as documentation.** `//` stays in the source. Public API documentation uses `///` or `//!`, as covered in 00.07.
- **Using `println!` for every diagnostic.** Standard output is the program’s primary output. `eprintln!` and `dbg!` write to standard error.

## Engineering applications

The syntax rules show up in ordinary program structure:

- A function body, a match arm, and a nested block all use the same statement-and-expression rules, so returned values stay consistent.
- rustfmt keeps layout uniform, so review can focus on names, values, and control flow.
- Format strings are checked at compile time, so a broken log line fails the build.
- `Display` is the form shown to a user or written to a report. `Debug` is the form used while diagnosing a value.
- Keywords stay reserved, so source remains parseable as the language grows.

`rs-runframe` already uses this surface: `fn main` is a block, `println!` writes the status line, and the library returns a string value. Later Chapter 01 work adds variables, types, and control flow on top of the same syntax.

## Summary

- Statements perform declarations or discard an expression’s value. Expressions produce values.
- A block is an expression. Its value is the trailing expression, or `()` when that expression is absent.
- A semicolon turns an expression into a statement and discards the value.
- Ordinary comments use `//` and `/* */`. Keywords cannot be ordinary identifiers unless they are weak keywords outside their special context, or raw identifiers.
- rustfmt applies the community layout. Formatting and validity are separate checks.
- `println!` and the related macros format text with a compile-time-checked format string.
- `{}` requires `Display`. `{:?}` requires `Debug`. `Display` is user-facing. `Debug` is diagnostic and can be derived.
