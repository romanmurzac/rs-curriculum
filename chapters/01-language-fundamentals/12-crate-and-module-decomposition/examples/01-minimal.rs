// Job naming and batch acceptance each live in their own module. `main`
// starts the program and calls the public functions.
//
// Compile and run after the toolchain is installed (Chapter 00.02):
//   rustc 01-minimal.rs
//   .\01-minimal.exe          # Windows
//   ./01-minimal              # Linux and macOS
//
// The same program can be run on the Rust Playground:
//   https://play.rust-lang.org/
//
// Remove `pub` from `pub fn name` and compile again. The compiler reports
// E0603: function `name` is private.

mod job {
    pub fn name() -> &'static str {
        "daily-load"
    }
}

mod batch {
    pub fn accepted_len() -> usize {
        2
    }
}

fn main() {
    println!("job {}", job::name());
    println!("accepted = {}", batch::accepted_len());
}
