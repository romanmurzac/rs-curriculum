// Addition produces a number. Comparison produces a `bool`.
//
// Compile and run after the toolchain is installed (Chapter 00.02):
//   rustc 01-minimal.rs
//   .\01-minimal.exe          # Windows
//   ./01-minimal              # Linux and macOS
//
// The same program can be run on the Rust Playground:
//   https://play.rust-lang.org/
//
// Change `total == 42` to `total == 42 == true` and compile again. Comparison
// operators cannot be chained. Write `total == 42 && true` for two checks.

fn main() {
    let left = 40;
    let right = 2;
    let total = left + right;
    let complete = total == 42;

    println!("total = {total}");
    println!("complete = {complete}");
}
