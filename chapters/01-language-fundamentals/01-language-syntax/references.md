# 01.01 - References

These sources support the language-syntax lesson. Study [`theory.md`](theory.md) and [`examples/`](examples/) first, then use the cited sections for original wording and further depth.

Citation rules are defined in [references-policy.md](../../../docs/references-policy.md). Catalog entries live in [`resources/`](../../../resources/).

## Official documentation

The Rust Programming Language, "Hello, World!", section "The Anatomy of a Rust Program"
https://doc.rust-lang.org/book/ch01-02-hello-world.html
Used for `fn main`, `println!` as a macro, the `!` marker, and the semicolon that ends a statement.

The Rust Programming Language, "Functions", sections "Statements and Expressions" and "Functions with Return Values"
https://doc.rust-lang.org/book/ch03-03-how-functions-work.html
Used for statements versus expressions, block values, trailing expressions, and the type error that appears when a trailing expression is turned into a statement.

The Rust Programming Language, "An Example Program Using Structs", section "Adding Functionality with Derived Traits"
https://doc.rust-lang.org/book/ch05-02-example-structs.html
Used for `Display` versus `Debug`, `{:?}`, `{:#?}`, `#[derive(Debug)]`, and `dbg!`.

The Rust Programming Language, Appendix A, "Keywords", including "Raw Identifiers"
https://doc.rust-lang.org/book/appendix-01-keywords.html
Used for the keyword lists and for `r#match` as a raw identifier.

The Rust Programming Language, Appendix B, "Operators and Symbols", tables "Stand-alone Syntax", "Comments", and "Curly Brackets"
https://doc.rust-lang.org/book/appendix-02-operators.html
Used for the semicolon, comment sigils, and `{...}` as a block expression.

The Rust Reference, "Identifiers", section "Raw identifiers"
https://doc.rust-lang.org/reference/identifiers.html
Used for identifier rules, the `r#` prefix, and the keywords that cannot be raw identifiers.

The Rust Reference, "Keywords", sections "Strict keywords", "Reserved keywords", and "Weak keywords"
https://doc.rust-lang.org/reference/keywords.html
Used for the three keyword groups, including `gen` as a 2024 reserved keyword.

The Rust Reference, "Comments", sections "Non-doc comments" and "Doc comments"
https://doc.rust-lang.org/reference/comments.html
Used for `//`, nested `/* */`, and the distinction from documentation comments.

The Rust Reference, "Statements", sections "Declaration statements" and "Expression statements"
https://doc.rust-lang.org/reference/statements.html
Used for `let` statements, item declarations, expression statements, and the semicolon rule.

The Rust Reference, "Expressions"
https://doc.rust-lang.org/reference/expressions.html
Used for the rule that an expression produces a value, and for the expression forms named in the overview.

The Rust Reference, "Block expressions"
https://doc.rust-lang.org/reference/expressions/block-expr.html
Used for block syntax, sequential evaluation, trailing operands, and the unit value of a block with no trailing expression.

The Standard Library, module `std::fmt`, sections "Usage", "Positional parameters", "Named parameters", and "Formatting Parameters"
https://doc.rust-lang.org/std/fmt/
Used for format strings, `{}`, `{:?}`, `{:#?}`, width, precision, and numeric bases.

The Standard Library, trait `std::fmt::Display`
https://doc.rust-lang.org/std/fmt/trait.Display.html
Used for user-facing `{}` formatting and the fact that `Display` cannot be derived.

The Standard Library, trait `std::fmt::Debug`
https://doc.rust-lang.org/std/fmt/trait.Debug.html
Used for programmer-facing `?` formatting, derived `Debug`, and pretty-printing with `#?`.

The Standard Library, macro `println!`
https://doc.rust-lang.org/std/macro.println.html
Used for stdout output with a newline and for captured `{name}` placeholders.

The Standard Library, macro `print!`
https://doc.rust-lang.org/std/macro.print.html
Used for stdout output without an added newline.

The Standard Library, macro `eprintln!`
https://doc.rust-lang.org/std/macro.eprintln.html
Used for diagnostic output on stderr.

The Standard Library, macro `format!`
https://doc.rust-lang.org/std/macro.format.html
Used for building a `String` with the same format language as `println!`.

The Standard Library, macro `dbg!`
https://doc.rust-lang.org/std/macro.dbg.html
Used for Debug output with file and line information on stderr, and for returning the inspected value.

Rust By Example, "Comments"
https://doc.rust-lang.org/rust-by-example/hello/comment.html
Used as a second official view of line comments, block comments, and documentation comments.

Rust By Example, "Formatted print"
https://doc.rust-lang.org/rust-by-example/hello/print.html
Used for `print!`, `println!`, `format!`, `eprint!`, `eprintln!`, and compile-time format checking.

Rust By Example, "Debug"
https://doc.rust-lang.org/rust-by-example/hello/print/print_debug.html
Used for `#[derive(Debug)]`, `{:?}`, and `{:#?}`.

The Rust Style Guide, "Introduction", sections "Indentation and line width" and "Comments"
https://doc.rust-lang.org/style-guide/
Used for four-space indentation, the 100-character line width, and comment style.

The Rust Style Guide, "Other style advice", sections "Expressions" and "Names"
https://doc.rust-lang.org/style-guide/advice.html
Used for expression-oriented style and for `snake_case` and `UpperCamelCase` naming.

The Cargo Book, "`cargo fmt`"
https://doc.rust-lang.org/cargo/commands/cargo-fmt.html
Used for formatting package sources with rustfmt.

## Books

Programming Rust, 2nd Edition, Chapter 2, "A Tour of Rust", section "Rust Functions"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch02.html
Used for the basic shape of a Rust function, `let` statements, macro invocations, and comments.

Programming Rust, 2nd Edition, Chapter 6, "Expressions"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch06.html
Used for Rust as an expression-oriented language.

## External resources

Rust Playground
https://play.rust-lang.org/
Used to compile and run the small programs in this subchapter.
