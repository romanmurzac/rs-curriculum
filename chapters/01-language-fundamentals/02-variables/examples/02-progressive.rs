// Mutability, shadowing, and type inference, using the statement and printing
// syntax from 01.01.
//
// Compile and run:
//   rustc 02-progressive.rs
//   .\02-progressive.exe      # Windows
//   ./02-progressive          # Linux and macOS
//
// Remove `mut` from `processed` and compile again. The assignment then fails
// with E0384. Replace the second `let spaces` with `spaces = spaces.len()`
// and compile again. The compiler reports E0308, because mutation cannot
// change the type.

fn main() {
    let ready = true;
    println!("ready = {ready}");

    // `mut` allows assignment. The type of `processed` stays the same.
    let mut processed = 0;
    println!("processed = {processed}");
    processed = processed + 1;
    println!("processed = {processed}");

    // Shadowing creates a new binding. The type can change.
    let spaces = "   ";
    let spaces = spaces.len();
    println!("spaces = {spaces}");

    // A block from 01.01 can produce the value stored in a binding.
    let total = {
        let extra = 2;
        processed + extra
    };
    println!("total = {total}");

    // Inference needs an annotation when several types are possible.
    let parsed: i32 = "42".parse().expect("number");
    println!("parsed = {parsed}");

    // `_` in type position asks the compiler to infer the type.
    let doubled: _ = parsed + parsed;
    println!("doubled = {doubled}");

    let _unused = doubled;
}
