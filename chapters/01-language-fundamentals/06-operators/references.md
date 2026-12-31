# 01.06 - References

These sources support the operators lesson. Study [`theory.md`](theory.md) and [`examples/`](examples/) first, then use the cited sections for original wording and further depth.

Citation rules are defined in [references-policy.md](../../../docs/references-policy.md). Catalog entries live in [`resources/`](../../../resources/).

## Official documentation

The Rust Programming Language, "Data Types", section "Numeric Operations"
https://doc.rust-lang.org/book/ch03-02-data-types.html
Used for `+`, `-`, `*`, `/`, and `%`, integer division that truncates toward zero, and the pointer to Appendix B for the full operator list.

The Rust Programming Language, Appendix B, "Operators and Symbols", table "Operators"
https://doc.rust-lang.org/book/appendix-02-operators.html
Used for the arithmetic, comparison, logical, bitwise, shift, assignment, and compound-assignment operators, and for the note that `&&` and `||` are short-circuiting.

The Rust Reference, "Operator expressions", sections "Overflow", "Negation operators", "Arithmetic and logical binary operators", "Comparison operators", "Lazy boolean operators", "Assignment expressions", and "Compound assignment expressions"
https://doc.rust-lang.org/reference/expressions/operator-expr.html
Used for integer overflow of `+`, `-`, `*`, `/`, `%`, and shifts, unary `-` and `!`, integer remainder signs, division by zero, chained-comparison parentheses, short-circuit `&&` and `||`, assignment producing `()`, and compound assignment as one token.

The Rust Reference, "Expressions", sections "Expression precedence" and "Evaluation order of operands"
https://doc.rust-lang.org/reference/expressions.html
Used for operator grouping from `*` `/` `%` through assignment, left-to-right evaluation of ordinary binary operators, and the rule that comparisons borrow their operands.

The Standard Library, module `std::ops`
https://doc.rust-lang.org/std/ops/
Used for the overloadable arithmetic, bitwise, shift, and compound-assignment operators, and for the rule that `&&` and `||` cannot be overloaded. Implementing these traits is taught in Chapter 03.

The Standard Library, trait `std::ops::Add`
https://doc.rust-lang.org/std/ops/trait.Add.html
Used for the `+` operator, including `String + &str`.

The Standard Library, trait `std::ops::AddAssign`
https://doc.rust-lang.org/std/ops/trait.AddAssign.html
Used for `+=`, including `u32 += 1` and `String += &str`.

The Standard Library, trait `std::ops::Not`
https://doc.rust-lang.org/std/ops/trait.Not.html
Used for `!` as logical negation on `bool` and bitwise complement on integers.

The Standard Library, module `std::cmp`
https://doc.rust-lang.org/std/cmp/
Used for `PartialEq` as the source of `==` and `!=`, and `PartialOrd` as the source of `<`, `<=`, `>`, and `>=`.

The Standard Library, trait `std::cmp::PartialEq`
https://doc.rust-lang.org/std/cmp/trait.PartialEq.html
Used for equality comparison, including `NaN != NaN` on floating-point types.

The Standard Library, trait `std::cmp::PartialOrd`
https://doc.rust-lang.org/std/cmp/trait.PartialOrd.html
Used for ordered comparison with `<`, `<=`, `>`, and `>=`.

The Standard Library, primitive `bool`
https://doc.rust-lang.org/std/primitive.bool.html
Used for `true` and `false` as the operands of `&&`, `||`, and `!`.

Rust By Example, "Literals and operators"
https://doc.rust-lang.org/rust-by-example/primitives/literals.html
Used for integer addition and subtraction, short-circuit `&&` and `||`, `!`, and bitwise `&`, `|`, `^`, `<<`, and `>>`.

The rustc book, "Deny-by-default lints", sections "`arithmetic_overflow`" and "`unconditional_panic`"
https://doc.rust-lang.org/rustc/lints/listing/deny-by-default.html
Used for compile-time rejection of a proven overflowing shift and of integer division or remainder by a proven zero.

The rustc book, "Warn-by-default lints", section "`invalid_nan_comparisons`"
https://doc.rust-lang.org/rustc/lints/listing/warn-by-default.html
Used for the warning on a comparison with a proven `NaN`.

rustc error codes, "E0308"
https://doc.rust-lang.org/error_codes/E0308.html
Used for a type mismatch, including mixed numeric operands and `&&` applied to an integer.

rustc error codes, "E0277"
https://doc.rust-lang.org/error_codes/E0277.html
Used for a missing trait implementation, including `i32 + u32`.

rustc error codes, "E0369"
https://doc.rust-lang.org/error_codes/E0369.html
Used for a binary operator that the operand types do not support, including `"a" + "b"`.

rustc error codes, "E0384"
https://doc.rust-lang.org/error_codes/E0384.html
Used for assignment or compound assignment to an immutable binding.

rustc error codes, "E0600"
https://doc.rust-lang.org/error_codes/E0600.html
Used for a unary operator applied to a type that does not support it, including `-1u8`.

## Books

Programming Rust, 2nd Edition, Chapter 6, "Expressions", sections "Precedence and Associativity", "Arithmetic, Bitwise, Comparison, and Logical Operators", and "Assignment"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/ch06.html
Used for operator grouping, the built-in arithmetic, bitwise, comparison, and logical operators, and assignment.

Rust in Action, Chapter 2, "Language foundations", sections "Integers and floating-point numbers" and "Comparing numbers"
https://www.rustinaction.com/
Used for infix arithmetic, numeric comparison, mixed-type comparisons, and floating-point equality.

## External resources

Rust Playground
https://play.rust-lang.org/
Used to compile and run the small programs in this subchapter.
