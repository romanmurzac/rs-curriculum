# Variables

## Introduction

A Rust program names values so later code can read them. A `let` statement binds a value to a name. That binding is immutable by default: after the name receives a value, assignment cannot replace it. Mutability, shadowing, constants, and static items exist so a program can still update state, reuse a name after a transformation, and share a compile-time value across a crate.

This subchapter covers bindings, mutability, shadowing, constants, static variables, type inference, and the inferred type `_`. Chapter 01.01 introduced `let` as a declaration statement and showed that a block creates a scope. Primitive types are taught in 01.03. Compound types are taught in 01.04. Patterns in `let` are introduced in 01.09. Ownership of bound values is taught in Chapter 02. Interior mutability and atomics in concurrent code are taught in Chapter 06. `static mut` and unsafe access are taught in Chapter 07.

Chapter 01.01 treated `let count = 3` as syntax. This subchapter explains what that binding means, when the value may change, and how the compiler decides the type.

## Core theory

### Bindings

A `let` statement introduces a local name and usually initializes it with an expression:

```rust
let count = 3;
let ready = true;
```

The name is visible from the point of declaration until the end of the enclosing block, unless a later binding shadows it. Code before the declaration cannot use the name. A name declared in an inner block is invisible outside that block.

A binding can be declared first and initialized later. The first assignment initializes the binding, even when the binding is immutable. The compiler requires every path that uses the name to initialize it first:

```rust
let count;
count = 3;
println!("{count}");
```

Reading an uninitialized binding is a compile-time error, `E0381`. After that first assignment, a later assignment needs `mut`, the same as a binding initialized on the `let` line. Declaration and initialization on the same line is the usual style, because a reader can see the value next to the name.

A `let` statement can introduce more than one name when the pattern has several parts. Tuple and array destructuring belong to 01.04 and 01.09. The form used here binds one identifier.

An unused binding produces a warning. A leading underscore silences that warning:

```rust
let _unused = 3;
```

`_` alone discards a value. `_unused` still binds the value; the underscore only marks the name as intentionally unused.

### Mutability

Bindings are immutable by default. After `let count = 3`, this assignment fails:

```rust
let count = 3;
// count = 4; // error[E0384]: cannot assign twice to immutable variable
```

`mut` opts into assignment:

```rust
let mut count = 3;
count = 4;
```

`mut` is part of the binding, not part of the type. The type of `count` is still the integer type inferred for `3`. Assignment replaces the value stored in that binding. It does not change the type.

Immutability is the default because a value that cannot change is easier to reason about. `mut` records the intent that later code will update the binding. Prefer an immutable binding when the value is computed once.

Assignment requires a mutable binding. Compound assignment such as `count += 1` has the same requirement. Operators are taught in 01.06. The mutability rule is already in force.

### Shadowing

Shadowing declares a new binding with the same name as an earlier one:

```rust
let count = 3;
let count = count + 1;
```

The second `let` creates a new binding. The first `count` is hidden until the new binding’s scope ends. Shadowing is not assignment. The new binding can keep the same type, or it can use a different type:

```rust
let spaces = "   ";
let spaces = spaces.len();
```

The first `spaces` is a string slice. The second `spaces` is the length. Mutation cannot do that:

```rust
let mut spaces = "   ";
// spaces = spaces.len(); // error[E0308]: expected `&str`, found `usize`
```

A mutable binding keeps one type for its whole life. Shadowing is the tool for transforming a value and then treating the result as a new immutable binding.

An inner block can shadow an outer name for the duration of that block. When the block ends, the outer binding is visible again.

### Constants

A constant item binds a name to a value that is computed at compile time:

```rust
const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
```

Constants differ from `let` bindings in several ways:

- The keyword is `const`, not `let`.
- The type annotation is required.
- `mut` is not allowed. A constant is always immutable.
- The initializer must be a constant expression.
- A constant can be declared in a module or inside a block.
- The naming convention is `SCREAMING_SNAKE_CASE`. Immutable statics use the same convention.

A constant has no fixed memory address of its own. Uses of the constant receive the value. Taking a reference to a constant may create a temporary.

The initializer cannot depend on a runtime value such as a function argument. A call to an ordinary function is rejected with `E0015`. Literals, arithmetic on constants, and calls to `const fn` functions are ordinary constant expressions. Constant evaluation is performed by the compiler. Overflow in a const context is a compile-time error, `E0080`. A panic during constant evaluation is also a compile-time error.

Constants are the usual place for domain limits, unit conversions, and other named compile-time values.

### Static variables

A static item also names a compile-time value, and it places that value in one allocation for the whole program:

```rust
static MAX_RECORDS: u32 = 10_000;
```

Every reference to `MAX_RECORDS` refers to the same address. The type annotation is required. The initializer must be a constant expression. Statics live for the entire program and are not dropped at process exit.

Prefer a constant unless the program needs one of these properties:

- A single address for the value
- A large value that should not be copied at every use
- Interior mutability, such as an atomic counter stored in a `static`

A mutable static, `static mut`, exists. Reading or writing it requires `unsafe`, because concurrent access can race. 01.02 does not use `static mut`. Shared mutable state belongs with atomics and concurrency later, and unsafe static access belongs with Chapter 07.

A non-`mut` static whose type has no interior mutability can live in read-only memory. Access to an ordinary static is safe.

### Type inference

Rust is statically typed. Every binding has a type known at compile time. A type annotation is optional when the compiler can infer that type from the initializer and later uses:

```rust
let count = 3;
let ready: bool = true;
```

`count` is inferred. `ready` is annotated as `bool`. Integer literals default to `i32` when nothing else constrains them. Primitive types and those defaults are taught in 01.03.

Inference looks at the whole local context, not only the initializer. If later code uses the binding in a way that requires a specific type, that use can determine the type. If several types remain possible, the compiler asks for an annotation.

```rust
let parsed: i32 = "42".parse().expect("number");
```

`parse` can produce many types. The annotation on `parsed` selects `i32`. Strings and parsing are taught later. The inference rule is already visible: when the compiler cannot choose one type, the program must say which type it wants.

Function signatures require type annotations. Local bindings often do not. An annotation is still useful when it documents intent or when inference fails.

### The inferred type `_`

`_` in type position asks the compiler to infer that part of the type:

```rust
let count: _ = 3;
```

Here `_` is the inferred type, not the discard pattern. The compiler still has to find one unique type. `_` is useful when a longer type can be partly written and partly inferred.

`_` cannot be used as the type of an item such as a function, constant, or static. Those signatures must be complete, and the compiler reports `E0121` when `_` appears there. Local bindings and some generic arguments can use `_`.

The discard pattern `_` and the inferred type `_` share a token and have different roles. `let _ = 3` discards the value. `let count: _ = 3` binds `count` and asks for inference.

## Syntax and semantics

A `let` statement has this shape:

```rust
let name = expression;
let mut name = expression;
let name: Type = expression;
let name: Type;
```

The initializer is an expression. The `let` itself is a statement, as covered in 01.01.

A `let` binding is in scope from just after its declaration until the end of the block. Using the name before that declaration is rejected with `E0425`. Shadowing starts a new scope for that name at the second `let`. After the second `let`, later code uses the new binding.

Assignment to an immutable binding is rejected with `E0384`. Assignment of a value with the wrong type is rejected with `E0308`. Failed inference is rejected with `E0282` or `E0284` when the compiler cannot name one type.

Constants and statics are items. They can appear at module level, which `let` cannot. An item declared in a block is in scope for the whole block, so a constant can be used before the line that declares it.

Useful commands while studying bindings:

```console
cargo fmt
cargo check
cargo run
```

Change a binding from immutable to `mut`, replace assignment with shadowing, or remove a type annotation, then read the compiler’s result.

## Code examples

The examples for this subchapter live in [`examples/`](examples/).

- [`01-minimal.rs`](examples/01-minimal.rs) binds a value, prints it, and shows that default bindings are immutable.
- [`02-progressive.rs`](examples/02-progressive.rs) combines mutability, shadowing, and type inference with the statement and printing syntax from 01.01.
- [`03-engineering.rs`](examples/03-engineering.rs) uses constants and a static limit in a small record-count check.

Read the theory first, then compile and run each example. Remove `mut`, reassign an immutable name, or delete a required type annotation on a constant, and read the compiler diagnostic.

## Common mistakes

- **Assigning to an immutable binding.** Add `mut` when the same binding must change, or use `let` again to shadow the name.
- **Using `mut` to change a type.** Mutation keeps the original type. Shadowing can introduce a new binding with a different type.
- **Expecting a `const` to accept a runtime value.** Constant and static initializers must be constant expressions.
- **Omitting the type on `const` or `static`.** Both items require an explicit type.
- **Using a `let` name before its declaration.** A local binding is in scope only after the `let` statement. An item such as a constant is in scope for the whole block.
- **Reading a binding that is not initialized on every path.** The compiler reports `E0381` for use of an uninitialized local.
- **Leaving an unused binding without a leading underscore.** Prefix the name with `_` when the unused value is intentional.
- **Treating `_` in `let _: i32` as a named binding.** `_` discards the value. `name: _` asks for type inference.
- **Reaching for `static mut` to share counters.** Mutable statics require `unsafe`. Later chapters use atomics and other safe shared state.

## Engineering applications

Bindings are the ordinary state of a function:

- Immutable locals record a computed value once and then only read it.
- `mut` marks the few names that a loop or update actually changes.
- Shadowing turns an input value into a parsed or normalized value without inventing a second public name.
- Constants name limits, timeouts, and unit conversions in one place.
- Statics hold process-wide values that need one address or interior mutability.
- Type annotations appear where inference cannot finish, or where a signature must be explicit.

`rs-runframe` will accumulate more named values as it grows. The same rules apply: prefer immutable bindings, annotate item types, and keep compile-time limits in constants or statics.

## Summary

- `let` binds a value to a local name. The binding is immutable unless it is declared with `mut`.
- Shadowing creates a new binding with the same name and can change the type. Assignment cannot change the type.
- `const` names a compile-time value and has no required unique address. `static` names one program-wide allocation.
- Constants and statics require type annotations and constant initializers.
- Local types are inferred when the compiler can find one unique type. `_` in type position asks for that inference.
- A binding must be initialized before it is used, and it is visible only in its scope.
