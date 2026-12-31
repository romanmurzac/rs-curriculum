// A function takes a record count and returns a status label.
//
// Compile and run after the toolchain is installed (Chapter 00.02):
//   rustc 01-minimal.rs
//   .\01-minimal.exe          # Windows
//   ./01-minimal              # Linux and macOS
//
// The same program can be run on the Rust Playground:
//   https://play.rust-lang.org/
//
// Add a semicolon after the `if` expression in `status_label` and compile
// again. The compiler reports E0308: the function expected `&str`, found `()`.

fn status_label(records: u32) -> &'static str {
    if records == 0 { "empty" } else { "ready" }
}

fn main() {
    let records = 42;
    let status = status_label(records);

    println!("records = {records}");
    println!("status = {status}");
}
