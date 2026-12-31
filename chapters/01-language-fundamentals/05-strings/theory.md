# Strings

## Introduction

A string is text. Rust stores text as UTF-8 bytes and keeps two related types for it. `str` is the primitive string slice. `&str` is a view of UTF-8 bytes that already exist. `String` is the owned, growable string from the standard library. Both types guarantee valid UTF-8. That guarantee makes indexing, slicing, and conversion follow UTF-8 rules rather than treating text as an ordinary array of characters.

This subchapter covers `str`, `String`, string literals, UTF-8, string operations, raw strings, byte strings, and raw identifiers. Chapter 01.03 introduced `char` as one Unicode scalar value and `b'A'` as a `u8`. Chapter 01.04 introduced slices, ranges, and indexing of arrays. Chapter 01.01 introduced identifiers, keywords, formatted printing, and a first mention of raw identifiers. Pattern matching is taught in 01.09. Growable collections, including `Vec`, are taught in 01.10. `for` loops are taught in 01.07. Functions that take `&str` are taught in 01.08. Ownership of `String` is taught in Chapter 02. `Result` as an error-handling type is taught in Chapter 03. Unsafe UTF-8 conversion and C strings belong with Chapter 07.

Chapter 01.04 used slices of numbers. This subchapter explains the string types, the UTF-8 rules those slices follow, and the literal forms used to write text and bytes.

## Core theory

### `str` and `String`

`str` is a dynamically sized type. A program uses it through a pointer, most often `&str`. A `&str` stores a pointer to UTF-8 bytes and a length in bytes. The layout of `&str` matches the layout of `&[u8]`. The extra rule is the UTF-8 invariant: a `str` is always valid UTF-8.

```rust
let greeting: &str = "Hello, world!";
```

A string literal has type `&'static str`. The bytes live in the compiled program and remain valid for the whole run.

`String` is the owned string type. It stores UTF-8 bytes in a heap-allocated buffer, can grow, and is not null-terminated. `String` and `&str` are both UTF-8 text. A `String` owns its buffer. A `&str` views bytes owned by a literal, a `String`, or another UTF-8 source.

```rust
let owned = String::from("Hello, world!");
let viewed = owned.as_str();
```

`String::from` and `"Hello, world!".to_string()` both create a `String` from a literal. `as_str` returns a `&str` view of the `String`. Methods defined on `str` also work on `String`.

`&mut str` is a mutable string slice. It can change UTF-8 bytes in place when the resulting text remains valid UTF-8.

### UTF-8

UTF-8 encodes each Unicode scalar value as one to four bytes. ASCII letters occupy one byte. Many other characters occupy two or more bytes.

```rust
let ascii = "Hola";
let cyrillic = "Здравствуйте";
```

`ascii.len()` is `4`. `cyrillic.len()` is `24`, because each of those twelve letters occupies two UTF-8 bytes. `len` returns the byte length. It is not always the count a person would call the length of the text.

Three views of the same string matter:

- Bytes are the `u8` values stored in memory.
- Unicode scalar values are the `char` values in the text.
- Grapheme clusters are the units a person often calls letters. A letter plus a combining mark can be one grapheme cluster and several `char` values.

`"नमस्ते"` occupies 18 UTF-8 bytes and six `char` values. A person reading Devanagari sees four letters. The standard library iterates bytes and `char` values. Grapheme clusters need a crate outside the standard library.

`chars` yields `char` values. `bytes` yields `u8` values. `chars().count()` is the scalar-value count. `chars().nth(0)` is the first `char`, wrapped in `Option`. Iteration with `for` is taught in 01.07. The string fact that matters now is that a byte index and a `char` index can name different positions.

### String literals

A string literal is written in double quotes. Escapes begin with `\`:

```rust
let quote = "say \"hi\"";
let path_hint = "line\nbreak";
let letter = "\u{211D}";
```

The usual simple escapes are `\0`, `\t`, `\n`, `\r`, `\"`, `\'`, and `\\`. `\x52` writes a 7-bit value as two hexadecimal digits. `\u{211D}` writes a Unicode scalar value. A backslash immediately before a line break continues the string and skips the following whitespace.

A string literal may span lines. The character `U+000D` (CR) is not allowed inside the literal. The represented text is stored as UTF-8.

### Raw strings

A raw string literal starts with `r` and does not process escapes:

```rust
let raw = r"Escapes stay literal: \n \u{211D}";
let quoted = r#"And then I said: "There is no escape!""#;
let hashed = r##"A string with "# in it."##;
```

`r"..."` is the form with no hashes. When the text itself contains `"`, the literal uses matching hashes: `r#"..."#`, `r##"..."##`, and so on, up to 255 hashes. The closing delimiter is `"` followed by the same number of hashes. The represented string is exactly the content between the delimiters.

Raw strings and raw identifiers both use `r`, and they name different things. `r"match"` is a string. `r#match` is an identifier.

### Byte strings

A byte string literal starts with `b` and produces bytes rather than text:

```rust
let bytes: &[u8; 5] = b"hello";
```

The type of `b"hello"` is `&'static [u8; 5]`. A non-raw byte string accepts ASCII text and byte escapes such as `\xFF`. Unicode escapes are rejected: `b"\u{211D}"` does not compile.

A raw byte string starts with `br` and follows the same hash rules as a raw string. `br"\n"` contains a backslash and the letter `n`.

Byte strings can hold data that is not UTF-8. Converting those bytes to `str` is a checked operation.

### String slices

A string slice is a `&str` view of part of a string. Range syntax from 01.04 selects the bytes:

```rust
let s = String::from("hello world");
let hello = &s[0..5];
let world = &s[6..11];
```

`hello` is `"hello"`. The range uses byte indexes. `0..5` starts at byte `0` and stops before byte `5`. `&s[..]` views the whole string. `&s[..5]` starts at `0`. `&s[6..]` continues through the last byte.

Slice indexes must fall on UTF-8 character boundaries. `&"Здравствуйте"[0..4]` is `"Зд"`, because each of those letters occupies two bytes. `&"Здравствуйте"[0..1]` panics, because byte `1` sits inside the first letter.

`get` performs the same slice and returns `Option`. A valid range on character boundaries produces `Some` of a `&str`. A range that is out of bounds or splits a character produces `None`.

A string slice borrows the bytes it views. Changing the source `String` while the slice is still in use is rejected by the borrow checker. Those rules are taught in Chapter 02.

### String operations

A `String` can grow:

```rust
let mut s = String::from("foo");
s.push_str("bar");
s.push('!');
```

`push_str` appends a `&str`. `push` appends one `char`. After those calls, `s` is `"foobar!"`.

`+` concatenates a `String` with a `&str` and produces a new `String`. The left-hand `String` is moved into that operation. `format!` builds a `String` from values and leaves the source bindings usable. `format!` was introduced in 01.01. The general `+` operator is taught in 01.06.

Useful read-only operations on `str` and `String` include:

- `len` returns the byte length.
- `is_empty` reports whether the byte length is zero.
- `contains` reports whether a substring is present.
- `starts_with` and `ends_with` test a prefix or suffix.
- `trim` returns a `&str` with surrounding whitespace removed.
- `replace` returns a new `String` with matches substituted.
- `as_bytes` returns the UTF-8 bytes as `&[u8]`.
- `is_char_boundary` reports whether a byte index starts a character.

`trim` and string slices view existing bytes. `replace` and `to_string` allocate a new `String`.

### Indexing

A string is indexed by a range of `usize`, not by a single integer. `"hi"[0]` does not compile. The compiler reports `E0277`: `str` cannot be indexed by an integer, and string indices are ranges of `usize`. The same error appears for `String`.

The missing integer index is intentional. A constant-time lookup can return a byte. A person asking for the first character usually wants a `char`. Walking to the nth `char` is not constant time. `chars().nth(n)` and `bytes().nth(n)` name the view the program wants.

### Converting bytes to text

`str::from_utf8` converts a `&[u8]` into `Result<&str, Utf8Error>`:

```rust
let ok = str::from_utf8(b"hello");
let bad = str::from_utf8(&[0xff, 0xfe]);
```

`ok` is `Ok("hello")`. `bad` is `Err`. `Utf8Error` reports how far the input was valid UTF-8. `String::from_utf8` performs the same check on an owned byte buffer and produces `Result<String, FromUtf8Error>`. Handling `Result` in depth is a Chapter 03 topic. The conversion rule is already in force: bytes become text only after a UTF-8 check succeeds.

`from_utf8_unchecked` skips that check and requires `unsafe`. It belongs with Chapter 07.

### Raw identifiers

A raw identifier is an identifier prefixed with `r#`. The prefix is not part of the name. `r#match` names `match`.

```rust
let r#match = 3;
println!("{}", r#match);
```

A raw identifier may be a strict or reserved keyword. These names cannot be raw identifiers: `r#self`, `r#Self`, `r#super`, `r#crate`, and `r#_`.

Format strings accept keywords without the `r#` prefix. `println!("{match}")` prints a binding named `r#match`. `println!("{r#match}")` is rejected, because raw identifiers are not supported inside a format string.

Raw identifiers exist for interoperability, when an external API requires a keyword spelling. Ordinary names stay ordinary identifiers. Raw strings are a separate literal form.

## Syntax and semantics

A string value can be written as a literal, converted to `String`, viewed as `&str`, and sliced by a byte range:

```rust
let literal: &str = "records";
let owned = String::from(literal);
let view = owned.as_str();
let prefix = &view[0..6];
```

The compiler rejects integer indexing of `str` or `String` with `E0277`. It rejects a Unicode escape in a byte string. It rejects a reserved raw identifier such as `r#self`. It rejects a raw identifier inside a format-string placeholder. A slice that splits a UTF-8 character panics at runtime. `from_utf8` returns `Err` for invalid bytes. A call to `from_utf8` with a compile-time invalid literal also produces the `invalid_from_utf8` warning.

Useful commands while studying strings:

```console
cargo fmt
cargo check
cargo run
```

Index a string with an integer, slice through the middle of a multi-byte character, write `b"\u{211D}"`, or convert `&[0xff, 0xfe]` with `from_utf8`, then read the compiler or the runtime result.

## Code examples

The examples for this subchapter live in [`examples/`](examples/).

- [`01-minimal.rs`](examples/01-minimal.rs) binds a string literal and a `String`, then prints both.
- [`02-progressive.rs`](examples/02-progressive.rs) combines UTF-8 length, string slices, raw strings, and byte strings with the types from 01.03 and 01.04.
- [`03-engineering.rs`](examples/03-engineering.rs) trims a record label, views a prefix as `&str`, and checks a byte buffer with `from_utf8`.

Read the theory first, then compile and run each example. Index a string with `s[0]`, replace a raw string with an ordinary string that contains unescaped quotes, slice `"Здравствуйте"` at `0..1`, or pass invalid bytes to `from_utf8`, and read the result.

## Common mistakes

- **Indexing a string with an integer.** `s[0]` is rejected. Use a byte range on character boundaries, or `chars().nth` and `bytes().nth` for one scalar value or one byte.
- **Treating `len` as a character count.** `len` counts bytes. `"Здравствуйте".len()` is `24`. `chars().count()` is `12`.
- **Slicing through a multi-byte character.** The range ends must be character boundaries. `get` returns `None` when the range is invalid.
- **Writing unescaped quotes in an ordinary string.** `"say "hi""` does not lex as one string. Escape the quotes, or use `r#"say "hi""#`.
- **Expecting a raw string to process escapes.** `r"\n"` is a backslash followed by `n`. Use an ordinary string when `\n` should become a line break.
- **Treating a byte string as `&str`.** `b"hello"` has type `&[u8; 5]`. Convert with `from_utf8` when the bytes must become text.
- **Putting a Unicode escape in a byte string.** `b"\u{211D}"` does not compile. Write UTF-8 text in an ordinary string, or write the UTF-8 bytes explicitly.
- **Using a reserved raw identifier.** `r#self`, `r#Self`, `r#super`, `r#crate`, and `r#_` are rejected.
- **Writing `r#match` inside a format placeholder.** Format strings already accept keywords. Print with `{match}` or with `println!("{}", r#match)`.
- **Assuming every language’s “character” is one `char`.** A `char` is one Unicode scalar value. A grapheme cluster can contain several scalar values.
- **Keeping a string slice and then changing the source `String`.** A slice borrows the bytes it views. Borrowing rules are taught in Chapter 02.

## Engineering applications

Strings show up in ordinary program data:

- Field names, job names, and status labels are `&str` literals or `String` values.
- Input that arrives as bytes is converted with `from_utf8` before it is treated as text.
- Protocol payloads and file bytes stay as `&[u8]` until UTF-8 is required.
- Byte length and character count answer different questions: buffer size versus scalar values.
- A prefix, suffix, or trimmed view is a `&str` slice of an existing string.
- Raw strings keep Windows paths, JSON fragments, and regular expressions readable when the text contains backslashes or quotes.
- Raw identifiers appear when generated or foreign names collide with keywords.

`rs-runframe` will read record labels, trim input, and distinguish a byte buffer from UTF-8 text. Those values need an explicit string type, a UTF-8 check when bytes become text, and slice ranges that stay on character boundaries.

## Summary

- `str` is the primitive UTF-8 string slice, usually used as `&str`. `String` is the owned, growable UTF-8 string.
- A string literal has type `&'static str`. `len` counts bytes.
- Raw strings skip escapes. Byte strings produce `&[u8; N]` and can hold non-UTF-8 data.
- Strings are sliced by byte ranges on character boundaries. Integer indexing is rejected.
- `chars` and `bytes` name the two standard views of UTF-8 text. `from_utf8` converts bytes to `str` only when the UTF-8 check succeeds.
- A raw identifier is `r#` plus a name. It is an identifier, not a string.
