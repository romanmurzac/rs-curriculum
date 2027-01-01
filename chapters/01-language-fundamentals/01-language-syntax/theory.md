# Language syntax

## Introduction

Rust programs are built from tokens, comments, statements, and expressions. A crate is compiled from that source. If the source is valid Rust, the compiler produces a binary or a library. If the source is invalid, the compiler rejects it before a binary or library is produced. The language is expression-oriented: most constructs produce a value, and a function body is a block whose value is the function’s result unless an earlier `return` leaves first.

This subchapter covers statements, expressions, blocks, comments, formatting, a keywords overview, formatted printing, `Display`, and `Debug`. Chapter 00 used `println!` and `fn main` as part of the toolchain and Cargo workflow. Variables, primitive types, operators, control flow, and functions are taught in the later Chapter 01 subchapters. Traits, including custom `Display` and `Debug` implementations, are taught in Chapter 03. Documentation comments were introduced in 00.07. rustfmt was introduced in 00.05.

Chapter 00 established a runnable package. This subchapter explains the language surface of the source that package already contains, and the rules that make that source compile.

## Core theory

### Source, tokens, and identifiers

A Rust source file is UTF-8 text. UTF-8 is the character encoding the compiler requires so one source file can contain ASCII program text and Unicode characters in comments and string literals. A small program is a `.rs` file whose bytes are valid UTF-8. The compiler reads those bytes as the crate source. Source that is invalid UTF-8 is rejected before the crate is compiled as a Rust program. A reader of an invalid encoding should expect a compile-time failure that names an encoding problem.

A token is the smallest unit the compiler recognizes in that text. The compiler tokenizes the source into keywords, identifiers, literals, punctuation, and comments. The language needs tokens so a sequence of characters can be read as a program: a name, a number, a keyword, or punctuation. A small program such as `fn main() { println!("ready"); }` tokenizes into the keyword `fn`, the identifier `main`, parentheses, braces, the macro invocation, and the string literal.

Whitespace separates tokens. Spaces, tabs, and line breaks mark where one token ends and the next begins. Inside a string or character literal, whitespace is part of the literal’s content. A small program can place a statement on one line or wrap it across lines when the tokens remain the same. The compiler checks that every sequence of characters forms a valid token and that tokens appear in a legal order. An unknown character, an unclosed string, or a missing delimiter stops compilation before a binary is produced.

An identifier names a variable, function, type, module, or other item. The language needs identifiers so later code can refer to a named thing by spelling. A small program uses identifiers such as `main`, `count`, and `println`. By convention, functions and variables use `snake_case`. Types and traits use `UpperCamelCase`. Those conventions are style, and rustfmt leaves naming to the author. The language rule is that an identifier cannot be a strict or reserved keyword unless it is written as a raw identifier. The compiler checks that a name is a legal identifier. A strict keyword used as an ordinary name fails during lexing unless the name is written as a raw identifier.

```rust
fn r#match() {}
```

A raw identifier is an identifier prefixed with `r#`. The prefix lets a keyword be used as a name when the surrounding API requires that spelling. The language needs raw identifiers for interoperability with generated or foreign names. `r#match` is a raw identifier. A small program can declare `fn r#match() {}` when a keyword spelling is required. Ordinary names stay ordinary identifiers. The compiler accepts a keyword spelling only with the `r#` prefix. Writing `fn match() {}` fails because `match` is a strict keyword. Raw string literals are taught in 01.05 and are a separate literal form.

### Comments

A comment is source text that the compiler ignores as program text. The language needs comments so a person can leave a note in the source without changing the program. A small program can place a comment on its own line or after a statement. The compiler checks that a comment is well formed and then treats it as whitespace. An unterminated block comment fails compilation.

A line comment starts with `//` and continues to the end of the line:

```rust
// This line is ignored by the compiler.
let ready = true; // A trailing comment is also ignored.
```

The first line has no program effect. The second line still binds `ready`. A reader who expects a line comment to hide only part of a line should know that everything after `//` on that line is ignored.

A block comment starts with `/*` and ends with `*/`. Block comments can span lines and can nest:

```rust
/* A block comment
   can cover several lines.
   /* Nested block comments are valid. */
*/
```

Nesting means an inner `/* */` pair does not close the outer comment. A small program can wrap a multi-line note in a block comment. The compiler checks that every `/*` has a matching `*/`. A missing close leaves the rest of the file inside the comment and fails compilation.

Documentation comments use `///` and `//!`. 00.07 covered those forms, rustdoc, and doctests. 01.01 uses ordinary comments for notes in the source. API documentation still belongs in documentation comments. A reader who writes `//` for a public item should expect that text to stay in the source files and to stay out of `cargo doc` output.

The style guide prefers line comments, a space after `//`, and comments that are complete sentences. rustfmt may leave comment wrapping to the author. A formatted file can still contain a comment that wraps past the usual line width when the author left that wrap in place.

### Keywords overview

A keyword is a reserved word with a special meaning. The language needs keywords so the parser can recognize constructs such as a function, a binding, or a return without guessing from surrounding names. A small program uses keywords such as `fn`, `let`, `true`, and `return`. The compiler recognizes keywords during lexing. A strict keyword used as a function name fails unless it is written as a raw identifier.

Rust divides keywords into three groups.

**Strict keywords** can appear only in their language roles. They cannot be used as ordinary identifiers. The current stable set includes:

`as`, `async`, `await`, `break`, `const`, `continue`, `crate`, `dyn`, `else`, `enum`, `extern`, `false`, `fn`, `for`, `if`, `impl`, `in`, `let`, `loop`, `match`, `mod`, `move`, `mut`, `pub`, `ref`, `return`, `self`, `Self`, `static`, `struct`, `super`, `trait`, `true`, `type`, `unsafe`, `use`, `where`, `while`, and `_`.

A small program uses `let` to bind a name and `fn` to declare a function. The compiler treats those spellings as keywords in every context. Writing `let let = 3;` fails because the second `let` is a strict keyword in an identifier position.

**Reserved keywords** are unused today and forbidden as identifiers so later language versions can adopt them. They include `abstract`, `become`, `box`, `do`, `final`, `gen`, `macro`, `override`, `priv`, `try`, `typeof`, `unsized`, `virtual`, and `yield`. Edition 2024 added `gen` to this reserved set. A small program that names a local `yield` fails compilation. The compiler rejects a reserved keyword in an identifier position on current stable Rust.

**Weak keywords** have special meaning only in certain contexts. `union`, `macro_rules`, `raw`, `safe`, and `'static` belong to this group. `union` is a keyword when it declares a union. Outside that context it can be an ordinary identifier. A small program can bind a local named `union` when it is not declaring a union. The compiler accepts that identifier. Declaring `union Flags { ... }` uses `union` in its special role.

Each later subchapter introduces the keywords it needs. 01.01 needs enough of this list to read source and to avoid naming collisions. `fn`, `let`, `true`, `false`, and `return` appear in the examples here. `if`, `match`, `struct`, and `trait` are named only so the overview is complete.

### Statements and expressions

A statement performs an action. An expression produces a value. The language needs both so a program can declare names, run effects, and compute results. A small program mixes statements that set up names with expressions that compute values. The compiler checks that each construct appears in a legal position: a statement where a statement is allowed, and an expression where a value is required.

Rust has two kinds of statement: declaration statements and expression statements.

A declaration statement introduces a name. A `let` statement binds a local name. An item declaration, such as `fn`, introduces an item. 01.02 teaches `let` bindings in depth. 01.08 teaches functions. The syntax fact that matters now is that a declaration is a statement. It does not itself produce a value that another expression can consume. A small program writes `let count = 3;` to introduce `count`. The compiler accepts that statement in statement position. Using a declaration where a value is required fails compilation.

```rust
let count = 3;
```

An expression always produces a value. It may also have effects, such as printing or calling a function. Literals, paths, calls, macros, operators, and blocks are expressions. The language needs expressions so a program can compute a result and pass that result to a binding, a call, or a return. A small program writes `2 + 3` as an expression whose value is `5`. The compiler checks the types of the expression. A type mismatch is a compile-time error.

An expression statement evaluates an expression and discards the result. A semicolon turns an expression into an expression statement:

```rust
println!("ready");
```

`println!("ready")` is an expression. The semicolon makes it a statement. The discarded value is `()`, the unit value, because printing produces no useful result for the surrounding code. A small program uses this form when the effect, such as writing a line, is the purpose of the line. The compiler accepts the discarded value. A reader who expected the print to produce a useful value should look for `format!` when a `String` is required.

The unit value `()` is the one value of the unit type, also written `()`. Expressions that have no other result produce unit. Later 01.04 names the unit type as the empty tuple. The fact that matters now is that a discarded print, an assignment, and a block with no trailing expression all produce `()`.

A statement cannot be used where a value is required:

```rust
// This does not compile: `let` is a statement, and a value position needs an expression.
// let value = (let count = 3);
```

The compiler rejects a statement in an expression position. A reader should expect a parse or syntax error and should rewrite the right-hand side as an expression or a block that produces a value.

Assignment in Rust is an expression that produces `()`. The assigned value stays in the place that received it. Chained assignment of the C form `a = b = 1` is absent from the Rust pattern. A small program writes `count = 4;` as a statement when `count` is mutable. The compiler checks mutability in 01.02. The expression fact is that assignment yields `()`. A reader who writes `a = b = 1` with integer bindings should expect a type mismatch, because `b = 1` produces `()` and `a` cannot store `()`.

### Blocks

A block is an expression written with braces. It contains any number of statements and an optional final expression:

```rust
let total = {
    let left = 2;
    let right = 3;
    left + right
};
```

The language needs blocks so a sequence of statements can produce one value and so a nested region can introduce local names. A small program binds `total` to the value of a block. The block evaluates its statements in order. If a final expression is present, the block’s value is that expression’s value. If no final expression is present, the block’s value is `()`. Adding a semicolon after `left + right` would make that line a statement, and the block would then evaluate to `()`. The compiler checks that the block’s value matches the type required by the surrounding code. A reader who adds that semicolon should expect the binding of `total` to receive `()` or a type mismatch if an integer was required.

A function body is a block. When 01.08 covers return values, the same rule applies: the last expression of the body is the returned value when its type matches the declared return type. A small program can write `fn answer() -> i32 { 42 }` and return `42` from the trailing expression. The compiler checks that the body type matches the declared return type.

Blocks also create a scope. A name declared inside a block is visible from its declaration to the end of that block. Nested blocks can declare names that hide outer names for the duration of the inner block. Shadowing is taught with variables in 01.02. A small program can declare `let left = 2;` inside the block and use `left` only until the block ends. The compiler rejects a use of `left` after the block ends.

### Expressions that the rest of Chapter 01 will fill in

Several expression forms are used here only as syntax. Each form still produces a value.

- A literal such as `3`, `true`, or `"ready"` is an expression. The compiler gives the literal a type. Primitive literals are taught in 01.03.
- A path such as `count` is an expression that reads a name. The compiler checks that the name is in scope. 01.02 teaches bindings.
- A call such as `status()` is an expression. Functions are taught in 01.08.
- A macro invocation such as `println!("ready")` is an expression. Format checking is taught in this subchapter.
- Parentheses group an expression: `(1 + 2)`. The compiler evaluates the grouped expression as one value.
- `if`, `match`, and loops are expressions. 01.07 and 01.09 teach them.

Operators are taught in 01.06. The examples in this subchapter use `+` only as a small expression whose value a block can return.

### Formatting the source

Source formatting is the layout of tokens: indentation, line breaks, and brace placement. The language still accepts many layouts. The community style exists so a reader can scan structure without first mentally reindenting the file. Rust source has a community style: four-space indentation, a 100-character line width, trailing commas in multiline lists, and braces placed according to rustfmt. 00.05 introduced `cargo fmt`. 01.01 treats that formatted layout as the readable form of the syntax.

A small program is formatted with `cargo fmt` before review. Formatting is a separate check from language validity. An unformatted file can still compile. A formatted file can still be invalid. Daily work formats first, then asks the compiler whether the source is valid. A reader who runs only `cargo fmt` should still run `cargo check` before treating the crate as valid.

### Formatted printing

`println!` writes a line to standard output. It is a macro. A macro is a compile-time expansion of source text. The `!` marks a macro invocation. A function call uses the name without `!`. The language needs macros such as `println!` so a format string can be checked before the program runs. A small program writes `println!("ready");` to print a line. The compiler checks the format string and the arguments during compilation. Printing itself happens at runtime, after a successful compile.

```rust
println!("ready");
println!("count = {}", 3);
println!("count = {count}", count = 3);
```

The first argument is a format string and must be a string literal. Later arguments fill the placeholders. `{}` uses `Display`. `{:?}` uses `Debug`. `{name}` reads a named argument or a variable of that name in the current scope. A small program can write `println!("count = {count}");` when `count` is a binding in scope. The compiler rejects a format string that does not match its arguments. A missing argument, an extra argument, or a placeholder whose type does not implement the requested formatting trait is a compile-time error. A reader who passes a runtime `String` as the format string should expect a compile-time error, because the format string must be a literal so the compiler can check it.

Related macros use the same format language:

| Macro | Destination | Newline |
|---|---|---|
| `print!` | standard output | no |
| `println!` | standard output | yes |
| `eprint!` | standard error | no |
| `eprintln!` | standard error | yes |
| `format!` | a `String` | no |

`format!` returns the formatted text. The related print macros write that text to a stream. `eprintln!` is the usual choice for diagnostic messages, so program output and error output stay separate. A small program can write a status line with `println!` and a diagnostic line with `eprintln!`. The compiler applies the same format checks to each of these macros.

A literal brace in a format string is written twice: `{{` or `}}`. A small program that must print `{` writes `"{{"` in the format string. A single unescaped brace is treated as the start of a placeholder and fails compilation when the placeholder is incomplete.

Width, alignment, precision, and numeric bases are format parameters after a colon:

```rust
println!("{:>5}", 3);
println!("{:.2}", 3.14159);
println!("{:x}", 255);
```

Those parameters are enough for ordinary output. The full list lives in `std::fmt`. Numeric types themselves are taught in 01.03. A small program uses `{:>5}` to pad a value to width 5, `{:.2}` to print two digits after the decimal point, and `{:x}` to print an integer in hexadecimal. The compiler still requires the value type to implement the requested format trait.

### `Display` and `Debug`

`Display` is the user-facing formatting trait. A trait is a contract a type can implement. `{}` asks a value to format itself for a person reading program output. Integers, booleans, characters, and string types implement `Display`. The language needs `Display` so user-facing output has a deliberate form. A small program writes `println!("{}", 3);` and prints `3`. The compiler requires `Display` for `{}`. A type that lacks `Display` fails compilation when formatted with `{}`.

`Debug` is the programmer-facing formatting trait. `{:?}` asks for a diagnostic representation. `{:#?}` asks for the pretty-printed form, with line breaks and indentation. `Debug` can be derived for many user-defined types:

```rust
#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}
```

`Display` cannot be derived. A custom type implements `Display` only when there is a deliberate user-facing form. Implementing either trait is a Chapter 03 topic. 01.01 uses the traits as formatting contracts: `{}` requires `Display`, `{:?}` requires `Debug`. A reader who formats a custom type with `{}` should expect a compile-time error until that type implements `Display`. `{:?}` works after `#[derive(Debug)]`.

`dbg!` prints a file name, line number, expression, and `Debug` value to standard error, then returns the value. It is a development aid. A program’s intended output still uses `println!` or a related print macro. A small program can write `let count = dbg!(2 + 3);` and then use `count`. The compiler requires the inspected value to implement `Debug`.

```rust
let count = dbg!(2 + 3);
```

A type that implements `Display` also gains `to_string()`, which produces a `String` using the same user-facing form. A small program can call `3.to_string()` to obtain `"3"`. The compiler requires `Display` for `to_string()`.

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

`rs-runframe` prints the application name in 01.01. The binary uses `fn main` as a block, `println!` as a formatted print, and the crate layout from Chapter 00. That print is the current project step and produces tag `v1.1.0`.

## Summary

- Statements perform declarations or discard an expression’s value. Expressions produce values.
- A block is an expression. Its value is the trailing expression, or `()` when that expression is absent.
- A semicolon turns an expression into a statement and discards the value.
- Ordinary comments use `//` and `/* */`. Keywords cannot be ordinary identifiers unless they are weak keywords outside their special context, or raw identifiers.
- rustfmt applies the community layout. Formatting and validity are separate checks.
- `println!` and the related macros format text with a compile-time-checked format string.
- `{}` requires `Display`. `{:?}` requires `Debug`. `Display` is user-facing. `Debug` is diagnostic and can be derived.
