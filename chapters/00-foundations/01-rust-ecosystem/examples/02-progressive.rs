// A compiled program can take input and produce output.
//
// Command-line arguments are explained later. Here, observe that the same
// binary prints a different line when the argument changes.
//
// Compile and run after the toolchain is installed (Chapter 00.02):
//   rustc 02-progressive.rs
//   .\02-progressive.exe
//   .\02-progressive.exe Ada
//
// On Linux and macOS, run `./02-progressive` and `./02-progressive Ada`.

fn main() {
    let name = std::env::args()
        .nth(1)
        .unwrap_or_else(|| String::from("world"));

    println!("Hello, {name}!");
}
