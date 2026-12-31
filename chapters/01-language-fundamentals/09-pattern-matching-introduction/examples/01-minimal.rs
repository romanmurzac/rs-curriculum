// A `let` pattern destructures a tuple and binds each field to a name.
//
// Compile and run after the toolchain is installed (Chapter 00.02):
//   rustc 01-minimal.rs
//   .\01-minimal.exe          # Windows
//   ./01-minimal              # Linux and macOS
//
// The same program can be run on the Rust Playground:
//   https://play.rust-lang.org/
//
// Change `let (count, ready) = record;` to `let (count, ready, extra) = record;`
// and compile again. The compiler reports E0308: the tuple has two fields.

fn main() {
    let record = (42u32, true);
    let (count, ready) = record;

    println!("count = {count}");
    println!("ready = {ready}");
    println!("record = {record:?}");
}
