// An inline module groups a public function. `main` calls that function
// through the module path.
//
// Compile and run after the toolchain is installed (Chapter 00.02):
//   rustc 01-minimal.rs
//   .\01-minimal.exe          # Windows
//   ./01-minimal              # Linux and macOS
//
// The same program can be run on the Rust Playground:
//   https://play.rust-lang.org/
//
// Remove `pub` from `pub fn len` and compile again. The compiler reports
// E0603: function `len` is private.

mod batch {
    pub fn len() -> usize {
        3
    }
}

fn main() {
    println!("batch len = {}", batch::len());
}
