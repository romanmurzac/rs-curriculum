# Functions

## Introduction

A function names a block of code, the values it accepts, and the value it produces. `main` is the entry point of a binary. Other functions split a program into steps that can be called more than once. Each parameter has a declared type. The return type is declared after `->`, or it is `()` when that arrow is omitted.

This subchapter covers parameters, return types, expressions, and early returns. Chapter 01.01 introduced statements, expressions, blocks, and `fn main`. Chapter 01.02 introduced bindings. Chapter 01.03 through 01.05 introduced the types a function can take and return. Chapter 01.06 introduced the operators used inside a function body. Chapter 01.07 introduced `if`, loops, and `match`, including `return` as the keyword that leaves a function. Pattern matching, including destructuring in a parameter, is taught in 01.09. Growable collections, including `Vec`, are taught in 01.10. Modules and `pub` are taught in 01.11. Ownership of moved arguments is taught in Chapter 02. Methods, associated functions, and `impl` blocks are taught in Chapter 03. Generic functions are taught in Chapter 03. Closures and function pointers are taught in Chapter 04. This subchapter uses `&str` and `&[T]` as parameter and return types so a function can read text or a sequence. The borrowing rules for those references are taught in Chapter 02.

Chapter 01.07 used `if`, `for`, and `match` inside `main`. This subchapter moves those steps into named functions and shows how a call passes arguments and receives a result.

## Core theory

### What a function is

A function is an item that gives a name to a reusable step. The language needs functions because a growing program repeats the same work: print a status, measure a length, or compute a remaining count. A function gathers that work in one place, states the values it needs, and states the value it produces.

Chapter 01.01 already used `fn main`. `main` is a function with a special role: it is the entry point of a binary. Other functions have the same definition form and a different purpose. They perform one named step that `main`, or another function, can call.

A small program can define a helper, call it from `main`, and print:

```rust
fn main() {
    println!("Hello, world!");
    announce();
}

fn announce() {
    println!("records ready");
}
```

The compiler checks that every called name exists, that each definition is well formed, and that a call supplies the values the function declared. A reader who calls a name that has no definition should expect the compiler to reject the program.

### Defining a function

A function definition starts with `fn`, then a name, a parameter list, an optional return type, and a body block. `fn` is the keyword that introduces the item. The name is the identifier later used at the call. The body block is the code that runs when the function is called.

```rust
fn announce() {
    println!("records ready");
}
```

This definition has an empty parameter list and an omitted return type. The body prints a message. The compiler treats `announce` as a function item in the current module.

A function can be defined before or after the call site. Function names use `snake_case`. Two functions with the same name in the same module are `E0428`. The language needs a unique name in one module so that a call can resolve to one function.

### Calling a function

A call writes the function name and a parenthesized argument list: `announce()`. The call is an expression. Its value is the value the function returns. The language needs the parentheses because a bare name refers to the function item, and the call is the operation that runs the body.

`five` without parentheses names the function item. A call needs the parentheses. Printing `five` with `{}` is `E0277`. The compiler suggests `five()`. A reader who writes `println!("{}", five);` when `five` is a function should expect `E0277`, and a suggestion to write `five()`.

### Parameters and arguments

A parameter is a binding in the function signature. An argument is the value supplied at the call. The language needs both names because the definition and the call have different roles: the definition declares what the function accepts, and the call supplies concrete values.

Each parameter needs a type. The compiler needs that type so that the body can be checked before any call is made. `fn show(x)` does not parse. The compiler asks for a type such as `x: i32`.

```rust
fn print_labeled(value: i32, unit_label: char) {
    println!("{value}{unit_label}");
}

fn main() {
    print_labeled(5, 'h');
}
```

Multiple parameters are separated by commas. The call supplies one argument for each parameter, in the same order. `add(1)` when `add` takes two `i32` values is `E0061`. Passing `"2"` where an `i32` is required is `E0308`. Ordinary Rust functions have a fixed argument count.

A reader who omits a parameter type should expect a parse error that asks for a type. A reader who calls a two-argument function with one argument should expect `E0061`, which names the missing or extra argument.

### Mutable parameters

A parameter is immutable unless it is written `mut`. The language needs that default because a parameter is a local binding, and Chapter 01.02 already taught that a binding is immutable unless it is `mut`. A body that updates a parameter must say so in the signature.

`n += 1` on `fn bump(n: u32)` is `E0384`. `fn bump(mut n: u32)` can update that local binding. Updating the parameter changes the function’s copy of a `u32`. The caller’s `u32` stays unchanged.

```rust
fn bump(mut n: u32) -> u32 {
    n += 1;
    n
}
```

A reader who assigns to an immutable parameter should expect `E0384`. The repair is `mut` on that parameter when the body updates it.

An unused parameter produces the `unused_variables` warning. A leading underscore, such as `_n`, marks an unused parameter as intentional.

### Copying and moving into parameters

A `u32` argument is copied into the parameter. After `take(n)` where `n` is `u32`, `n` remains usable. A `String` argument is moved into a `String` parameter. Using that `String` after the call is `E0382`. Ownership of moved values is taught in Chapter 02. A parameter of type `&str` or `&[T]` reads the caller’s data and leaves the original binding usable.

The language needs these three cases because different types have different ways of being passed. A copied integer can be used by both sides. A moved `String` belongs to the function after the call. A borrowed view lets the function read the caller’s value and leave that value in place.

A reader who passes a `String` by value and then uses the original binding should expect `E0382`. Passing `&str` keeps the original `String` usable when the function only reads the text.

### Return types

A return type is written after `->`. When the arrow is omitted, the function returns `()`. The language needs a declared return type so that every call site knows the type of the value the call produces.

```rust
fn five() -> i32 {
    5
}

fn main() {
    let x = five();
    println!("{x}");
}
```

`five()` produces the `i32` value `5`, and `x` holds that value.

The value of the function body is the value of its last expression. `5` with no semicolon is that value. A semicolon turns the expression into a statement. The body then produces `()`. A function declared `-> i32` whose body ends with `x + 1;` is `E0308`: expected `i32`, found `()`. The compiler suggests removing the semicolon.

A reader who writes:

```rust
fn plus_one(x: i32) -> i32 {
    x + 1;
}
```

should expect `E0308`, because the trailing semicolon discards the `i32` and the body produces `()`. Remove the semicolon, or write `return x + 1;`.

A function with no declared return type returns `()`. `return 1;` in such a function is `E0308`.

### Early `return`

`return value;` leaves the function immediately and produces `value`. A `return` expression has type `!`. The usual style returns the last expression and uses `return` for an early exit. The language needs `return` so that a function can leave before the last expression when a special case has already produced the result.

```rust
fn label(records: u32) -> &'static str {
    if records == 0 {
        return "empty";
    }
    "ready"
}
```

`label(0)` returns `"empty"`. `label(42)` skips the `return` and produces `"ready"` from the last expression.

`if` and `match` can produce the function’s result when every arm has the declared return type:

```rust
fn classify(n: u32) -> &'static str {
    if n == 0 {
        "empty"
    } else if n == 1 {
        "one"
    } else {
        "many"
    }
}
```

`return` leaves the function. `break` leaves a loop. Inside a function that contains a loop, those two keywords have those two roles.

### Expressions in a function body

A function body is a block. Statements run for their effects. Expressions produce values. A call, a block, an `if`, a `match`, and a `loop` that `break`s with a value can all supply the returned value. The language needs that rule because Chapter 01.01 already taught that a trailing expression is the block’s value, and a function body is a block.

```rust
fn plus_one(x: i32) -> i32 {
    x + 1
}
```

`x + 1` is the returned expression. The same rules from 01.01 apply: a trailing expression is the block’s value, and a trailing semicolon discards that value.

A function can return a tuple, an array of a known length, `Option`, or another type already introduced:

```rust
fn split_count(total: u32, size: u32) -> (u32, u32) {
    (total / size, total % size)
}

fn first(counts: &[u32]) -> Option<u32> {
    counts.get(0).copied()
}
```

`split_count(250, 100)` returns `(2, 50)`. `first` returns `Some` of the first element, or `None` when the slice is empty. `get` was taught in 01.04. `copied` turns `Option<&u32>` into `Option<u32>` because `u32` implements `Copy`. `Option` as an error-handling type is taught in Chapter 03.

The compiler checks that the body’s value has the declared return type. A body that produces a different type is `E0308`.

### `&str` parameters

A function that reads text can take `&str`. A string literal is already a `&str`. A `String` is passed with `&owned`. After the call, the `String` remains usable. The language needs `&str` parameters so that one function can read a literal, a `String`, or another string view.

```rust
fn label_len(label: &str) -> usize {
    label.len()
}

fn trim_label(label: &str) -> &str {
    label.trim()
}
```

`label_len("daily-load")` returns the length of that text. `trim_label` returns a view of the same text with surrounding whitespace removed.

When a function has one reference parameter and returns a reference, the compiler infers that the result comes from that input. `trim_label` can return `&str` without a lifetime name.

A function with two `&str` parameters that returns `&str` is `E0106` until the signature names which input the result comes from. Named lifetimes are taught in Chapter 02. A reader who writes `fn pick(a: &str, b: &str) -> &str` should expect `E0106`.

Functions that take `&str` were deferred from 01.05 to this subchapter.

### Slice parameters

A function that reads a sequence of numbers can take `&[u32]`. The language needs slice parameters so that one function can read an array of a known length, or a later `Vec`, through the same view.

```rust
fn sum(counts: &[u32]) -> u32 {
    let mut total = 0;
    for count in counts {
        total += count;
    }
    total
}
```

`sum(&counts)` walks the array through a slice. After the call, `counts` remains usable. Functions that take or return tuples, arrays, and slices were deferred from 01.04.

The compiler checks that the argument can be viewed as `&[u32]`. An array of the wrong element type is a type error at the call.

### Nested functions

A function can be defined inside another function. The inner function is visible in that block. The language allows this form when a helper belongs to one body and has no use outside that body.

```rust
fn main() {
    fn inner() -> i32 {
        7
    }
    println!("{}", inner());
}
```

Item functions at the crate root, including `main` and helpers beside `main`, are the usual form in these lessons. Modules are taught in 01.11.

The compiler still checks the inner function’s signature and body. A call to `inner` from outside `main` is rejected, because that name is visible in the enclosing block.

## Syntax and semantics

A function signature is checked, then a call evaluates each argument and runs the body. The body’s value becomes the call’s value.

```rust
fn remaining(processed: u32, limit: u32) -> u32 {
    if processed >= limit {
        return 0;
    }
    limit - processed
}

fn main() {
    let left = remaining(40, 100);
    println!("{left}");
}
```

The compiler rejects a missing parameter type. It rejects the wrong number of arguments with `E0061`. It rejects a wrong argument type with `E0308`. It rejects a trailing semicolon on a required return value with `E0308`. It rejects assignment to an immutable parameter with `E0384`. It rejects a duplicate function name with `E0428`. It warns about an unused parameter. It rejects a returned `&str` from two `&str` inputs with `E0106`.

Useful commands while studying functions:

```console
cargo fmt
cargo check
cargo run
```

Omit a parameter type, call a two-argument function with one argument, add a semicolon after the last expression, assign to an immutable parameter, or write a function that returns `&str` from two `&str` parameters, then read the compiler result.

## Code examples

The examples for this subchapter live in [`examples/`](examples/).

- [`01-minimal.rs`](examples/01-minimal.rs) defines a function that takes a record count and returns a status label, then calls it from `main`.
- [`02-progressive.rs`](examples/02-progressive.rs) combines parameters, return values, early returns, `&str`, slices, and tuples with the types and control flow from 01.03 through 01.07.
- [`03-engineering.rs`](examples/03-engineering.rs) uses functions to classify a record size, sum a batch, and report remaining capacity.

Read the theory first, then compile and run each example. Omit a parameter type, call a function with the wrong number of arguments, add a semicolon after a return expression, or assign to an immutable parameter, and read the result.

## Common mistakes

- **Omitting a parameter type.** Every parameter needs a declared type.
- **Calling a function with the wrong number of arguments.** The call supplies one argument per parameter. `E0061` names the missing or extra argument.
- **Passing the wrong argument type.** The argument type must match the parameter type.
- **Ending a returned expression with a semicolon.** The body then produces `()`. Remove the semicolon, or write `return value;`.
- **Writing `five` when the call is `five()`.** Parentheses perform the call.
- **Assigning to an immutable parameter.** Write `mut` on that parameter when the body updates it.
- **Leaving an unused parameter without `_`.** Prefix the name with `_` when the parameter is unused.
- **Using `return` when a trailing expression already produces the value.** `return` is the early-exit form. The last expression is the usual result.
- **Returning `&str` from two reference parameters without naming the source.** One reference input lets the compiler infer the result. Two inputs need named lifetimes from Chapter 02.
- **Passing a `String` by value and using it after the call.** A `String` argument is moved. Pass `&str` when the function only reads the text. Ownership is taught in Chapter 02.

## Engineering applications

Functions show up in ordinary program data:

- A status label is chosen by a function that takes a count or a size.
- A batch total is computed by a function that takes `&[u32]`.
- Remaining capacity is computed from a processed count and a limit.
- A job name is read through a `&str` parameter.
- An early `return` handles an empty batch or a reached limit.
- A tuple return reports both a batch count and a leftover size.

Chapter 01.08 of `rs-runframe` moves the print into a function. That step produces tag `v1.8.0`. The binary calls that function, and the print of the application name or startup status lives in the function.

## Summary

- `fn` defines a function. A call writes the name and a parenthesized argument list. Definition order does not matter.
- Every parameter has a type. The call supplies one argument of that type for each parameter.
- The return type follows `->`. An omitted return type is `()`. The last expression is the usual result. `return` leaves early.
- A parameter is immutable unless it is `mut`. A `u32` argument is copied. A `&str` or `&[T]` argument lets the caller keep the original value.
- One reference parameter can return a reference with an inferred lifetime. Two reference inputs that return a reference need named lifetimes from Chapter 02.
