// `if` chooses a branch. As an expression, `if` and `else` produce a value.
//
// Compile and run after the toolchain is installed (Chapter 00.02):
//   rustc 01-minimal.rs
//   .\01-minimal.exe          # Windows
//   ./01-minimal              # Linux and macOS
//
// The same program can be run on the Rust Playground:
//   https://play.rust-lang.org/
//
// Change `if records == 0` to `if records` and compile again. The compiler
// reports E0308: `if` expected `bool`, found integer.

fn main() {
    let records = 42;
    let status = if records == 0 { "empty" } else { "ready" };

    println!("records = {records}");
    println!("status = {status}");
}
