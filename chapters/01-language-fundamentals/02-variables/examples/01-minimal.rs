// A `let` binding names a value. Bindings are immutable by default.
//
// Compile and run after the toolchain is installed (Chapter 00.02):
//   rustc 01-minimal.rs
//   .\01-minimal.exe          # Windows
//   ./01-minimal              # Linux and macOS
//
// The same program can be run on the Rust Playground:
//   https://play.rust-lang.org/
//
// Uncomment the assignment below and compile again. The compiler reports
// E0384: cannot assign twice to immutable variable.

fn main() {
    let count = 3;
    println!("count = {count}");

    // count = 4;
}
