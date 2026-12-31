// A string literal is `&str`. `String` is the owned, growable UTF-8 string.
//
// Compile and run after the toolchain is installed (Chapter 00.02):
//   rustc 01-minimal.rs
//   .\01-minimal.exe          # Windows
//   ./01-minimal              # Linux and macOS
//
// The same program can be run on the Rust Playground:
//   https://play.rust-lang.org/
//
// Add `println!("{}", owned[0]);` and compile again. The compiler reports
// E0277: string indices are ranges of `usize`.

fn main() {
    let literal: &str = "records";
    let owned = String::from("runframe");

    println!("literal = {literal}");
    println!("owned = {owned}");
}
