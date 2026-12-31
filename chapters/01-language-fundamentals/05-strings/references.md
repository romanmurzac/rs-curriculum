# 01.05 - References

These sources support the strings lesson. Study [`theory.md`](theory.md) and [`examples/`](examples/) first, then use the cited sections for original wording and further depth.

Citation rules are defined in [references-policy.md](../../../docs/references-policy.md). Catalog entries live in [`resources/`](../../../resources/).

## Official documentation

The Rust Programming Language, "Storing UTF-8 Encoded Text with Strings", sections "Defining Strings", "Creating a New String", "Updating a String", "Indexing into Strings", "Internal Representation", "Bytes, Scalar Values, and Grapheme Clusters", "Slicing Strings", and "Iterating Over Strings"
https://doc.rust-lang.org/book/ch08-02-strings.html
Used for `str` and `String`, `String::from` and `to_string`, `push` and `push_str`, concatenation with `+` and `format!`, the rejection of integer indexing, `len` as a byte count, UTF-8 bytes versus scalar values versus grapheme clusters, range slices, and `chars` and `bytes`.

The Rust Programming Language, "The Slice Type", sections "String Slices" and "String Literals as Slices"
https://doc.rust-lang.org/book/ch04-03-slices.html
Used for `&str` views of a `String`, range indexes such as `&s[0..5]`, `&s[..]`, the character-boundary rule, and the `&'static str` type of a string literal. Functions that take `&str` are taught in 01.08.

The Rust Programming Language, Appendix A, "Keywords", section "Raw Identifiers"
https://doc.rust-lang.org/book/appendix-01-keywords.html
Used for `r#match` as a raw identifier and for the distinction between a keyword and a raw identifier name.

The Rust Reference, "Types"
https://doc.rust-lang.org/reference/types.html
Used for `str` as a primitive type.

The Rust Reference, "String slice type"
https://doc.rust-lang.org/reference/types/str.html
Used for unsized `str`, `&str`, the same layout as `&[u8]`, and the UTF-8 invariant assumed by `str` methods.

The Rust Reference, "Literal expressions", sections "Escapes", "String literal expressions", and "Byte string literal expressions"
https://doc.rust-lang.org/reference/expressions/literal-expr.html
Used for simple, 7-bit, Unicode, and continuation escapes, `&'static str` string literals, raw strings that keep the literal content, and byte strings of type `&'static [u8; N]`.

The Rust Reference, "Tokens", sections "String literals", "Raw string literals", "Byte string literals", and "Raw byte string literals"
https://doc.rust-lang.org/reference/tokens.html
Used for the lexer forms of ordinary strings, `r"..."` and `r#"..."#`, `b"..."`, and `br"..."`, including the 255-hash limit and the ban on `U+000D` inside a string literal.

The Rust Reference, "Identifiers", section "Raw identifiers"
https://doc.rust-lang.org/reference/identifiers.html
Used for the `r#` prefix, the rule that the prefix is not part of the name, and the reserved names `r#self`, `r#Self`, `r#super`, `r#crate`, and `r#_`.

The Standard Library, primitive `str`, including `len`, `as_bytes`, `chars`, `bytes`, `get`, `is_char_boundary`, `contains`, `trim`, and `from_utf8`
https://doc.rust-lang.org/std/primitive.str.html
Used for string slices, the `&'static str` type of a literal, `len` in bytes, UTF-8 views, range slicing, `get` returning `Option`, and conversion from `&[u8]`.

The Standard Library, `std::string::String`, including `as_str`, `push`, `push_str`, `from_utf8`, and the "UTF-8" section
https://doc.rust-lang.org/std/string/struct.String.html
Used for the owned growable UTF-8 string, viewing a `String` as `&str`, appending a `char` or a `&str`, range slicing, and `String::from_utf8`.

The Standard Library, module `std::str`, including `from_utf8`
https://doc.rust-lang.org/std/str/
Used for utilities of the `str` primitive type and for the checked conversion from a byte slice to `&str`.

The Standard Library, module `std::string`
https://doc.rust-lang.org/std/string/
Used for `String`, `ToString`, and creation with `to_string` or `String::from`.

The Standard Library, function `std::str::from_utf8`
https://doc.rust-lang.org/std/str/fn.from_utf8.html
Used for `Result<&str, Utf8Error>` and for converting a stack-allocated `[u8; N]` after a UTF-8 check.

The Standard Library, `std::str::Utf8Error`, including `valid_up_to` and `error_len`
https://doc.rust-lang.org/std/str/struct.Utf8Error.html
Used for the error returned when bytes are not valid UTF-8.

The Standard Library, `std::string::FromUtf8Error`
https://doc.rust-lang.org/std/string/struct.FromUtf8Error.html
Used for the error returned by `String::from_utf8`.

The Standard Library, enum `std::option::Option`
https://doc.rust-lang.org/std/option/enum.Option.html
Used for the `Some` and `None` results of `get`, `chars().nth`, and `bytes().nth`.

The Standard Library, enum `std::result::Result`
https://doc.rust-lang.org/std/result/enum.Result.html
Used for the `Ok` and `Err` results of `from_utf8`. Handling `Result` in depth is taught in Chapter 03.

The Standard Library, macro `format!`
https://doc.rust-lang.org/std/macro.format.html
Used for building a `String` from values without consuming the source bindings.

The Standard Library, module `std::fmt`, section "Named parameters"
https://doc.rust-lang.org/std/fmt/
Used for captured placeholders such as `{match}` when the binding is named with a raw identifier.

Rust By Example, "Strings", including "Literals and escapes"
https://doc.rust-lang.org/rust-by-example/std/str.html
Used for `String` and `&str`, `push` and `push_str`, `trim` and `replace`, Unicode and hexadecimal escapes, raw strings, byte strings, the rejection of `\u{...}` in a byte string, and `str::from_utf8`.

The rustc book, "Warn-by-default lints", section "`invalid_from_utf8`"
https://doc.rust-lang.org/rustc/lints/listing/warn-by-default.html
Used for the warning on a `from_utf8` call whose input is known at compile time to be invalid UTF-8.

rustc error codes, "E0277"
https://doc.rust-lang.org/error_codes/E0277.html
Used for a missing trait implementation, including `str` indexed by an integer.

## Books

Programming Rust, 2nd Edition, Chapter 3, "Fundamental Types", sections "String Types", "String Literals", "Byte Strings", "Strings in Memory", and "String"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch03.html
Used for string and byte-string literals, the in-memory form of `str` and `String`, and `String` as owned UTF-8 text.

Programming Rust, 2nd Edition, Chapter 17, "Strings and Text", sections "UTF-8", "String and str", "Simple Inspection", "Accessing Text as UTF-8", and "Producing Text from UTF-8 Data"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch17.html
Used for UTF-8 length, byte-range slicing, character boundaries, and conversion between bytes and text.

Rust in Action, Chapter 2, "Language foundations", sections "Creating grep-lite" and "Navigating Rust's rich collection of string types"
https://www.rustinaction.com/
Used for `String` versus `&str`, string literals as `&'static str`, and `contains` on a line of text.

## External resources

Rust Playground
https://play.rust-lang.org/
Used to compile and run the small programs in this subchapter.
