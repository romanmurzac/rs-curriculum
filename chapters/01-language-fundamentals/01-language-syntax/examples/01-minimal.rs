// A small program built from comments, a block, statements, and println!.
//
// Compile and run after the toolchain is installed (Chapter 00.02):
//   rustc 01-minimal.rs
//   .\01-minimal.exe          # Windows
//   ./01-minimal              # Linux and macOS
//
// The same program can be run on the Rust Playground:
//   https://play.rust-lang.org/

fn main() {
    // Line comments are ignored by the compiler.

    /* A block comment can span lines.
       /* Nested block comments are valid. */
    */

    // `let` is a declaration statement. It introduces a name.
    let ready = true;

    // `println!` is an expression. The semicolon makes it a statement.
    println!("ready = {ready}");

    // A block is an expression. This block ends with a statement, so its
    // value is discarded.
    {
        println!("inside a nested block");
    }
}
