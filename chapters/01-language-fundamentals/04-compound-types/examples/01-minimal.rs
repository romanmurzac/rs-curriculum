// A tuple groups values of different types. An array groups values of one type.
//
// Compile and run after the toolchain is installed (Chapter 00.02):
//   rustc 01-minimal.rs
//   .\01-minimal.exe          # Windows
//   ./01-minimal              # Linux and macOS
//
// The same program can be run on the Rust Playground:
//   https://play.rust-lang.org/
//
// Change `record.0` to `record.2` and compile again. The compiler reports
// E0609: the tuple has fields `0` and `1`.

fn main() {
    let record = (42u32, true);
    let counts = [10, 20, 30];

    println!("id = {}", record.0);
    println!("ready = {}", record.1);
    println!("first count = {}", counts[0]);
    println!("record = {record:?}");
    println!("counts = {counts:?}");
}
