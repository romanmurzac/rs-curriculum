// A vector created with `vec!` stores a growable list of one element type.
//
// Compile and run after the toolchain is installed (Chapter 00.02):
//   rustc 01-minimal.rs
//   .\01-minimal.exe          # Windows
//   ./01-minimal              # Linux and macOS
//
// The same program can be run on the Rust Playground:
//   https://play.rust-lang.org/
//
// Add `counts.push(40);` after the `let counts` line and compile again.
// The compiler reports E0596: `counts` is not declared as mutable.

fn main() {
    let counts = vec![10, 20, 30];

    println!("len = {}", counts.len());
    println!("first = {}", counts[0]);
    println!("counts = {counts:?}");
}
