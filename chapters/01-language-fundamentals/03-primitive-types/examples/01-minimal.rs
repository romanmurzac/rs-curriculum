// The four scalar primitives: an integer, a float, a boolean, and a character.
//
// Compile and run after the toolchain is installed (Chapter 00.02):
//   rustc 01-minimal.rs
//   .\01-minimal.exe          # Windows
//   ./01-minimal              # Linux and macOS
//
// The same program can be run on the Rust Playground:
//   https://play.rust-lang.org/
//
// Change `42` to `42u8` or `2.5` to `2.5f32` and compile again. The suffix
// selects the type. The printed values stay the same.

fn main() {
    let records = 42;
    let ratio = 2.5;
    let ready = true;
    let mark = 'R';

    println!("records = {records}");
    println!("ratio = {ratio}");
    println!("ready = {ready}");
    println!("mark = {mark}");
}
